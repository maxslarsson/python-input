//! A Rust implementation of Python's `input` function.

use std::io::{self, BufRead, Write};

/// Prints `prompt`, then reads one line from stdin and returns it without the
/// trailing line terminator (`\n` or `\r\n`).
///
/// At end of input, returns whatever was read, possibly an empty string.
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
/// let name = input("What is your name? ");
/// println!("Hello {name}!");
/// ```
pub fn input(prompt: &str) -> String {
    read_input(prompt, &mut io::stdin().lock(), &mut io::stdout()).expect("failed to read input")
}

fn read_input(
    prompt: &str,
    reader: &mut impl BufRead,
    writer: &mut impl Write,
) -> io::Result<String> {
    write!(writer, "{prompt}")?;
    writer.flush()?;

    let mut line = String::new();
    reader.read_line(&mut line)?;

    // The last line of input may have no terminator, so only strip one if present.
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::read_input;
    use std::io::Cursor;

    fn run(prompt: &str, stdin: &str) -> (String, String) {
        let mut out = Vec::new();
        let line = read_input(prompt, &mut Cursor::new(stdin), &mut out).unwrap();
        (line, String::from_utf8(out).unwrap())
    }

    #[test]
    fn writes_prompt() {
        assert_eq!(run("Name? ", "Max\n"), ("Max".into(), "Name? ".into()));
    }

    #[test]
    fn strips_lf() {
        assert_eq!(run("", "hello\n").0, "hello");
    }

    #[test]
    fn strips_crlf() {
        assert_eq!(run("", "hello\r\n").0, "hello");
    }

    #[test]
    fn keeps_last_char_without_terminator() {
        assert_eq!(run("", "hello").0, "hello");
    }

    #[test]
    fn keeps_inner_whitespace() {
        assert_eq!(run("", "  a b  \n").0, "  a b  ");
    }

    #[test]
    fn reads_only_first_line() {
        assert_eq!(run("", "first\nsecond\n").0, "first");
    }

    #[test]
    fn empty_line() {
        assert_eq!(run("", "\n").0, "");
    }

    #[test]
    fn eof_returns_empty() {
        assert_eq!(run("", "").0, "");
    }
}
