//! A stand-in for `iced_core`: the defining crate of iced's `Length`.

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Length {
    #[default]
    Fill,
    Shrink,
    Fixed(f32),
}

impl From<f32> for Length {
    fn from(pixels: f32) -> Self {
        Self::Fixed(pixels)
    }
}

pub struct Container;

impl Container {
    pub fn width(self, _width: impl Into<Length>) -> Self {
        self
    }
}
