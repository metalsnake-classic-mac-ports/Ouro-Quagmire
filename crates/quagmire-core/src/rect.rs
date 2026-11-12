//! QuickDraw rectangles, in QuickDraw's field order.

/// A QuickDraw `Rect`: top, left, bottom, right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rect {
    pub top: i16,
    pub left: i16,
    pub bottom: i16,
    pub right: i16,
}

impl Rect {
    pub const fn new(top: i16, left: i16, bottom: i16, right: i16) -> Rect {
        Rect { top, left, bottom, right }
    }

    /// `SetRect(r, left, top, right, bottom)` - note QuickDraw's argument order.
    pub const fn set(left: i16, top: i16, right: i16, bottom: i16) -> Rect {
        Rect { top, left, bottom, right }
    }
}
