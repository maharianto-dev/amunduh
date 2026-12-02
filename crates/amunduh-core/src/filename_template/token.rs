//! The Tokens a Filename Template can contain.

/// A placeholder that yt-dlp fills from Video Metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Token {
    /// Video title.
    Title,
    /// Video ID.
    Id,
    /// Channel (uploader) name.
    Channel,
    /// Upload date, YYYYMMDD.
    UploadDate,
    /// Resolution, e.g. 1920x1080.
    Resolution,
    /// Format note, e.g. 1080p.
    FormatNote,
    /// Frames per second.
    Fps,
    /// Video codec.
    Vcodec,
    /// Audio codec.
    Acodec,
}

impl Token {
    /// All Tokens, in the order the palette shows them.
    pub const ALL: [Self; 9] = [
        Self::Title,
        Self::Id,
        Self::Channel,
        Self::UploadDate,
        Self::Resolution,
        Self::FormatNote,
        Self::Fps,
        Self::Vcodec,
        Self::Acodec,
    ];

    /// The yt-dlp field name, as used in `%(<field>)s`.
    pub fn field(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Id => "id",
            Self::Channel => "channel",
            Self::UploadDate => "upload_date",
            Self::Resolution => "resolution",
            Self::FormatNote => "format_note",
            Self::Fps => "fps",
            Self::Vcodec => "vcodec",
            Self::Acodec => "acodec",
        }
    }

    /// Text shown on the Token's chip and palette button (same as the field name).
    pub fn label(self) -> &'static str {
        self.field()
    }

    /// The Token whose yt-dlp field name is `field`, if any.
    pub fn from_field(field: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.field() == field)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_token_round_trips_through_its_field() {
        for token in Token::ALL {
            assert_eq!(Token::from_field(token.field()), Some(token));
        }
    }

    #[test]
    fn fields_match_yt_dlp_names() {
        assert_eq!(Token::Channel.field(), "channel");
        assert_eq!(Token::UploadDate.field(), "upload_date");
        assert_eq!(Token::FormatNote.field(), "format_note");
    }

    #[test]
    fn unknown_field_is_none() {
        assert_eq!(Token::from_field("ext"), None);
        assert_eq!(Token::from_field("nonsense"), None);
    }
}
