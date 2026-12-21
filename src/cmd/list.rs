use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::error::{Error, Result};
use crate::profiles::{self, Profile};
use crate::running;

#[derive(Debug, Clone)]
struct Row {
    name: String,
    path: PathBuf,
    default: bool,
    running: Option<libc::pid_t>,
}

impl Serialize for Row {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        let mut st = s.serialize_struct("Row", 5)?;
        st.serialize_field("name", &self.name)?;
        st.serialize_field("path", &self.path)?;
        st.serialize_field("default", &self.default)?;
        st.serialize_field("running", &self.running.is_some())?;
        st.serialize_field("pid", &self.running)?;
        st.end()
    }
}

pub fn run(profiles_dir: &Path, json: bool) -> Result<()> {
    let (ps, default_idx) = profiles::load(profiles_dir)?;
    let rs = to_rows(ps, default_idx)?;

    let out = match (json, std::io::stdout().is_terminal()) {
        (true, _) => serde_json::to_string_pretty(&rs)?,
        (false, true) => format_table(&rs),
        (false, false) => format_plain(&rs),
    };

    let mut stdout = io::stdout().lock();
    match writeln!(stdout, "{out}").and_then(|()| stdout.flush()) {
        Ok(()) => Ok(()),
        // if/when the reader of pipe exits early there is nothing left to do
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(Error::Stdout(e)),
    }
}

fn to_rows(ps: Vec<Profile>, default_idx: Option<usize>) -> Result<Vec<Row>> {
    ps.into_iter()
        .enumerate()
        .map(|(i, p)| {
            Ok(Row {
                default: Some(i) == default_idx,
                running: running::pid(&p.path)?,
                name: p.name,
                path: p.path,
            })
        })
        .collect()
}

fn format_plain(rs: &[Row]) -> String {
    rs.iter()
        .map(|r| r.name.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_table(rs: &[Row]) -> String {
    let width = rs.iter().map(|r| r.name.chars().count()).max().unwrap_or(0);

    rs.iter()
        .map(|r| {
            let tags = [
                r.default.then_some("default"),
                r.running.is_some().then_some("running"),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");

            format!("{:<width$}   {tags}", r.name)
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, default: bool, running: Option<libc::pid_t>) -> Row {
        Row {
            name: name.to_string(),
            path: PathBuf::from(format!("/zen/Profiles/{name}")),
            default,
            running,
        }
    }

    // a running profile that isn't the default gets only the `running` tag
    #[test]
    fn table_running_not_default() {
        let rows = [row("Main", true, Some(100)), row("PhD", false, Some(200))];

        assert_eq!(
            format_table(&rows),
            "Main   default, running\nPhD    running"
        );
    }

    // a profile with no tags is just its name
    #[test]
    fn table_no_tags() {
        let rows = [row("Main", true, None), row("Work stuff", false, None)];

        assert_eq!(format_table(&rows), "Main         default\nWork stuff");
    }

    // a profile that isn't running serializes as running: false, pid: null
    #[test]
    fn json_not_running_has_null_pid() {
        let rows = [row("Main", false, None)];

        let json: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&rows).unwrap()).unwrap();

        assert_eq!(
            json,
            serde_json::json!([{
                "name": "Main",
                "path": "/zen/Profiles/Main",
                "default": false,
                "running": false,
                "pid": null,
            }])
        );
    }
}
