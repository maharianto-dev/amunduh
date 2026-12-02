//! Integration test: parse a recorded `yt-dlp -J` fixture into Video Metadata.

use amunduh_core::video_metadata::{FormatKind, VideoMetadata, parse};

const FIXTURE: &str = include_str!("fixtures/ytdlp-J-jNQXAC9IVRw.json");

#[test]
fn parses_recorded_fixture() {
    let meta: VideoMetadata = parse(FIXTURE).expect("fixture parses");

    assert_eq!(meta.id, "jNQXAC9IVRw");
    assert_eq!(meta.title, "Me at the zoo");
    assert_eq!(meta.channel, "jawed");
    assert_eq!(meta.duration_secs, Some(19));
    assert!(
        meta.thumbnail_url
            .as_deref()
            .is_some_and(|t| t.starts_with("https://i.ytimg.com/vi/jNQXAC9IVRw/"))
    );

    assert_eq!(meta.formats.len(), 8);
    let ids: Vec<&str> = meta.formats.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids, ["233", "139", "140", "251", "160", "134", "18", "395"]);

    let by_id = |id: &str| meta.formats.iter().find(|f| f.id == id).unwrap();

    for id in ["233", "139", "140", "251"] {
        assert_eq!(by_id(id).kind, FormatKind::AudioOnly, "kind of {id}");
    }
    for id in ["160", "134", "395"] {
        assert_eq!(by_id(id).kind, FormatKind::VideoOnly, "kind of {id}");
    }
    assert_eq!(by_id("18").kind, FormatKind::Combined);

    assert_eq!(by_id("233").acodec, None);
    assert_eq!(by_id("18").filesize, Some(635110));
    assert_eq!(by_id("160").height, Some(144));
    assert_eq!(by_id("160").acodec, None);
    assert_eq!(by_id("140").abr, Some(129.796));
}

#[test]
fn invalid_json_is_an_error() {
    assert!(parse("{ not json").is_err());
}

#[test]
fn missing_title_is_an_error() {
    assert!(parse(r#"{"id": "abc", "channel": "c"}"#).is_err());
}
