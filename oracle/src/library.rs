//! One set of calls for each library, from the same text, so that both get the same options.

/// Writes the module `$name` for the crate `$library`. The options follow from the number `bits`.
macro_rules! library {
    ($name:ident, $library:ident) => {
        pub mod $name {
            use std::io::{self, Write};

            use flintstack_gen::Rng;
            use $library::collapse::*;
            use $library::flamegraph::color::PaletteMap;
            use $library::flamegraph::{self, Direction, FuncFrameAttrsMap, TextTruncateDirection};
            use $library::{collapse, differential};

            fn perf(bits: u64) -> collapse::perf::Options {
                let mut rng = Rng::new(bits);
                let mut flag = || rng.below(4) == 0;
                let mut opt = collapse::perf::Options::default();
                opt.annotate_jit = flag();
                opt.annotate_kernel = flag();
                opt.include_addrs = flag();
                opt.include_pid = flag();
                opt.include_tid = flag();
                opt.event_filter = flag().then(|| "cycles".to_string());
                if flag() {
                    opt.skip_after = ["main", "write", "a", "f(int)"].map(str::to_string).to_vec();
                }
                opt.nthreads = 1 + usize::from(flag());
                opt
            }

            fn dtrace(bits: u64) -> collapse::dtrace::Options {
                let mut opt = collapse::dtrace::Options::default();
                opt.includeoffset = bits % 2 == 0;
                opt.nthreads = 1 + (bits / 2 % 2) as usize;
                opt
            }

            fn ghcprof(bits: u64) -> collapse::ghcprof::Options {
                let mut opt = collapse::ghcprof::Options::default();
                opt.source = match bits % 3 {
                    0 => collapse::ghcprof::Source::PercentTime,
                    1 => collapse::ghcprof::Source::Ticks,
                    _ => collapse::ghcprof::Source::Bytes,
                };
                opt
            }

            fn graph<'a>(bits: u64) -> flamegraph::Options<'a> {
                let mut rng = Rng::new(bits);
                let mut opt = flamegraph::Options::default();
                let palettes = flamegraph::Palette::VARIANTS;
                opt.colors = palettes[rng.below(palettes.len())].parse().unwrap();
                let mut rare = |n: usize| rng.below(n) == 0;
                opt.hash = rare(5);
                opt.deterministic = rare(5);
                opt.color_diffusion = rare(12);
                opt.negate_differentials = rare(3);
                opt.no_sort = rare(8);
                opt.reverse_stack_order = rare(8);
                opt.flame_chart = rare(8);
                opt.pretty_xml = rare(8);
                opt.direction = if rare(4) { Direction::Inverted } else { Direction::Straight };
                opt.text_truncate_direction =
                    if rare(4) { TextTruncateDirection::Right } else { TextTruncateDirection::Left };
                if rare(6) {
                    opt.bgcolors = ["blue", "green", "grey", "yellow", "#0aFf10"][rng.below(5)].parse().ok();
                }
                let mut one_of = |texts: &[&str]| texts[rng.below(texts.len())].to_string();
                opt.uicolor = flamegraph::color::parse_hex_color(&one_of(&["#000000", "#12ab09"])).unwrap();
                opt.stroke_color = one_of(&["none", "none", "#ffaa01"]).parse().unwrap();
                opt.title = one_of(&["Flame Graph", "a < b & \"c\"", ""]);
                opt.no_javascript = one_of(&["yes", ""]) == "yes";
                opt.name_type = one_of(&["Function:", "Function:", "it's\\\"<&>"]);
                opt.search_color = one_of(&["#e600e6", "#01fF00"]).parse().unwrap();
                opt.count_name = one_of(&["samples", "samples", "ms & <x>"]);
                opt.notes = one_of(&["", "a -- b <c>"]);
                opt.font_type = one_of(&["monospace", "monospace", "Verdana", "serif", "a\"b\\c", ""]);
                opt.subtitle = Some(one_of(&["", "sub 'title'"])).filter(|s| !s.is_empty());
                opt.image_width = one_of(&["", "", "1200", "640", "100", "20", "7", "0"]).parse().ok();
                opt.frame_height = one_of(&["16", "16", "16", "20", "1", "0"]).parse().unwrap();
                opt.font_size = one_of(&["12", "12", "12", "17", "1", "0"]).parse().unwrap();
                opt.font_width = one_of(&["0.59", "0.59", "0.59", "0.7", "0", "-1"]).parse().unwrap();
                opt.min_width = one_of(&["0.01", "0.01", "0", "0", "5", "50", "100", "101", "-1"]).parse().unwrap();
                opt.factor = one_of(&["1", "1", "1", "1", "0.5", "1000", "0.001", "0", "-2"]).parse().unwrap();
                if one_of(&["", "", "", "", "b"]) == "b" {
                    opt.base = ["main", "b", "a"].map(str::to_string).to_vec();
                }
                if one_of(&["", "", "", "a"]) == "a" {
                    let attrs = "main\thref=x&y\tclass=c\nb\ttitle=T<\tid=i\nb\tclass=q\tclass=r\nc\ttarget=t\thref=h\n\
                                 d\tg_extra=x=\"1\"\ta_extra=y=2 z=\"<&\"\tclass=k\n\
                                 a\tx=1\t=2\tnone\tg_extra=1\n\nparse\ttitle=\n";
                    opt.func_frameattrs = FuncFrameAttrsMap::from_reader(attrs.as_bytes()).unwrap();
                }
                opt
            }

            /// The options, for the report; both libraries print the same.
            #[allow(dead_code)]
            pub fn describe(area: &str, bits: u64) -> String {
                match area {
                    "perf" => format!("{:?}", perf(bits)),
                    "dtrace" => format!("{:?}", dtrace(bits)),
                    "ghcprof" => format!("{:?}", ghcprof(bits)),
                    "flamegraph" => format!("{:?} map {}", graph(bits), bits % 5 == 0),
                    "sample" | "vtune" => format!("no_modules {}", bits % 2 == 0),
                    _ => format!("bits {bits}"),
                }
            }

            pub fn call(area: &str, bits: u64, input: &[u8], out: &mut Vec<u8>) -> io::Result<()> {
                match area {
                    "perf" => collapse::perf::Folder::from(perf(bits)).collapse(input, out),
                    "dtrace" => collapse::dtrace::Folder::from(dtrace(bits)).collapse(input, out),
                    "ghcprof" => collapse::ghcprof::Folder::from(ghcprof(bits)).collapse(input, out),
                    "sample" => {
                        let mut opt = collapse::sample::Options::default();
                        opt.no_modules = bits % 2 == 0;
                        collapse::sample::Folder::from(opt).collapse(input, out)
                    }
                    "vtune" => {
                        let mut opt = collapse::vtune::Options::default();
                        opt.no_modules = bits % 2 == 0;
                        collapse::vtune::Folder::from(opt).collapse(input, out)
                    }
                    "vsprof" => collapse::vsprof::Folder::default().collapse(input, out),
                    "xctrace" => collapse::xctrace::Folder::default().collapse(input, out),
                    "guess" => collapse::guess::Folder::default().collapse(input, out),
                    "recursive" => {
                        let mut opt = collapse::recursive::Options::default();
                        opt.nthreads = 1 + (bits % 2) as usize;
                        collapse::recursive::Folder::from(opt).collapse(input, out)
                    }
                    "diff" => {
                        let half = input.len() / 2;
                        let cut = input[half..].iter().position(|b| *b == b'\n').map_or(half, |n| half + n + 1);
                        let opt = differential::Options { normalize: bits % 2 == 0, strip_hex: bits % 3 == 0 };
                        let mut lines = Vec::new();
                        differential::from_readers(opt, &input[..cut], &input[cut..], &mut lines)?;
                        // The original's order changes from run to run.
                        let mut lines: Vec<&[u8]> = lines.split_inclusive(|b| *b == b'\n').collect();
                        lines.sort_unstable();
                        out.write_all(&lines.concat())
                    }
                    "flamegraph" => {
                        let mut opt = graph(bits);
                        if bits % 5 != 0 {
                            return flamegraph::from_reader(&mut opt, input, out);
                        }
                        let known = "main->rgb(1, 2 ,+3) \n b->rgb(9,9,9)\nbad\nx->rgb(1,2,300)\n\nx->y->rgb(7,7,7)\n";
                        let mut map = PaletteMap::from_reader(&mut known.as_bytes())?;
                        opt.palette_map = Some(&mut map);
                        flamegraph::from_reader(&mut opt, input, &mut *out)?;
                        drop(opt);
                        map.to_writer(out)
                    }
                    _ => unreachable!("{area}"),
                }
            }

            /// What every format says about the input.
            pub fn applicable(input: &str) -> Vec<Option<bool>> {
                vec![
                    collapse::perf::Folder::default().is_applicable(input),
                    collapse::dtrace::Folder::default().is_applicable(input),
                    collapse::sample::Folder::default().is_applicable(input),
                    collapse::vtune::Folder::default().is_applicable(input),
                    collapse::vsprof::Folder::default().is_applicable(input),
                    collapse::xctrace::Folder::default().is_applicable(input),
                    collapse::ghcprof::Folder::default().is_applicable(input),
                    collapse::recursive::Folder::default().is_applicable(input),
                ]
            }
        }
    };
}

library!(ours, flintstack);
library!(theirs, inferno);
