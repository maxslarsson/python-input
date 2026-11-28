# python-input

[![crates.io](https://img.shields.io/crates/v/python-input.svg)](https://crates.io/crates/python-input)
[![docs.rs](https://img.shields.io/docsrs/python-input)](https://docs.rs/python-input)
[![CI](https://github.com/maxslarsson/python-input/actions/workflows/ci.yml/badge.svg)](https://github.com/maxslarsson/python-input/actions/workflows/ci.yml)

Python's [`input()`](https://docs.python.org/3/library/functions.html#input) for Rust. No dependencies.

## Install

```sh
cargo add python-input
```

## Usage

```rust
use python_input::input;

fn main() {
    let name = input("What is your name? ");
    let age = input("How old are you? ");

    println!("Hello {name}, you are {age} years old.");
}
```

`input` panics on I/O errors and returns an empty string at EOF. `try_input` returns `io::Result<Option<String>>`, with `None` at EOF:

```rust
use python_input::try_input;

fn main() -> std::io::Result<()> {
    while let Some(line) = try_input("> ")? {
        println!("{line}");
    }
    Ok(())
}
```

Both strip a trailing `\n` or `\r\n` and keep all other whitespace.

Run the examples with `cargo run --example greet` or `cargo run --example echo`.

## Rust version support

Requires Rust 1.58 or newer.

## License

MIT
