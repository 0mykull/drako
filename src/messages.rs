//! User-facing output. Informational messages go to stdout; warnings and
//! errors go to stderr. `anstream` strips colour automatically when the
//! stream is not a terminal or when `NO_COLOR`/`CLICOLOR` ask for it.

use std::fmt::Display;
use std::io::Write;

use anstyle::{AnsiColor, Style};

const GREEN: Style = AnsiColor::Green.on_default().bold();
const YELLOW: Style = AnsiColor::Yellow.on_default().bold();
const RED: Style = AnsiColor::Red.on_default().bold();

/// Prints a plain informational message to stdout (shown in verbose and
/// dry-run modes).
pub fn info(msg: impl Display) {
    let _ = writeln!(anstream::stdout().lock(), "{GREEN}{msg}{GREEN:#}");
}

pub fn warning(msg: impl Display) {
    let _ = writeln!(
        anstream::stderr().lock(),
        "{YELLOW}Warning:{YELLOW:#} {msg}"
    );
}

pub fn error(msg: impl Display) {
    let _ = writeln!(anstream::stderr().lock(), "{RED}Error:{RED:#} {msg}");
}
