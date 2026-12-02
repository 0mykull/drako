//! Static file templates and the helpers used to fill them in.

use std::borrow::Cow;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::LicenseKind;

pub const TS_INDEX: &str = "console.log(\"Hello, drako!\");\n";

pub fn readme() -> &'static str {
    include_str!("../templates/README.md")
}

pub fn dockerfile() -> &'static str {
    include_str!("../templates/Dockerfile")
}

pub fn tsconfig() -> &'static str {
    include_str!("../templates/tsconfig.json")
}

pub fn pyproject(name: &str) -> String {
    include_str!("../templates/pyproject.toml").replace("{name}", name)
}

pub fn license(kind: LicenseKind) -> Cow<'static, str> {
    let template = match kind {
        LicenseKind::Mit => include_str!("../templates/LICENSE-MIT.txt"),
        LicenseKind::Bsd3 => include_str!("../templates/LICENSE-BSD3.txt"),
        LicenseKind::Apache => {
            return Cow::Borrowed(include_str!("../templates/LICENSE-APACHE.txt"));
        }
        LicenseKind::Gpl3 => return Cow::Borrowed(include_str!("../templates/LICENSE-GPL3.txt")),
    };
    let name = git_user_name().unwrap_or_else(|| "[YOUR NAME]".to_string());
    Cow::Owned(
        template
            .replace("{year}", &current_year().to_string())
            .replace("{name}", &name),
    )
}

/// Turns a directory name into a valid Python distribution name.
pub fn python_name(dir_name: &str) -> String {
    let name: String = dir_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let name = name.trim_matches('-');
    if name.is_empty() {
        "project".to_string()
    } else {
        name.to_string()
    }
}

fn current_year() -> i64 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    year_from_unix(secs)
}

/// Civil year (UTC) for a Unix timestamp (Howard Hinnant's `civil_from_days`).
fn year_from_unix(secs: i64) -> i64 {
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + i64::from(month <= 2)
}

fn git_user_name() -> Option<String> {
    let out = Command::new("git")
        .args(["config", "user.name"])
        .output()
        .ok()?;
    let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !name.is_empty()).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_boundaries() {
        assert_eq!(year_from_unix(0), 1970);
        assert_eq!(year_from_unix(1_767_225_599), 2025);
        assert_eq!(year_from_unix(1_767_225_600), 2026);
        assert_eq!(year_from_unix(951_782_400), 2000); // 2000-02-29
        assert_eq!(year_from_unix(-1), 1969);
    }

    #[test]
    fn current_year_is_plausible() {
        assert!(current_year() >= 2025);
    }

    #[test]
    fn python_names_are_sanitised() {
        assert_eq!(python_name("My App_v2"), "my-app-v2");
        assert_eq!(python_name("---"), "project");
    }

    #[test]
    fn licenses_have_expected_headers() {
        assert!(license(LicenseKind::Mit).starts_with("MIT License"));
        assert!(license(LicenseKind::Bsd3).contains("BSD 3-Clause"));
        assert!(license(LicenseKind::Apache).contains("Apache License"));
        assert!(license(LicenseKind::Gpl3).contains("GNU GENERAL PUBLIC LICENSE"));
        assert!(!license(LicenseKind::Mit).contains("{year}"));
    }

    #[test]
    fn pyproject_uses_name() {
        assert!(pyproject("demo").contains("name = \"demo\""));
    }
}
