use chimitheque_types::name::Name;
use rust_i18n::t;

/// Validates a new product name with the rules of `chimitheque_types`.
///
/// Returns the cleaned name, in uppercase, or the localized error.
pub fn validate(s: &str) -> Result<String, String> {
    let mut name = Name {
        name_label: s.to_string(),
        ..Default::default()
    };
    name.sanitize_and_validate()
        .map(|()| name.name_label)
        .map_err(|_| t!("validator_name_required").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_name() {
        assert_eq!(
            validate("  ethyl   alcohol "),
            Ok("ETHYL ALCOHOL".to_string())
        );
    }

    #[test]
    fn test_validate_rejects_empty() {
        for s in ["", "   "] {
            assert!(validate(s).is_err(), "{s:?}");
        }
    }
}
