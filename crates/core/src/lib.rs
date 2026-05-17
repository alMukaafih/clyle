pub use error::{Error};
pub use parser::Parser;
use scanner::*;

mod error;
mod parser;
mod scanner;
mod style;

pub fn try_clyle(s: &str) -> Result<String, Error> {
    Parser::new(s).parse()
}

pub fn clyle(s: &str) -> String {
    match try_clyle(s) {
        Ok(s) => s,
        Err(e) => panic!("{e}"),
    }
}
