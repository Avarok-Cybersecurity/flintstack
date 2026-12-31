//! A line of a stack: `    ffffffff81000010 do_syscall_64+0x5b ([kernel.kallsyms])`

use std::borrow::Cow;

use super::super::names;
use super::Options;
use crate::util::{trim, trim_end, trim_start};

pub(super) struct FrameLine<'a> {
    /// From the address to the end of the symbol.
    pub(super) address_and_symbol: &'a [u8],
    /// Without the offset.
    pub(super) symbol: &'a [u8],
    /// The module in its brackets.
    pub(super) module: &'a [u8],
}

pub(super) const UNKNOWN: &[u8] = b"[unknown]";

pub(super) fn parse(line: &[u8]) -> Option<FrameLine<'_>> {
    let line = trim(line);
    let inside = line.strip_suffix(b")")?;
    let bracket = memchr::memrchr(b'(', inside)?;
    if inside[bracket..].iter().any(u8::is_ascii_whitespace) {
        return None;
    }
    let head = &line[..bracket];
    let left = trim_end(head);
    if left.len() == head.len() {
        return None;
    }
    let gap = left.iter().position(u8::is_ascii_whitespace)?;
    let symbol = without_offset(trim_start(&left[gap..]));
    let end = symbol.as_ptr_range().end as usize - left.as_ptr() as usize;
    Some(FrameLine { address_and_symbol: &left[..end], symbol, module: &line[bracket..] })
}

/// Removes `+0x1f` from the end.
fn without_offset(symbol: &[u8]) -> &[u8] {
    let digits = symbol.iter().rev().take_while(|b| b.is_ascii_hexdigit()).count();
    match symbol[..symbol.len() - digits].strip_suffix(b"+0x") {
        Some(name) if digits > 0 => name,
        _ => symbol,
    }
}

/// Appends the frames of a line.
pub(super) fn push_frames(out: &mut String, line: &FrameLine<'_>, opt: &Options, java: bool) {
    let module = String::from_utf8_lossy(&line.module[1..line.module.len() - 1]);
    let file = module.rsplit('/').next().unwrap_or_default();
    let mut symbol = String::from_utf8_lossy(line.symbol);
    if line.symbol == UNKNOWN {
        let name = if module == "[unknown]" { "unknown" } else { file };
        symbol = Cow::Owned(if opt.include_addrs {
            let end = line.address_and_symbol.iter().position(u8::is_ascii_whitespace).unwrap_or(0);
            format!("[{name} <{}>]", String::from_utf8_lossy(&line.address_and_symbol[..end]))
        } else {
            format!("[{name}]")
        });
    }
    let mark = annotation(&module, file, opt);
    let mut first = true;
    names::push_inlined(out, &names::demangle(&symbol), |part| {
        let name = names::tidy(Cow::Borrowed(part));
        let mut name = match name.strip_prefix('L') {
            Some(class) if java && name.contains('/') => class.to_string(),
            _ => name.into_owned(),
        };
        if std::mem::take(&mut first) && !(mark == JIT && name.ends_with(JIT)) {
            name.push_str(mark);
        }
        name
    });
}

const JIT: &str = "_[j]";
const KERNEL: &str = "_[k]";

fn annotation(module: &str, file: &str, opt: &Options) -> &'static str {
    let kernel = (module.starts_with('[') && module != "[unknown]")
        || module.ends_with(".ko")
        || file.starts_with("vmlinux");
    if opt.annotate_kernel && kernel {
        KERNEL
    } else if opt.annotate_jit && is_jit(module, file) {
        JIT
    } else {
        ""
    }
}

/// `/tmp/perf-7.map` or `jitted-7-1.so`
fn is_jit(module: &str, file: &str) -> bool {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let between = |text: &'_ str, start, end| -> Option<String> {
        Some(text.strip_prefix(start)?.strip_suffix(end)?.to_string())
    };
    between(module, "/tmp/perf-", ".map").is_some_and(|n| number(&n))
        || between(file, "jitted-", ".so")
            .is_some_and(|n| n.split_once('-').is_some_and(|(a, b)| number(a) && number(b)))
}
