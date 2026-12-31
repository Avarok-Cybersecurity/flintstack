//! One frame: a group or link with a tooltip, a rectangle and a label.

use std::io::Write;

use super::super::color::Color;
use super::super::merge::{percent, Frame};
use super::super::Options;
use super::layout::Layout;
use super::xml::{escape, Xml};
use crate::util::number::{fixed, thousands};

/// Space between the left edge of a frame and its label.
const LABEL_PAD: usize = 3;
/// The mark of a shortened label.
const CUT: &str = "..";

pub(super) struct FrameWriter<'o> {
    opt: &'o Options<'o>,
    layout: &'o Layout,
    total: u64,
    /// The unit, escaped.
    unit: Vec<u8>,
    font_size: f64,
    font_width: f64,
    label_offset: f64,
}

/// Names end in one of these to say what kind of code they are; people need not see it.
fn without_annotation(name: &str) -> &str {
    ["_[k]", "_[j]", "_[i]", "_[w]"].iter().find_map(|mark| name.strip_suffix(mark)).unwrap_or(name)
}

impl<'o> FrameWriter<'o> {
    pub(super) fn new(opt: &'o Options<'o>, layout: &'o Layout, total: u64) -> Self {
        let mut unit = Vec::new();
        escape(&mut unit, &opt.count_name);
        Self {
            opt,
            layout,
            total,
            unit,
            font_size: opt.font_size as f64,
            font_width: opt.font_width,
            label_offset: (100 * LABEL_PAD) as f64 / layout.width as f64,
        }
    }

    pub(super) fn write<W: Write>(&self, xml: &mut Xml<W>, frame: &Frame<'_>, color: Color) {
        let name = without_annotation(frame.name);
        let attrs = self.opt.attrs(frame.name);
        let end_tag = match attrs {
            Some(attrs) => {
                let link = attrs.is_link();
                xml.open().raw(if link { "<a" } else { "<g" });
                for (attr, value) in &attrs.list {
                    xml.raw(" ").raw(attr).raw("=\"").text(value).raw("\"");
                }
                xml.raw(">");
                if link {
                    "</a>"
                } else {
                    "</g>"
                }
            }
            None => {
                xml.open().raw("<g>");
                "</g>"
            }
        };

        xml.line().raw("<title>");
        match attrs.and_then(|attrs| attrs.title.as_ref()) {
            Some(title) => {
                xml.text(title);
            }
            None => self.tooltip(&mut xml.out, frame, name),
        }
        xml.raw("</title>");
        self.shape(xml, frame, name, color);
        xml.close(end_tag);
    }

    fn shape<W: Write>(&self, xml: &mut Xml<W>, frame: &Frame<'_>, name: &str, color: Color) {
        let x = percent(frame.start, self.total);
        let width = percent(frame.start.wrapping_add(frame.width), self.total) - x;
        xml.line()
            .raw("<rect x=\"")
            .fixed::<4>(x)
            .raw("%\" y=\"")
            .int(self.layout.frame_y(frame.depth));
        xml.raw("\" width=\"")
            .fixed::<4>(width)
            .raw("%\" height=\"")
            .int(self.layout.frame_height());
        xml.raw("\" fill=\"").rgb(color).raw("\" fg:x=\"").int(frame.start as usize);
        xml.raw("\" fg:w=\"").int(frame.width as usize).raw("\"/>");
        xml.line().raw("<text x=\"").fixed::<4>(x + self.label_offset).raw("%\" y=\"");
        xml.fixed::<2>(self.layout.label_y(frame.depth)).raw("\">");
        if frame.depth > 0 {
            let room =
                self.layout.width as f64 * (width / 100.0) / self.font_size / self.font_width;
            let room = room as usize;
            label(xml, name, room);
        }
        xml.raw("</text>");
    }

    /// `name (1,234 samples, 5.67%)`, with the change at the end of a differential one.
    fn tooltip(&self, out: &mut Vec<u8>, frame: &Frame<'_>, name: &str) {
        let count = (frame.width as f64 * self.opt.factor).round() as u64;
        let root = frame.depth == 0;
        escape(out, if root { "all" } else { name });
        out.extend_from_slice(b" (");
        thousands(out, count);
        out.push(b' ');
        out.extend_from_slice(&self.unit);
        out.extend_from_slice(b", ");
        if root {
            out.extend_from_slice(b"100%)");
            return;
        }
        let whole = self.total as f64 * self.opt.factor;
        fixed::<2>(out, 100.0 * count as f64 / whole);
        out.push(b'%');
        if let Some(delta) = frame.delta {
            let delta = if self.opt.negate_differentials { delta.wrapping_neg() } else { delta };
            let change = 100.0 * delta as f64 / whole;
            // Without a change there is nothing to divide, even if the total is scaled to 0.
            let change = if delta == 0 { 0.0 } else { change };
            out.extend_from_slice(if change > 0.0 { b"; +" } else { b"; " });
            fixed::<2>(out, change);
            out.push(b'%');
        }
        out.push(b')');
    }
}

/// The name, or its beginning if it does not fit into `room` characters.
fn label<W: Write>(xml: &mut Xml<W>, name: &str, room: usize) {
    if room < CUT.len() + 1 {
        return;
    }
    if name.len() < room {
        xml.text(name);
        return;
    }
    let end = name.char_indices().nth(room - CUT.len()).map_or(name.len(), |(at, _)| at);
    xml.text(&name[..end]).raw(CUT);
}
