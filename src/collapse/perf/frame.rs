//! A line of a stack: `    ffffffff81000010 do_syscall_64+0x5b ([kernel.kallsyms])`

use std::borrow::Cow;

use super::super::names;
use super::Options;
use crate::util::{trim, trim_start};

pub(super) struct FrameLine<'a> {
    /// From the address to the end of the symbol.
    pub(super) address_and_symbol: &'a [u8],
    /// Without the offset.
    pub(super) symbol: &'a [u8],
    /// The module in its brackets, with the space before it.
    pub(super) module: &'a [u8],
}

pub(super) const UNKNOWN: &[u8] = b"[unknown]";

/// The module is the last word. `None` if a part is missing.
pub(super) fn parse(line: &[u8]) -> Option<FrameLine<'_>> {
    let line = trim(line);
    let space = memchr::memrchr(b' ', line)?;
    let module = &line[space..];
    if !module.starts_with(b" (") || !module.ends_with(b")") {
        return None;
    }
    let head = &line[..space];
    let address = memchr::memchr(b' ', head)?;
    let gap = &head[address..];
    let symbol = match trim(gap) {
        [] => &gap[..1],
        symbol => symbol,
    };
    let start = match trim_start(gap) {
        [] => address,
        rest => head.len() - rest.len(),
    };
    let symbol = without_offset(symbol);
    Some(FrameLine { address_and_symbol: &line[..start + symbol.len()], symbol, module })
}

/// Removes `+0x1f` from the end.
fn without_offset(symbol: &[u8]) -> &[u8] {
    let digits = symbol.iter().rev().take_while(|b| b.is_ascii_hexdigit()).count();
    symbol[..symbol.len() - digits].strip_suffix(b"+0x").unwrap_or(symbol)
}

/// Appends the frames of a line.
pub(super) fn push_frames(out: &mut String, line: &FrameLine<'_>, opt: &Options, java: bool) {
    let module = String::from_utf8_lossy(&line.module[2..line.module.len() - 1]);
    let file = module.rsplit('/').next().unwrap_or_default();
    let symbol = String::from_utf8_lossy(line.symbol);
    let mark = annotation(&module, file, opt);
    let mut first = true;
    names::push_inlined(out, &names::demangle(&symbol), |part| {
        let name = names::tidy(if part.as_bytes() == UNKNOWN {
            Cow::Owned(unknown(line, &module, file, opt.include_addrs))
        } else {
            Cow::Borrowed(part)
        });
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

/// The file of a frame without a symbol, with its address if wanted.
fn unknown(line: &FrameLine<'_>, module: &str, file: &str, include_address: bool) -> String {
    let name = if module == "[unknown]" { "unknown" } else { file };
    if !include_address {
        return format!("[{name}]");
    }
    let end = memchr::memchr(b' ', line.address_and_symbol).unwrap_or(0);
    format!("[{name} <{}>]", String::from_utf8_lossy(&line.address_and_symbol[..end]).trim_end())
}

const JIT: &str = "_[j]";
const KERNEL: &str = "_[k]";

fn annotation(module: &str, file: &str, opt: &Options) -> &'static str {
    let kernel = (module.starts_with('[') && module != "[unknown]")
        || module.ends_with(".ko")
        || is_vmlinux(file);
    if opt.annotate_kernel && kernel {
        KERNEL
    } else if opt.annotate_jit && is_jit(module) {
        JIT
    } else {
        ""
    }
}

/// `vmlinux`, or with a version: `vmlinux-6.1.0`.
fn is_vmlinux(file: &str) -> bool {
    let version =
        |rest: &str| rest.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
    file.rsplit_once("vmlinux").is_some_and(|(_, rest)| version(rest))
}

/// `/tmp/perf-7.map` or `/tmp/jitted-7-1.so`
fn is_jit(module: &str) -> bool {
    (module.starts_with("/tmp/perf-") && module.ends_with(".map"))
        || (module.contains("/jitted-") && module.ends_with(".so"))
}
