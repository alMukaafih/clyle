use core::ops::{Deref, DerefMut};

use alloc::string::String;

use crate::style::{Color, convert::FromU128};

use super::ColorKind;

pub trait Effect: Sized {
    const SHIFT: usize;
    const NO_OF_BITS: usize;

    #[inline]
    #[must_use]
    fn max() -> u128 {
        2u128.pow(Self::NO_OF_BITS as u32) - 1
    }

    fn into_u128(self) -> u128;
    fn from_u128(value: u128) -> Self;

    fn write_into(&self, buf: &mut String);

    fn layer_on(self, target: Self) -> Self;
    fn arrive_at(self, target: Self) -> Self;
}

//===----------------------------------------------------------------------===//
// Intensity
//===----------------------------------------------------------------------===//
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum Intensity {
    #[default]
    None,
    Bold,
    Dim,
    Unset,
}

impl Effect for Intensity {
    const SHIFT: usize = 0;

    const NO_OF_BITS: usize = 2;

    #[inline]
    fn into_u128(self) -> u128 {
        self as u128
    }

    #[inline]
    fn from_u128(value: u128) -> Self {
        use Intensity::{Bold, Dim, None, Unset};

        match value {
            0 => None,
            1 => Bold,
            2 => Dim,
            3 => Unset,
            _ => unreachable!(),
        }
    }

    #[inline]
    fn write_into(&self, buf: &mut String) {
        use Intensity::*;

        match self {
            Dim => buf.push_str("22;2;"),
            Bold => buf.push_str("22;1;"),
            None => {}
            Unset => buf.push_str("22;"),
        }
    }

    fn layer_on(self, target: Self) -> Self {
        layer_on!(Intensity, self, target)
    }

    fn arrive_at(self, target: Self) -> Self {
        arrive_at!(Intensity, self, target)
    }
}

//===----------------------------------------------------------------------===//
// FontStyle
//===----------------------------------------------------------------------===//
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum FontStyle {
    #[default]
    None,
    Italics,
    Fraktur,
    Unset,
}

impl Effect for FontStyle {
    const SHIFT: usize = Intensity::SHIFT + Intensity::NO_OF_BITS;

    const NO_OF_BITS: usize = 2;

    #[inline]
    fn into_u128(self) -> u128 {
        self as u128
    }

    #[inline]
    fn from_u128(value: u128) -> Self {
        use FontStyle::{Fraktur, Italics, None, Unset};

        match value {
            0 => None,
            1 => Italics,
            2 => Fraktur,
            3 => Unset,
            _ => unreachable!(),
        }
    }

    #[inline]
    fn write_into(&self, buf: &mut String) {
        use FontStyle::{Fraktur, Italics, None, Unset};

        match self {
            None => {}
            Italics => buf.push_str("3;"),
            Fraktur => buf.push_str("20;"),
            Unset => buf.push_str("23;"),
        };
    }

    fn layer_on(self, target: Self) -> Self {
        layer_on!(FontStyle, self, target)
    }

    fn arrive_at(self, target: Self) -> Self {
        arrive_at!(FontStyle, self, target)
    }
}

//===----------------------------------------------------------------------===//
// Underline
//===----------------------------------------------------------------------===//
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum Underline {
    #[default]
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
    Unset,
}

impl Effect for Underline {
    const SHIFT: usize = FontStyle::SHIFT + FontStyle::NO_OF_BITS;

    const NO_OF_BITS: usize = 3;

    #[inline]
    fn into_u128(self) -> u128 {
        self as u128
    }

    #[inline]
    fn from_u128(value: u128) -> Self {
        use Underline::{Curly, Dashed, Dotted, Double, None, Single, Unset};

        match value {
            0 => None,
            1 => Single,
            2 => Double,
            3 => Curly,
            4 => Dotted,
            5 => Dashed,
            6 => Unset,
            _ => unreachable!(),
        }
    }

    #[inline]
    fn write_into(&self, buf: &mut String) {
        use Underline::{Curly, Dashed, Dotted, Double, None, Single, Unset};

        match self {
            None => {}
            Single => buf.push_str("4;"),
            Double => buf.push_str("21;"),
            Curly => buf.push_str("4:3;"),
            Dotted => buf.push_str("4:4;"),
            Dashed => buf.push_str("4:5;"),
            Unset => buf.push_str("24;"),
        }
    }

    fn layer_on(self, target: Self) -> Self {
        layer_on!(Underline, self, target)
    }

    fn arrive_at(self, target: Self) -> Self {
        arrive_at!(Underline, self, target)
    }
}

//===----------------------------------------------------------------------===//
// Blink
//===----------------------------------------------------------------------===//
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum Blink {
    #[default]
    None,
    Slow,
    Fast,
    Unset,
}

impl Effect for Blink {
    const SHIFT: usize = Underline::SHIFT + Underline::NO_OF_BITS;

    const NO_OF_BITS: usize = 2;

    #[inline]
    fn into_u128(self) -> u128 {
        self as u128
    }

    #[inline]
    fn from_u128(value: u128) -> Self {
        use Blink::{Fast, None, Slow, Unset};

        match value {
            0 => None,
            1 => Slow,
            2 => Fast,
            3 => Unset,
            _ => unreachable!(),
        }
    }

    #[inline]
    fn write_into(&self, buf: &mut String) {
        use Blink::{Fast, None, Slow, Unset};

        match self {
            None => {}
            Slow => buf.push_str("5;"),
            Fast => buf.push_str("6;"),
            Unset => buf.push_str("25;"),
        }
    }

    fn layer_on(self, target: Self) -> Self {
        layer_on!(Blink, self, target)
    }

    fn arrive_at(self, target: Self) -> Self {
        arrive_at!(Blink, self, target)
    }
}

//===----------------------------------------------------------------------===//
// Invert
//===----------------------------------------------------------------------===//
define_effect! {Blink::SHIFT + Blink::NO_OF_BITS=>
    enum Reverse {
        set: "7;",
        unset: "27;",
    }
}

//===----------------------------------------------------------------------===//
// Hide
//===----------------------------------------------------------------------===//
define_effect! {Reverse::SHIFT + Reverse::NO_OF_BITS=>
    enum Hide {
        set: "8;",
        unset: "28;",
    }
}

//===----------------------------------------------------------------------===//
// Delete
//===----------------------------------------------------------------------===//
define_effect! {Hide::SHIFT + Hide::NO_OF_BITS=>
    enum Strike {
        set: "9;",
        unset: "29;",
    }
}

//===----------------------------------------------------------------------===//
// FgColor
//===----------------------------------------------------------------------===//
define_color! {
    Strike::SHIFT + Strike::NO_OF_BITS => struct FgColor(Foreground)
}

//===----------------------------------------------------------------------===//
// BgColor
//===----------------------------------------------------------------------===//
define_color! {
    FgColor::SHIFT + FgColor::NO_OF_BITS => struct BgColor(Background)
}

//===----------------------------------------------------------------------===//
// UlColor
//===----------------------------------------------------------------------===//
define_color! {
    BgColor::SHIFT + BgColor::NO_OF_BITS => struct UlColor(Underline)
}

//===----------------------------------------------------------------------===//
// Font
//===----------------------------------------------------------------------===//
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum Font {
    #[default]
    None,
    Primary,
    FirstAlt,
    SecondAlt,
    ThirdAlt,
    FourthAlt,
    FifthAlt,
    SixthAlt,
    SeventhAlt,
    EighthAlt,
    NinthAlt,
}

impl Effect for Font {
    const SHIFT: usize = UlColor::SHIFT + UlColor::NO_OF_BITS;

    const NO_OF_BITS: usize = 4;

    #[inline]
    fn into_u128(self) -> u128 {
        self as u128
    }

    #[inline]
    fn from_u128(value: u128) -> Self {
        use Font::{
            EighthAlt, FifthAlt, FirstAlt, FourthAlt, NinthAlt, None, Primary, SecondAlt,
            SeventhAlt, SixthAlt, ThirdAlt,
        };

        match value {
            0 => None,
            1 => Primary,
            2 => FirstAlt,
            3 => SecondAlt,
            4 => ThirdAlt,
            5 => FourthAlt,
            6 => FifthAlt,
            7 => SixthAlt,
            8 => SeventhAlt,
            9 => EighthAlt,
            10 => NinthAlt,
            _ => unreachable!(),
        }
    }

    #[inline]
    fn write_into(&self, buf: &mut String) {
        use Font::{
            EighthAlt, FifthAlt, FirstAlt, FourthAlt, NinthAlt, None, Primary, SecondAlt,
            SeventhAlt, SixthAlt, ThirdAlt,
        };

        match self {
            None => {}
            Primary => buf.push_str("10;"),
            FirstAlt => buf.push_str("11;"),
            SecondAlt => buf.push_str("12;"),
            ThirdAlt => buf.push_str("13;"),
            FourthAlt => buf.push_str("14;"),
            FifthAlt => buf.push_str("15;"),
            SixthAlt => buf.push_str("16;"),
            SeventhAlt => buf.push_str("17;"),
            EighthAlt => buf.push_str("18;"),
            NinthAlt => buf.push_str("19;"),
        }
    }

    fn layer_on(self, target: Self) -> Self {
        match (self, target) {
            (Font::None, target) => target,
            (me, _) => me,
        }
    }

    fn arrive_at(self, target: Self) -> Self {
        match (self, target) {
            (me, target) if me == target => Font::None,
            (Font::None, target) => target,
            (_, target) => target,
        }
    }
}

//===----------------------------------------------------------------------===//
// PropSpace
//===----------------------------------------------------------------------===//

define_effect! {Font::SHIFT + Font::NO_OF_BITS=>
    enum PropSpace {
        set: "26;",
        unset: "50;",
    }
}

//===----------------------------------------------------------------------===//
// Frame
//===----------------------------------------------------------------------===//

#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum Frame {
    #[default]
    None,
    Framed,
    Encircled,
    Unset,
}

impl Effect for Frame {
    const SHIFT: usize = PropSpace::SHIFT + PropSpace::NO_OF_BITS;

    const NO_OF_BITS: usize = 3;

    fn into_u128(self) -> u128 {
        self as u128
    }

    fn from_u128(value: u128) -> Self {
        use Frame::{Encircled, Framed, None, Unset};

        match value {
            0 => None,
            1 => Framed,
            2 => Encircled,
            3 => Unset,
            _ => unreachable!(),
        }
    }

    fn write_into(&self, buf: &mut String) {
        use Frame::{Encircled, Framed, None, Unset};

        match self {
            None => {}
            Framed => buf.push_str("51;"),
            Encircled => buf.push_str("52;"),
            Unset => buf.push_str("54;"),
        }
    }

    fn layer_on(self, target: Self) -> Self {
        layer_on!(Frame, self, target)
    }

    fn arrive_at(self, target: Self) -> Self {
        arrive_at!(Frame, self, target)
    }
}

//===----------------------------------------------------------------------===//
// Overline
//===----------------------------------------------------------------------===//
define_effect! {Frame::SHIFT + Frame::NO_OF_BITS=>
        enum Overline {
        set: "53;",
        unset: "55;",
    }
}

//===----------------------------------------------------------------------===//
// Reserved1
//===----------------------------------------------------------------------===//
define_switch! {Overline::SHIFT + Overline::NO_OF_BITS =>
    enum Reserved1 {
        on: "56;"
    }
}

//===----------------------------------------------------------------------===//
// Reserved2
//===----------------------------------------------------------------------===//
define_switch! {Reserved1::SHIFT + Reserved1::NO_OF_BITS =>
    enum Reserved2 {
        on: "57;"
    }
}
