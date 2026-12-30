use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use ini::Ini;

#[derive(Debug, Clone)]
pub struct Profile {
    pub name: String,
    /// already resolved
    pub path: PathBuf,
}

pub fn find(name: &str, mut ps: Vec<Profile>) -> Result<Profile> {
    let idx = ps
        .iter()
        .position(|p| p.name == name)
        .or_else(|| ps.iter().position(|p| p.name.eq_ignore_ascii_case(name)));

    match idx {
        Some(idx) => Ok(ps.swap_remove(idx)),
        None => Err(Error::UnknownProfile {
            name: name.to_string(),
            available: ps.into_iter().map(|p| p.name).collect(),
        }),
    }
}

pub fn load(zen_dir: &Path) -> Result<(Vec<Profile>, Option<usize>)> {
    let path = zen_dir.join("profiles.ini");
    let text = std::fs::read_to_string(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Error::IniNotFound(path),
        _ => Error::Io { path, source: e },
    })?;
    parse(&text, zen_dir)
}

pub fn parse(text: &str, zen_dir: &Path) -> Result<(Vec<Profile>, Option<usize>)> {
    // don't interpret backslash escapes or strip surrounding quotes from names and paths
    let opt = ini::ParseOption {
        enabled_escape: false,
        enabled_quote: false,
        ..Default::default()
    };

    let ini = Ini::load_from_str_opt(text, opt).map_err(|e| Error::MalformedIni(e.to_string()))?;

    let mut default_profile: Option<PathBuf> = None;
    let mut profiles: Vec<(Option<usize>, bool, Profile)> = Vec::new();

    for (section, props) in ini.iter() {
        let Some(section) = section else { continue };

        if section.starts_with("Install") {
            let Some(default_value) = props.get("Default") else {
                continue;
            };
            // if several [Install] sections, keep first
            if default_profile.is_none() {
                default_profile = Some(zen_dir.join(default_value));
            }
            continue;
        }

        let Some(suffix) = section.strip_prefix("Profile") else {
            continue;
        };

        let (Some(name), Some(path)) = (props.get("Name"), props.get("Path")) else {
            continue; // for now just ignore bad entries
        };

        let n = suffix.parse::<usize>().ok();

        let path = if props.get("IsRelative") == Some("1") {
            zen_dir.join(path)
        } else {
            PathBuf::from(path)
        };

        // legacy default marker, used only when no Install section matches
        let is_legacy_default = props.get("Default") == Some("1");

        let profile = Profile {
            name: name.to_string(),
            path,
        };

        profiles.push((n, is_legacy_default, profile));
    }

    profiles.sort_by_key(|(n, _, _)| (n.is_none(), *n));

    // prefer the Install section's default, fall back to `Default=1`, else no default
    let default_index = default_profile
        .and_then(|path| profiles.iter().position(|(_, _, p)| p.path == path))
        .or_else(|| profiles.iter().position(|(_, is_default, _)| *is_default));

    Ok((
        profiles.into_iter().map(|(_, _, p)| p).collect(),
        default_index,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INI: &str = "\
[Profile1]
Name=P2
IsRelative=1
Path=Profiles/abcd1234.P2

[Profile0]
Name=P1
IsRelative=1
Path=Profiles/wxyz5678.Default (release)

[Install6ED35B3CA1B2C3D4]
Default=Profiles/wxyz5678.Default (release)
Locked=1

[General]
StartWithLastProfile=1
Version=2
";

    const ZEN_DIR: &str = "/zen";

    fn parse_ok(ini: &str) -> (Vec<Profile>, Option<usize>) {
        parse(ini, Path::new(ZEN_DIR)).unwrap()
    }

    fn expect_default(ini: &str, idx: Option<usize>) {
        let (_, default_idx) = parse_ok(ini);
        assert_eq!(default_idx, idx);
    }

    fn names(profiles: &[Profile]) -> Vec<&str> {
        profiles.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn default_from_install_section_only() {
        let (profiles, default_idx) = parse_ok(INI);

        assert_eq!(names(&profiles), ["P1", "P2"]);
        assert_eq!(
            profiles[0].path,
            PathBuf::from("/zen/Profiles/wxyz5678.Default (release)")
        );
        assert_eq!(default_idx, Some(0));
    }

    // -- defaults
    // legacy `Default=1` on a profile is used when there is no `Install*` section
    #[test]
    fn legacy_default_no_install_section() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1

[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2
Default=1
";
        expect_default(ini, Some(1))
    }

    // `Install*` default wins over a legacy `Default=1` on a different profile
    #[test]
    fn install_default_over_legacy_default() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1

[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2
Default=1

[Install6ED35B3CA1B2C3D4]
Default=Profiles/P1
";
        expect_default(ini, Some(0))
    }

    // `Install*` default that matches no profile falls back to legacy `Default=1`
    #[test]
    fn unmatched_install_default_falls_back_to_legacy() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1

[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2
Default=1

[Install6ED35B3CA1B2C3D4]
Default=Profiles/Gone
";
        expect_default(ini, Some(1))
    }

    // no `Install*` section and no `Default=1` -> default index is None
    #[test]
    fn no_default_at_all() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1

[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2
";
        expect_default(ini, None)
    }

    // several `Default=1` profiles -> the first one wins
    #[test]
    fn first_legacy_default_wins() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1

[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2
Default=1

[Profile2]
Name=P3
IsRelative=1
Path=Profiles/P3
Default=1
";
        expect_default(ini, Some(1))
    }

    // several `Install*` sections -> the first one that has a `Default` key wins
    #[test]
    fn first_install_default_wins() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1

[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2

[InstallAAAAAAAAAAAAAAAA]
Default=Profiles/P2

[InstallBBBBBBBBBBBBBBBB]
Default=Profiles/P1
";
        expect_default(ini, Some(1))
    }

    // `Install*` section without a `Default` key is skipped, not treated as "no default"
    #[test]
    fn install_without_default_key_skipped() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1

[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2

[InstallAAAAAAAAAAAAAAAA]
Locked=1

[InstallBBBBBBBBBBBBBBBB]
Default=Profiles/P2
";
        expect_default(ini, Some(1))
    }

    // `Install*` default with an absolute path matches a profile with IsRelative=0
    #[test]
    fn absolute_install_default_matches_absolute_profile() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1

[Profile1]
Name=P2
IsRelative=0
Path=/elsewhere/P2

[Install6ED35B3CA1B2C3D4]
Default=/elsewhere/P2
";
        expect_default(ini, Some(1))
    }

    // -- paths
    // IsRelative=0 keeps the path as-is
    #[test]
    fn absolute_path_kept_as_is() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=0
Path=Profiles/P1
";
        let (profiles, _) = parse_ok(ini);

        assert_eq!(profiles[0].path, Path::new("Profiles/P1"));
    }

    // missing IsRelative is treated as absolute (also keep as is)
    #[test]
    fn missing_is_relative_treated_as_absolute() {
        let ini = "\
[Profile0]
Name=P1
Path=Profiles/P1
";
        let (profiles, _) = parse_ok(ini);

        assert_eq!(profiles[0].path, Path::new("Profiles/P1"));
    }

    // relative paths need no prefix
    #[test]
    fn relative_paths_without_profiles_prefix() {
        let ini = "\
[Profile0]
Name=P1
IsRelative=1
Path=abcd1234.P1

[Profile1]
Name=P2
IsRelative=1
Path=wxyz5678.P2

[Install6ED35B3CA1B2C3D4]
Default=wxyz5678.P2
";
        let (profiles, default_idx) = parse_ok(ini);

        assert_eq!(profiles[0].path, Path::new("/zen/abcd1234.P1"));
        assert_eq!(profiles[1].path, Path::new("/zen/wxyz5678.P2"));
        assert_eq!(default_idx, Some(1));
    }

    // -- ordering
    // a gap in the numbering is handled
    #[test]
    fn gap_in_numbering_kept() {
        let ini = "\
[Profile2]
Name=P3
IsRelative=1
Path=Profiles/P3

[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1
";
        let (profiles, _) = parse_ok(ini);

        assert_eq!(names(&profiles), ["P1", "P3"]);
    }

    // unnumbered `Profile*` sections go last, in file order
    #[test]
    fn unnumbered_profiles_last_in_file_order() {
        let ini = "\
[ProfileB]
Name=B
IsRelative=1
Path=Profiles/B

[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2

[ProfileA]
Name=A
IsRelative=1
Path=Profiles/A

[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1
";
        let (profiles, _) = parse_ok(ini);

        assert_eq!(names(&profiles), ["P1", "P2", "B", "A"]);
    }

    // legacy `Default=1` still marks the correct profile after sorting
    #[test]
    fn legacy_default_follows_sort() {
        let ini = "\
[Profile1]
Name=P2
IsRelative=1
Path=Profiles/P2
Default=1

[Profile0]
Name=P1
IsRelative=1
Path=Profiles/P1
";
        let (profiles, default_idx) = parse_ok(ini);

        assert_eq!(names(&profiles), ["P1", "P2"]);
        assert_eq!(default_idx, Some(1));
    }

    // -- robustness
    const BROKEN_INI: &str = "\
[General]
Name=Ghost
Path=Profiles/ghost

[Profile0]
Name=P1
IsRelative=1
Path=Profiles/wxyz5678.P1

[Profile1]
IsRelative=1
Path=Profiles/pqrs4321.NoName

[Profile2]
Name=NoPath
IsRelative=1
";

    // profile missing Name or Path is skipped
    #[test]
    fn skip_invalid_profiles() {
        let (profiles, _) = parse_ok(BROKEN_INI);

        let names = names(&profiles);
        assert!(names.contains(&"P1"));
        assert!(!names.contains(&"NoPath"));
        assert!(!profiles.iter().any(|p| p.path.ends_with("pqrs4321.NoName")));
    }

    // sections other than Profile*/Install* are ignored
    #[test]
    fn ignore_non_profile_sections() {
        let (profiles, _) = parse_ok(BROKEN_INI);

        let names = names(&profiles);
        assert!(!names.contains(&"Ghost"));
    }

    // backslashes and surrounding quotes in Name/Path are kept verbatim
    #[test]
    fn quotes_and_backslashes_kept_verbatim() {
        let ini = r#"
[Profile2]
Name="P some N"
Path=C:\Users\me\P2
"#;

        let (profiles, _) = parse_ok(ini);

        assert_eq!(profiles[0].name, r#""P some N""#);
        assert_eq!(profiles[0].path, Path::new(r"C:\Users\me\P2"));
    }

    // empty input -> no profiles, no default
    #[test]
    fn empty_ini() {
        let (profiles, default_idx) = parse_ok("");

        assert!(profiles.is_empty());
        assert_eq!(default_idx, None)
    }

    // malformed ini -> Error::MalformedIni
    #[test]
    fn malformed_ini() {
        let res = parse("bli blo", Path::new("/zen"));

        assert!(matches!(res.unwrap_err(), Error::MalformedIni(_)));
    }

    // -- find
    // matches a name case-insensitively ("p1" finds "P1")
    #[test]
    fn find_case_insensitive() {
        let (profiles, _) = parse_ok(INI);

        assert_eq!(find("p1", profiles.clone()).unwrap().name, "P1");
        assert_eq!(find("P1", profiles).unwrap().name, "P1");
    }

    // exact name match wins over case-insensitive
    #[test]
    fn find_prefers_exact_match() {
        let ini = "\
[Profile0]
Name=Work
IsRelative=1
Path=Profiles/abcd1234.Work

[Profile1]
Name=work
IsRelative=1
Path=Profiles/wxyz5678.work
";
        let (profiles, _) = parse_ok(ini);

        assert_eq!(find("Work", profiles.clone()).unwrap().name, "Work");
        assert_eq!(find("work", profiles.clone()).unwrap().name, "work");
        assert_eq!(find("WORK", profiles).unwrap().name, "Work");
    }

    // unknown name -> Error::UnknownProfile listing all available names
    #[test]
    fn find_unknown_lists_available() {
        let (profiles, _) = parse_ok(INI);

        assert!(matches!(
            find("P3", profiles).unwrap_err(),
            Error::UnknownProfile { name, available } if name == "P3" && available == ["P1", "P2"]
        ));
    }

    // -- load
    // missing profiles.ini -> Error::IniNotFound with the expected path
    #[test]
    fn missing_ini() {
        let zen_dir = Path::new("/bli/blo/bla");

        let err = load(zen_dir).unwrap_err();

        assert!(matches!(err, Error::IniNotFound(p) if p == zen_dir.join("profiles.ini")));
    }
}
