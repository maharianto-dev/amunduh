//! Parsing YouTube video links and bare video IDs into [`VideoId`].

use std::fmt;

/// A validated 11-character YouTube video identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VideoId(String);

impl VideoId {
    /// The raw 11-character identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for VideoId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The input was neither a YouTube video link nor a valid video ID.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("not a YouTube video link or ID")]
pub struct InvalidVideoInput;

/// Parse a YouTube video link or a bare 11-character video ID.
///
/// Accepted: `watch?v=`, `youtu.be/`, `shorts/` links (any of
/// `youtube.com`, `music.youtube.com`, `m.`, `www.`, `http(s)://` optional)
/// and bare IDs. Surrounding whitespace is trimmed; extra query params
/// (`list=`, `index=`, `si=`, `t=`, ...) are ignored.
pub fn parse(input: &str) -> Result<VideoId, InvalidVideoInput> {
    let input = input.trim();
    let candidate = if input.contains('/') || input.contains('.') {
        candidate_from_url(input)?
    } else {
        input.to_owned()
    };
    validate(candidate)
}

fn candidate_from_url(input: &str) -> Result<String, InvalidVideoInput> {
    let rest = if input
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
    {
        &input[8..]
    } else if input
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("http://"))
    {
        &input[7..]
    } else {
        input
    };
    let (host, path_and_query) = rest.split_once('/').ok_or(InvalidVideoInput)?;
    let host = host.to_ascii_lowercase();
    let host = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("m."))
        .unwrap_or(&host);
    let path = path_and_query.split(['?', '#']).next().unwrap_or("");
    let query = path_and_query
        .split_once('?')
        .map(|(_, q)| q.split('#').next().unwrap_or(""));
    let segments: Vec<&str> = path.split('/').collect();
    match host {
        "youtu.be" => Ok(segments.first().copied().unwrap_or("").to_owned()),
        "youtube.com" | "music.youtube.com" => {
            if segments.first() == Some(&"watch") {
                query_param(query, "v")
                    .map(str::to_owned)
                    .ok_or(InvalidVideoInput)
            } else if segments.first() == Some(&"shorts") {
                Ok(segments.get(1).copied().unwrap_or("").to_owned())
            } else {
                Err(InvalidVideoInput)
            }
        }
        _ => Err(InvalidVideoInput),
    }
}

fn query_param<'a>(query: Option<&'a str>, key: &str) -> Option<&'a str> {
    let query = query?;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == key
        {
            return Some(v);
        }
    }
    None
}

fn validate(candidate: String) -> Result<VideoId, InvalidVideoInput> {
    let ok = candidate.len() == 11
        && candidate
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if ok {
        Ok(VideoId(candidate))
    } else {
        Err(InvalidVideoInput)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES: &[(&str, Option<&str>)] = &[
        // watch URLs
        (
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            Some("dQw4w9WgXcQ"),
        ),
        (
            "https://youtube.com/watch?v=dQw4w9WgXcQ",
            Some("dQw4w9WgXcQ"),
        ),
        (
            "http://www.youtube.com/watch?v=dQw4w9WgXcQ",
            Some("dQw4w9WgXcQ"),
        ),
        (
            "https://m.youtube.com/watch?v=dQw4w9WgXcQ",
            Some("dQw4w9WgXcQ"),
        ),
        ("youtube.com/watch?v=dQw4w9WgXcQ", Some("dQw4w9WgXcQ")),
        (
            "https://www.youtube.com/watch?list=PLabc123&v=dQw4w9WgXcQ&index=2",
            Some("dQw4w9WgXcQ"),
        ),
        // youtu.be
        ("https://youtu.be/dQw4w9WgXcQ", Some("dQw4w9WgXcQ")),
        (
            "https://youtu.be/dQw4w9WgXcQ?si=abc123&t=42",
            Some("dQw4w9WgXcQ"),
        ),
        // shorts
        (
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            Some("dQw4w9WgXcQ"),
        ),
        (
            "https://www.youtube.com/shorts/dQw4w9WgXcQ?si=xyz",
            Some("dQw4w9WgXcQ"),
        ),
        // music
        (
            "https://music.youtube.com/watch?v=dQw4w9WgXcQ",
            Some("dQw4w9WgXcQ"),
        ),
        // case-insensitive scheme and host; ID case preserved
        (
            "HTTPS://WWW.YouTube.com/watch?v=dQw4w9WgXcQ",
            Some("dQw4w9WgXcQ"),
        ),
        ("https://YOUTU.BE/dQw4w9WgXcQ", Some("dQw4w9WgXcQ")),
        ("https://youtu.be/DQW4W9WGXCQ", Some("DQW4W9WGXCQ")),
        // bare IDs
        ("dQw4w9WgXcQ", Some("dQw4w9WgXcQ")),
        ("  dQw4w9WgXcQ  ", Some("dQw4w9WgXcQ")),
        // invalid: empty / whitespace
        ("", None),
        ("   ", None),
        // invalid: playlist URL without v=
        ("https://www.youtube.com/playlist?list=PLabc123", None),
        // invalid: other host
        ("https://vimeo.com/123456789", None),
        // invalid: watch without v
        ("https://www.youtube.com/watch", None),
        ("https://www.youtube.com/watch?list=PLabc123", None),
        ("https://www.youtube.com/watch?v=", None),
        // invalid: bad bare IDs
        ("abc", None),
        ("dQw4w9WgXc!", None),
        ("dQw4w9WgXcQ-extra", None),
        // invalid: empty path segments
        ("https://youtu.be/", None),
        ("https://www.youtube.com/shorts/", None),
    ];

    #[test]
    fn parse_table() {
        for (input, expected) in CASES {
            match (parse(input), expected) {
                (Ok(id), Some(exp)) => assert_eq!(id.as_str(), *exp, "input: {input:?}"),
                (Err(e), None) => assert_eq!(e, InvalidVideoInput, "input: {input:?}"),
                (Ok(id), None) => panic!("input {input:?} should be invalid, got {id:?}"),
                (Err(e), Some(exp)) => panic!("input {input:?} should parse to {exp}, got {e:?}"),
            }
        }
    }

    #[test]
    fn as_str_and_display_print_id() {
        let id = parse("dQw4w9WgXcQ").unwrap();
        assert_eq!(id.as_str(), "dQw4w9WgXcQ");
        assert_eq!(id.to_string(), "dQw4w9WgXcQ");
    }
}
