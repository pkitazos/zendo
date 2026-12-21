use std::{
    io,
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    time::Duration,
};

#[cfg(target_os = "macos")]
use crate::focus;
use crate::{
    error::{Error, Result},
    launch::{self},
    platform::Install,
    profiles::{self, Profile},
    running,
    url::Url,
};

const TIMEOUT: Duration = Duration::from_secs(5);

enum Action {
    Spawn(Command),
    Handover(Command),
    #[cfg(target_os = "macos")]
    Focus(libc::pid_t),
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Action::Spawn(_) | Action::Handover(_) => write!(f, "Opening"),
            #[cfg(target_os = "macos")]
            Action::Focus(_) => write!(f, "Focusing"),
        }
    }
}

fn format_cmd(cmd: &Command) -> String {
    let words: Vec<_> = std::iter::once(cmd.get_program())
        .chain(cmd.get_args())
        .map(|s| s.to_string_lossy())
        .collect();

    shlex::try_join(words.iter().map(|w| w.as_ref())).unwrap_or_else(|_| words.join(" "))
}

fn to_launch_err(e: std::io::Error, cmd: &Command) -> Error {
    match e.kind() {
        io::ErrorKind::NotFound => Error::CommandNotFound(cmd.get_program().to_owned()),
        _ => Error::LaunchFailed(e.to_string()),
    }
}

impl Action {
    fn choose(z: &Install, p: &Profile, urls: &[Url]) -> Result<Self> {
        let action = match (running::pid(&p.path)?, urls.is_empty()) {
            (None, _) => Self::Spawn(detached_cmd(z, p, urls)),
            #[cfg(target_os = "macos")]
            (Some(pid), true) => Self::Focus(pid),
            (Some(_), _) => Self::Handover(detached_cmd(z, p, urls)),
        };

        Ok(action)
    }

    #[cfg_attr(not(target_os = "macos"), expect(unused_variables))]
    fn dry_run(&self, p: &Profile) {
        match self {
            Self::Spawn(cmd) => eprintln!("would start: {}", format_cmd(cmd)),
            Self::Handover(cmd) => eprintln!("would hand over and wait: {}", format_cmd(cmd)),
            #[cfg(target_os = "macos")]
            Self::Focus(pid) => eprintln!("would focus {} (pid {pid})", p.name),
        }
    }

    fn run(&mut self, p: &Profile) -> Result<()> {
        match self {
            Self::Spawn(cmd) => {
                cmd.stderr(Stdio::null())
                    .spawn()
                    .map_err(|e| to_launch_err(e, cmd))?;

                Ok(())
            }

            Self::Handover(cmd) => {
                let outcome = launch::handover(cmd, TIMEOUT).map_err(|e| to_launch_err(e, cmd))?;

                outcome.map_err(|reason| Error::HandoverFailed {
                    profile: p.name.clone(),
                    reason,
                })
            }

            #[cfg(target_os = "macos")]
            Self::Focus(pid) => {
                if !focus::activate(*pid) {
                    return Err(Error::FocusFailed {
                        profile: p.name.clone(),
                        pid: *pid,
                    });
                }

                Ok(())
            }
        }
    }
}

fn resolve_profile(z: &Install, name: Option<&str>) -> Result<Profile> {
    let (mut ps, idx) = profiles::load(&z.profiles_dir)?;

    if ps.is_empty() {
        return Err(Error::EmptyIni(z.profiles_dir.join("profiles.ini")));
    }

    match (name, idx) {
        (Some(name), _) => profiles::find(name, ps),
        (None, Some(i)) => Ok(ps.swap_remove(i)),
        (None, None) => Err(Error::NoProfile),
    }
}

fn detached_cmd(z: &Install, p: &Profile, urls: &[Url]) -> Command {
    let mut cmd = launch::build_argv(&z.cmd, p, urls);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .process_group(0);
    cmd
}

pub fn run(
    z: &Install,
    profile_name: Option<&str>,
    urls: &[Url],
    dry_run: bool,
    verbose: bool,
) -> Result<()> {
    let p = resolve_profile(z, profile_name)?;

    let mut action = Action::choose(z, &p, urls)?;

    if dry_run {
        action.dry_run(&p);
        return Ok(());
    }

    action.run(&p)?;

    if verbose {
        match urls {
            [] => eprintln!("{action} {}", p.name),
            [url] => eprintln!("{action} {url} in {}", p.name),
            urls => eprintln!("{action} {} URLs in {}", urls.len(), p.name),
        }
    }

    Ok(())
}
