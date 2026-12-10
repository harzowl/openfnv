//! Terminal output helpers for command results.

use std::io::IsTerminal;

/// Whether colour should be used for stderr.
fn use_colour(is_terminal: bool, no_colour: bool, term: Option<&str>) -> bool {
    is_terminal && !no_colour && term != Some("dumb")
}

/// The prefix that marks a warning line.
fn warning_prefix(colour: bool) -> &'static str {
    if colour {
        "\x1b[1;33mwarning:\x1b[0m"
    } else {
        "warning:"
    }
}

/// Prints a warning to stderr, separated from the command output.
pub fn warning(message: &str) {
    let colour = use_colour(
        std::io::stderr().is_terminal(),
        std::env::var_os("NO_COLOR").is_some(),
        std::env::var("TERM").ok().as_deref(),
    );
    eprintln!("{} {message}", warning_prefix(colour));
}

/// Prints all warnings after a blank line so they do not blend into the report.
pub fn warnings(messages: &[String]) {
    if messages.is_empty() {
        return;
    }

    eprintln!();

    for message in messages {
        warning(message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_needs_a_terminal() {
        assert!(use_colour(true, false, Some("xterm-256color")));
        assert!(!use_colour(false, false, Some("xterm-256color")));
    }

    #[test]
    fn no_colour_and_dumb_terminals_disable_colour() {
        assert!(!use_colour(true, true, Some("xterm-256color")));
        assert!(!use_colour(true, false, Some("dumb")));
    }

    #[test]
    fn the_prefix_is_visible_without_colour() {
        assert_eq!(warning_prefix(false), "warning:");
        assert!(warning_prefix(true).contains("warning:"));
    }
}
