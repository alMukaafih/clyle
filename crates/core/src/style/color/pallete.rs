use core::fmt::Write;

use alloc::string::String;

use super::ColorKind;

#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Pallete(pub u8);

impl Pallete {
    #[must_use]
    #[inline]
    pub fn write_into(&self, kind: ColorKind, buf: &mut String) {
        let Pallete(n) = self;
        let _ = write!(buf, "{};5;{n};", kind as u8 + 8);
    }
}
