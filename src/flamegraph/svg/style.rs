//! The style sheet inside the SVG.

use std::io::Write;

use super::super::color::StrokeColor;
use super::super::Options;
use super::xml::Xml;

/// Generic font families, which are keywords and stay without quotes.
const GENERIC: [&str; 5] = ["monospace", "serif", "sans-serif", "cursive", "fantasy"];

pub(super) fn write<W: Write>(xml: &mut Xml<W>, opt: &Options<'_>) {
    xml.raw("<style type=\"text/css\">\ntext { font-family:");
    font(xml, &opt.font_type);
    xml.raw("; font-size:").int(opt.font_size).raw("px }\n#title { text-anchor:middle; font-size:");
    xml.int(opt.font_size.wrapping_add(5)).raw("px; }\n");
    if let StrokeColor::Color(color) = opt.stroke_color {
        xml.raw("#frames > g > rect { stroke:").rgb(color).raw("; stroke-width:1; }\n");
    }
    xml.raw(
        "#matched { text-anchor:end; }
#search { text-anchor:end; opacity:0.1; cursor:pointer; }
#search:hover, #search.show { opacity:1; }
#subtitle { text-anchor:middle; font-color:rgb(160,160,160); }
#unzoom { cursor:pointer; }
#frames > *:hover { stroke:black; stroke-width:0.5; cursor:pointer; }
.hide { display:none; }
.parent { opacity:0.5; }
</style>",
    );
}

fn font<W: Write>(xml: &mut Xml<W>, name: &str) {
    if GENERIC.contains(&name) {
        xml.raw(name);
        return;
    }
    let mut quoted = String::with_capacity(name.len() + 2);
    quoted.push('"');
    for c in name.chars() {
        // `<` and `&` end the style element or start an entity, so they become CSS escapes.
        match c {
            '"' | '\\' => quoted.extend(['\\', c]),
            '<' => quoted.push_str("\\3c "),
            '&' => quoted.push_str("\\26 "),
            _ => quoted.push(c),
        }
    }
    quoted.push('"');
    xml.raw(&quoted);
}
