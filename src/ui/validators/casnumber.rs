use chimitheque_types::casnumber::CasNumber;
use rust_i18n::t;

/// Validates a new CAS number with the rules of `chimitheque_types`.
///
/// Returns the cleaned CAS number, or the localized error.
pub fn validate(s: &str) -> Result<String, String> {
    let mut cas_number = CasNumber {
        cas_number_label: s.to_string(),
        ..Default::default()
    };
    cas_number
        .sanitize_and_validate()
        .map(|()| cas_number.cas_number_label)
        .map_err(|_| t!("validator_cas_number_invalid").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_cas_number() {
        assert_eq!(validate(" 64-17-5 "), Ok("64-17-5".to_string()));
    }

    #[test]
    fn test_validate_rejects_invalid() {
        for s in ["", "   ", "64-17-6", "not a cas number"] {
            assert!(validate(s).is_err(), "{s:?}");
        }
    }
}
