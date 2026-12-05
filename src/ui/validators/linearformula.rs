use chimitheque_types::linearformula::LinearFormula;
use rust_i18n::t;

/// Validates a new linear formula with the rules of `chimitheque_types`.
///
/// Returns the cleaned value, or the localized error.
pub fn validate(s: &str) -> Result<String, String> {
    let mut linearformula = LinearFormula {
        linear_formula_label: s.to_string(),
        ..Default::default()
    };
    linearformula
        .sanitize_and_validate()
        .map(|()| linearformula.linear_formula_label)
        .map_err(|_| t!("validator_linear_formula_invalid").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_valid() {
        assert_eq!(validate("  CH3CH2OH "), Ok("CH3CH2OH".to_string()));
    }

    #[test]
    fn test_validate_rejects_invalid() {
        for s in ["", "X123X", "(CH3"] {
            assert!(validate(s).is_err(), "{s:?}");
        }
    }
}
