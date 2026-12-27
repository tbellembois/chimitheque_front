use rust_i18n::t;

/// Validates the borrower of a storage, the id of the selected person.
///
/// Returns the borrower id, or the localized error when no person is selected.
pub fn validate(borrower_id: Option<u64>) -> Result<u64, String> {
    borrower_id.ok_or_else(|| t!("validator_borrower_required").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_selected() {
        assert_eq!(validate(Some(3)), Ok(3));
    }

    #[test]
    fn test_validate_rejects_missing() {
        assert_eq!(validate(None), Err("the borrower is required".to_string()));
    }
}
