mod xml;

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{self, BufRead, Write};

use super::text::read_lossy;
use super::Collapse;
use crate::util::count::Stacks;
use crate::util::invalid;
use xml::{Event, Xml};

/// Folds the `time-profile` table that `xcrun xctrace export` writes as XML. Every row counts 1.
#[derive(Default)]
pub struct Folder(());

const ROOT: &str = "trace-query-result";

impl Collapse for Folder {
    fn collapse<R, W>(&mut self, reader: R, writer: W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        let text = read_lossy(reader)?;
        let mut profile = Profile::default();
        profile.read(&mut Xml::new(&text))?;
        profile.stacks()?.write(writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        let declaration = input.find("<?xml")?;
        input[declaration..].contains("<trace-query-result").then_some(true)
    }
}

/// Elements are written once with an `id` and named by `ref` afterwards. A row that only names a
/// tagged backtrace is not counted, as in the original.
#[derive(Default)]
struct Profile<'a> {
    frames: HashMap<u64, Cow<'a, str>>,
    /// Frame ids, leaf first.
    backtraces: HashMap<u64, Vec<u64>>,
    /// Rows per backtrace.
    rows: HashMap<u64, usize>,
}

fn unexpected_end() -> io::Error {
    invalid("Unexpected EOF")
}

impl<'a> Profile<'a> {
    fn read(&mut self, xml: &mut Xml<'a>) -> io::Result<()> {
        let mut depth = 0_usize;
        let mut in_result = false;
        loop {
            match xml.next()? {
                Event::Start { name, empty, .. } => {
                    if depth == 0 && name == ROOT {
                        in_result = true;
                    }
                    if name == "row" && in_result && !empty {
                        self.row(xml)?;
                    } else if !empty {
                        depth += 1;
                    } else if depth == 0 && in_result {
                        return Ok(());
                    }
                }
                Event::End => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 && in_result {
                        return Ok(());
                    }
                }
                Event::Eof => return Err(unexpected_end()),
            }
        }
    }

    /// Everything up to the end of the row. The first backtrace counts.
    fn row(&mut self, xml: &mut Xml<'a>) -> io::Result<()> {
        let mut found = None;
        self.children(xml, &mut found)?;
        if let Some(id) = found {
            *self.rows.entry(id).or_insert(0) += 1;
        }
        Ok(())
    }

    fn children(&mut self, xml: &mut Xml<'a>, found: &mut Option<u64>) -> io::Result<()> {
        loop {
            let (name, attributes, empty) = match xml.next()? {
                Event::Start { name, attributes, empty } => (name, attributes, empty),
                Event::End => return Ok(()),
                Event::Eof => return Err(unexpected_end()),
            };
            match name {
                "backtrace" => {
                    let id = self.backtrace(xml, attributes, empty)?;
                    found.get_or_insert(id);
                }
                _ if !empty => self.children(xml, found)?,
                _ => {}
            }
        }
    }

    fn backtrace(
        &mut self,
        xml: &mut Xml<'a>,
        attributes: &'a str,
        empty: bool,
    ) -> io::Result<u64> {
        if let Some(id) = number(attributes, "ref")? {
            if !self.backtraces.contains_key(&id) {
                return Err(bad_backtrace(id));
            }
            if !empty {
                self.frames(xml)?;
            }
            return Ok(id);
        }
        let id = number(attributes, "id")?.ok_or_else(|| invalid("No id found in attributes"))?;
        let frames = if empty { Vec::new() } else { self.frames(xml)? };
        self.backtraces.insert(id, frames);
        Ok(id)
    }

    /// The frames up to the end of a backtrace.
    fn frames(&mut self, xml: &mut Xml<'a>) -> io::Result<Vec<u64>> {
        let mut frames = Vec::new();
        let mut depth = 0_usize;
        loop {
            match xml.next()? {
                Event::Start { name, attributes, empty } => {
                    if name == "frame" && depth == 0 {
                        frames.push(self.frame(attributes)?);
                    }
                    depth += usize::from(!empty);
                }
                Event::End if depth == 0 => return Ok(frames),
                Event::End => depth -= 1,
                Event::Eof => return Err(unexpected_end()),
            }
        }
    }

    fn frame(&mut self, attributes: &'a str) -> io::Result<u64> {
        if let Some(id) = number(attributes, "ref")? {
            return Ok(id);
        }
        let name = xml::attribute(attributes, "name");
        let (Some(id), Some(name)) = (number(attributes, "id")?, name) else {
            return Err(invalid("Get ref_id or attributes of frame failed."));
        };
        if self.frames.insert(id, xml::unescape(name)?).is_some() {
            return Err(invalid(format!("Repeated frame id in xctrace output: FrameId({id})")));
        }
        Ok(id)
    }

    fn stacks(&self) -> io::Result<Stacks> {
        let mut stacks = Stacks::default();
        for (id, &count) in &self.rows {
            let mut stack = String::new();
            for (i, frame) in self.backtraces[id].iter().rev().enumerate() {
                let name = self.frames.get(frame);
                let name = name.ok_or_else(|| invalid(format!("Invalid frame ref id: {frame}")))?;
                if i > 0 {
                    stack.push(';');
                }
                stack.push_str(name);
            }
            stacks.add(stack, count);
        }
        Ok(stacks)
    }
}

fn bad_backtrace(id: u64) -> io::Error {
    invalid(format!("Invalid backtrace ref id: {id}"))
}

fn number(attributes: &str, name: &str) -> io::Result<Option<u64>> {
    let Some(text) = xml::attribute(attributes, name) else { return Ok(None) };
    let number = text.parse();
    number
        .map(Some)
        .map_err(|e: std::num::ParseIntError| invalid(format!("Unrecognized id: {text}: {e:?}")))
}
