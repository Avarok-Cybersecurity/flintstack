//! `flamegraph`

use std::io;
#[cfg(feature = "nameattr")]
use std::path::Path;

use flintstack::flamegraph::color::{parse_hex_color, PaletteMap};
use flintstack::flamegraph::{
    defaults, from_files, Direction, Options, Palette, TextTruncateDirection,
};

use crate::args::{Args, Failure, Opt, Program, MESSAGES};

/// Where `--cp` keeps the colours.
const PALETTE_FILE: &str = "palette.map";
const INVERTED_TITLE: &str = "Icicle Graph";

pub fn program() -> Program {
    let mut options = OPTIONS.to_vec();
    #[cfg(feature = "nameattr")]
    options.push(Opt::value(
        "nameattr",
        "PATH",
        "File with attributes such as links for single functions",
    ));
    options.extend(MESSAGES);
    Program {
        name: "flamegraph",
        about: "Make an interactive SVG from folded stacks",
        paths: "[PATH]...",
        path_count: (0, usize::MAX),
        options,
        conflicts: &[
            &["hash", "deterministic"],
            &["colors", "colordiffusion"],
            &["no-sort", "reverse", "flamechart"],
        ],
        run,
    }
}

const OPTIONS: [Opt; 30] = [
    Opt::value("colors", "STRING", "Palette [default: hot]").short('c'),
    Opt::value("bgcolors", "STRING", "Background: yellow, blue, green, grey or #RRGGBB"),
    Opt::value("uicolor", "#RRGGBB", "Colour of the text around the graph [default: #000000]"),
    Opt::value("search-color", "STRING", "Colour of search matches [default: #e600e6]"),
    Opt::value("stroke-color", "STRING", "Outline of the frames: none or #RRGGBB [default: none]"),
    Opt::flag("hash", "Colours by the first letters of the name"),
    Opt::flag("deterministic", "Colours by the whole name"),
    Opt::flag("colordiffusion", "Colours by width"),
    Opt::flag("cp", "Keep colours from run to run in palette.map"),
    Opt::flag("inverted", "Root at the top: an icicle graph").short('i'),
    Opt::flag("truncate-text-right", "Keep the start of long names in the browser, not the end"),
    Opt::flag("negate", "Swap the colours of a differential graph"),
    Opt::flag("no-sort", "Keep the order of the input, which must be sorted"),
    Opt::flag("reverse", "Merge from the leaves instead of from the root"),
    Opt::flag("flamechart", "Keep the order of time"),
    Opt::value("base", "STRING", "Start every stack at this function; repeatable").repeats(),
    Opt::flag("pretty-xml", "One element per line"),
    Opt::flag("no-javascript", "Leave the script out: no zoom and no search"),
    Opt::value("countname", "STRING", "Unit of the counts [default: samples]"),
    Opt::value(
        "nametype",
        "STRING",
        "Label of the function under the pointer [default: Function:]",
    ),
    Opt::value("notes", "STRING", "Comment inside the SVG"),
    Opt::value("subtitle", "STRING", "Second line of the title"),
    Opt::value("title", "STRING", "Title [default: Flame Graph]"),
    Opt::value("factor", "FLOAT", "Multiply the counts by this [default: 1]"),
    Opt::value("fontwidth", "FLOAT", "Character width as a share of the font size [default: 0.59]"),
    Opt::value(
        "minwidth",
        "FLOAT",
        "Leave out frames narrower than this, in percent [default: 0.01]",
    ),
    Opt::value("fontsize", "UINT", "Font size in pixels [default: 12]"),
    Opt::value("height", "UINT", "Height of a row in pixels [default: 16]"),
    Opt::value("width", "UINT", "Width in pixels [default: the window]"),
    Opt::value("fonttype", "STRING", "Font family [default: monospace]"),
];

fn run(args: &Args) -> Result<(), Failure> {
    let mut opt = options(args)?;
    let mut map = None;
    if args.has("cp") {
        opt.palette_map = Some(map.insert(PaletteMap::load_from_file_or_empty(&PALETTE_FILE)?));
    }
    from_files(&mut opt, &args.paths, io::stdout().lock())?;
    drop(opt);
    match map {
        Some(map) => Ok(map.save_to_file(&PALETTE_FILE)?),
        None => Ok(()),
    }
}

/// Copies the options that are given into the fields of the same type.
macro_rules! take {
    ($opt:ident, $args:ident, $($field:ident = $name:literal),* $(,)?) => {
        $(if let Some(value) = $args.get($name)? {
            $opt.$field = value;
        })*
    };
}

fn options<'a>(args: &Args) -> Result<Options<'a>, Failure> {
    let mut opt = Options::default();
    take!(
        opt,
        args,
        search_color = "search-color",
        stroke_color = "stroke-color",
        count_name = "countname",
        name_type = "nametype",
        notes = "notes",
        title = "title",
        font_type = "fonttype",
        factor = "factor",
        font_width = "fontwidth",
        min_width = "minwidth",
        font_size = "fontsize",
        frame_height = "height",
    );
    let palette = |text: &str| {
        text.parse().map_err(|e| format!("{e} [possible values: {}]", Palette::VARIANTS.join(", ")))
    };
    opt.colors = args.get_with("colors", palette)?.unwrap_or_default();
    let color = |text: &str| {
        parse_hex_color(text)
            .ok_or_else(|| format!("Expected a color in hexadecimal format, got: {text}"))
    };
    opt.uicolor = args.get_with("uicolor", color)?.unwrap_or(opt.uicolor);
    opt.bgcolors = args.get("bgcolors")?;
    opt.subtitle = args.get("subtitle")?;
    opt.image_width = args.get("width")?;
    opt.base = args.all("base");
    opt.hash = args.has("hash");
    opt.deterministic = args.has("deterministic");
    opt.color_diffusion = args.has("colordiffusion");
    opt.negate_differentials = args.has("negate");
    opt.no_sort = args.has("no-sort");
    opt.reverse_stack_order = args.has("reverse");
    opt.flame_chart = args.has("flamechart");
    opt.pretty_xml = args.has("pretty-xml");
    opt.no_javascript = args.has("no-javascript");
    if args.has("inverted") {
        opt.direction = Direction::Inverted;
    }
    if args.has("truncate-text-right") {
        opt.text_truncate_direction = TextTruncateDirection::Right;
    }
    if opt.title == defaults::TITLE {
        if opt.flame_chart {
            opt.title = defaults::CHART_TITLE.to_string();
        } else if opt.direction == Direction::Inverted {
            opt.title = INVERTED_TITLE.to_string();
        }
    }
    #[cfg(feature = "nameattr")]
    if let Some(path) = args.text("nameattr") {
        opt.func_frameattrs =
            flintstack::flamegraph::FuncFrameAttrsMap::from_file(Path::new(path))?;
    }
    Ok(opt)
}
