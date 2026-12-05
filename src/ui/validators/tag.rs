use chimitheque_types::tag::Tag;
use rust_i18n::t;

/// Validates a new tag with the rules of `chimitheque_types`.
///
/// Returns the cleaned value, or the localized error.
pub fn validate(s: &str) -> Result<String, String> {
    let mut tag = Tag {
        tag_label: s.to_string(),
        ..Default::default()
    };
    tag.sanitize_and_validate()
        .map(|()| tag.tag_label)
        .map_err(|_| t!("validator_tag_required").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_valid() {
        assert_eq!(validate(" my  tag "), Ok("my tag".to_string()));
    }

    #[test]
    fn test_validate_rejects_invalid() {
        for s in ["", "   "] {
            assert!(validate(s).is_err(), "{s:?}");
        }
    }
}
