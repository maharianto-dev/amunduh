//! Previewing the filename a Filename Template produces.
use super::{FilenameTemplate, Part, Token};

/// Values to fill Tokens with in a preview: the fetched Video Metadata, or sample data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewData {
    /// Video title.
    pub title: String,
    /// Video ID.
    pub id: String,
    /// Channel name.
    pub channel: String,
    /// Upload date, YYYYMMDD.
    pub upload_date: String,
    /// Resolution, e.g. 1920x1080.
    pub resolution: String,
    /// Format note, e.g. 1080p.
    pub format_note: String,
    /// Frames per second.
    pub fps: String,
    /// Video codec.
    pub vcodec: String,
    /// Audio codec.
    pub acodec: String,
    /// File extension without the dot.
    pub ext: String,
}

impl PreviewData {
    /// Sample values used when no Video Metadata has been fetched.
    pub fn sample() -> Self {
        Self {
            title: "Sample Video".to_string(),
            id: "dQw4w9WgXcQ".to_string(),
            channel: "Sample Channel".to_string(),
            upload_date: "20240131".to_string(),
            resolution: "1920x1080".to_string(),
            format_note: "1080p".to_string(),
            fps: "30".to_string(),
            vcodec: "avc1".to_string(),
            acodec: "mp4a".to_string(),
            ext: "mp4".to_string(),
        }
    }

    /// The value shown for `token`.
    pub fn value(&self, token: Token) -> &str {
        match token {
            Token::Title => &self.title,
            Token::Id => &self.id,
            Token::Channel => &self.channel,
            Token::UploadDate => &self.upload_date,
            Token::Resolution => &self.resolution,
            Token::FormatNote => &self.format_note,
            Token::Fps => &self.fps,
            Token::Vcodec => &self.vcodec,
            Token::Acodec => &self.acodec,
        }
    }
}

impl FilenameTemplate {
    /// The filename this template gives for `data`, extension included. Literals appear as typed.
    pub fn preview(&self, data: &PreviewData) -> String {
        let mut out = String::new();
        for part in self.parts() {
            match part {
                Part::Token(token) => out.push_str(data.value(*token)),
                Part::Literal(text) => out.push_str(text),
            }
        }
        out.push('.');
        out.push_str(&data.ext);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_template_previews_with_sample_data() {
        assert_eq!(
            FilenameTemplate::initial().preview(&PreviewData::sample()),
            "Sample Video [dQw4w9WgXcQ].mp4"
        );
    }

    #[test]
    fn preview_uses_given_metadata_and_keeps_percent() {
        let data = PreviewData {
            title: "Cats".to_string(),
            upload_date: "20231105".to_string(),
            ext: "webm".to_string(),
            ..PreviewData::sample()
        };
        let t = FilenameTemplate::new(vec![
            Part::Token(Token::UploadDate),
            Part::Literal(" 100% ".to_string()),
            Part::Token(Token::Title),
        ]);
        assert_eq!(t.preview(&data), "20231105 100% Cats.webm");
    }

    #[test]
    fn empty_template_previews_only_the_extension() {
        assert_eq!(
            FilenameTemplate::new(vec![]).preview(&PreviewData::sample()),
            ".mp4"
        );
    }
}
