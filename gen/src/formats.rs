//! The same synthetic call trees as other profilers print them.

use std::fmt::Write;

use crate::Workload;

impl Workload {
    /// `dtrace` aggregation output of `ustack()`: one block per distinct stack, leaf first.
    pub fn dtrace(&mut self, stacks: usize) -> String {
        let mut out = String::from("CPU     ID                    FUNCTION:NAME\n\n");
        for _ in 0..stacks {
            for &s in self.stack().iter().rev() {
                let _ = writeln!(out, "              app`{}+0x{:x}", self.symbols[s], s % 512);
            }
            let _ = writeln!(out, "              {}\n", 1 + self.rng.below(50));
        }
        out
    }

    /// The XML of `xctrace export` for a time profile. Frames and stacks are written once and
    /// then named by their number, as Instruments does.
    pub fn xctrace(&mut self, samples: usize) -> String {
        let mut out = String::from(
            "<?xml version=\"1.0\"?>\n<trace-query-result>\n<node xpath='//trace-toc[1]/run[1]/data[1]/table[1]'>\
             <schema name=\"time-profile\"><col><mnemonic>time</mnemonic><name>Sample Time</name>\
             <engineering-type>sample-time</engineering-type></col></schema>",
        );
        let mut frame_ids = vec![0_usize; self.symbols.len()];
        let mut next = 1;
        for i in 0..samples {
            let _ = write!(
                out,
                "<row><sample-time id=\"{}\" fmt=\"00:00.{i}\">{i}</sample-time><weight id=\"{}\" \
                 fmt=\"1.00 ms\">1000000</weight><backtrace id=\"{}\">",
                next,
                next + 1,
                next + 2
            );
            next += 3;
            for &s in self.stack().iter().rev() {
                if frame_ids[s] > 0 {
                    let _ = write!(out, "<frame ref=\"{}\"/>", frame_ids[s]);
                    continue;
                }
                frame_ids[s] = next;
                let name = self.symbols[s].replace('<', "&lt;").replace('>', "&gt;");
                let _ = write!(out, "<frame id=\"{next}\" name=\"{name}\" addr=\"0x{s:x}\"/>");
                next += 1;
            }
            out.push_str("</backtrace></row>");
        }
        out.push_str("</node></trace-query-result>\n");
        out
    }
}
