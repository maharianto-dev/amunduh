//! Filename Templates: an ordered list of Tokens and Literals rendered to a yt-dlp output template.

mod parse;
mod preview;
mod token;

pub use parse::TemplateParseError;
pub use preview::PreviewData;
pub use token::Token;

/// The suffix every rendered template ends with; it cannot be removed.
pub(crate) const EXT_SUFFIX: &str = ".%(ext)s";

/// One piece of a Filename Template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// A placeholder yt-dlp fills in.
    Token(Token),
    /// Fixed user-typed text.
    Literal(String),
}

/// An ordered list of Tokens and Literals; `.%(ext)s` is always appended when rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilenameTemplate {
    parts: Vec<Part>,
}

impl FilenameTemplate {
    /// A template made of `parts`, in order.
    pub fn new(parts: Vec<Part>) -> Self {
        Self { parts }
    }

    /// The template used on first launch: `title [id]`.
    pub fn initial() -> Self {
        Self::new(vec![
            Part::Token(Token::Title),
            Part::Literal(" [".to_string()),
            Part::Token(Token::Id),
            Part::Literal("]".to_string()),
        ])
    }

    /// The parts, in order.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// True when there is nothing to name the file with: no Tokens and no non-blank Literal.
    /// An empty template can't be saved or used.
    pub fn is_empty(&self) -> bool {
        self.parts
            .iter()
            .all(|p| matches!(p, Part::Literal(text) if text.trim().is_empty()))
    }

    /// The yt-dlp output template, e.g. `%(title)s [%(id)s].%(ext)s`.
    /// `%` in Literals is escaped as `%%`.
    pub fn to_ytdlp(&self) -> String {
        let mut out = String::new();
        for part in &self.parts {
            match part {
                Part::Token(token) => {
                    out.push_str("%(");
                    out.push_str(token.field());
                    out.push_str(")s");
                }
                Part::Literal(text) => out.push_str(&text.replace('%', "%%")),
            }
        }
        out.push_str(EXT_SUFFIX);
        out
    }

    /// Parses a stored yt-dlp output template produced by [`Self::to_ytdlp`].
    /// Adjacent Literal text is merged into one Literal.
    pub fn parse(rendered: &str) -> Result<Self, TemplateParseError> {
        parse::parse_parts(rendered).map(Self::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_renders_title_and_id() {
        assert_eq!(
            FilenameTemplate::initial().to_ytdlp(),
            "%(title)s [%(id)s].%(ext)s"
        );
    }

    #[test]
    fn percent_in_literal_is_escaped() {
        let t = FilenameTemplate::new(vec![
            Part::Literal("100% ".to_string()),
            Part::Token(Token::Title),
        ]);
        assert_eq!(t.to_ytdlp(), "100%% %(title)s.%(ext)s");
    }

    #[test]
    fn empty_and_blank_literal_templates_are_empty() {
        assert!(FilenameTemplate::new(vec![]).is_empty());
        assert!(FilenameTemplate::new(vec![Part::Literal(String::new())]).is_empty());
        assert!(FilenameTemplate::new(vec![Part::Literal("  ".into())]).is_empty());
        assert!(!FilenameTemplate::new(vec![Part::Literal("x".into())]).is_empty());
        assert!(!FilenameTemplate::initial().is_empty());
    }

    #[test]
    fn parse_round_trips_rendered_template() {
        let t = FilenameTemplate::new(vec![
            Part::Token(Token::UploadDate),
            Part::Literal(" - 50% - ".to_string()),
            Part::Token(Token::Channel),
            Part::Token(Token::Resolution),
        ]);
        assert_eq!(FilenameTemplate::parse(&t.to_ytdlp()), Ok(t));
        assert_eq!(
            FilenameTemplate::parse("%(title)s [%(id)s].%(ext)s"),
            Ok(FilenameTemplate::initial())
        );
    }
}
