//! Colours FAIL lines red and warning lines yellow when stdout is a terminal.
//! Piped output and `NO_COLOR` (https://no-color.org) stay plain.

use std::{ffi::OsStr, io::IsTerminal};

const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const RESET: &str = "\x1b[0m";

/// Colour only on a terminal, and only when `NO_COLOR` is unset or empty.
pub fn wanted(no_color: Option<&OsStr>, is_terminal: bool) -> bool {
    is_terminal && no_color.is_none_or(OsStr::is_empty)
}

/// Whether to colour what this process prints to stdout.
pub fn for_stdout() -> bool {
    wanted(
        std::env::var_os("NO_COLOR").as_deref(),
        std::io::stdout().is_terminal(),
    )
}

/// Wraps each finding line (`FAIL: ...` or `warning: ...`, optionally as a
/// Markdown bullet) in its colour. Other lines are unchanged.
pub fn paint(text: &str, on: bool) -> String {
    if !on {
        return text.to_string();
    }
    text.split_inclusive('\n')
        .map(|line| {
            let body = line.strip_suffix('\n').unwrap_or(line);
            let finding = body.strip_prefix("- ").unwrap_or(body);
            let colour = if finding.starts_with("FAIL:") {
                RED
            } else if finding.starts_with("warning:") {
                YELLOW
            } else {
                return line.to_string();
            };
            let newline = if line.ends_with('\n') { "\n" } else { "" };
            format!("{colour}{body}{RESET}{newline}")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_needs_a_terminal_and_no_no_color() {
        assert!(wanted(None, true));
        assert!(wanted(Some(OsStr::new("")), true));
        assert!(!wanted(Some(OsStr::new("1")), true));
        assert!(!wanted(None, false));
    }

    #[test]
    fn paints_only_finding_lines() {
        let text = "Call  CPU\nx     1\n\nFAIL: `x` grew\n- warning: `y` is close\n";
        assert_eq!(
            paint(text, true),
            "Call  CPU\nx     1\n\n\x1b[31mFAIL: `x` grew\x1b[0m\n\x1b[33m- warning: `y` is close\x1b[0m\n"
        );
        assert_eq!(paint(text, false), text);
        assert_eq!(paint("FAIL: last", true), "\x1b[31mFAIL: last\x1b[0m");
    }
}
