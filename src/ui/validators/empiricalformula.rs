use chimitheque_types::empiricalformula::EmpiricalFormula;
use rust_i18n::t;

/// Validates a new empirical formula, stored as its sorted empirical formula with the rules of `chimitheque_types`.
///
/// Returns the cleaned value, or the localized error.
pub fn validate(s: &str) -> Result<String, String> {
    let mut empiricalformula = EmpiricalFormula {
        empirical_formula_label: s.to_string(),
        ..Default::default()
    };
    empiricalformula
        .sanitize_and_validate()
        .map(|()| empiricalformula.empirical_formula_label)
        .map_err(|_| t!("validator_empirical_formula_invalid").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_valid() {
        assert_eq!(validate("CH3CH2OH"), Ok("C2H6O".to_string()));
    }

    #[test]
    fn test_validate_rejects_invalid() {
        for s in ["", "x", "X123X", "(CH3"] {
            assert!(validate(s).is_err(), "{s:?}");
        }
    }
}
