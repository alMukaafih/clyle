use alloc::collections::BTreeMap;
use alloc::string::String;
use core::mem::take;
use core::ops::Range;

use crate::error::{Error, ErrorKind};
use crate::scanner::{Scanner, Token, TokenType};
use crate::style::{AnsiColor, BgColor, Color, FgColor, Pallete, Rgb, Style, UlColor};

pub struct Parser<'c> {
    scanner: Scanner<'c>,
    current: Token<'c>,
    previous: Token<'c>,
    buf: String,
    tag_name: Token<'c>,
    style: Style,
    pending: Option<Style>,
    bindings: BTreeMap<&'c str, Style>,
    closed: bool,
}

type Result<T> = core::result::Result<T, Error>;

impl<'c> Parser<'c> {
    pub fn new(s: &'c str) -> Self {
        Self {
            scanner: Scanner::new(s),
            current: Token::default(),
            previous: Token::default(),
            buf: String::with_capacity(1024),
            tag_name: Token::default(),
            style: Style::new(),
            pending: None,
            bindings: BTreeMap::new(),
            closed: false,
        }
    }

    pub fn parse(&mut self) -> Result<String> {
        self.advance()?;
        self.nodes()?;

        match self.pending.take() {
            Some(pending) => pending.write_into(&mut self.buf),
            None => {}
        }

        Ok(take(&mut self.buf))
    }

    fn nodes(&mut self) -> Result<()> {
        while !self.closed && !self.is_at_end() {
            self.node_rule()?;
        }
        Ok(())
    }

    fn node_rule(&mut self) -> Result<()> {
        if self.match_(&[TokenType::Less]) {
            self.open_tag()
        } else if self.match_(&[TokenType::LessSlash]) {
            self.close_tag()
        } else if self.match_(&[TokenType::GreaterGreater]) {
            self.write_str(">");
            Ok(())
        } else if self.match_(&[TokenType::LessLess]) {
            self.write_str("<");
            Ok(())
        } else if self.match_(&[TokenType::Text]) {
            self.write_str(self.previous.content);
            Ok(())
        } else if self.match_(&[TokenType::AnsiSgr]) {
            self.ansi_sgr()
        } else {
            unreachable!()
        }
    }

    fn open_tag(&mut self) -> Result<()> {
        if self.current.type_ == TokenType::Let {
            return self.let_tag();
        }

        let name = self.current.clone();

        if !name.is_ident {
            return self.error_at_current(ErrorKind::InvalidTagName);
        }

        let prev_style = self.style;

        while !self.check(TokenType::Greater) && !self.is_at_end() {
            self.attribute()?;
        }

        self.consume(TokenType::Greater, ErrorKind::ExpectGreater)?;

        let prev_tag_name = self.tag_name.clone();
        self.tag_name = name;

        self.write_style(prev_style.arrive_at(self.style));
        self.nodes()?;
        self.write_style(self.style.arrive_at(prev_style));

        self.closed = false;
        self.tag_name = prev_tag_name;
        self.style = prev_style;

        Ok(())
    }

    fn let_tag(&mut self) -> Result<()> {
        let begin = self.previous.clone();
        self.advance()?;

        let mut name = None;

        let prev_style = self.style;
        self.style = Style::new();

        while !self.check(TokenType::SlashGreater) && !self.is_at_end() {
            if name.is_none() && self.check(TokenType::Name) {
                self.advance()?;
                if self.match_(&[TokenType::Equal]) {
                    name = Some(self.name()?)
                }
            } else {
                self.attribute()?;
            }
        }

        self.consume(TokenType::SlashGreater, ErrorKind::ExpectSlashGreater)?;

        let name = match name {
            Some(n) => n,
            None => {
                return Err(Error::new(
                    TokenType::Let,
                    Range {
                        start: begin.span.start,
                        end: self.previous.span.end,
                    },
                    ErrorKind::LetWithoutName,
                ));
            }
        };

        self.bindings.insert(name.content, self.style);
        self.style = prev_style;

        Ok(())
    }

    fn name(&mut self) -> Result<Token<'c>> {
        let mut name = self.advance()?;

        let quote = match name.type_ {
            type_ @ TokenType::DoubleQuote | type_ @ TokenType::SingleQuote => {
                name = self.advance()?;
                Some(type_)
            }
            _ => None,
        };

        if !name.is_ident {
            return self.error(ErrorKind::InvalidLetname);
        }

        if let Some(quote) = quote {
            self.consume(quote, ErrorKind::UnterminatedString)?;
        }

        Ok(name)
    }

    fn close_tag(&mut self) -> Result<()> {
        if self.match_(&[TokenType::Greater]) {
            return Ok(());
        }

        let name = self.advance()?;

        if !name.is_ident {
            return self.error_at_current(ErrorKind::InvalidTagName);
        }

        if name != self.tag_name {
            return self.error_at_current(ErrorKind::InvalidCloseTag);
        }

        self.consume(TokenType::Greater, ErrorKind::ExpectGreater)?;

        self.closed = true;

        Ok(())
    }

    fn attribute(&mut self) -> Result<()> {
        let name = self.advance()?;

        if !name.is_ident {
            return self.error_at_current(ErrorKind::InvalidAttributeName);
        }

        match name.type_ {
            TokenType::Bg => {
                self.consume(TokenType::Equal, ErrorKind::ExpectEqual)?;
                let color = self.color()?;
                self.style.set(BgColor(color));
            }
            TokenType::Fg => {
                self.consume(TokenType::Equal, ErrorKind::ExpectEqual)?;
                let color = self.color()?;
                self.style.set(FgColor(color));
            }
            TokenType::Ul => {
                self.consume(TokenType::Equal, ErrorKind::ExpectEqual)?;
                let token = self.advance()?;
                let color = match token.type_ {
                    TokenType::Pallete => self.pallete()?,
                    TokenType::Rgb => self.rgb()?,
                    _ => return self.error(ErrorKind::ExpectColor),
                };
                self.style.set(UlColor(color));
            }
            TokenType::Identifier => {
                if let Some(style) = self.bindings.get(name.content) {
                    self.style = style.layer_on(self.style);
                }
            }
            type_ => {
                self.style.assign(type_);
            }
        };

        Ok(())
    }

    fn color(&mut self) -> Result<Color> {
        let mut token = self.advance()?;

        let quote = match token.type_ {
            type_ @ TokenType::DoubleQuote | type_ @ TokenType::SingleQuote => {
                token = self.advance()?;
                Some(type_)
            }
            _ => None,
        };

        let color = match token.type_ {
            TokenType::K | TokenType::Black => AnsiColor::Blue.into(),
            TokenType::R | TokenType::Red => AnsiColor::Red.into(),
            TokenType::Green => AnsiColor::Green.into(),
            TokenType::Yellow => AnsiColor::Yellow.into(),
            TokenType::B | TokenType::Blue => AnsiColor::Blue.into(),
            TokenType::Magenta => AnsiColor::Magenta.into(),
            TokenType::Cyan => AnsiColor::Cyan.into(),
            TokenType::White => AnsiColor::White.into(),
            TokenType::BrightBlack => AnsiColor::BrightBlack.into(),
            TokenType::BrightRed => AnsiColor::BrightRed.into(),
            TokenType::BrightGreen => AnsiColor::BrightGreen.into(),
            TokenType::BrightYellow => AnsiColor::BrightYellow.into(),
            TokenType::BrightBlue => AnsiColor::BrightBlue.into(),
            TokenType::BrightMagenta => AnsiColor::BrightMagenta.into(),
            TokenType::BrightCyan => AnsiColor::BrightCyan.into(),
            TokenType::BrightWhite => AnsiColor::BrightWhite.into(),
            TokenType::Pallete => self.pallete()?,
            TokenType::Rgb => self.rgb()?,
            _ => return self.error(ErrorKind::ExpectColor),
        };

        if let Some(quote) = quote {
            self.consume(quote, ErrorKind::UnterminatedString)?;
        }

        Ok(color)
    }

    fn pallete(&mut self) -> Result<Color> {
        self.consume(TokenType::LeftParen, ErrorKind::ExpectLeftParen)?;

        let n = self
            .consume(TokenType::Number, ErrorKind::ExpectNumber)?
            .content
            .parse()
            .unwrap();

        self.consume(TokenType::RightParen, ErrorKind::ExpectRightParen)?;

        Ok(Pallete(n).into())
    }

    fn rgb(&mut self) -> Result<Color> {
        self.consume(TokenType::LeftParen, ErrorKind::ExpectLeftParen)?;

        let r = self
            .consume(TokenType::Number, ErrorKind::ExpectNumber)?
            .content
            .parse()
            .unwrap();
        self.consume(TokenType::Comma, ErrorKind::ExpectComma)?;

        let g = self
            .consume(TokenType::Number, ErrorKind::ExpectNumber)?
            .content
            .parse()
            .unwrap();
        self.consume(TokenType::Comma, ErrorKind::ExpectComma)?;

        let b = self
            .consume(TokenType::Number, ErrorKind::ExpectNumber)?
            .content
            .parse()
            .unwrap();
        self.consume(TokenType::RightParen, ErrorKind::ExpectRightParen)?;

        Ok(Rgb(r, g, b).into())
    }

    fn ansi_sgr(&mut self) -> Result<()> {
        let source = self.previous.content;
        let style = Style::from_ansi_sgr(&source[2..source.len() - 1]).layer_on(self.style);
        self.write_style(self.style.arrive_at(style));
        self.style = style;
        Ok(())
    }

    fn match_(&mut self, types: &[TokenType]) -> bool {
        for type_ in types {
            if self.check(*type_) {
                let _ = self.advance();
                return true;
            }
        }
        false
    }

    fn write_str(&mut self, string: &str) {
        match self.pending.take() {
            Some(pending) => pending.write_into(&mut self.buf),
            None => {}
        }

        self.buf.push_str(string);
    }

    fn write_style(&mut self, style: Style) {
        self.pending = match self.pending.take() {
            Some(pending) => Some(style.layer_on(pending)),
            None => Some(style),
        };
    }

    fn consume(&mut self, type_: TokenType, kind: ErrorKind) -> Result<Token<'c>> {
        if self.current.type_ == type_ {
            return self.advance();
        }

        self.error_at_current(kind)
    }

    fn check(&self, type_: TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }
        self.current.type_ == type_
    }

    fn advance(&mut self) -> Result<Token<'c>> {
        self.previous = self.current.clone();
        self.current = self.scanner.scan_token();

        if self.current.type_ == TokenType::Error {
            self.error_at_current(ErrorKind::UnknownChar)
        } else {
            Ok(self.previous.clone())
        }
    }

    fn is_at_end(&self) -> bool {
        self.current.type_ == TokenType::Eof
    }

    fn error_at_current<T>(&self, kind: ErrorKind) -> Result<T> {
        self.error_at(self.current.clone(), kind)
    }

    fn error<T>(&self, kind: ErrorKind) -> Result<T> {
        self.error_at(self.previous.clone(), kind)
    }

    fn error_at<T>(&self, token: Token<'c>, kind: ErrorKind) -> Result<T> {
        Err(Error::new(token.type_, token.span, kind))
    }
}
