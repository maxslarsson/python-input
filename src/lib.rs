//! Python's [`input()`](https://docs.python.org/3/library/functions.html#input) for Rust:
//! print a prompt, read a line from stdin.
//!
//! ```no_run
//! use python_input::input;
//!
//! let name = input("What is your name? ");
//! println!("Hello {name}!");
//! ```
//!
//! [`input`] panics on I/O errors and returns an empty string at end of input.
//! [`try_input`] returns errors instead and reports end of input as `None`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::io::{self, BufRead, Write};

/// Prints `prompt`, then reads one line from stdin and returns it without the
/// trailing line terminator (`\n` or `\r\n`).
///
/// Returns an empty string at end of input (e.g. Ctrl-D). Use [`try_input`] to
/// tell that apart from an empty line.
///
/// # Panics
///
/// Panics if writing to stdout or reading from stdin fails, or if the input is
/// not valid UTF-8.
///
/// # Examples
///
/// ```no_run
/// use python_input::input;
///
/// let age: u32 = input("How old are you? ").trim().parse().expect("not a number");
/// ```
pub fn input(prompt: &str) -> String {
    try_input(prompt)
        .expect("failed to read input")
        .unwrap_or_default()
}

/// Like [`input`], but returns I/O errors instead of panicking, and `None` at
/// end of input.
///
/// # Errors
///
/// Returns an error if writing to stdout or reading from stdin fails. Input
/// that is not valid UTF-8 gives an error of kind [`io::ErrorKind::InvalidData`].
///
/// # Examples
///
/// Echo lines until the user presses Ctrl-D:
///
/// ```no_run
/// use python_input::try_input;
///
/// while let Some(line) = try_input("> ")? {
///     println!("{line}");
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn try_input(prompt: &str) -> io::Result<Option<String>> {
    read_input(prompt, &mut io::stdin().lock(), &mut io::stdout())
}

fn read_input(
    prompt: &str,
    reader: &mut impl BufRead,
    writer: &mut impl Write,
) -> io::Result<Option<String>> {
    write!(writer, "{prompt}")?;
    writer.flush()?;

    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Ok(None);
    }

    // The last line of input may have no terminator, so only strip one if present.
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    Ok(Some(line))
}

#[cfg(test)]
mod tests {
    use super::read_input;
    use std::io::{Cursor, ErrorKind};

    fn read(stdin: &str) -> Option<String> {
        read_input("", &mut Cursor::new(stdin), &mut Vec::new()).unwrap()
    }

    #[test]
    fn writes_prompt() {
        let mut out = Vec::new();
        read_input("Name? ", &mut Cursor::new("Max\n"), &mut out).unwrap();
        assert_eq!(out, b"Name? ");
    }

    #[test]
    fn strips_lf() {
        assert_eq!(read("hello\n").as_deref(), Some("hello"));
    }

    #[test]
    fn strips_crlf() {
        assert_eq!(read("hello\r\n").as_deref(), Some("hello"));
    }

    #[test]
    fn keeps_last_char_without_terminator() {
        assert_eq!(read("hello").as_deref(), Some("hello"));
    }

    #[test]
    fn keeps_inner_whitespace() {
        assert_eq!(read("  a b  \n").as_deref(), Some("  a b  "));
    }

    #[test]
    fn reads_only_first_line() {
        assert_eq!(read("first\nsecond\n").as_deref(), Some("first"));
    }

    #[test]
    fn empty_line_is_some() {
        assert_eq!(read("\n").as_deref(), Some(""));
    }

    #[test]
    fn eof_is_none() {
        assert_eq!(read(""), None);
    }

    #[test]
    fn invalid_utf8_is_error() {
        let err = read_input("", &mut Cursor::new(b"\xff\n"), &mut Vec::new()).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidData);
    }
}
