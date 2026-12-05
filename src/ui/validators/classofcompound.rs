use chimitheque_types::classofcompound::ClassOfCompound;
use rust_i18n::t;

/// Validates a new class of compound with the rules of `chimitheque_types`.
///
/// Returns the cleaned value, or the localized error.
pub fn validate(s: &str) -> Result<String, String> {
    let mut classofcompound = ClassOfCompound {
        class_of_compound_label: s.to_string(),
        ..Default::default()
    };
    classofcompound
        .sanitize_and_validate()
        .map(|()| classofcompound.class_of_compound_label)
        .map_err(|_| t!("validator_class_of_compound_required").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_valid() {
        assert_eq!(validate(" alcohol "), Ok("alcohol".to_string()));
    }

    #[test]
    fn test_validate_rejects_invalid() {
        for s in ["", "   "] {
            assert!(validate(s).is_err(), "{s:?}");
        }
    }
}
