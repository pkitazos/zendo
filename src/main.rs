use crate::{
    error::{Error, Result},
    launch::ZenCmd,
    url::Url,
};

use clap::{Parser, Subcommand};
use std::{
    io,
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{ExitCode, Stdio},
    time::Duration,
};

mod cmd;
mod error;
#[cfg(target_os = "macos")]
mod focus;
mod launch;
mod platform;
mod profiles;
mod running;
mod url;

const ZEN_CMD: &str = "ZEN_CMD";
const ZEN_PROFILES_DIR: &str = "ZEN_PROFILES_DIR";
const NAME: &str = env!("CARGO_PKG_NAME");

/// Opening and switching between Zen instances
#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(after_help = env_help())]
#[command(args_conflicts_with_subcommands = true)]
struct Args {
    /// Profile to open (default: the profile Zen marks as default)
    #[arg(
        short = 'p',
        long = "profile",
        visible_short_alias = 'P',
        value_name = "NAME"
    )]
    profile: Option<String>,

    /// URLs to open (optional)
    url: Vec<Url>,

    #[command(subcommand)]
    command: Option<Commands>,

    /// Print the actions and argv that would run, without running them
    #[arg(long)]
    dry_run: bool,

    /// Print diagnostics to stderr
    #[arg(short, long)]
    verbose: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Lists available profiles and marks the default and any that are running
    ///
    /// Output depends on where it goes:
    ///   terminal   names with their tags
    ///   piped      names only, one per line
    ///   --json     JSON, either way
    #[command(verbatim_doc_comment)]
    List {
        /// Print as JSON
        #[arg(long)]
        json: bool,
    },
}

fn env_help() -> String {
    let styles = clap::builder::Styles::default();
    let h = styles.get_header();
    let l = styles.get_literal();
    format!(
        "\
{h}Environment variables:{h:#}
  {l}{ZEN_CMD}{l:#}           Command that launches Zen, e.g. \"flatpak run app.zen_browser.zen\"
  {l}{ZEN_PROFILES_DIR}{l:#}  Directory containing Zen's profiles.ini

Set both to skip install detection; setting only one is an error."
    )
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{NAME}: {e}");
            ExitCode::from(e.exit_code())
        }
    }
}

fn get_zen_cmd() -> Result<Option<ZenCmd>> {
    std::env::var_os(ZEN_CMD)
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.to_str()
                .ok_or_else(|| Error::InvalidZenCmd("not valid UTF-8".into()))
                .and_then(ZenCmd::try_from)
        })
        .transpose()
}

fn get_profiles_dir() -> Option<PathBuf> {
    std::env::var_os(ZEN_PROFILES_DIR)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

const TIMEOUT: Duration = Duration::from_secs(5);

fn run() -> Result<()> {
    let args = Args::parse();

    let cmd = get_zen_cmd()?;
    let dir = get_profiles_dir();

    let z = platform::resolve(cmd, dir)?;

    match args.command {
        Some(Commands::List { json }) => cmd::list::run(&z.profiles_dir, json),
        None => {
            let (mut ps, idx) = profiles::load(&z.profiles_dir)?;

            let p = match (&args.profile, idx) {
                (Some(name), _) => profiles::find(name, ps)?,
                (None, Some(i)) => ps.swap_remove(i),
                (None, None) => return Err(Error::NoProfile),
            };

            let mut cmd = launch::build_argv(&z.cmd, &p, &args.url);

            if args.dry_run {
                let line = std::iter::once(cmd.get_program())
                    .chain(cmd.get_args())
                    .map(|s| format!("{s:?}"))
                    .collect::<Vec<_>>()
                    .join(" ");

                eprintln!("{line}");
                return Ok(());
            }

            let cmd = cmd
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .process_group(0);

            let handle_err = |e: std::io::Error| match e.kind() {
                io::ErrorKind::NotFound => Error::CommandNotFound(z.cmd.program),
                _ => Error::LaunchFailed(e.to_string()),
            };

            match (running::pid(&p.path)?, args.url.is_empty()) {
                (None, _) => {
                    /* not running: detached spawn */
                    if let Err(e) = cmd.stderr(Stdio::null()).spawn() {
                        return Err(handle_err(e));
                    }
                }

                #[cfg(target_os = "macos")]
                (Some(pid), true) => {
                    /* running, no URLs: focus */
                    let pid = pid as libc::pid_t;
                    if !focus::activate(pid) {
                        return Err(Error::FocusFailed {
                            profile: p.name.clone(),
                            pid,
                        });
                    }
                }

                (Some(_), _) => {
                    /* running: waited handover */
                    let outcome = launch::handover(cmd, TIMEOUT).map_err(handle_err)?;

                    outcome.map_err(|reason| Error::HandoverFailed {
                        profile: p.name.clone(),
                        reason,
                    })?;
                }
            }

            if args.verbose {
                match args.url.as_slice() {
                    [] => eprintln!("Opening {}", p.name),
                    [url] => eprintln!("Opening {url} in {}", p.name),
                    urls => eprintln!("Opening {} URLs in {}", urls.len(), p.name),
                }
            }

            Ok(())
        }
    }
}
