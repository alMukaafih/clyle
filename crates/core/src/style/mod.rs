use alloc::string::String;
pub use color::*;
pub use effect::*;
use core::fmt::Debug;

use crate::TokenType;

#[macro_use]
mod macros;

mod color;
mod convert;
mod effect;

#[repr(transparent)]
#[derive(Default, PartialEq, Clone, Copy, Eq, Hash)]
pub struct Style(u128);

impl Style {
    #[must_use]
    #[inline]
    pub const fn new() -> Self {
        Style(0)
    }

    #[inline]
    pub fn set<E: Effect>(&mut self, effect: E) {
        let mask: u128 = !(E::max() << E::SHIFT);
        self.0 = (self.0 & mask) | ((effect.into_u128()) << E::SHIFT);
    }

    #[inline]
    #[must_use]
    pub fn get<E: Effect>(&self) -> E {
        E::from_u128((self.0 >> E::SHIFT) & E::max())
    }

    pub fn assign(&mut self, type_: TokenType) {
        match type_ {
            TokenType::B | TokenType::Bold => self.set(Intensity::Bold),
            TokenType::K | TokenType::Blink => self.set(Blink::Slow),
            TokenType::Dim => self.set(Intensity::Dim),
            TokenType::Hide => self.set(Hide::Set),
            TokenType::Italics => self.set(FontStyle::Italics),
            TokenType::R | TokenType::Rev => self.set(Reverse::Set),
            TokenType::Strike => self.set(Strike::Set),
            TokenType::Under => self.set(Underline::Single),
            TokenType::Under2 => self.set(Underline::Double),
            TokenType::Under3 => self.set(Underline::Curly),
            TokenType::Under4 => self.set(Underline::Dotted),
            TokenType::Under5 => self.set(Underline::Dashed),
            _ => {}
        }
    }

    pub fn layer_on(self, target: Self) -> Self {
        let mut ret = Style::new();

        ret.set(self.get::<Intensity>().layer_on(target.get::<Intensity>()));
        ret.set(self.get::<FontStyle>().layer_on(target.get::<FontStyle>()));
        ret.set(self.get::<Underline>().layer_on(target.get::<Underline>()));
        ret.set(self.get::<Blink>().layer_on(target.get::<Blink>()));
        ret.set(self.get::<Reverse>().layer_on(target.get::<Reverse>()));
        ret.set(self.get::<Hide>().layer_on(target.get::<Hide>()));
        ret.set(self.get::<Strike>().layer_on(target.get::<Strike>()));
        ret.set(self.get::<FgColor>().layer_on(target.get::<FgColor>()));
        ret.set(self.get::<BgColor>().layer_on(target.get::<BgColor>()));
        ret.set(self.get::<UlColor>().layer_on(target.get::<UlColor>()));
        ret.set(self.get::<Font>().layer_on(target.get::<Font>()));
        ret.set(self.get::<PropSpace>().layer_on(target.get::<PropSpace>()));
        ret.set(self.get::<Frame>().layer_on(target.get::<Frame>()));
        ret.set(self.get::<Overline>().layer_on(target.get::<Overline>()));
        ret.set(self.get::<Reserved1>().layer_on(target.get::<Reserved1>()));
        ret.set(self.get::<Reserved2>().layer_on(target.get::<Reserved2>()));

        ret
    }

    pub fn arrive_at(self, target: Self) -> Self {
        let mut ret = Style::new();

        ret.set(self.get::<Intensity>().arrive_at(target.get::<Intensity>()));
        ret.set(self.get::<FontStyle>().arrive_at(target.get::<FontStyle>()));
        ret.set(self.get::<Underline>().arrive_at(target.get::<Underline>()));
        ret.set(self.get::<Blink>().arrive_at(target.get::<Blink>()));
        ret.set(self.get::<Reverse>().arrive_at(target.get::<Reverse>()));
        ret.set(self.get::<Hide>().arrive_at(target.get::<Hide>()));
        ret.set(self.get::<Strike>().arrive_at(target.get::<Strike>()));
        ret.set(self.get::<FgColor>().arrive_at(target.get::<FgColor>()));
        ret.set(self.get::<BgColor>().arrive_at(target.get::<BgColor>()));
        ret.set(self.get::<UlColor>().arrive_at(target.get::<UlColor>()));
        ret.set(self.get::<Font>().arrive_at(target.get::<Font>()));
        ret.set(self.get::<PropSpace>().arrive_at(target.get::<PropSpace>()));
        ret.set(self.get::<Frame>().arrive_at(target.get::<Frame>()));
        ret.set(self.get::<Overline>().arrive_at(target.get::<Overline>()));
        ret.set(self.get::<Reserved1>().arrive_at(target.get::<Reserved1>()));
        ret.set(self.get::<Reserved2>().arrive_at(target.get::<Reserved2>()));

        ret
    }

    #[inline]
    pub fn write_into(&self, buf: &mut String) {
        let len = buf.len();
        buf.push_str("\x1b[");

        self.get::<Intensity>().write_into(buf);
        self.get::<FontStyle>().write_into(buf);
        self.get::<Underline>().write_into(buf);
        self.get::<Blink>().write_into(buf);
        self.get::<Reverse>().write_into(buf);
        self.get::<Hide>().write_into(buf);
        self.get::<Strike>().write_into(buf);
        self.get::<FgColor>().write_into(buf);
        self.get::<BgColor>().write_into(buf);
        self.get::<UlColor>().write_into(buf);
        self.get::<Font>().write_into(buf);
        self.get::<PropSpace>().write_into(buf);
        self.get::<Frame>().write_into(buf);
        self.get::<Overline>().write_into(buf);
        self.get::<Reserved1>().write_into(buf);
        self.get::<Reserved2>().write_into(buf);

        if buf.len() - len == 2 {
            buf.truncate(len);
            return;
        }

        buf.pop();
        buf.push('m');
    }

    pub fn from_ansi_sgr(source: &str) -> Self {
        let mut parts = source.split(';').peekable();
        let mut style = Style::default();

        loop {
            let part = parts.next();

            let Some(part) = part else { break };

            match part {
                "" | "0" => style = Style::default(),
                "1" => style.set(Intensity::Bold),
                "2" => style.set(Intensity::Dim),
                "3" => style.set(FontStyle::Italics),
                "4" => style.set(Underline::Single),
                "4:3" => style.set(Underline::Curly),
                "4:4" => style.set(Underline::Dotted),
                "4:5" => style.set(Underline::Dashed),
                "5" => style.set(Blink::Slow),
                "6" => style.set(Blink::Fast),
                "7" => style.set(Reverse::Set),
                "8" => style.set(Hide::Set),
                "9" => style.set(Strike::Set),
                "10" => style.set(Font::Primary),
                "11" => style.set(Font::FirstAlt),
                "12" => style.set(Font::SecondAlt),
                "13" => style.set(Font::ThirdAlt),
                "14" => style.set(Font::FourthAlt),
                "15" => style.set(Font::FifthAlt),
                "16" => style.set(Font::SixthAlt),
                "17" => style.set(Font::SeventhAlt),
                "18" => style.set(Font::EighthAlt),
                "19" => style.set(Font::NinthAlt),
                "20" => style.set(FontStyle::Fraktur),
                "21" => style.set(Underline::Double),
                "22" => style.set(Intensity::Unset),
                "23" => style.set(FontStyle::Unset),
                "24" => style.set(Underline::Unset),
                "25" => style.set(Blink::Unset),
                "26" => style.set(PropSpace::Set),
                "27" => style.set(Reverse::Unset),
                "28" => style.set(Hide::Unset),
                "29" => style.set(Strike::Unset),
                "30" => style.set(FgColor(Color::AnsiColor(AnsiColor::Black))),
                "31" => style.set(FgColor(Color::AnsiColor(AnsiColor::Red))),
                "32" => style.set(FgColor(Color::AnsiColor(AnsiColor::Green))),
                "33" => style.set(FgColor(Color::AnsiColor(AnsiColor::Yellow))),
                "34" => style.set(FgColor(Color::AnsiColor(AnsiColor::Blue))),
                "35" => style.set(FgColor(Color::AnsiColor(AnsiColor::Magenta))),
                "36" => style.set(FgColor(Color::AnsiColor(AnsiColor::Cyan))),
                "37" => style.set(FgColor(Color::AnsiColor(AnsiColor::White))),
                "38" => {
                    if part == "2" {
                        let r = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        let g = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        let b = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        style.set(FgColor(Color::Rgb(Rgb(r, g, b))));
                    }

                    if part == "5" {
                        let fixed = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        style.set(FgColor(Color::Pallete(Pallete(fixed))));
                    }
                }
                "39" => style.set(FgColor(Color::Unset)),
                "40" => style.set(BgColor(Color::AnsiColor(AnsiColor::Black))),
                "41" => style.set(BgColor(Color::AnsiColor(AnsiColor::Red))),
                "42" => style.set(BgColor(Color::AnsiColor(AnsiColor::Green))),
                "43" => style.set(BgColor(Color::AnsiColor(AnsiColor::Yellow))),
                "44" => style.set(BgColor(Color::AnsiColor(AnsiColor::Blue))),
                "45" => style.set(BgColor(Color::AnsiColor(AnsiColor::Magenta))),
                "46" => style.set(BgColor(Color::AnsiColor(AnsiColor::Cyan))),
                "47" => style.set(BgColor(Color::AnsiColor(AnsiColor::White))),
                "48" => {
                    if part == "2" {
                        let r = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        let g = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        let b = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        style.set(BgColor(Color::Rgb(Rgb(r, g, b))));
                    }

                    if part == "5" {
                        let fixed = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        style.set(BgColor(Color::Pallete(Pallete(fixed))));
                    }
                }
                "49" => style.set(BgColor(Color::Unset)),
                "50" => style.set(PropSpace::Unset),
                "51" => style.set(Frame::Framed),
                "52" => style.set(Frame::Encircled),
                "53" => style.set(Overline::Set),
                "54" => style.set(Frame::Unset),
                "55" => style.set(Overline::Unset),
                "56" => style.set(Reserved1::Yes),
                "57" => style.set(Reserved2::Yes),
                "58" => {
                    if part == "2" {
                        let r = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        let g = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        let b = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        style.set(UlColor(Color::Rgb(Rgb(r, g, b))));
                    }

                    if part == "5" {
                        let fixed = match parts.next() {
                            Some(s) => match u8::from_str_radix(s, 10) {
                                Ok(n) => n,
                                Err(_) => continue,
                            },
                            None => continue,
                        };

                        style.set(UlColor(Color::Pallete(Pallete(fixed))));
                    }
                }
                "59" => style.set(UlColor(Color::Unset)),

                "90" => style.set(FgColor(Color::AnsiColor(AnsiColor::BrightBlack))),
                "91" => style.set(FgColor(Color::AnsiColor(AnsiColor::BrightRed))),
                "92" => style.set(FgColor(Color::AnsiColor(AnsiColor::BrightGreen))),
                "93" => style.set(FgColor(Color::AnsiColor(AnsiColor::BrightYellow))),
                "94" => style.set(FgColor(Color::AnsiColor(AnsiColor::BrightBlue))),
                "95" => style.set(FgColor(Color::AnsiColor(AnsiColor::BrightMagenta))),
                "96" => style.set(FgColor(Color::AnsiColor(AnsiColor::BrightCyan))),
                "97" => style.set(FgColor(Color::AnsiColor(AnsiColor::BrightWhite))),

                "100" => style.set(BgColor(Color::AnsiColor(AnsiColor::BrightBlack))),
                "101" => style.set(BgColor(Color::AnsiColor(AnsiColor::BrightRed))),
                "102" => style.set(BgColor(Color::AnsiColor(AnsiColor::BrightGreen))),
                "103" => style.set(BgColor(Color::AnsiColor(AnsiColor::BrightYellow))),
                "104" => style.set(BgColor(Color::AnsiColor(AnsiColor::BrightBlue))),
                "105" => style.set(BgColor(Color::AnsiColor(AnsiColor::BrightMagenta))),
                "106" => style.set(BgColor(Color::AnsiColor(AnsiColor::BrightCyan))),
                "107" => style.set(BgColor(Color::AnsiColor(AnsiColor::BrightWhite))),
                _ => {}
            }
        }

        style
    }
}

impl Debug for Style {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            let mut d = f.debug_struct("Style");

            d.field("intensity", &self.get::<Intensity>())
                .field("font_style", &self.get::<FontStyle>())
                .field("underline", &self.get::<Underline>())
                .field("blink", &self.get::<Intensity>())
                .field("invert", &self.get::<Reverse>())
                .field("delete", &self.get::<Strike>())
                .field("fg_color", &self.get::<FgColor>())
                .field("bg_color", &self.get::<BgColor>())
                .field("ul_color", &self.get::<UlColor>())
                .field("font", &self.get::<Font>())
                .field("prop_space", &self.get::<PropSpace>())
                .field("frame", &self.get::<Frame>())
                .field("overline", &self.get::<Overline>())
                .field("reserved1", &self.get::<Reserved1>())
                .field("reserved2", &self.get::<Reserved2>())
                .finish()
        } else {
            f.debug_tuple("Style").field(&self.0).finish()
        }
    }
}
