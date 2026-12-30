use std::{ffi::OsStr, str::FromStr};

#[derive(Debug, Clone)]
pub struct Url(String);

impl AsRef<OsStr> for Url {
    fn as_ref(&self) -> &OsStr {
        self.0.as_ref()
    }
}

impl std::fmt::Display for Url {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Url {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(':') {
            Some((scheme, _)) if is_valid_scheme(scheme) => Ok(Url(s.to_owned())),
            _ if looks_like_domain(s) => Err(format!(
                "not a URL (did you mean https://{s}? To open a profile, use -p {s})"
            )),
            _ => Err(format!("not a URL (to open a profile, use -p {s})")),
        }
    }
}

fn looks_like_domain(s: &str) -> bool {
    let host = s.split(['/', '?', '#']).next().unwrap_or_default();
    let is_label = |l: &str| !l.is_empty() && l.chars().all(|c| c.is_alphanumeric() || c == '-');

    host.rsplit_once('.').is_some_and(|(rest, tld)| {
        rest.split('.').all(is_label)
            && tld.chars().count() >= 2
            && tld.chars().all(char::is_alphabetic)
    })
}

fn is_valid_scheme(v: &str) -> bool {
    let mut bytes = v.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_urls() {
        for input in [
            "https://a.com",
            "http://localhost:8080",
            "about:blank",
            "file:///tmp/test.html",
            "mailto:user@example.com",
            "view-source:https://a.com",
            "git+https://example.com/repo.git",
            "com.example.app:callback",
        ] {
            let url = input.parse::<Url>().unwrap();
            assert_eq!(url.as_ref(), input);
        }
    }

    #[test]
    fn invalid_urls() {
        for input in [
            "Main",
            "example.com",
            "123:foo",
            ":foo",
            "+http://a.com",
            "",
        ] {
            assert!(input.parse::<Url>().is_err())
        }
    }

    #[test]
    fn domains_get_both_hints() {
        for input in ["github.com", "github.com/foo?q=1", "docs.rs", "john.work"] {
            let err = input.parse::<Url>().unwrap_err();
            assert!(err.contains(&format!("https://{input}?")), "{err}");
            assert!(err.contains(&format!("-p {input})")), "{err}");
        }
    }

    #[test]
    fn other_input_gets_only_the_profile_hint() {
        for input in [
            "Main",
            "v1.2",
            "Default (release)",
            ".com",
            "user@example.com",
            "127.0.0.1",
        ] {
            let err = input.parse::<Url>().unwrap_err();
            assert!(!err.contains("https://"), "{err}");
            assert!(err.contains(&format!("-p {input})")), "{err}");
        }
    }
}
