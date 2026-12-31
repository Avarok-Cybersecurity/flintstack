//! What a flame graph looks like.

#[cfg(feature = "nameattr")]
use super::attrs::FuncFrameAttrsMap;
use super::color::{BackgroundColor, Color, Palette, PaletteMap, SearchColor, StrokeColor};
use super::defaults;

/// Where the root of the graph is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Direction {
    /// Root at the bottom: a flame graph.
    #[default]
    Straight,
    /// Root at the top: an icicle graph.
    Inverted,
}

/// Which side of a name is cut off when the browser fits it into its frame.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextTruncateDirection {
    /// Keep the end of the name.
    #[default]
    Left,
    /// Keep the start of the name.
    Right,
}

/// The options of a flame graph. Start from [`Options::default`] and set what you need.
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub struct Options<'a> {
    /// Palette of the frames.
    pub colors: Palette,
    /// Background; `None` takes the one that belongs to the palette.
    pub bgcolors: Option<BackgroundColor>,
    /// Colour of the text around the graph.
    pub uicolor: Color,
    /// Choose the colour from the first letters of a name, so that related names look alike.
    pub hash: bool,
    /// Choose the colour from the whole name.
    pub deterministic: bool,
    /// Colours to reuse for known names; colours of new names are added.
    pub palette_map: Option<&'a mut PaletteMap>,
    /// Attributes for single functions, such as links.
    #[cfg(feature = "nameattr")]
    pub func_frameattrs: FuncFrameAttrsMap,
    /// Where the root is.
    pub direction: Direction,
    /// Colour of frames that match a search.
    pub search_color: SearchColor,
    /// Outline of the frames.
    pub stroke_color: StrokeColor,
    /// Title above the graph.
    pub title: String,
    /// Second line of the title.
    pub subtitle: Option<String>,
    /// Width in pixels; `None` fills the browser window.
    pub image_width: Option<usize>,
    /// Height of a row in pixels.
    pub frame_height: usize,
    /// Narrowest frame that is drawn, in percent of the whole.
    pub min_width: f64,
    /// Font family.
    pub font_type: String,
    /// Font size in pixels.
    pub font_size: usize,
    /// Average character width as a share of the font size.
    pub font_width: f64,
    /// Which side of a name is cut off in the browser.
    pub text_truncate_direction: TextTruncateDirection,
    /// Unit of the counts.
    pub count_name: String,
    /// Label in front of the name of the frame under the pointer.
    pub name_type: String,
    /// Text for a comment inside the SVG.
    pub notes: String,
    /// Swap the two colours of a differential graph.
    pub negate_differentials: bool,
    /// Multiply the counts in the text by this.
    pub factor: f64,
    /// Write the SVG with one element per line.
    pub pretty_xml: bool,
    /// Keep the order of the lines, which must be sorted by stack.
    pub no_sort: bool,
    /// Merge from the leaves instead of from the root.
    pub reverse_stack_order: bool,
    /// Leave the script out, so that the graph is not interactive. Only the values it would use
    /// are written. For tests that compare whole files.
    pub no_javascript: bool,
    /// Colour by width instead of by name.
    pub color_diffusion: bool,
    /// Keep the order of time: a flame chart.
    pub flame_chart: bool,
    /// Start every stack at one of these functions and drop stacks without one.
    pub base: Vec<String>,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options {
            colors: Palette::default(),
            bgcolors: None,
            uicolor: Color::default(),
            hash: false,
            deterministic: false,
            palette_map: None,
            #[cfg(feature = "nameattr")]
            func_frameattrs: FuncFrameAttrsMap::default(),
            direction: Direction::default(),
            search_color: SearchColor::STANDARD,
            stroke_color: StrokeColor::None,
            title: defaults::TITLE.to_string(),
            subtitle: None,
            image_width: None,
            frame_height: defaults::FRAME_HEIGHT,
            min_width: defaults::MIN_WIDTH,
            font_type: defaults::FONT_TYPE.to_string(),
            font_size: defaults::FONT_SIZE,
            font_width: defaults::FONT_WIDTH,
            text_truncate_direction: TextTruncateDirection::default(),
            count_name: defaults::COUNT_NAME.to_string(),
            name_type: defaults::NAME_TYPE.to_string(),
            notes: String::new(),
            negate_differentials: false,
            factor: defaults::FACTOR,
            pretty_xml: false,
            no_sort: false,
            reverse_stack_order: false,
            no_javascript: false,
            color_diffusion: false,
            flame_chart: false,
            base: Vec::new(),
        }
    }
}

impl Options<'_> {
    /// The attributes of a function, if any were given.
    #[cfg(feature = "nameattr")]
    pub(super) fn attrs(&self, function: &str) -> Option<&super::attrs::FrameAttrs> {
        self.func_frameattrs.get(function)
    }

    #[cfg(not(feature = "nameattr"))]
    pub(super) fn attrs(&self, _function: &str) -> Option<&super::attrs::FrameAttrs> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_that_are_written_twice_agree() {
        let opt = Options::default();
        assert_eq!(defaults::COLORS.parse(), Ok(opt.colors));
        assert_eq!(defaults::SEARCH_COLOR.parse(), Ok(opt.search_color));
        assert_eq!(defaults::STROKE_COLOR.parse(), Ok(opt.stroke_color));
        assert_eq!(super::super::color::parse_hex_color(defaults::UI_COLOR), Some(opt.uicolor));
    }
}
