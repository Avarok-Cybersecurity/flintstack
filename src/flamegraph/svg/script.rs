//! The script that makes the SVG interactive, with the values it needs from the options.

use std::io::Write;

use super::super::{Direction, Options, TextTruncateDirection};
use super::layout::PAD;
use super::xml::Xml;

const SCRIPT: &str = include_str!("flame.js");

pub(super) fn write<W: Write>(xml: &mut Xml<W>, opt: &Options<'_>) {
    if opt.no_javascript {
        values_only(xml, opt);
        return;
    }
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

/// The values in the form that inferno gives them when it leaves its script out.
fn values_only<W: Write>(xml: &mut Xml<W>, opt: &Options<'_>) {
    let mut value = |name: &str, value: &str| {
        xml.raw("\n        var ").raw(name).raw(" = ").raw(value).raw(";");
    };
    let name_type = opt.name_type.replace('\\', "\\\\").replace('\'', "\\'");
    value("nametype", &format!("'{name_type}'"));
    value("fontsize", &opt.font_size.to_string());
    value("fontwidth", &opt.font_width.to_string());
    value("xpad", &PAD.to_string());
    value("inverted", &(opt.direction == Direction::Inverted).to_string());
    value("searchcolor", &format!("'{}'", opt.search_color));
    value("fluiddrawing", &opt.image_width.is_none().to_string());
    let right = opt.text_truncate_direction == TextTruncateDirection::Right;
    value("truncate_text_right", &right.to_string());
    xml.raw("\n    ");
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
