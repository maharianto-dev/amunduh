//! Parsing a stored yt-dlp output template back into Parts.
use super::{EXT_SUFFIX, Part, Token};

/// A stored template that this app could not have produced.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateParseError {
    /// The template does not end with `.%(ext)s`.
    #[error("filename template {0:?} does not end with .%(ext)s")]
    MissingExt(String),
    /// A `%(field)s` names a field that is not a Token.
    #[error("filename template has an unknown field {0:?}")]
    UnknownField(String),
    /// A `%` that is neither `%%` nor the start of `%(field)s`.
    #[error("filename template has a stray % in {0:?}")]
    StrayPercent(String),
}

/// Splits `rendered` (which must end with `.%(ext)s`) into Tokens and Literals.
pub(super) fn parse_parts(rendered: &str) -> Result<Vec<Part>, TemplateParseError> {
    let body = rendered
        .strip_suffix(EXT_SUFFIX)
        .ok_or_else(|| TemplateParseError::MissingExt(rendered.to_string()))?;
    let mut parts = Vec::new();
    let mut literal = String::new();
    let mut rest = body;
    while let Some(pos) = rest.find('%') {
        literal.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        if let Some(tail) = after.strip_prefix('%') {
            literal.push('%');
            rest = tail;
        } else if let Some(open) = after.strip_prefix('(')
            && let Some(close) = open.find(")s")
        {
            let field = &open[..close];
            let token = Token::from_field(field)
                .ok_or_else(|| TemplateParseError::UnknownField(field.to_string()))?;
            if !literal.is_empty() {
                parts.push(Part::Literal(std::mem::take(&mut literal)));
            }
            parts.push(Part::Token(token));
            rest = &open[close + 2..];
        } else {
            return Err(TemplateParseError::StrayPercent(rendered.to_string()));
        }
    }
    literal.push_str(rest);
    if !literal.is_empty() {
        parts.push(Part::Literal(literal));
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_ext_is_an_error() {
        assert_eq!(
            parse_parts("%(title)s"),
            Err(TemplateParseError::MissingExt("%(title)s".into()))
        );
    }

    #[test]
    fn unknown_field_is_an_error() {
        assert_eq!(
            parse_parts("%(duration)s.%(ext)s"),
            Err(TemplateParseError::UnknownField("duration".into()))
        );
    }

    #[test]
    fn stray_percent_is_an_error() {
        assert!(matches!(
            parse_parts("50% off.%(ext)s"),
            Err(TemplateParseError::StrayPercent(_))
        ));
    }

    #[test]
    fn escaped_percent_becomes_literal_text() {
        assert_eq!(
            parse_parts("100%%.%(ext)s"),
            Ok(vec![Part::Literal("100%".into())])
        );
    }
}
