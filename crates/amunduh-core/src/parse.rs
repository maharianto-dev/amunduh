/// A stored text value that names no known variant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown {kind}: {value:?}")]
pub struct UnknownVariant {
    /// The kind of value being parsed (e.g. `"theme"`).
    pub kind: &'static str,
    /// The offending text as stored.
    pub value: String,
}

#[cfg(test)]
mod tests {
    use super::UnknownVariant;

    #[test]
    fn display_names_kind_and_value() {
        let err = UnknownVariant {
            kind: "theme",
            value: "neon".to_string(),
        };
        assert_eq!(err.to_string(), "unknown theme: \"neon\"");
    }
}
