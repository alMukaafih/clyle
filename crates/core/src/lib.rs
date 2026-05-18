#![doc = include_str!("../README.md")]
#![no_std]

#[cfg(feature = "std")]
extern crate std;

extern crate alloc;

use alloc::string::String;
pub use error::Error;
pub use parser::Parser;
use scanner::*;

mod error;
mod parser;
mod scanner;
mod style;

/// Parse and style a string with HTML-like markup, returning a `Result`.
///
/// This is the main entry point for runtime parsing of styled strings.
/// If you need panic-on-error behavior, use [`clyle`] instead.
///
/// # Arguments
///
/// * `s` - A string slice containing HTML-style markup with styling tags
///
/// # Returns
///
/// Returns `Ok(String)` with the styled text if parsing succeeds,
/// or `Err(Error)` if parsing fails.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "std")]
/// # {
/// use clyle_core::try_clyle;
///
/// let result = try_clyle("<fg=red>Error:</> Something went wrong");
/// assert!(result.is_ok());
///
/// let result = try_clyle("<fg=invalid>text</>");
/// assert!(result.is_err());
/// # }
/// ```
/// *See the [`crate`] documentation for detailed syntax.*
pub fn try_clyle(s: &str) -> Result<String, Error> {
    Parser::new(s).parse()
}

/// Parse and style a string with HTML-like markup, panicking on parse errors.
///
/// This is a convenience function that panics if the input cannot be parsed.
/// For error handling, use [`try_clyle`] instead.
///
/// # Panics
///
/// Panics with a descriptive message if the styling markup is invalid.
///
/// # Arguments
///
/// * `s` - A string slice containing HTML-style markup with styling tags
///
/// # Returns
///
/// Returns a `String` with ANSI escape sequences for styling.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "std")]
/// # {
/// use clyle_core::clyle;
///
/// let styled = clyle("<fg=green>Success!</>");
/// println!("{}", styled);
/// # }
/// ```
///
/// # Panicking Example (should only be used for known-good input)
///
/// ```should_panic
/// # #[cfg(feature = "std")]
/// # {
/// use clyle_core::clyle;
///
/// // This will panic because "invalid" is not a recognized color
/// let _styled = clyle("<fg=invalid>text</>");
/// # }
/// ```
/// *See the [`crate`] documentation for detailed syntax.*
pub fn clyle(s: &str) -> String {
    match try_clyle(s) {
        Ok(s) => s,
        Err(e) => panic!("{e}"),
    }
}
