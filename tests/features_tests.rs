use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;
use tempfile::tempdir;

fn drako(args: &[&str]) -> Output {
    cargo_bin_cmd!("drako")
        .args(args)
        .env_remove("NO_COLOR")
        .output()
        .unwrap()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn has(tool: &str) -> bool {
    Command::new(tool).arg("--version").output().is_ok()
}

fn path_str(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn dry_run_creates_nothing_and_describes_actions() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("proj");
    let out = drako(&[path_str(&dir), "--git", "-r", "-l", "--dry-run", "-755"]);
    assert!(out.status.success());
    assert!(!dir.exists());
    let text = stdout(&out);
    assert!(text.contains("Would create directory"), "{text}");
    assert!(text.contains("Would run: git init"), "{text}");
    assert!(text.contains("README.md"), "{text}");
    assert!(text.contains("LICENSE"), "{text}");
    assert!(text.contains("permissions 755"), "{text}");
}

#[test]
fn license_types() {
    for (arg, needle) in [
        ("--license=mit", "MIT License"),
        ("--license=apache", "Apache License"),
        ("--license=gpl3", "GNU GENERAL PUBLIC LICENSE"),
        ("--license=bsd3", "BSD 3-Clause"),
        ("--mit", "MIT License"),
        ("-l", "MIT License"),
    ] {
        let tmp = tempdir().unwrap();
        let dir = tmp.path().join("p");
        assert!(drako(&[path_str(&dir), arg]).status.success(), "{arg}");
        let text = fs::read_to_string(dir.join("LICENSE")).unwrap();
        assert!(text.contains(needle), "{arg}");
        assert!(!text.contains("{year}"), "{arg}");
    }
}

#[test]
fn license_before_directory_is_not_swallowed() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("p");
    assert!(drako(&["-l", path_str(&dir)]).status.success());
    assert!(dir.join("LICENSE").exists());
}

#[test]
fn invalid_license_type_is_rejected() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("p");
    let out = drako(&[path_str(&dir), "--license=nope"]);
    assert!(!out.status.success());
    assert!(!dir.exists());
}

#[test]
fn existing_files_are_not_overwritten() {
    let tmp = tempdir().unwrap();
    fs::write(tmp.path().join("README.md"), "mine").unwrap();
    let out = drako(&[path_str(tmp.path()), "--readme"]);
    assert!(out.status.success());
    assert_eq!(
        fs::read_to_string(tmp.path().join("README.md")).unwrap(),
        "mine"
    );
    assert!(stderr(&out).contains("already exists"));
}

#[test]
fn combined_short_flags() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("p");
    assert!(drako(&[path_str(&dir), "-rl"]).status.success());
    assert!(dir.join("README.md").exists());
    assert!(dir.join("LICENSE").exists());
}

#[test]
fn python_scaffold_writes_pyproject() {
    if !has("python3") {
        return;
    }
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("My Proj");
    // venv creation can fail on systems without the venv module; the
    // pyproject.toml is written first either way.
    let out = drako(&[path_str(&dir), "--python"]);
    let text = fs::read_to_string(dir.join("pyproject.toml")).unwrap();
    assert!(text.contains("name = \"my-proj\""));
    if out.status.success() {
        assert!(dir.join(".venv").is_dir());
    }
}

#[test]
fn typescript_scaffold_dry_run() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("ts");
    let out = drako(&[path_str(&dir), "--typescript", "--dry-run"]);
    let text = stdout(&out);
    assert!(text.contains("npm init -y"), "{text}");
    assert!(text.contains("tsconfig.json"), "{text}");
    assert!(text.contains("index.ts"), "{text}");
}

#[test]
fn failing_command_sets_exit_code() {
    if has("git") {
        return;
    }
    let tmp = tempdir().unwrap();
    let out = drako(&[path_str(&tmp.path().join("p")), "--git"]);
    assert!(!out.status.success());
}

#[test]
fn init_shell_scripts() {
    for shell in ["bash", "zsh", "fish"] {
        let out = drako(&["--init-shell", shell]);
        assert!(out.status.success());
        assert!(stdout(&out).contains("--cd"), "{shell}");
    }
}

#[test]
fn completions_are_generated() {
    let out = drako(&["--completions", "bash"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("drako"));
}

#[test]
fn cd_without_integration_warns() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("p");
    let out = drako(&[path_str(&dir), "--cd"]);
    assert!(out.status.success());
    assert!(stderr(&out).contains("shell integration"));
}

#[test]
fn output_is_plain_when_not_a_terminal() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("p");
    let out = drako(&[path_str(&dir), "-v", "--bogus"]);
    assert!(!stdout(&out).contains('\x1b'));
    assert!(!stderr(&out).contains('\x1b'));
}

#[test]
fn version_flag() {
    let out = drako(&["--version"]);
    assert!(stdout(&out).starts_with("drako "));
}

#[test]
fn path_that_is_a_file_fails() {
    let tmp = tempdir().unwrap();
    let file = tmp.path().join("f");
    fs::write(&file, "x").unwrap();
    let out = drako(&[path_str(&file)]);
    assert!(!out.status.success());
}

#[test]
fn man_page_is_generated() {
    cargo_bin_cmd!("drako")
        .arg("--man")
        .assert()
        .success()
        .stdout(predicate::str::contains(".TH drako"));
}

#[test]
fn missing_arguments_print_usage() {
    cargo_bin_cmd!("drako")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Usage:"));
}

#[test]
fn missing_tool_is_reported_clearly() {
    let tmp = tempdir().unwrap();
    cargo_bin_cmd!("drako")
        .arg(tmp.path().join("p"))
        .arg("--git")
        .env("PATH", "")
        .assert()
        .failure()
        .stderr(predicate::str::contains("`git` was not found in PATH"));
}
