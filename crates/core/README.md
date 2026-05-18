# Clyle Core Library

Core parsing and styling engine for the Clyle terminal styling library.

This library provides the fundamental parsing and styling functionality for Clyle.
It has **zero external dependencies**, making it lightweight and suitable for
embedded use or environments where minimizing dependencies is critical.

## Usage

The main entry points are:

- [`try_clyle`] — Parse and style a string, returning a `Result`
- [`clyle`] — Parse and style a string, panicking on errors
- [`Parser`] — For fine-grained control over parsing

## Examples

### Basic Styling

```rust
use clyle_core::try_clyle;

let styled = try_clyle("<fg=green>Hello</> <fg=cyan>World</>");
match styled {
    Ok(output) => println!("{}", output),
    Err(e) => eprintln!("Error: {}", e),
}
```

### Using the Parser Directly

```rust
use clyle_core::Parser;

let mut parser = Parser::new("<fg=red>Styled text</>");
match parser.parse() {
    Ok(styled) => println!("{}", styled),
    Err(e) => eprintln!("Parse error: {}", e),
}
```

## Syntax Guide

### Color Syntax

- **Standard ANSI colors** (16 colors):
  - Lowercase: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`
  - Short form: `k`, `r`, `g`, `y`, `b`, `m`, `c`, `w`
  - Bright variants (uppercase): `Black`, `Red`, `Green`, `Yellow`, `Blue`, `Magenta`, `Cyan`, `White`
  - Bright variants short form: `K`, `R`, `G`, `Y`, `B`, `M`, `C`, `W`

- **256-Color Palette**: `palette(0)` through `palette(255)`

- **True RGB Colors**:
  - Hex format: `#FF00FF` (magenta)
  - RGB format: `rgb(255,0,255)` (magenta)

> Use the `fg=` attribute for foreground colors and `bg=` attribute for background colors.
>
> Use the `ul=` attribute for underline colors (only 256-Color Palette and True RGB Colors are supported).

#### Example

```rust
use clyle::clyle;

fn main() {
    println!("{}", clyle!("<bg=blue>Blue background</>"));
    println!("{}", clyle!("<fg=white bg=red>Red background with white text</>"));
    println!("{}", clyle!("<bg=#00FF00>RGB green background</>"));
}
```

### Text Effects

- `bold` or `b` — Bold text
- `dim` or `d` — Dimmed/faint text
- `italic` or `i` — Italic text
- `under` or `u` — Underlined text
- `strike` or `s` — Strikethrough text
- `blink` or `k` — Blinking text
- `reverse` or `r` — Inverted foreground and background
- `hidden` or `h` — Hidden text (not visible)

Effects can be combined in a single tag:

```rust
use clyle::clyle;

fn main() {
    println!("{}", clyle!("<bold>Bold text</bold>"));
    println!("{}", clyle!("<italic dim>Dimmed italic</italic>"));
    println!("{}", clyle!("<fg=cyan bold under>Cyan, bold, underlined</>"));
}
```

### Tag Nesting and Closing

Tags are closed with `</>` or `</TAG-NAME>` which removes all active styling. You can nest tags:

```rust
use clyle::clyle;

fn main() {
    println!("{}", clyle!("<fg=red>Red <bold>and bold</> just red</>"));
}
```

## Error Handling

Errors are represented by the [`Error`] type and include:

- Invalid tag syntax
- Unknown color names
- Malformed RGB/hex values

See [`Error`] documentation for details.

## No_std Support

The core library is designed to be `no_std` compatible, though it requires an allocator
for string processing. Standard library features are used only when necessary.

## Terminal Support

Clyle works on any terminal supporting ANSI escape sequences:

- ✅ Most modern terminals (bash, zsh, PowerShell 7+, etc.)
- ✅ Windows 10+ (with ANSI support enabled or Windows Terminal)
- ✅ macOS Terminal and iTerm2
- ℹ️ Always test on your target platform to ensure color support

## License

Clyle is dual-licensed under either of:

- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- **MIT License** ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

Choose whichever license works best for your use case.
