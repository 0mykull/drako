use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::CommandFactory;

use crate::cli::Cli;
use crate::error::{Error, Result};
use crate::messages::{error, warning};
use crate::ops::{self, Options, Step};
use crate::shell;

pub fn run(cli: &Cli) -> ExitCode {
    if let Some(code) = print_and_exit(cli) {
        return code;
    }

    let opts = Options {
        verbose: cli.verbose,
        dry_run: cli.dry_run,
    };
    let steps = cli.steps();
    let mut ok = true;

    let mode = cli.mode.as_deref().and_then(|raw| {
        let parsed = ops::parse_mode(raw);
        if parsed.is_none() {
            error(Error::InvalidMode(raw.to_string()));
        }
        parsed
    });

    if cli.cd && !cli.dry_run && env::var_os("DRAKO_SHELL_INTEGRATION").is_none() {
        warning(
            "--cd has no effect without shell integration: eval \"$(drako --init-shell bash)\"",
        );
    }

    for dir in &cli.dirs {
        if let Err(e) = setup(dir, mode, &steps, opts) {
            error(e);
            ok = false;
        }
    }

    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Creates one directory and applies permissions and steps. Setup errors are
/// reported per step so one failure does not prevent the remaining steps.
fn setup(dir: &Path, mode: Option<u32>, steps: &[Step], opts: Options) -> Result<()> {
    ops::create_directory(dir, opts)?;
    let mut first_error = None;
    let mut record = |result: Result<()>| {
        if let Err(e) = result {
            if first_error.is_some() {
                error(e);
            } else {
                first_error = Some(e);
            }
        }
    };
    if let Some(mode) = mode {
        record(ops::set_permissions(dir, mode, opts));
    }
    for step in steps {
        record(step.run(dir, opts));
    }
    first_error.map_or(Ok(()), Err)
}

/// Handles the flags that only print something (completions, man page, shell
/// wrapper). Returns `None` when drako should go on to create directories.
fn print_and_exit(cli: &Cli) -> Option<ExitCode> {
    let mut stdout = io::stdout().lock();
    let result = if let Some(shell) = cli.completions {
        clap_complete::generate(shell, &mut Cli::command(), "drako", &mut stdout);
        Ok(())
    } else if cli.man {
        clap_mangen::Man::new(Cli::command()).render(&mut stdout)
    } else {
        let shell = cli.init_shell?;
        stdout.write_all(shell::init_script(shell).as_bytes())
    };
    Some(match result {
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => {
            error(e);
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    })
}
