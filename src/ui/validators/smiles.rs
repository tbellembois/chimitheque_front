use chimitheque_types::productcanonicalsmiles;
use rust_i18n::t;

/// Validates the optional SMILES field with the rules of `chimitheque_types`:
/// it is valid when empty, or when it is a SMILES after cleaning.
///
/// Returns the cleaned value, empty when the field is, or the localized error.
pub fn validate(s: &str) -> Result<String, String> {
    let mut value = Some(s.to_string());
    productcanonicalsmiles::sanitize_and_validate(&mut value)
        .map(|()| value.unwrap_or_default())
        .map_err(|_| t!("create_product_form_smiles_invalid").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_empty() {
        for s in ["", "   "] {
            assert_eq!(validate(s), Ok(String::new()), "{s:?}");
        }
    }

    #[test]
    fn test_validate_accepts_valid() {
        assert_eq!(validate(" CCO "), Ok("CCO".to_string()));
    }

    #[test]
    fn test_validate_rejects_invalid() {
        for s in ["hello world", "C1CC", "C(C", "[Xx]"] {
            assert!(validate(s).is_err(), "{s:?}");
        }
    }
}
