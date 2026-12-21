use crate::{NAME, launch};
use std::{ffi::OsString, io, path::PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no profiles listed in {0}")]
    EmptyIni(PathBuf),

    #[error("unknown profile '{name}'. Available: {}", available.join(", "))]
    UnknownProfile {
        name: String,
        available: Vec<String>,
    },

    #[error(
        "no profile given and profiles.ini marks none as default. Pass one with -p <NAME> (see {NAME} list)"
    )]
    NoProfile,

    #[error("invalid ZEN_CMD: {0}")]
    InvalidZenCmd(String),

    #[error("{missing} is not set: ZEN_CMD and ZEN_PROFILES_DIR must be set together")]
    PartialOverride { missing: &'static str },

    #[error("Zen command {0:?} not found")]
    CommandNotFound(OsString),

    #[error("no Zen install found. Set ZEN_CMD and ZEN_PROFILES_DIR to point {NAME} at one")]
    NoInstallFound,

    #[cfg(target_os = "macos")]
    #[error("profile '{profile}' is running (pid {pid}) but could not be focused")]
    FocusFailed { profile: String, pid: libc::pid_t },

    #[error("profiles.ini not found at {0}")]
    IniNotFound(PathBuf),

    #[error(
        "found Zen ({found}) but no profiles.ini. Run Zen once to create it, or set ZEN_CMD and ZEN_PROFILES_DIR"
    )]
    NeverRun { found: String },

    #[error("malformed profiles.ini: {0}")]
    MalformedIni(String),

    #[error("profile '{profile}' is running but handover failed: {reason}")]
    HandoverFailed {
        profile: String,
        reason: launch::Failure,
    },

    #[error("failed to launch Zen: {0}")]
    LaunchFailed(String),

    #[error("could not determine the user data directory")]
    NoDataDir,

    #[error("{}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },

    #[error("could not write to stdout: {0}")]
    Stdout(io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::MalformedIni(_)
            | Error::Io { .. }
            | Error::Stdout(_)
            | Error::Json(_)
            | Error::NoDataDir
            | Error::LaunchFailed(_) => 1,

            Error::UnknownProfile { .. }
            | Error::EmptyIni(_)
            | Error::NoProfile
            | Error::InvalidZenCmd(_)
            | Error::PartialOverride { .. } => 2,

            Error::CommandNotFound(_)
            | Error::NoInstallFound
            | Error::IniNotFound(_)
            | Error::NeverRun { .. } => 3,

            Error::HandoverFailed { .. } => 4,

            #[cfg(target_os = "macos")]
            Error::FocusFailed { .. } => 4,
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
