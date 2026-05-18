use core::ops::Range;

#[derive(Debug, Default, Clone)]
pub struct Token<'c> {
    pub type_: TokenType,
    pub content: &'c str,
    pub is_ident: bool,
    pub span: Range<usize>,
}

impl PartialEq for Token<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.type_ == other.type_ && self.content == other.content
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TokenType {
    // Single-character tokens.
    LeftParen,
    RightParen,
    Comma,
    DoubleQuote,
    Equal,
    SingleQuote,
    
    // One or two character tokens.
    Greater,
    GreaterGreater,
    Less,
    LessLess,
    LessSlash,

    // Two character tokens.
    SlashGreater,

    // Literals.
    AnsiSgr,
    Hex,
    Identifier,
    Number,
    Text,

    // Colors.
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    Pallete,
    Rgb,

    // Keywords.
    B,
    Bold,
    Bg,
    Blink,
    Dim,
    Fg,
    Hide,
    Italics,
    K,
    Let,
    Name,
    R,
    Rev,
    Strike,
    Under,
    Under2,
    Under3,
    Under4,
    Under5,
    Ul,
    Use,

    #[default]
    Default,
    Eof,
    Error,
}
