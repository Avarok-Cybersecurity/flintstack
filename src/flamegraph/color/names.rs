//! Which hue a multi-hue palette gives to a name.

use super::palette::{BasicPalette, MultiPalette};

pub(super) fn hue(palette: MultiPalette, name: &str) -> BasicPalette {
    match palette {
        MultiPalette::Java => java(name),
        MultiPalette::Js => js(name),
        MultiPalette::Perl => perl(name),
        MultiPalette::Python => python(name),
        MultiPalette::Rust => rust(name),
        MultiPalette::Wakeup => BasicPalette::Aqua,
    }
}

const KERNEL: &str = "_[k]";
const JIT: &str = "_[j]";
const INLINED: &str = "_[i]";

fn java(name: &str) -> BasicPalette {
    if name.ends_with(JIT) {
        BasicPalette::Green
    } else if name.ends_with(INLINED) {
        BasicPalette::Aqua
    } else if name.ends_with(KERNEL) {
        BasicPalette::Orange
    } else if name.contains("::") || is_objective_c(name) {
        BasicPalette::Yellow
    } else if is_java_name(name) {
        BasicPalette::Green
    } else {
        BasicPalette::Red
    }
}

fn is_objective_c(name: &str) -> bool {
    name.starts_with("-[") || name.starts_with("+[")
}

fn is_java_name(name: &str) -> bool {
    let class = name.strip_prefix('L').unwrap_or(name);
    class.starts_with(|c: char| c.is_ascii_uppercase())
        || name.contains('/')
        || (name.contains('.') && !class.starts_with('['))
}

fn js(name: &str) -> BasicPalette {
    let below_a_folder = |text| name.split_once('/').is_some_and(|(_, path)| path.contains(text));
    if !name.is_empty() && name.trim().is_empty() {
        BasicPalette::Green
    } else if name.ends_with(KERNEL) {
        BasicPalette::Orange
    } else if name.ends_with(JIT) {
        if name.contains('/') {
            BasicPalette::Green
        } else {
            BasicPalette::Aqua
        }
    } else if name.contains("::") {
        BasicPalette::Yellow
    } else if name.contains(':') {
        BasicPalette::Aqua
    } else if below_a_folder("node_modules/") {
        BasicPalette::Purple
    } else if below_a_folder(".js") {
        BasicPalette::Green
    } else {
        BasicPalette::Red
    }
}

fn perl(name: &str) -> BasicPalette {
    if name.ends_with(KERNEL) {
        BasicPalette::Orange
    } else if name.contains("Perl") || name.contains(".pl") {
        BasicPalette::Green
    } else if name.contains("::") {
        BasicPalette::Yellow
    } else {
        BasicPalette::Red
    }
}

fn python(name: &str) -> BasicPalette {
    let parts = || name.split(['/', '\\']);
    let is_version = |part: &str| {
        part.strip_prefix("python")
            .or_else(|| part.strip_prefix("Python"))
            .is_some_and(|rest| rest.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
    };
    let builtin = ["<built-in", "<method", "<frozen"];
    if parts().any(|part| part == "site-packages") {
        BasicPalette::Aqua
    } else if parts().any(is_version) || builtin.iter().any(|b| name.starts_with(b)) {
        BasicPalette::Yellow
    } else {
        BasicPalette::Red
    }
}

fn rust(name: &str) -> BasicPalette {
    let name = name.split_once('`').map_or(name, |(_, rest)| rest);
    let path = name.strip_prefix('<').unwrap_or(name);
    if name.starts_with("<core::future::from_generator::GenFuture<T>") {
        BasicPalette::Aqua
    } else if ["std::", "core::", "alloc::"].iter().any(|std| path.starts_with(std)) {
        BasicPalette::Orange
    } else if name.contains("::") {
        BasicPalette::Aqua
    } else {
        BasicPalette::Yellow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_class_names() {
        for name in ["Foo", "LFoo", "F", "LB", "a/b", "a.b"] {
            assert_eq!(java(name), BasicPalette::Green, "{name}");
        }
        for name in ["L", "Lb", "foo", "[a.b"] {
            assert_eq!(java(name), BasicPalette::Red, "{name}");
        }
    }
}
