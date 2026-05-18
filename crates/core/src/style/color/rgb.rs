use core::fmt::Write;

use alloc::string::String;

use super::ColorKind;

#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    #[must_use]
    #[inline]
    pub fn write_into(&self, kind: ColorKind, buf: &mut String) {
        let Rgb(r, g, b) = self;
        let _ = write!(buf, "{};2;{r};{g};{b};", kind as u8 + 8);
    }
}
