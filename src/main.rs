use std::env;
use std::process::ExitCode;

use clap::Parser;
use drako::{app, cli, messages};

fn main() -> ExitCode {
    let (args, unknown) = cli::normalize_args(env::args_os());
    for flag in &unknown {
        messages::warning(format!("Unknown flag: {flag}"));
    }
    app::run(&cli::Cli::parse_from(args))
}
