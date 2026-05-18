pub use self::token::{Token, TokenType};

mod token;

pub struct Scanner<'c> {
    source: &'c str,
    start: usize,
    current: usize,
    text_mode: bool,
}

impl<'c> Scanner<'c> {
    pub fn new(source: &'c str) -> Self {
        Self {
            source,
            start: 0,
            current: 0,
            text_mode: true,
        }
    }

    pub fn scan_token(&mut self) -> Token<'c> {
        self.skip_whitespace();
        self.start = self.current;

        if self.is_at_end() {
            return self.make_token(TokenType::Eof);
        }

        if self.text_mode {
            return self.text();
        }

        let ch = self.advance();

        match ch {
            ch if ch.is_ascii_digit() => self.number(),
            ch if ch.is_ascii_alphabetic() || ch == '_' => self.identifier(),
            '(' => self.make_token(TokenType::LeftParen),
            ')' => self.make_token(TokenType::RightParen),
            ',' => self.make_token(TokenType::Comma),
            '=' => self.make_token(TokenType::Equal),
            '"' => self.make_token(TokenType::DoubleQuote),
            '\'' => self.make_token(TokenType::SingleQuote),
            '#' => self.hex(),
            '>' => match self.peek() {
                '>' => {
                    self.text_mode = true;
                    self.advance();
                    self.make_token(TokenType::GreaterGreater)
                }
                _ => {
                    self.text_mode = true;
                    self.make_token(TokenType::Greater)
                }
            },
            '/' if self.peek() == '>' => {
                self.text_mode = true;
                self.advance();
                self.make_token(TokenType::SlashGreater)
            }
            '\x1b' if self.peek() == '[' => {
                self.text_mode = true;
                self.advance();
                self.ansi_sgr()
            }
            '<' => match self.peek() {
                '/' => {
                    self.advance();
                    self.make_token(TokenType::LessSlash)
                }
                '<' => {
                    self.text_mode = true;
                    self.advance();
                    self.make_token(TokenType::LessLess)
                }
                _ => self.make_token(TokenType::Less),
            },
            _ => self.make_token(TokenType::Error),
        }
    }

    fn identifier(&mut self) -> Token<'c> {
        while self.peek().is_ascii_alphanumeric() || self.peek() == '_' {
            self.advance();
        }

        let type_ = self.identifier_kind();
        self.make_ident(type_)
    }

    fn identifier_kind(&mut self) -> TokenType {
        macro_rules! get {
            ($idx:expr, $type_:ident) => {
                if self.current - self.start > $idx {
                    self.source.as_bytes()[self.start + $idx] as char
                } else {
                    return TokenType::$type_;
                }
            };

            ($idx:expr) => {
                if self.current - self.start > $idx {
                    self.source.as_bytes()[self.start + $idx] as char
                } else {
                    return TokenType::Identifier;
                }
            };
        }

        macro_rules! check {
            ($start:expr, $rest:literal, $type_:ident) => {
                self.check_keyword($start, $rest, TokenType::$type_)
            };
        }

        macro_rules! match_ident {
            ({ $($ch:literal => $v:tt),* $(,)? }) => {
                match_ident!(@ 0, { $($ch => $v),* })
            };

            (@ $idx:expr, { $($ch:literal => $v:tt),* $(,)? }) => {
                match get!($idx) {
                    $($ch => { match_ident!(@ $idx + 1, $v) })*
                    _ => TokenType::Identifier
                }
            };

            (@ $idx:expr, ($str:literal, $type_:ident)) => {
                check!($idx, $str, $type_)
            };

            (@ $idx:expr, $type_:ident) => {
                check!($idx, "", $type_)
            };

            (@ $idx:expr, [ $else:ident / { $($ch:literal => $v:tt),* $(,)? } ]) => {
                match get!($idx , $else) {
                    $($ch => { match_ident!(@ $idx + 1, $v) })*
                    _ => TokenType::Identifier
                }
            };

            (@ $idx:expr, [ $else:ident / ($str:literal, $type_:ident) ]) => {
                match get!($idx , $else) {
                    _ => check!($idx, $str, $type_),
                }
            };
        }

        match_ident!({
            'B' => [BrightBlue / {
                'l' => {
                    'a' => ("ck", BrightBlack),
                    'u' => ("e", BrightBlue),
                },
            }],
            'C' => [BrightCyan / ("yan", BrightCyan)],
            'G' => [BrightGreen / ("reen", BrightGreen)],
            'K' => BrightBlack,
            'M' => [BrightMagenta / ("agenta", BrightMagenta)],
            'R' => [BrightRed / ("ed", BrightRed)],
            'W' => [BrightWhite / ("hite", BrightWhite)],
            'Y' => [BrightYellow / ("yellow", BrightYellow)],
            'b' => [B / {
                'g' => Bg,
                'l' => {
                    'a' => ("ck", Black),
                    'i' => ("nk", Blink),
                    'u' => ("e", Blue),
                },
                'o' => ("ld", Bold),
            }],
            'c' => ("yan", Cyan),
            'd' => [Dim / ("im", Dim)],
            'f' => ("g", Fg),
            'g' => ("reen", Green),
            'h' => [Hide / ("ide", Hide)],
            'i' => [Italics / ("talics", Italics)],
            'k' => K,
            'l' => ("et", Let),
            'm' => [Magenta / ("agenta", Magenta)],
            'n' => [Name / ("ame", Name)],
            'p' => [Pallete / ("allete", Pallete)],
            'r' => [R / {
                'e' => {
                    'd' => Red,
                    'v' => Rev,
                },
                'g' => ("b", Rgb),
            }],
            's' => [Strike / ("trike", Strike)],
            'u' => [Under / {
                '2' => Under2,
                '3' => Under3,
                '4' => Under4,
                '5' => Under5,
                'l' => Ul,
                'n' => {
                    'd' => {
                        'e' => {
                            'r' => [Under / {
                                '2' => Under2,
                                '3' => Under3,
                                '4' => Under4,
                                '5' => Under5,
                            }]
                        }
                    }
                },
                's' => ("e", Use),
                'u' => ("e", Under2),
            }],
            'w' => [White / ("hite", White)],
            'y' => [Yellow / ("ellow", Yellow)],
        })
    }

    fn check_keyword(&mut self, start: usize, rest: &str, type_: TokenType) -> TokenType {
        let s = &self.source[(self.start + start)..self.current];
        if (self.current - self.start) == start + rest.len() && s == rest {
            type_
        } else {
            TokenType::Identifier
        }
    }

    fn number(&mut self) -> Token<'c> {
        while self.peek().is_ascii_digit() {
            self.advance();
        }

        self.make_token(TokenType::Number)
    }

    fn hex(&mut self) -> Token<'c> {
        while self.peek().is_ascii_hexdigit() {
            self.advance();
        }
        self.make_token(TokenType::Hex)
    }

    fn text(&mut self) -> Token<'c> {
        while !self.is_at_end() {
            match self.peek() {
                '<' | '\x1b' => {
                    self.text_mode = false;
                    break;
                }
                _ => {
                    self.advance();
                }
            }
        }

        if self.current == self.start {
            self.scan_token()
        } else {
            self.make_token(TokenType::Text)
        }
    }

    fn ansi_sgr(&mut self) -> Token<'c> {
        if !matches!(self.peek(), '\x30'..='\x39' | '\x3b' | '\x40'..='\x7e') {
            return self.text();
        }

        while !self.is_at_end() && !matches!(self.peek(), '\x40'..='\x7e') {
            self.advance();
        }

        if self.peek() == 'm' {
            self.advance();
            self.make_token(TokenType::AnsiSgr)
        } else {
            self.text()
        }
    }

    fn make_token(&mut self, type_: TokenType) -> Token<'c> {
        let span = self.start..self.current;
        let content = &self.source[span.clone()];

        Token {
            type_,
            content,
            is_ident: false,
            span,
        }
    }

    fn make_ident(&mut self, type_: TokenType) -> Token<'c> {
        let span = self.start..self.current;
        let content = &self.source[span.clone()];

        Token {
            type_,
            content,
            is_ident: true,
            span,
        }
    }

    fn skip_whitespace(&mut self) {
        if self.text_mode {
            return;
        }

        loop {
            if self.peek().is_ascii_whitespace() {
                self.advance();
            } else {
                return;
            }
        }
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            return '\0';
        }
        self.source.as_bytes()[self.current] as char
    }

    fn is_at_end(&self) -> bool {
        self.current + 1 > self.source.len()
    }

    fn advance(&mut self) -> char {
        self.current += 1;
        self.source.as_bytes()[self.current - 1] as char
    }
}
