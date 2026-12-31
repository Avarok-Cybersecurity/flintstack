//! Any bytes as folded stacks, with options taken from the first bytes: no panic, and the SVG
//! holds no control character of its own and no unescaped text.
#![no_main]

use flintstack::differential;
use flintstack::flamegraph::{from_reader, Direction, Options, Palette, TextTruncateDirection};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&[flags, palette, more], input)) = data.split_first_chunk::<3>() else { return };
    let mut options = Options::default();
    options.reverse_stack_order = flags & 1 != 0;
    options.no_sort = flags & 2 != 0;
    options.flame_chart = flags & 4 != 0;
    options.hash = flags & 8 != 0;
    options.deterministic = flags & 16 != 0;
    options.color_diffusion = flags & 32 != 0;
    options.negate_differentials = flags & 64 != 0;
    options.pretty_xml = flags & 128 != 0;
    if more & 1 != 0 {
        options.direction = Direction::Inverted;
    }
    if more & 2 != 0 {
        options.text_truncate_direction = TextTruncateDirection::Right;
    }
    options.min_width = if more & 4 != 0 { 0.0 } else { 0.01 };
    options.image_width = (more & 8 != 0).then_some(300);
    options.factor = f64::from(more >> 4) - 2.0;
    let name = Palette::VARIANTS[usize::from(palette) % Palette::VARIANTS.len()];
    options.colors = name.parse().expect("a listed palette");

    let mut svg = Vec::new();
    if from_reader(&mut options, input, &mut svg).is_ok() {
        let text = std::str::from_utf8(&svg).expect("the SVG is UTF-8");
        assert!(text.trim_end().ends_with("</svg>"));
        // Control characters in names are passed on, as inferno does; none are added.
        let control = |c: char| c < ' ' && !matches!(c, '\t' | '\n' | '\r');
        assert!(!text.contains(control) || input.iter().any(|&b| control(char::from(b))));
        // Every quote of an attribute is closed: text from the input cannot end one.
        let body = text.rsplit("]]>").next().unwrap_or_default();
        assert!(body.split('<').skip(1).all(|tag| {
            tag.split_once('>').is_some_and(|(tag, _)| tag.matches('"').count() % 2 == 0)
        }));
    }

    let half = input.len() / 2;
    let mut merged = Vec::new();
    let _ = differential::from_readers(
        differential::Options { normalize: flags & 1 != 0, strip_hex: flags & 2 != 0 },
        &input[..half],
        &input[half..],
        &mut merged,
    );
});
