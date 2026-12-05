use chimitheque_types::{supplier::Supplier, supplierref::SupplierRef};
use rust_i18n::t;

/// Validates a new reference of the existing supplier `supplier_id` with the
/// rules of `chimitheque_types`.
///
/// Returns the cleaned reference, or the localized error.
pub fn validate(supplier_id: u64, s: &str) -> Result<String, String> {
    let mut supplierref = SupplierRef {
        supplier_ref_label: s.to_string(),
        supplier: Supplier {
            supplier_id: Some(supplier_id),
            ..Default::default()
        },
        ..Default::default()
    };
    supplierref
        .sanitize_and_validate()
        .map(|()| supplierref.supplier_ref_label)
        .map_err(|_| t!("validator_supplier_ref_required").to_string())
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn test_validate_accepts_reference() {
        assert_eq!(validate(1, "  REF  123 "), Ok("REF 123".to_string()));
    }

    #[test]
    fn test_validate_rejects_empty() {
        for s in ["", "   "] {
            assert!(validate(1, s).is_err(), "{s:?}");
        }
    }
}
