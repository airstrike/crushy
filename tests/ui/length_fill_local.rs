// A crate's own `Length` is not iced's: neither its derive output nor its
// call arguments are flagged.

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Length {
    #[default]
    Fill,
    Shrink,
    Fixed(f32),
}

pub fn width(_width: Length) {}

pub fn call() {
    width(Length::Fill);
    width(Length::Fixed(20.0));
}
