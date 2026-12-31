//! Reads the input in blocks and lets several threads work on each block.

use std::io::{self, BufRead, Read};
use std::thread;

/// One thread's part of the work.
pub(super) trait Worker: Send {
    /// The end of the last complete record in `block`, or `None` if there is none.
    fn last_end(block: &[u8]) -> Option<usize>;
    /// Looks at the next block before the workers get their pieces of it.
    fn prepare(_workers: &mut [Self], _block: &[u8])
    where
        Self: Sized,
    {
    }
    /// Reads complete records.
    fn work(&mut self, block: &[u8]) -> io::Result<()>;
}

/// Bytes that each thread gets per block: enough to make starting a thread worth it.
const SHARE: usize = 1 << 20;

/// Feeds the whole input to the workers. The first worker's error wins.
pub(super) fn run<R: BufRead, T: Worker>(mut reader: R, workers: &mut [T]) -> io::Result<()> {
    let size = SHARE * workers.len();
    let mut block = Vec::with_capacity(size + size / 4);
    loop {
        if block.is_empty() {
            whole_blocks(&mut reader, size, workers)?;
        }
        let wanted = block.len() + size;
        let read = (&mut reader).take(size as u64).read_to_end(&mut block)?;
        if read == 0 {
            return share(&block, workers);
        }
        if block.len() < wanted {
            continue;
        }
        if let Some(end) = T::last_end(&block) {
            share(&block[..end], workers)?;
            block.drain(..end);
        }
    }
}

/// Works on what the reader has in memory already, as long as that is a block or more.
fn whole_blocks<R: BufRead, T: Worker>(
    reader: &mut R,
    size: usize,
    workers: &mut [T],
) -> io::Result<()> {
    loop {
        let ready = reader.fill_buf()?;
        if ready.len() < size {
            return Ok(());
        }
        let Some(end) = T::last_end(&ready[..size]) else { return Ok(()) };
        share(&ready[..end], workers)?;
        reader.consume(end);
    }
}

fn share<T: Worker>(block: &[u8], workers: &mut [T]) -> io::Result<()> {
    T::prepare(workers, block);
    let (first, others) = workers.split_first_mut().expect("at least one worker");
    if others.is_empty() || block.len() < SHARE / 8 {
        return first.work(block);
    }
    let share = block.len() / (others.len() + 1);
    let mut rest = block;
    let mut cut = || {
        let piece = &rest[..T::last_end(&rest[..share.min(rest.len())]).unwrap_or(0)];
        rest = &rest[piece.len()..];
        piece
    };
    let pieces: Vec<&[u8]> = others.iter().map(|_| cut()).collect();
    thread::scope(|scope| {
        let jobs: Vec<_> = others
            .iter_mut()
            .zip(pieces)
            .map(|(worker, piece)| scope.spawn(move || worker.work(piece)))
            .collect();
        let mine = first.work(rest);
        jobs.into_iter().try_for_each(|job| {
            job.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        })?;
        mine
    })
}
