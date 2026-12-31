//! What is left of the frame attributes without the feature `nameattr`: none.

pub(super) struct FrameAttrs {
    pub(super) title: Option<String>,
    pub(super) list: Vec<(&'static str, String)>,
}

impl FrameAttrs {
    pub(super) fn is_link(&self) -> bool {
        false
    }
}
