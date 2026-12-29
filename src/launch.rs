use std::io::{self, Read};
use std::process::{ExitStatus, Stdio};
use std::str::FromStr;
use std::time::{Duration, Instant};
use std::{ffi::OsString, process::Command};

use crate::error::Error;
use crate::profiles::Profile;
use crate::url::Url;

#[derive(Debug, Clone, PartialEq)]
pub struct ZenCmd {
    pub program: OsString,
    pub args: Vec<OsString>,
}

impl FromStr for ZenCmd {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match shlex::split(s).as_deref() {
            Some([]) => Err(Error::InvalidZenCmd("empty command".into())),
            Some([program, args @ ..]) => Ok(ZenCmd {
                program: program.into(),
                args: args.iter().map(Into::into).collect(),
            }),
            None => Err(Error::InvalidZenCmd(format!(
                "unclosed quote or trailing backslash in: {s}"
            ))),
        }
    }
}

impl From<&ZenCmd> for Command {
    fn from(z: &ZenCmd) -> Self {
        let mut cmd = Command::new(&z.program);
        cmd.args(&z.args);
        cmd
    }
}

pub fn build_argv(zen: &ZenCmd, profile: &Profile, urls: &[Url]) -> Command {
    let mut cmd: Command = zen.into();
    cmd.arg("-P");
    cmd.arg(&profile.name);
    cmd.args(urls);
    cmd
}

#[derive(Debug)]
pub enum Failure {
    TimedOut(Duration),
    Exited {
        status: ExitStatus,
        stderr: Option<String>,
    },
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::TimedOut(t) => write!(f, "timed out after {}s", t.as_secs()),
            Failure::Exited {
                status,
                stderr: Some(line),
            } => write!(f, "{status}: {line}"),
            Failure::Exited {
                status,
                stderr: None,
            } => write!(f, "{status}"),
        }
    }
}

const POLL: Duration = Duration::from_millis(50);

pub fn handover(cmd: &mut Command, timeout: Duration) -> io::Result<Result<(), Failure>> {
    let mut child = cmd.stderr(Stdio::piped()).spawn()?;

    let start = Instant::now();

    let status = loop {
        match child.try_wait()? {
            Some(status) => break status,

            None if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(Err(Failure::TimedOut(timeout)));
            }

            None => std::thread::sleep(POLL),
        }
    };

    if status.success() {
        return Ok(Ok(()));
    }

    let stderr = child.stderr.take().and_then(|mut s| {
        let mut buf = Vec::new();
        let _ = s.read_to_end(&mut buf);

        let out = String::from_utf8_lossy(&buf);
        Some(out.trim().to_string()).filter(|s| !s.is_empty())
    });

    Ok(Err(Failure::Exited { status, stderr }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // a non-empty prefix, so the tests check it comes before `-P`
    fn zen_cmd() -> ZenCmd {
        ZenCmd {
            program: "flatpak".into(),
            args: vec!["run".into(), "app.zen_browser.zen".into()],
        }
    }

    #[test]
    fn build_argv_with_urls() {
        let profile = Profile {
            name: "P2".to_string(),
            path: PathBuf::from("/zen/Profiles/abcd1234.P2"),
        };
        let urls: Vec<Url> = vec![
            "https://a.com".parse().unwrap(),
            "https://b.com".parse().unwrap(),
        ];

        let cmd = build_argv(&zen_cmd(), &profile, &urls);

        assert_eq!(cmd.get_program(), "flatpak");
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(
            args,
            [
                "run",
                "app.zen_browser.zen",
                "-P",
                "P2",
                "https://a.com",
                "https://b.com",
            ]
        );
    }

    #[test]
    fn build_argv_without_urls() {
        let profile = Profile {
            name: "P2".to_string(),
            path: PathBuf::from("/zen/Profiles/abcd1234.P2"),
        };

        let cmd = build_argv(&zen_cmd(), &profile, &[]);

        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args, ["run", "app.zen_browser.zen", "-P", "P2"]);
    }

    #[test]
    fn build_argv_profile_name_with_spaces_is_one_arg() {
        let profile = Profile {
            name: "Default (release)".to_string(),
            path: PathBuf::from("/zen/Profiles/wxyz5678.Default (release)"),
        };

        let cmd = build_argv(&zen_cmd(), &profile, &[]);

        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args.last().unwrap(), &"Default (release)");
        assert_eq!(args.len(), 4);
    }

    // -- handover

    fn sh(script: &str) -> Command {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", script]);
        cmd
    }

    #[test]
    fn handover_exit_zero_succeeds() {
        let res = handover(&mut sh("exit 0"), Duration::from_secs(5)).unwrap();

        assert!(res.is_ok());
    }

    // a non-zero exit keeps the status and stderr
    #[test]
    fn handover_nonzero_exit_reports_status_and_stderr() {
        let res = handover(&mut sh("echo oops >&2; exit 1"), Duration::from_secs(5)).unwrap();

        match res {
            Err(Failure::Exited { status, stderr }) => {
                assert_eq!(status.code(), Some(1));
                assert_eq!(stderr.as_deref(), Some("oops"));
            }
            other => panic!("expected Failure::Exited, got {other:?}"),
        }
    }

    // `exec` so the kill reaches `sleep`
    #[test]
    fn handover_times_out() {
        let start = Instant::now();

        let res = handover(&mut sh("exec sleep 10"), Duration::from_millis(200)).unwrap();

        assert!(matches!(res, Err(Failure::TimedOut(_))));
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}
