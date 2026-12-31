mod xml;

use std::io::{self, BufRead, Write};

use super::names::demangle;
use super::stacks::{self, Stacks};
use super::text::read_lossy;
use super::Collapse;
use crate::util::hash::Seed;
use crate::util::invalid;
use crate::util::table::SliceTable;
use xml::{Attributes, Event, Xml};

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
        let mut profile = Profile::new(Seed::random());
        profile.read(&mut Xml::new(&text))?;
        stacks::write(&[profile.stacks()?], writer)
    }

    fn is_applicable(&mut self, input: &str) -> Option<bool> {
        let (_, after) = input.split_once("<?xml version=\"")?;
        after.find("?>")?;
        let (_, root) = input.split_once("<trace-query-result")?;
        (!root.is_empty()).then_some(true)
    }
}

/// Elements are written once with an `id` and named by `ref` afterwards. A row that only names a
/// tagged backtrace is not counted, as in the original.
struct Profile {
    seed: Seed,
    /// The numbers of frames in the file, here called 0, 1, 2 and so on.
    frame_ids: SliceTable<u64>,
    /// The unit in `stacks` of each frame, once its name is known.
    units: Vec<Option<u32>>,
    backtrace_ids: SliceTable<u64>,
    backtraces: Vec<Backtrace>,
    /// The frames of all backtraces, leaf first.
    frames: Vec<u32>,
    stacks: Stacks,
}

#[derive(Clone, Copy)]
struct Backtrace {
    start: usize,
    end: usize,
    rows: u64,
}

fn unexpected_end() -> io::Error {
    invalid("Unexpected EOF")
}

impl Profile {
    fn new(seed: Seed) -> Self {
        Self {
            seed,
            frame_ids: SliceTable::new(),
            units: Vec::new(),
            backtrace_ids: SliceTable::new(),
            backtraces: Vec::new(),
            frames: Vec::new(),
            stacks: Stacks::new(seed),
        }
    }

    fn read(&mut self, xml: &mut Xml<'_>) -> io::Result<()> {
        loop {
            match xml.next()? {
                Event::Start { name: ROOT, empty: true, .. } => return Ok(()),
                Event::Start { name: ROOT, .. } => break,
                Event::Start { .. } | Event::End { .. } => {}
                Event::Eof => return Err(unexpected_end()),
            }
        }
        loop {
            match xml.next()? {
                Event::Start { name: "row", empty: false, .. } => self.row(xml)?,
                Event::End { name: ROOT } => return Ok(()),
                Event::Start { .. } | Event::End { .. } => {}
                Event::Eof => return Err(unexpected_end()),
            }
        }
    }

    /// Everything up to the end of the row. Its last backtrace counts.
    fn row(&mut self, xml: &mut Xml<'_>) -> io::Result<()> {
        let mut found = None;
        let mut depth = 0_usize;
        loop {
            match xml.next()? {
                Event::Start { name: "backtrace", attributes, empty } => {
                    found = Some(self.backtrace(xml, attributes, empty)?);
                }
                Event::Start { empty, .. } => depth += usize::from(!empty),
                Event::End { .. } if depth == 0 => break,
                Event::End { .. } => depth -= 1,
                Event::Eof => return Err(unexpected_end()),
            }
        }
        if let Some(backtrace) = found {
            self.backtraces[backtrace].rows += 1;
        }
        Ok(())
    }

    fn backtrace(&mut self, xml: &mut Xml<'_>, attributes: &str, empty: bool) -> io::Result<usize> {
        let start = self.frames.len();
        if !empty {
            self.read_frames(xml)?;
        }
        let attributes = xml::attributes(attributes);
        // Only a self-closing tag can be a reference.
        if let Some(id) = reference(&attributes).filter(|_| empty) {
            let known = self.backtrace_ids.find(self.seed.id(id), &[&[id]]);
            let known = known.ok_or_else(|| invalid(format!("Invalid backtrace ref id: {id}")))?;
            return Ok(known as usize);
        }
        let id = number(attributes.id.ok_or_else(no_id)?)?;
        let (index, new) = self.backtrace_ids.insert(self.seed.id(id), &[&[id]]);
        let index = index as usize;
        if new {
            self.backtraces.push(Backtrace { start: 0, end: 0, rows: 0 });
        }
        let end = self.frames.len();
        self.backtraces[index] = Backtrace { start, end, ..self.backtraces[index] };
        Ok(index)
    }

    /// Adds the frames up to the end of a backtrace.
    fn read_frames(&mut self, xml: &mut Xml<'_>) -> io::Result<()> {
        let mut depth = 0_usize;
        loop {
            match xml.next()? {
                Event::Start { name, attributes, empty } => {
                    if name == "frame" && depth == 0 {
                        let frame = self.frame(attributes, empty)?;
                        self.frames.push(frame);
                    }
                    depth += usize::from(!empty);
                }
                Event::End { .. } if depth == 0 => return Ok(()),
                Event::End { .. } => depth -= 1,
                Event::Eof => return Err(unexpected_end()),
            }
        }
    }

    fn frame(&mut self, attributes: &str, empty: bool) -> io::Result<u32> {
        let attributes = xml::attributes(attributes);
        if let Some(id) = reference(&attributes).filter(|_| empty) {
            return Ok(self.frame_index(id));
        }
        let no_attributes = || invalid("Get ref_id or attributes of frame failed.");
        let missing = || if empty { no_attributes() } else { no_id() };
        let id = number(attributes.id.ok_or_else(missing)?)?;
        let name = attributes.name.ok_or_else(missing)?;
        let name = xml::unescape(name)?;
        let index = self.frame_index(id);
        let (unit, _) =
            self.stacks.unit(0, [name.as_bytes(), b""], |out| out.push_str(&demangle(&name)));
        if self.units[index as usize].replace(unit).is_some() {
            return Err(invalid(format!("Repeated frame id in xctrace output: FrameId({id})")));
        }
        Ok(index)
    }

    fn frame_index(&mut self, id: u64) -> u32 {
        let (index, new) = self.frame_ids.insert(self.seed.id(id), &[&[id]]);
        if new {
            self.units.push(None);
        }
        index
    }

    fn stacks(mut self) -> io::Result<Stacks> {
        let mut units = Vec::new();
        for backtrace in self.backtraces.iter().filter(|backtrace| backtrace.rows > 0) {
            units.clear();
            for &frame in &self.frames[backtrace.start..backtrace.end] {
                units.push(self.units[frame as usize].ok_or_else(|| {
                    let id = self.frame_ids.get(frame)[0];
                    invalid(format!("Invalid frame ref id: {id}"))
                })?);
            }
            self.stacks.add(&units, backtrace.rows);
        }
        Ok(self.stacks)
    }
}

/// The number in `ref`; anything else there does not count.
fn reference(attributes: &Attributes<'_>) -> Option<u64> {
    attributes.reference?.parse().ok()
}

fn no_id() -> io::Error {
    invalid("No id found in attributes")
}

fn number(text: &str) -> io::Result<u64> {
    text.parse()
        .map_err(|e: std::num::ParseIntError| invalid(format!("Unrecognized id: {text}: {e:?}")))
}
