//! Filesystem and subprocess operations. Every operation honours `--dry-run`
//! and `--verbose` and returns a typed [`Error`] for the caller to report.

use std::borrow::Cow;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use fs_err::{self as fs, OpenOptions};
use indicatif::{ProgressBar, ProgressStyle};

use crate::cli::LicenseKind;
use crate::error::{Error, Result};
use crate::messages::{info, warning};
use crate::templates;

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    pub verbose: bool,
    pub dry_run: bool,
}

/// A project setup action applied to a directory, in execution order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Git,
    Cargo,
    Go,
    Npm,
    Yarn,
    Pnpm,
    Bun,
    Deno,
    Python,
    TypeScript,
    Readme,
    Docker,
    License(LicenseKind),
}

impl Step {
    /// Applies this step to `dir`.
    ///
    /// # Errors
    /// Returns an error if a file cannot be written or a tool fails or is missing.
    pub fn run(self, dir: &Path, opts: Options) -> Result<()> {
        match self {
            Self::Git => run_command(dir, "git", &["init"], opts),
            Self::Cargo => run_command(dir, "cargo", &["init"], opts),
            Self::Go => {
                let module = project_name(dir);
                run_command(dir, "go", &["mod", "init", &module], opts)
            }
            Self::Npm => run_command(dir, "npm", &["init", "-y"], opts),
            Self::Yarn => run_command(dir, "yarn", &["init", "-y"], opts),
            Self::Pnpm => run_command(dir, "pnpm", &["init"], opts),
            Self::Bun => run_command(dir, "bun", &["init", "-y"], opts),
            Self::Deno => run_command(dir, "deno", &["init"], opts),
            Self::Python => {
                let name = templates::python_name(&project_name(dir));
                write_file(
                    dir,
                    "pyproject.toml",
                    || Cow::Owned(templates::pyproject(&name)),
                    opts,
                )?;
                run_command(dir, "python3", &["-m", "venv", ".venv"], opts)
            }
            Self::TypeScript => {
                run_command(dir, "npm", &["init", "-y"], opts)?;
                write_file(
                    dir,
                    "tsconfig.json",
                    || Cow::Borrowed(templates::tsconfig()),
                    opts,
                )?;
                write_file(
                    dir,
                    "src/index.ts",
                    || Cow::Borrowed(templates::TS_INDEX),
                    opts,
                )
            }
            Self::Readme => write_file(
                dir,
                "README.md",
                || Cow::Borrowed(templates::readme()),
                opts,
            ),
            Self::Docker => write_file(
                dir,
                "Dockerfile",
                || Cow::Borrowed(templates::dockerfile()),
                opts,
            ),
            Self::License(kind) => write_file(dir, "LICENSE", || templates::license(kind), opts),
        }
    }
}

/// Creates `dir` (and parents). An existing directory is not an error.
///
/// # Errors
/// Fails if the path is an existing non-directory or cannot be created.
pub fn create_directory(dir: &Path, opts: Options) -> Result<()> {
    if dir.is_dir() {
        if opts.verbose {
            info(format!("Directory already exists: {}", dir.display()));
        } else {
            warning(format!("Directory already exists {}", dir.display()));
        }
        return Ok(());
    }
    if dir.exists() {
        return Err(Error::NotADirectory(dir.to_path_buf()));
    }
    if opts.dry_run {
        info(format!(
            "[dry-run] Would create directory {}",
            dir.display()
        ));
        return Ok(());
    }
    if opts.verbose {
        info(format!("Creating directory {}", dir.display()));
    }
    fs::create_dir_all(dir)?;
    if opts.verbose {
        let full = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        info(format!("Created directory {}", full.display()));
    }
    Ok(())
}

/// Parses an octal mode of at most three digits (e.g. `"755"`).
pub fn parse_mode(s: &str) -> Option<u32> {
    if s.is_empty() || s.len() > 3 || !s.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
        return None;
    }
    u32::from_str_radix(s, 8).ok()
}

/// Sets the permission bits of `dir` (Unix only; a no-op warning elsewhere).
///
/// # Errors
/// Fails if the permissions cannot be changed.
#[cfg(unix)]
pub fn set_permissions(dir: &Path, mode: u32, opts: Options) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    if opts.dry_run {
        info(format!(
            "[dry-run] Would set permissions {mode:o} on {}",
            dir.display()
        ));
        return Ok(());
    }
    fs::set_permissions(dir, std::fs::Permissions::from_mode(mode))?;
    if opts.verbose {
        info(format!("Set permissions {mode:o} on {}", dir.display()));
    }
    Ok(())
}

#[cfg(not(unix))]
pub fn set_permissions(_dir: &Path, _mode: u32, _opts: Options) -> Result<()> {
    warning("Setting permissions is only supported on Unix; ignoring");
    Ok(())
}

/// Writes `relative` inside `dir` without overwriting an existing file.
/// An already existing file is a warning, not a failure.
fn write_file(
    dir: &Path,
    relative: &str,
    content: impl FnOnce() -> Cow<'static, str>,
    opts: Options,
) -> Result<()> {
    let path = dir.join(relative);
    if opts.dry_run {
        info(format!("[dry-run] Would create {}", path.display()));
        return Ok(());
    }
    match create_new(&path, &content()) {
        Ok(()) => {
            if opts.verbose {
                info(format!("Created {relative} in {}", dir.display()));
            }
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            warning(format!("{relative} already exists in {}", dir.display()));
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}

fn create_new(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(content.as_bytes())
}

fn run_command(dir: &Path, program: &str, args: &[&str], opts: Options) -> Result<()> {
    let command = format!("{program} {}", args.join(" "));
    if opts.dry_run {
        info(format!(
            "[dry-run] Would run: {command} in {}",
            dir.display()
        ));
        return Ok(());
    }

    let spinner = (!opts.verbose).then(|| spinner(&command));
    let result = Command::new(program).args(args).current_dir(dir).output();
    if let Some(spinner) = spinner {
        spinner.finish_and_clear();
    }

    let output = result.map_err(|source| Error::Spawn {
        command: command.clone(),
        dir: dir.to_path_buf(),
        source,
    })?;
    if !output.status.success() {
        return Err(Error::CommandFailed {
            command,
            dir: dir.to_path_buf(),
            stderr: String::from_utf8_lossy(&output.stderr)
                .trim_end()
                .to_string(),
        });
    }
    if opts.verbose {
        info(format!("Ran: {command} in {}", dir.display()));
    }
    Ok(())
}

/// A stderr spinner; indicatif hides it automatically when stderr is not a terminal.
fn spinner(command: &str) -> ProgressBar {
    let bar = ProgressBar::new_spinner();
    bar.set_style(ProgressStyle::with_template("{spinner:.green} {msg}").unwrap());
    bar.set_message(format!("Running {command}"));
    bar.enable_steady_tick(Duration::from_millis(80));
    bar
}

/// The directory's own name, resolving `.` and `..` where possible.
fn project_name(dir: &Path) -> String {
    let resolved = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    resolved
        .file_name()
        .map_or_else(|| "project".into(), |n| n.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_modes() {
        assert_eq!(parse_mode("755"), Some(0o755));
        assert_eq!(parse_mode("0"), Some(0));
        assert_eq!(parse_mode("700"), Some(0o700));
    }

    #[test]
    fn rejects_invalid_modes() {
        for bad in ["", "9", "1234", "-1", "78", "abc"] {
            assert_eq!(parse_mode(bad), None, "{bad}");
        }
    }

    #[test]
    fn write_file_never_overwrites() {
        let tmp = tempfile::tempdir().unwrap();
        let opts = Options::default();
        write_file(tmp.path(), "a/b.txt", || "one".into(), opts).unwrap();
        write_file(tmp.path(), "a/b.txt", || "two".into(), opts).unwrap();
        let text = fs::read_to_string(tmp.path().join("a/b.txt")).unwrap();
        assert_eq!(text, "one");
    }

    #[test]
    fn dry_run_touches_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("x");
        let opts = Options {
            dry_run: true,
            verbose: false,
        };
        create_directory(&dir, opts).unwrap();
        Step::Readme.run(&dir, opts).unwrap();
        Step::Git.run(&dir, opts).unwrap();
        assert!(!dir.exists());
    }

    #[test]
    fn missing_program_is_reported_clearly() {
        let tmp = tempfile::tempdir().unwrap();
        let err =
            run_command(tmp.path(), "drako-no-such-tool", &[], Options::default()).unwrap_err();
        assert!(err.to_string().contains("not found in PATH"), "{err}");
    }

    #[test]
    fn existing_file_as_directory_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("f");
        fs::write(&file, "x").unwrap();
        let err = create_directory(&file, Options::default()).unwrap_err();
        assert!(matches!(err, Error::NotADirectory(_)));
    }

    #[test]
    fn license_step_writes_file() {
        let tmp = tempfile::tempdir().unwrap();
        Step::License(LicenseKind::Apache)
            .run(tmp.path(), Options::default())
            .unwrap();
        let text = fs::read_to_string(tmp.path().join("LICENSE")).unwrap();
        assert!(text.contains("Apache License"));
    }
}
