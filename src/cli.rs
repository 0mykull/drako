//! Command-line definition and argument normalisation.
//!
//! drako keeps a few historical spellings that clap cannot express directly
//! (`-755` permissions, the multi-letter `-go`/`-do` shorts, `--mit`) and is
//! lenient about unknown flags. [`normalize_args`] rewrites those into
//! canonical clap arguments before parsing.

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::PathBuf;

use clap::{CommandFactory, Parser, ValueEnum};
use clap_complete::Shell;

use crate::ops::Step;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum LicenseKind {
    Mit,
    Apache,
    Gpl3,
    Bsd3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum InitShell {
    Bash,
    Zsh,
    Fish,
}

#[derive(Debug, Parser)]
#[command(
    name = "drako",
    version,
    about = "A better mkdir command with project setup automation.",
    arg_required_else_help = true
)]
pub struct Cli {
    /// Directories to create
    #[arg(value_name = "DIR", required_unless_present_any = ["completions", "init_shell", "man"])]
    pub dirs: Vec<PathBuf>,

    /// Initialize a Git repository
    #[arg(short, long)]
    pub git: bool,
    /// Generate a template README.md
    #[arg(short, long)]
    pub readme: bool,
    /// Generate a LICENSE file (mit, apache, gpl3, bsd3); `-l` alone means mit
    #[arg(
        short,
        long,
        value_enum,
        value_name = "TYPE",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "mit",
        overrides_with = "license"
    )]
    pub license: Option<LicenseKind>,
    /// Generate a template Dockerfile (short: -do)
    #[arg(long)]
    pub docker: bool,
    /// Initialize a Go module (short: -go)
    #[arg(long)]
    pub go: bool,
    /// Initialize a Rust Cargo project
    #[arg(short, long)]
    pub cargo: bool,
    /// Initialize an npm project
    #[arg(short, long)]
    pub npm: bool,
    /// Initialize a Bun project
    #[arg(short, long)]
    pub bun: bool,
    /// Initialize a Yarn project
    #[arg(short, long)]
    pub yarn: bool,
    /// Initialize a pnpm project
    #[arg(short, long)]
    pub pnpm: bool,
    /// Initialize a Deno project
    #[arg(short, long)]
    pub deno: bool,
    /// Scaffold a Python project (pyproject.toml and .venv)
    #[arg(short = 'P', long)]
    pub python: bool,
    /// Scaffold a TypeScript project (npm init, tsconfig.json, src/index.ts)
    #[arg(short = 't', long)]
    pub typescript: bool,

    /// Show detailed output
    #[arg(short, long)]
    pub verbose: bool,
    /// Print what would be done without changing anything
    #[arg(long)]
    pub dry_run: bool,
    /// Change into the (first) directory; requires `--init-shell` integration
    #[arg(long)]
    pub cd: bool,

    /// Octal permissions, written as `-755`
    #[arg(long, hide = true, overrides_with = "mode")]
    pub mode: Option<String>,

    /// Print shell completions and exit
    #[arg(long, value_name = "SHELL")]
    pub completions: Option<Shell>,
    /// Print a shell function enabling `--cd` and exit (eval it in your rc file)
    #[arg(long, value_name = "SHELL")]
    pub init_shell: Option<InitShell>,
    /// Print the man page (roff) and exit
    #[arg(long)]
    pub man: bool,
}

impl Cli {
    /// The setup steps requested on the command line, in execution order.
    pub fn steps(&self) -> Vec<Step> {
        let toggles = [
            (self.git, Step::Git),
            (self.cargo, Step::Cargo),
            (self.go, Step::Go),
            (self.npm, Step::Npm),
            (self.yarn, Step::Yarn),
            (self.pnpm, Step::Pnpm),
            (self.bun, Step::Bun),
            (self.deno, Step::Deno),
            (self.python, Step::Python),
            (self.typescript, Step::TypeScript),
            (self.readme, Step::Readme),
            (self.docker, Step::Docker),
        ];
        let mut steps: Vec<Step> = toggles
            .into_iter()
            .filter_map(|(on, step)| on.then_some(step))
            .collect();
        steps.extend(self.license.map(Step::License));
        steps
    }
}

struct KnownFlags {
    longs: HashSet<String>,
    shorts: HashSet<char>,
}

impl KnownFlags {
    fn from_command() -> Self {
        let cmd = Cli::command();
        let mut longs: HashSet<String> = ["help", "version"].map(String::from).into();
        let mut shorts: HashSet<char> = ['h', 'V'].into();
        for arg in cmd.get_arguments() {
            longs.extend(arg.get_long().map(String::from));
            shorts.extend(arg.get_short());
        }
        Self { longs, shorts }
    }

    fn accepts(&self, arg: &str) -> bool {
        arg.strip_prefix("--").map_or_else(
            || arg[1..].chars().all(|c| self.shorts.contains(&c)),
            |long| self.longs.contains(long.split('=').next().unwrap_or(long)),
        )
    }
}

/// Rewrites legacy spellings into clap syntax and separates out unknown flags.
///
/// Returns the arguments to hand to clap, plus the flags that were dropped
/// because they are not recognised.
pub fn normalize_args<I>(args: I) -> (Vec<OsString>, Vec<String>)
where
    I: IntoIterator<Item = OsString>,
{
    let known = KnownFlags::from_command();
    let mut args = args.into_iter();
    let mut out: Vec<OsString> = args.next().into_iter().collect();
    let mut unknown = Vec::new();
    let mut options_ended = false;

    for arg in args {
        let Some(s) = arg.to_str() else {
            out.push(arg);
            continue;
        };
        if options_ended || !s.starts_with('-') {
            out.push(arg);
            continue;
        }
        match s {
            "--" => {
                options_ended = true;
                out.push(arg);
            }
            "-" => unknown.push(s.to_string()),
            "-go" => out.push("--go".into()),
            "-do" => out.push("--docker".into()),
            "--mit" => out.push("--license=mit".into()),
            _ if s[1..].bytes().all(|b| b.is_ascii_digit()) => {
                out.push("--mode".into());
                out.push(s[1..].into());
            }
            _ if known.accepts(s) => out.push(arg),
            _ => unknown.push(s.to_string()),
        }
    }
    (out, unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(args: &[&str]) -> (Vec<String>, Vec<String>) {
        let (out, unknown) = normalize_args(args.iter().map(OsString::from));
        let out = out.into_iter().map(|a| a.into_string().unwrap()).collect();
        (out, unknown)
    }

    #[test]
    fn rewrites_permissions_and_legacy_shorts() {
        let (out, unknown) = normalize(&["drako", "d", "-755", "-go", "-do", "--mit"]);
        assert_eq!(
            out,
            [
                "drako",
                "d",
                "--mode",
                "755",
                "--go",
                "--docker",
                "--license=mit"
            ]
        );
        assert!(unknown.is_empty(), "{unknown:?}");
    }

    #[test]
    fn drops_unknown_flags() {
        let (out, unknown) = normalize(&["drako", "d", "--nope", "-xz", "-"]);
        assert_eq!(out, ["drako", "d"]);
        assert_eq!(unknown, ["--nope", "-xz", "-"]);
    }

    #[test]
    fn keeps_combined_shorts_and_long_values() {
        let (out, unknown) = normalize(&["drako", "d", "-gr", "--license=apache"]);
        assert_eq!(out, ["drako", "d", "-gr", "--license=apache"]);
        assert!(unknown.is_empty(), "{unknown:?}");
    }

    #[test]
    fn double_dash_ends_option_parsing() {
        let (out, unknown) = normalize(&["drako", "--", "-weird", "-755"]);
        assert_eq!(out, ["drako", "--", "-weird", "-755"]);
        assert!(unknown.is_empty(), "{unknown:?}");
    }

    #[test]
    fn parses_into_cli() {
        let (args, _) = normalize(&["drako", "a", "b", "-g", "-l", "--dry-run", "-700"]);
        let cli = Cli::try_parse_from(args).unwrap();
        assert_eq!(cli.dirs.len(), 2);
        assert!(cli.git && cli.dry_run);
        assert_eq!(cli.license, Some(LicenseKind::Mit));
        assert_eq!(cli.mode.as_deref(), Some("700"));
    }
}
