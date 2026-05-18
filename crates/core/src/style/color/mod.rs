use core::fmt::Write;

use crate::style::convert::FromU128;

use alloc::string::String;
pub use ansi_color::AnsiColor;
pub use pallete::Pallete;
pub use rgb::Rgb;

mod pallete;
mod ansi_color;
mod rgb;

macro_rules! t {
    ( !$x:expr ) => {
        $x == 0
    };

    ( $x:expr ) => {
        $x >= 1
    };
}

#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum Color {
    #[default]
    None,
    AnsiColor(AnsiColor),
    Pallete(Pallete),
    Rgb(Rgb),
    Unset,
}

pub enum ColorKind {
    Foreground = 30,
    Background = 40,
    Underline = 50,
}

impl Color {
    pub fn layer_on(self, target: Self) -> Self {
       layer_on!(Color, self, target)
    }

    pub fn arrive_at(self, target: Self) -> Self {
        arrive_at!(Color, self, target)
    }

    #[must_use]
    pub fn write_into(&self, kind: ColorKind, buf: &mut String) {
        match self {
            Color::Rgb(rgb) => rgb.write_into(kind, buf),
            Color::Pallete(ansi256) => ansi256.write_into(kind, buf),
            Color::AnsiColor(ansi_color) => ansi_color.write_into(kind, buf),
            Color::Unset => {
                let _ = write!(buf, "{};", kind as u8 + 9);
            }
            Color::None => {}
        }
    }
}

impl FromU128 for Color {
    fn from_u128(n: u128) -> Self {
        if t!(!n) {
            Color::None
        } else if t!(n & 0b01) {
            Color::Rgb(Rgb(
                ((n >> 1) & 0xFF) as u8,
                ((n >> 9) & 0xFF) as u8,
                ((n >> 17) & 0xFF) as u8,
            ))
        } else if t!(n & 0b10) {
            Color::Pallete(Pallete((n >> 2) as u8))
        } else {
            let x = ((n >> 2) - 1) as u8;
            if x == 9 {
                Color::Unset
            } else {
                Color::AnsiColor(match AnsiColor::try_from(x) {
                    Ok(x) => x,
                    Err(_) => unreachable!(),
                })
            }
        }
    }
}

impl From<Color> for u128 {
    fn from(val: Color) -> Self {
        match val {
            Color::None => 0,
            Color::Rgb(Rgb(r, g, b)) => {
                0b1 | (u128::from(r) << 1) | (u128::from(g) << 9) | (u128::from(b) << 17)
            }
            Color::Pallete(Pallete(n)) => 0b10 | u128::from(n) << 2,
            Color::AnsiColor(n) => ((n as u128) + 1) << 2,
            Color::Unset => (9 + 1) << 2,
        }
    }
}

impl From<Rgb> for Color {
    fn from(value: Rgb) -> Self {
        Color::Rgb(value)
    }
}

impl From<Pallete> for Color {
    fn from(value: Pallete) -> Self {
        Color::Pallete(value)
    }
}

impl From<AnsiColor> for Color {
    fn from(value: AnsiColor) -> Self {
        Color::AnsiColor(value)
    }
}
