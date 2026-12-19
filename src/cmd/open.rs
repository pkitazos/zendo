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

fn build_line(cmd: &Command) -> String {
    let words: Vec<_> = std::iter::once(cmd.get_program())
        .chain(cmd.get_args())
        .map(|s| s.to_string_lossy())
        .collect();

    shlex::try_join(words.iter().map(|w| w.as_ref())).unwrap_or_else(|_| words.join(" "))
}

fn handle_err(e: std::io::Error, cmd: &Command) -> Error {
    match e.kind() {
        io::ErrorKind::NotFound => Error::CommandNotFound(cmd.get_program().to_owned()),
        _ => Error::LaunchFailed(e.to_string()),
    }
}

impl Action {
    fn dry_run(&self, p: &Profile) {
        match self {
            Action::Spawn(cmd) => eprintln!("would start: {}", build_line(cmd)),
            Action::Handover(cmd) => eprintln!("would hand over and wait: {}", build_line(cmd)),
            #[cfg(target_os = "macos")]
            Action::Focus(pid) => eprintln!("would focus {} (pid {pid})", p.name),
        }
    }

    fn run(&mut self, p: &Profile) -> Result<()> {
        match self {
            Action::Spawn(cmd) => {
                cmd.stderr(Stdio::null())
                    .spawn()
                    .map_err(|e| handle_err(e, cmd))?;

                Ok(())
            }

            Action::Handover(cmd) => {
                let outcome = launch::handover(cmd, TIMEOUT).map_err(|e| handle_err(e, cmd))?;

                outcome.map_err(|reason| Error::HandoverFailed {
                    profile: p.name.clone(),
                    reason,
                })
            }

            #[cfg(target_os = "macos")]
            Action::Focus(pid) => {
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

fn sort_out_profile(profile_name: Option<String>, z: &Install) -> Result<Profile> {
    let (mut ps, idx) = profiles::load(&z.profiles_dir)?;

    match (profile_name, idx) {
        (Some(name), _) => profiles::find(&name, ps),
        (None, Some(i)) => Ok(ps.swap_remove(i)),
        (None, None) => Err(Error::NoProfile),
    }
}

fn build_cmd(z: &Install, p: &Profile, urls: &[Url]) -> Command {
    let mut cmd = launch::build_argv(&z.cmd, p, urls);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .process_group(0);
    cmd
}

fn classify_action(z: &Install, p: &Profile, urls: &[Url]) -> Result<Action> {
    let action = match (running::pid(&p.path)?, urls.is_empty()) {
        (None, _) => Action::Spawn(build_cmd(z, p, urls)),
        #[cfg(target_os = "macos")]
        (Some(pid), true) => Action::Focus(pid),
        (Some(_), _) => Action::Handover(build_cmd(z, p, urls)),
    };

    Ok(action)
}

pub fn run(
    z: &Install,
    profile_name: Option<String>,
    urls: &[Url],
    dry_run: bool,
    verbose: bool,
) -> Result<()> {
    let p = sort_out_profile(profile_name, z)?;

    let mut action = classify_action(z, &p, urls)?;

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
