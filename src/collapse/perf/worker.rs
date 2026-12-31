//! Reads samples and counts their stacks.

use std::io;

use log::{info, warn};

use super::super::names;
use super::super::parallel::Worker;
use super::super::stacks::Stacks;
use super::event::{self, Event};
use super::frame::{self, FrameLine, UNKNOWN};
use super::Options;
use crate::util::hash::Seed;

/// What a kind of unit text is.
mod kind {
    pub(super) const PROCESS: u8 = 0;
    pub(super) const FRAME: u8 = 1;
    pub(super) const JAVA_FRAME: u8 = 2;
    /// Added for a frame without a symbol, whose text begins with its address.
    pub(super) const ADDRESS: u8 = 4;
}

/// What a unit does to its stack.
#[derive(Clone, Copy, PartialEq)]
enum Role {
    Frame,
    /// Not shown.
    Dropped,
    /// The root of the stack: what comes after it in the input is left out.
    Base,
}

enum State {
    /// Between samples.
    Outside,
    /// In a sample that is counted.
    Counted { process: u32, java: bool, count: u64 },
    /// In a sample of another event.
    Ignored,
}

pub(super) struct Reader<'o> {
    opt: &'o Options,
    filter: Option<Vec<u8>>,
    stacks: Stacks,
    roles: Vec<Role>,
    state: State,
    /// The units of the current sample, leaf first.
    units: Vec<u32>,
    has_base: bool,
}

impl<'o> Reader<'o> {
    pub(super) fn new(opt: &'o Options, seed: Seed) -> Self {
        Self {
            opt,
            filter: opt.event_filter.as_ref().map(|name| name.clone().into_bytes()),
            stacks: Stacks::new(seed),
            roles: Vec::new(),
            state: State::Outside,
            units: Vec::new(),
            has_base: false,
        }
    }

    pub(super) fn finish(mut self) -> Stacks {
        self.end_sample();
        self.stacks
    }

    fn line(&mut self, line: &[u8]) {
        if line.first() == Some(&b'#') {
            return;
        }
        let blank = line.iter().all(u8::is_ascii_whitespace);
        match self.state {
            State::Outside if !blank => self.start_sample(line),
            State::Outside => {}
            _ if blank => self.end_sample(),
            State::Counted { java, .. } => self.add_frame(line, java),
            State::Ignored => {}
        }
    }

    fn start_sample(&mut self, line: &[u8]) {
        let Some(event) = event::parse(line) else {
            warn!("Weird event line: {}", String::from_utf8_lossy(line).trim_end());
            return;
        };
        let counted = match (event.name, &self.filter) {
            (Some(name), Some(filter)) => name == &filter[..],
            _ => true,
        };
        self.state = State::Ignored;
        if counted {
            let java = event.command.starts_with(b"java");
            let process = self.process(&event);
            self.state = State::Counted { process, java, count: event.period };
            if !event.frame.is_empty() {
                self.add_frame(event.frame, java);
                self.end_sample();
            }
        }
        // An ignored sample ends at a blank line even if its frame was on this one, as in the original.
    }

    /// The unit for the process, with its numbers if they are wanted.
    fn process(&mut self, event: &Event<'_>) -> u32 {
        let (pid, tid) = match event.numbers.iter().position(|&b| b == b'/') {
            Some(slash) => (&event.numbers[..slash], &event.numbers[slash + 1..]),
            None => (&b"?"[..], event.numbers),
        };
        let numbers: &[u8] = if self.opt.include_tid {
            event.numbers
        } else if self.opt.include_pid {
            pid
        } else {
            b""
        };
        let (unit, new) = self.stacks.unit(kind::PROCESS, [event.command, numbers], |out| {
            out.push_str(&String::from_utf8_lossy(event.command).replace(' ', "_"));
            for (separator, number, wanted) in [
                ('-', pid, self.opt.include_pid || self.opt.include_tid),
                ('/', tid, self.opt.include_tid),
            ] {
                if wanted {
                    out.push(separator);
                    out.push_str(&String::from_utf8_lossy(number));
                }
            }
        });
        if new {
            self.roles.push(Role::Frame);
        }
        unit
    }

    fn add_frame(&mut self, text: &[u8], java: bool) {
        if self.has_base {
            return;
        }
        let Some(line) = frame::parse(text) else {
            warn!("Weird stack line: {}", String::from_utf8_lossy(text).trim_end());
            return;
        };
        let mut kind = if java { kind::JAVA_FRAME } else { kind::FRAME };
        let shows_address = self.opt.include_addrs && line.symbol == UNKNOWN;
        let mut name = line.symbol;
        if shows_address {
            name = line.address_and_symbol;
            kind |= kind::ADDRESS;
        }
        let (unit, new) = self.stacks.unit(kind, [name, line.module], |out| {
            frame::push_frames(out, &line, self.opt, java);
        });
        if new {
            self.roles.push(self.role(&line));
        }
        match self.roles[unit as usize] {
            Role::Dropped => {}
            role => {
                self.units.push(unit);
                self.has_base = role == Role::Base;
            }
        }
    }

    fn role(&self, line: &FrameLine<'_>) -> Role {
        let symbol = String::from_utf8_lossy(line.symbol);
        let readable = names::demangle(&symbol);
        if self.opt.skip_after.iter().any(|name| *name == readable) {
            Role::Base
        } else if line.symbol.starts_with(b"(") {
            Role::Dropped
        } else {
            Role::Frame
        }
    }

    fn end_sample(&mut self) {
        if let State::Counted { process, count, .. } = self.state {
            if !self.units.is_empty() {
                if !self.has_base {
                    self.units.push(process);
                }
                self.stacks.add(&self.units, count);
            }
        }
        self.units.clear();
        self.has_base = false;
        self.state = State::Outside;
    }
}

/// Splits at line breaks.
fn lines(block: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut start = 0;
    let ends =
        memchr::memchr_iter(b'\n', block).chain((!block.ends_with(b"\n")).then_some(block.len()));
    ends.map(move |end| {
        let line = &block[start..end];
        start = end + 1;
        line
    })
}

impl Worker for Reader<'_> {
    /// Samples end at blank lines.
    fn last_end(block: &[u8]) -> Option<usize> {
        let mut end = memchr::memrchr(b'\n', block)?;
        loop {
            let previous = memchr::memrchr(b'\n', &block[..end])?;
            if block[previous + 1..end].iter().all(u8::is_ascii_whitespace) {
                return Some(end + 1);
            }
            end = previous;
        }
    }

    /// Without a filter the first event of the input becomes the filter.
    fn prepare(workers: &mut [Self], block: &[u8]) {
        if workers[0].filter.is_some() {
            return;
        }
        let mut in_sample = false;
        for line in lines(block).filter(|line| line.first() != Some(&b'#')) {
            if in_sample {
                in_sample = !line.iter().all(u8::is_ascii_whitespace);
                continue;
            }
            let Some(event) = event::parse(line) else { continue };
            in_sample = event.frame.is_empty();
            if let Some(name) = event.name {
                info!("Filtering for events of type: {}", String::from_utf8_lossy(name));
                for worker in workers {
                    worker.filter = Some(name.to_vec());
                }
                return;
            }
        }
    }

    fn work(&mut self, block: &[u8]) -> io::Result<()> {
        lines(block).for_each(|line| self.line(line));
        Ok(())
    }
}
