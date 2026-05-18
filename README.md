
# Clyle

**Clyle** is a Rust library that lets you style terminal output using HTML-like syntax.
Bring the familiarity of web development to CLI styling with an intuitive, markup-based approach.

## Features

- 🎨 **HTML-like Syntax** — Style terminal text using familiar tags
- 🎯 **Rich Colors & Effects** — 16 ANSI colors, 256-color palette, true RGB, and multiple text effects
- ⚡ **Compile-Time Processing** — Procedural macros for zero-runtime overhead (when using `clyle!`)
- 🔧 **Flexible Styling** — Combine foreground colors, background colors, and text effects
- 📦 **Modular Design** — Core parser library with optional procedural macro support
- 🚀 **No Dependencies** — Minimal footprint (zero in core library)

## Getting Started

Add clyle to your `Cargo.toml`:

```toml
[dependencies]
clyle = "0.1"
```

## Usage Examples

### Using the `clyle!` Macro (Recommended)

The `clyle!` macro provides compile-time styling with zero runtime overhead:

```rust
use clyle::clyle;

fn main() {
    // Basic foreground colors
    println!("{}", clyle!("<fg=red>Error:</> Something went wrong"));
    println!("{}", clyle!("<fg=green>Success!</> Operation completed"));

    // With text effects
    println!("{}", clyle!("<fg=blue bold>Important:</> Please read this"));

    // Background colors
    println!("{}", clyle!("<fg=white bg=blue>Info</> on blue background"));

    // Multiple effects
    println!("{}", clyle!("<fg=yellow bold under>Warning:</> Check this out"));
}
```

### Using the Core Library (Runtime Parsing)

When you need runtime flexibility, use the core functions:

```rust
use clyle::try_clyle;

fn main() {
    let user_input = "<fg=green>Hello</> <fg=cyan>World</>";

    match try_clyle(user_input) {
        Ok(styled) => println!("{}", styled),
        Err(e) => eprintln!("Parse error: {}", e),
    }
}
```

### Panicking on Errors

If you're confident in your input or want panic-on-error behavior:

```rust,no_run
use clyle::clyle;

fn main() {
    // This will panic if the styling syntax is invalid
    let message = clyle("<fg=red>This will panic if malformed</>");
    println!("{}", message);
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

> Use the `fg=` attribute for background colors and the `bg=` attribute for background colors.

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

## Performance

Clyle is designed for minimal overhead:

- **Macro-based approach** processes styles at compile-time, producing zero-overhead ANSI sequences
- **Core library** has no dependencies, making it lightweight for embedded or minimal environments
- **Streaming semantics** — styles are computed incrementally without allocating multiple passes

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
