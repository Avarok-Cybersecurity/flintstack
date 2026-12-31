//! The script that makes the SVG interactive, with the values it needs from the options.

use std::io::Write;

use super::super::{Options, TextTruncateDirection};
use super::layout::PAD;
use super::xml::Xml;

const SCRIPT: &str = include_str!("flame.js");

pub(super) fn write<W: Write>(xml: &mut Xml<W>, opt: &Options<'_>) {
    xml.raw("\nconst PAD = ").int(PAD);
    xml.raw(", FLUID = ").raw(if opt.image_width.is_none() { "true" } else { "false" });
    xml.raw(", CHAR_WIDTH = ").raw(&number(opt.font_size as f64 * opt.font_width));
    xml.raw(", KEEP_END = ");
    xml.raw(if opt.text_truncate_direction == TextTruncateDirection::Left {
        "true"
    } else {
        "false"
    });
    xml.raw(";\nconst MATCH_COLOR = \"").raw(&opt.search_color.to_string());
    xml.raw("\", NAME_TYPE = \"");
    string(xml, &opt.name_type);
    xml.raw("\";\n").raw(SCRIPT);
}

/// A number that is always a valid literal.
fn number(value: f64) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        "0".to_string()
    }
}

/// The inside of a string literal. Nothing in it can end the string, the script or the CDATA section.
fn string<W: Write>(xml: &mut Xml<W>, text: &str) {
    for c in text.chars() {
        if c.is_alphanumeric() || " :.,()_-/+*#%!?".contains(c) {
            xml.raw(c.encode_utf8(&mut [0; 4]));
        } else {
            xml.raw(&format!("\\u{{{:x}}}", u32::from(c)));
        }
    }
}
