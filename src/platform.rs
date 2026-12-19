use std::path::PathBuf;

#[cfg(target_os = "linux")]
use std::{
    path::Path,
    process::{Command, Stdio},
};

use crate::{
    error::{Error, Result},
    launch::ZenCmd,
};

#[derive(Debug, Clone)]
pub struct Install {
    pub cmd: ZenCmd,
    pub profiles_dir: PathBuf,
}

pub fn resolve(cmd: Option<ZenCmd>, dir: Option<PathBuf>) -> Result<Install> {
    match (cmd, dir) {
        (Some(cmd), Some(profiles_dir)) => {
            if which::which(&cmd.program).is_err() {
                return Err(Error::CommandNotFound(cmd.program));
            }

            let ini_path = profiles_dir.join("profiles.ini");
            if !ini_path.is_file() {
                return Err(Error::IniNotFound(ini_path));
            }

            Ok(Install { cmd, profiles_dir })
        }

        (Some(_), None) => Err(Error::PartialOverride {
            missing: "ZEN_PROFILES_DIR",
        }),

        (None, Some(_)) => Err(Error::PartialOverride { missing: "ZEN_CMD" }),

        (None, None) => get_os_specific_install(),
    }
}

#[cfg(target_os = "macos")]
fn get_os_specific_install() -> Result<Install> {
    let Some(bin_path) = [
        PathBuf::from("/Applications/Zen.app"),
        dirs::home_dir()
            .ok_or(Error::NoDataDir)?
            .join("Applications/Zen.app"),
    ]
    .into_iter()
    .find(|p| p.is_dir()) else {
        return Err(Error::NoInstallFound);
    };

    let profiles_dir = dirs::data_dir().ok_or(Error::NoDataDir)?.join("zen");

    if !profiles_dir.join("profiles.ini").is_file() {
        return Err(Error::NeverRun {
            found: bin_path.display().to_string(),
        });
    }

    let cmd = ZenCmd {
        program: "open".into(),
        args: Vec::from(["-n".into(), "-a".into(), bin_path.into(), "--args".into()]),
    };

    Ok(Install { cmd, profiles_dir })
}

#[cfg(target_os = "linux")]
fn get_os_specific_install() -> Result<Install> {
    let home = dirs::home_dir().ok_or(Error::NoDataDir)?;

    native_check(&home).or_else(|native| {
        flatpak_check(&home).map_err(|flatpak| match native {
            Error::NoInstallFound => flatpak,
            _ => native,
        })
    })
}

#[cfg(target_os = "linux")]
fn native_check(home: &Path) -> Result<Install> {
    let cmd_program_str = ["zen", "zen-browser", "zen-bin"]
        .into_iter()
        .find(|s| which::which(s).is_ok())
        .ok_or(Error::NoInstallFound)?;

    let profiles_dir = [home.join(".zen"), home.join(".config/zen")]
        .into_iter()
        .find(|p| p.join("profiles.ini").is_file())
        .ok_or_else(|| Error::NeverRun {
            found: cmd_program_str.into(),
        })?;

    Ok(Install {
        cmd: ZenCmd {
            program: cmd_program_str.into(),
            args: Vec::new(),
        },
        profiles_dir,
    })
}

#[cfg(target_os = "linux")]
fn flatpak_check(home: &Path) -> Result<Install> {
    let installed = Command::new("flatpak")
        .args(["info", "app.zen_browser.zen"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());

    if !installed {
        return Err(Error::NoInstallFound);
    }

    let profiles_dir = home.join(".var/app/app.zen_browser.zen/.zen");
    if !profiles_dir.join("profiles.ini").is_file() {
        return Err(Error::NeverRun {
            found: "flatpak app.zen_browser.zen".into(),
        });
    }

    Ok(Install {
        cmd: ZenCmd {
            program: "flatpak".into(),
            args: Vec::from(["run".into(), "app.zen_browser.zen".into()]),
        },
        profiles_dir,
    })
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!(concat!(
    env!("CARGO_PKG_NAME"),
    " supports macOS and Linux only"
));

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    // a program that's definitely (probably) on PATH on both macOS and Linux
    fn real_cmd() -> ZenCmd {
        ZenCmd {
            program: "sh".into(),
            args: Vec::new(),
        }
    }

    fn missing_cmd() -> ZenCmd {
        ZenCmd {
            program: "zendo-test-no-such-binary".into(),
            args: Vec::new(),
        }
    }

    /// A temp profiles dir, with or without a `profiles.ini` in it.
    fn profiles_dir(with_ini: bool) -> TempDir {
        let dir = TempDir::new().unwrap();
        if with_ini {
            std::fs::write(dir.path().join("profiles.ini"), "").unwrap();
        }
        dir
    }

    // -- both overrides set

    #[test]
    fn override_ok() {
        let dir = profiles_dir(true);
        let install = resolve(Some(real_cmd()), Some(dir.path().to_path_buf())).unwrap();

        assert_eq!(install.cmd, real_cmd());
        assert_eq!(install.profiles_dir, dir.path());
    }

    #[test]
    fn override_cmd_absolute_path() {
        let cmd = ZenCmd {
            program: "/bin/sh".into(),
            args: Vec::new(),
        };
        let dir = profiles_dir(true);
        let install = resolve(Some(cmd.clone()), Some(dir.path().to_path_buf())).unwrap();

        assert_eq!(install.cmd, cmd);
    }

    #[test]
    fn override_cmd_not_on_path() {
        let dir = profiles_dir(true);
        let err = resolve(Some(missing_cmd()), Some(dir.path().to_path_buf())).unwrap_err();

        assert!(matches!(err, Error::CommandNotFound(p) if p == missing_cmd().program));
    }

    #[test]
    fn override_dir_without_ini() {
        let dir = profiles_dir(false);
        let err = resolve(Some(real_cmd()), Some(dir.path().to_path_buf())).unwrap_err();

        assert!(matches!(err, Error::IniNotFound(p) if p == dir.path().join("profiles.ini")));
    }

    #[test]
    fn override_dir_does_not_exist() {
        // keep the TempDir alive so `missing` is inside a real dir that's guaranteed not to have it
        let dir = profiles_dir(false);
        let missing = dir.path().join("missing");
        let err = resolve(Some(real_cmd()), Some(missing.clone())).unwrap_err();

        assert!(matches!(err, Error::IniNotFound(p) if p == missing.join("profiles.ini")));
    }

    // -- only one override set

    #[test]
    fn only_cmd_set() {
        let err = resolve(Some(real_cmd()), None).unwrap_err();

        assert!(matches!(
            err,
            Error::PartialOverride {
                missing: "ZEN_PROFILES_DIR"
            }
        ));
    }

    #[test]
    fn only_dir_set() {
        let dir = profiles_dir(true);
        let err = resolve(None, Some(dir.path().to_path_buf())).unwrap_err();

        assert!(matches!(err, Error::PartialOverride { missing: "ZEN_CMD" }));
    }
}
