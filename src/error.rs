use std::io;
use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Path exists and is not a directory: {}", .0.display())]
    NotADirectory(PathBuf),

    /// `fs_err` already puts the operation and path in the message.
    #[error(transparent)]
    Io(#[from] io::Error),

    #[error("Could not run `{command}` in {}: {}", dir.display(), spawn_reason(source, command))]
    Spawn {
        command: String,
        dir: PathBuf,
        source: io::Error,
    },

    #[error("`{command}` failed in {}\n{stderr}", dir.display())]
    CommandFailed {
        command: String,
        dir: PathBuf,
        stderr: String,
    },

    #[error("Invalid permission format -{0}")]
    InvalidMode(String),
}

fn spawn_reason(source: &io::Error, command: &str) -> String {
    if source.kind() == io::ErrorKind::NotFound {
        let program = command.split(' ').next().unwrap_or(command);
        format!("`{program}` was not found in PATH")
    } else {
        source.to_string()
    }
}

pub type Result<T> = std::result::Result<T, Error>;
