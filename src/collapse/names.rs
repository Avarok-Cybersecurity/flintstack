//! Function names as people want to read them.

use std::borrow::Cow;

/// Removes a Rust hash from the end of a name and then decodes the old Rust escapes.
pub(super) fn demangle(name: &str) -> Cow<'_, str> {
    match without_hash(name) {
        Some(name) => unescape(name),
        None => Cow::Borrowed(name),
    }
}

/// `path::h0123456789abcdef` without the hash.
fn without_hash(name: &str) -> Option<&str> {
    const DIGITS: usize = 16;
    let start = name.len().checked_sub(DIGITS + 1)?;
    let (head, hash) = (name.get(..start)?, name.get(start..)?);
    let digits = hash.strip_prefix('h')?;
    let is_hash = digits.bytes().all(|b| b.is_ascii_hexdigit());
    is_hash.then(|| head.strip_suffix("::").unwrap_or(head))
}

const ESCAPES: [(&str, &str); 20] = [
    ("SP", "@"),
    ("BP", "*"),
    ("RF", "&"),
    ("LT", "<"),
    ("GT", ">"),
    ("LP", "("),
    ("RP", ")"),
    ("C", ","),
    ("u20", " "),
    ("u21", "!"),
    ("u22", "\""),
    ("u27", "'"),
    ("u2b", "+"),
    ("u3b", ";"),
    ("u3d", "="),
    ("u5b", "["),
    ("u5d", "]"),
    ("u7b", "{"),
    ("u7d", "}"),
    ("u7e", "~"),
];

fn unescape(name: &str) -> Cow<'_, str> {
    if !name.contains('$') && !name.contains("..") {
        return Cow::Borrowed(name);
    }
    let mut rest = if name.starts_with("_$") { &name[1..] } else { name };
    let mut out = String::with_capacity(rest.len());
    while let Some(at) = rest.find(['.', '$']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(after) = rest.strip_prefix("..") {
            out.push_str("::");
            rest = after;
        } else if let Some(after) = rest.strip_prefix('.') {
            out.push('.');
            rest = after;
        } else {
            let known = rest[1..].split_once('$').and_then(|(code, after)| {
                let found = ESCAPES.iter().find(|(name, _)| *name == code)?;
                Some((found.1, after))
            });
            let Some((plain, after)) = known else { break };
            out.push_str(plain);
            rest = after;
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// Replaces `;`, which separates frames, and cuts off the arguments.
pub(super) fn tidy(name: Cow<'_, str>) -> Cow<'_, str> {
    let name = if name.contains(';') { Cow::Owned(name.replace(';', ":")) } else { name };
    match arguments(&name) {
        Some(at) => match name {
            Cow::Borrowed(name) => Cow::Borrowed(&name[..at]),
            Cow::Owned(mut name) => {
                name.truncate(at);
                Cow::Owned(name)
            }
        },
        None => name,
    }
}

/// Where the argument list begins: the first `(` outside of brackets that is neither a Go method nor
/// an anonymous namespace. After a closing bracket too many, one more has to open.
fn arguments(name: &str) -> Option<usize> {
    let mut depth = 0_i64;
    let mut previous = 0;
    for (at, byte) in name.bytes().enumerate() {
        match byte {
            b'<' | b'{' | b'[' => depth += 1,
            b'>' | b'}' | b']' | b')' => depth -= 1,
            b'(' => {
                let part_of_name =
                    previous == b'.' || name[at..].starts_with("(anonymous namespace)");
                if depth == 0 && !part_of_name {
                    return Some(at);
                }
                depth += 1;
            }
            _ => {}
        }
        previous = byte;
    }
    None
}

/// The mark of a function that was inlined into its caller.
pub(super) const INLINED: &str = "_[i]";

/// The parts of `outer->inlined->inlined`, outermost first, each inlined one marked.
pub(super) fn push_inlined(out: &mut String, name: &str, mut tidy: impl FnMut(&str) -> String) {
    for (i, part) in name.split("->").enumerate() {
        if i > 0 {
            out.push(';');
        }
        out.push_str(&tidy(part));
        if i > 0 {
            out.push_str(INLINED);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_escapes() {
        for (raw, want) in [
            ("a::b::h0123456789abcdef", "a::b"),
            ("a::bh0123456789abcdef", "a::b"),
            ("a::h0123456789abcdef.llvm.1", "a::h0123456789abcdef.llvm.1"),
            ("no..hash$LT$", "no..hash$LT$"),
            ("_$LT$a..B$GT$::h0123456789abcdef", "<a::B>"),
            ("x..y$ZZ$p..q$LT$::h0123456789abcdef", "x::y$ZZ$p..q$LT$"),
        ] {
            assert_eq!(demangle(raw), want, "{raw}");
        }
    }

    #[test]
    fn arguments_are_cut() {
        for (raw, want) in [
            ("f(int, char)", "f"),
            ("operator()(int)", "operator"),
            ("a<b(c)>::d(e)", "a<b(c)>::d"),
            ("foo.(*T).m", "foo.(*T).m"),
            ("(anonymous namespace)::f(int)", "(anonymous namespace)::f"),
            ("a>b(c)", "a>b(c)"),
            ("x;y", "x:y"),
        ] {
            assert_eq!(tidy(Cow::Borrowed(raw)), want, "{raw}");
        }
    }
}
