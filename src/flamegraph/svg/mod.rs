//! The SVG file: page, controls and frames.

mod frame;
mod layout;
mod script;
mod style;
mod xml;

use std::io::{self, Write};

use super::color::{Color, Colorizer};
use super::merge::Frames;
use super::Options;
use frame::FrameWriter;
use layout::Layout;
use xml::Xml;

const CREDIT: &str = "<!--Flame graph stack visualization. See \
https://github.com/brendangregg/FlameGraph for latest version, and \
http://www.brendangregg.com/flamegraphs.html for examples.-->";

/// Writes the graph.
pub(super) fn write<'m, W: Write>(
    opt: &mut Options<'m>,
    frames: &Frames<'_>,
    writer: W,
) -> io::Result<()> {
    let layout = Layout::new(opt, frames.rows);
    let map = opt.palette_map.take();
    let mut colors = Colorizer::new(opt, map, frames);
    let mut xml = Xml::new(writer, opt.pretty_xml);

    head(&mut xml, opt, &layout);
    background(&mut xml, opt);
    xml.line();
    style::write(&mut xml, opt);
    xml.line().raw("<script type=\"text/ecmascript\"><![CDATA[");
    script::write(&mut xml, opt);
    xml.raw("]]></script>");
    controls(&mut xml, opt, &layout);

    xml.open().raw("<svg id=\"frames\" x=\"").int(layout::PAD).raw("\" width=\"");
    xml.int(layout.width.wrapping_sub(2 * layout::PAD)).raw("\" total_samples=\"");
    xml.int(frames.total as usize).raw("\">");
    let writer = FrameWriter::new(opt, &layout, frames.total);
    let result = frames.list.iter().try_for_each(|frame| {
        writer.write(&mut xml, frame, colors.color(frame));
        xml.flush_if_full()
    });
    opt.palette_map = colors.into_map();
    result?;
    xml.close("</svg>");
    xml.close("</svg>");
    xml.finish()
}

/// Writes the small image that says there was nothing to draw.
pub(super) fn write_error<W: Write>(opt: &Options<'_>, writer: W) -> io::Result<()> {
    let layout = Layout::for_error(opt);
    let mut xml = Xml::new(writer, opt.pretty_xml);
    head(&mut xml, opt, &layout);
    xml.line().raw("<text x=\"50.0000%\" y=\"").fixed::<2>(layout.title_y);
    xml.raw("\">ERROR: No valid input provided to flamegraph</text>");
    xml.close("</svg>");
    xml.finish()
}

fn head<W: Write>(xml: &mut Xml<W>, opt: &Options<'_>, layout: &Layout) {
    xml.raw("<?xml version=\"1.0\" standalone=\"no\"?>");
    xml.line().raw(
        "<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \
         \"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">",
    );
    let (width, height) = (layout.width, layout.height);
    xml.open().raw("<svg version=\"1.1\" width=\"").int(width).raw("\" height=\"").int(height);
    xml.raw("\" onload=\"init(evt)\" viewBox=\"0 0 ").int(width).raw(" ").int(height);
    xml.raw(
        "\" xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         xmlns:fg=\"http://github.com/jonhoo/inferno\">",
    );
    xml.line().raw(CREDIT);
    xml.line().raw("<!--NOTES: ").text(&opt.notes).raw("-->");
}

fn background<W: Write>(xml: &mut Xml<W>, opt: &Options<'_>) {
    let (top, bottom) = opt.bgcolors.unwrap_or_else(|| opt.colors.background()).gradient();
    xml.open().raw("<defs>");
    xml.open().raw("<linearGradient id=\"background\" y1=\"0\" y2=\"1\" x1=\"0\" x2=\"0\">");
    for (color, offset) in [(top, "5%"), (bottom, "95%")] {
        let Color { r, g, b } = color;
        xml.line()
            .raw(&format!("<stop stop-color=\"#{r:02x}{g:02x}{b:02x}\" offset=\"{offset}\"/>"));
    }
    xml.close("</linearGradient>");
    xml.close("</defs>");
}

/// The texts around the graph that the script fills and listens to.
fn controls<W: Write>(xml: &mut Xml<W>, opt: &Options<'_>, layout: &Layout) {
    let right = layout.width.wrapping_sub(layout::PAD);
    xml.line().raw("<rect x=\"0\" y=\"0\" width=\"100%\" height=\"").int(layout.height);
    xml.raw("\" fill=\"url(#background)\"/>");

    let mut control = |id: &str, class: &str, colored: bool, x: &str, y: f64, text: &str| {
        xml.line().raw("<text id=\"").raw(id).raw("\"").raw(class);
        if colored {
            xml.raw(" fill=\"").rgb(opt.uicolor).raw("\"");
        }
        xml.raw(" x=\"").raw(x).raw("\" y=\"").fixed::<2>(y).raw("\">").text(text).raw("</text>");
    };
    let (left, right) = (layout::PAD.to_string(), right.to_string());
    control("title", "", true, "50.0000%", layout.title_y, &opt.title);
    if let Some(subtitle) = &opt.subtitle {
        control("subtitle", "", false, "50.0000%", layout.subtitle_y, subtitle);
    }
    control("details", "", true, &left, layout.details_y, " ");
    control("unzoom", " class=\"hide\"", true, &left, layout.title_y, "Reset Zoom");
    control("search", "", true, &right, layout.title_y, "Search");
    control("matched", "", true, &right, layout.matched_y, " ");
}
