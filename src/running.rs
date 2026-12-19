use crate::error::{Error, Result};
use std::{fs, io, os::fd::AsRawFd, path::Path};

// How do we even detect which profile is running?
// - get a file descriptor from the `<profile>/.parentlock` file with `O_RDWR` and without `O_CREAT`
// - ask the kernel *if* a whole-file write lock (`F_WRLCK`, `SEEK_SET`, `0`, `0`) would be blocked (`F_GETLK`)
// - check if `l_type` has changed to `F_UNLCK` which we treat as the profile not running
// - otherwise we return the lock holder's `l_pid` which is the running main process for that profile
pub fn pid(profile_dir: &Path) -> Result<Option<libc::pid_t>> {
    let path = profile_dir.join(".parentlock");

    let fd = match fs::OpenOptions::new().read(true).write(true).open(&path) {
        Ok(fd) => fd,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Error::Io { path, source: e }),
    };

    let mut flok = libc::flock {
        // would a write lock be blocked
        l_type: libc::F_WRLCK as libc::c_short,

        // cover the entire file
        l_whence: libc::SEEK_SET as libc::c_short,
        l_start: 0,
        l_len: 0,

        // ignored on input; overwritten by the kernel if locked
        l_pid: 0,
    };

    // holy shit my first big boy unsafe block!
    let ret = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETLK, &mut flok) };

    if ret == -1 {
        return Err(Error::Io {
            path,
            source: io::Error::last_os_error(),
        });
    }

    let maybe_pid = if flok.l_type == libc::F_UNLCK as libc::c_short {
        None
    } else {
        Some(flok.l_pid)
    };

    Ok(maybe_pid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn missing_parentlock_returns_none() {
        let dir = TempDir::new().unwrap();

        let res = pid(dir.path());
        assert!(!dir.path().join(".parentlock").exists());
        assert!(matches!(res, Ok(None)))
    }

    #[test]
    fn unlocked_parentlock_returns_none() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join(".parentlock"), "").unwrap();

        let res = pid(dir.path());
        assert!(matches!(res, Ok(None)))
    }

    #[test]
    fn locked_parentlock_returns_holder_pid() {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};

        let dir = TempDir::new().unwrap();
        let lock_path = dir.path().join(".parentlock");

        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "running::tests::hold_lock_helper",
                "--ignored",
                "--nocapture",
            ])
            .env("ZENDO_TEST_LOCK_FILE", &lock_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();

        // read stdout until the helper prints "LOCK"
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let got_lock = (&mut stdout)
            .lines()
            .map_while(std::result::Result::ok)
            .any(|line| line == "LOCK");
        assert!(got_lock, "helper exited before acquiring lock");

        assert_eq!(pid(dir.path()).unwrap(), Some(child.id() as libc::pid_t));

        // close the child process stdin so the helper can exit and release the lock
        drop(child.stdin.take());
        let status = child.wait().unwrap();
        assert!(status.success(), "helper exited with {status}");
        drop(stdout);

        assert_eq!(pid(dir.path()).unwrap(), None);
    }

    #[test]
    #[ignore]
    fn hold_lock_helper() {
        use std::io::{Read, Write};

        let path = std::env::var_os("ZENDO_TEST_LOCK_FILE").unwrap();
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .unwrap();

        let flok = libc::flock {
            l_type: libc::F_WRLCK as libc::c_short,
            l_whence: libc::SEEK_SET as libc::c_short,
            l_start: 0,
            l_len: 0,
            l_pid: 0,
        };
        let ret = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETLK, &flok) };
        assert_ne!(ret, -1, "failed to acquire test lock");

        println!("LOCK");
        io::stdout().flush().unwrap();

        // keep the process alive until the test closes this stdin
        let _ = io::stdin().read_to_end(&mut Vec::new());
    }
}
