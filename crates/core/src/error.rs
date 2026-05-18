use core::fmt::Display;
use core::ops::Range;

use crate::scanner::TokenType;

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum ErrorKind {
    ExpectColor,
    ExpectComma,
    ExpectEqual,
    ExpectGreater,
    ExpectLeftParen,
    ExpectNumber,
    ExpectRightParen,
    ExpectSlashGreater,
    InvalidAttributeName,
    InvalidCloseTag,
    InvalidLetname,
    InvalidTagName,
    LetWithoutName,
    UnknownChar,
    UnterminatedString,
}

#[derive(Debug)]
pub struct Error {
    #[allow(dead_code)]
    token: TokenType,
    span: Range<usize>,
    kind: ErrorKind,
}

#[allow(dead_code)]
impl Error {
    pub(crate) fn new(token: TokenType, span: Range<usize>, kind: ErrorKind) -> Self {
        Self { token, span, kind }
    }

    pub(crate) fn span(&self) -> Range<usize> {
        self.span.clone()
    }

    pub(crate) fn kind(&self) -> ErrorKind {
        self.kind
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let s = match self.kind {
            ErrorKind::ExpectComma => "Expect ','",
            ErrorKind::ExpectColor => "Expect color",
            ErrorKind::ExpectEqual => "Expect '='",
            ErrorKind::ExpectGreater => "Expect '>'",
            ErrorKind::ExpectLeftParen => "Expect '('",
            ErrorKind::ExpectNumber => "Expect number",
            ErrorKind::ExpectRightParen => "Expect ')'",
            ErrorKind::ExpectSlashGreater => "Expect '/>'",
            ErrorKind::InvalidAttributeName => "Invalid attribute name",
            ErrorKind::InvalidCloseTag => "Invalid close tag",
            ErrorKind::InvalidLetname => "Invalid let name",
            ErrorKind::InvalidTagName => "Invalid tag name",
            ErrorKind::LetWithoutName => "Let without name",
            ErrorKind::UnknownChar => "Unknown char",
            ErrorKind::UnterminatedString => "Unterminated string",
        };

        s.fmt(f)?;

        f.write_fmt(format_args!(" at ({:?})", self.span))
    }
}
