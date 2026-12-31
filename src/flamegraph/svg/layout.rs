//! Where everything goes, in pixels.

use super::super::{Direction, Options};

/// Space at the left and right of the graph.
pub(super) const PAD: usize = 10;
/// Width when the graph fills the window; the script replaces it.
const FLUID_WIDTH: usize = 1200;

pub(super) struct Layout {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) title_y: f64,
    pub(super) subtitle_y: f64,
    pub(super) details_y: f64,
    pub(super) matched_y: f64,
    /// `y` of the root row.
    root_y: usize,
    row: usize,
    direction: Direction,
}

/// Sizes come from the caller and are not checked, so everything wraps instead of overflowing.
fn sum(parts: &[usize]) -> usize {
    parts.iter().fold(0, |sum, part| sum.wrapping_add(*part))
}

impl Layout {
    pub(super) fn new(opt: &Options<'_>, rows: usize) -> Self {
        let line = opt.font_size;
        let double = line.wrapping_mul(2);
        let subtitle = if opt.subtitle.is_some() { double } else { 0 };
        let (top, bottom) = match opt.direction {
            Direction::Straight => (sum(&[double, line, subtitle]), sum(&[double, PAD])),
            Direction::Inverted => (sum(&[double, double, 4, subtitle]), sum(&[line, PAD])),
        };
        let height = sum(&[rows.wrapping_mul(opt.frame_height), top, bottom]);
        let matched = height.wrapping_sub(bottom / 2);
        let (details, root_y) = match opt.direction {
            Direction::Straight => (
                matched,
                height.wrapping_sub(bottom).wrapping_sub(opt.frame_height).wrapping_add(1),
            ),
            Direction::Inverted => (sum(&[double, line, 4, subtitle]), top),
        };
        Self {
            width: opt.image_width.unwrap_or(FLUID_WIDTH),
            height,
            title_y: double as f64,
            subtitle_y: double.wrapping_mul(2) as f64,
            details_y: details as f64,
            matched_y: matched as f64,
            root_y,
            row: opt.frame_height,
            direction: opt.direction,
        }
    }

    pub(super) fn for_error(opt: &Options<'_>) -> Self {
        Self { height: opt.font_size.wrapping_mul(5), ..Self::new(opt, 0) }
    }

    /// Height of a frame: a row without the gap to the next one.
    pub(super) fn frame_height(&self) -> usize {
        self.row.wrapping_sub(1)
    }

    pub(super) fn frame_y(&self, depth: usize) -> usize {
        let offset = depth.wrapping_mul(self.row);
        match self.direction {
            Direction::Straight => self.root_y.wrapping_sub(offset),
            Direction::Inverted => self.root_y.wrapping_add(offset),
        }
    }

    pub(super) fn label_y(&self, depth: usize) -> f64 {
        let top = self.frame_y(depth);
        let bottom = top.wrapping_add(self.frame_height());
        3.0 + (top as f64 + bottom as f64) / 2.0
    }
}
