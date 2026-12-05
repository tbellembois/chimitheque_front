use chimitheque_types::{producer::Producer, producerref::ProducerRef};
use rust_i18n::t;

/// Validates a new reference of the existing producer `producer_id` with the
/// rules of `chimitheque_types`.
///
/// Returns the cleaned reference, or the localized error.
pub fn validate(producer_id: u64, s: &str) -> Result<String, String> {
    let mut producerref = ProducerRef {
        producer_ref_label: s.to_string(),
        producer: Producer {
            producer_id: Some(producer_id),
            ..Default::default()
        },
        ..Default::default()
    };
    producerref
        .sanitize_and_validate()
        .map(|()| producerref.producer_ref_label)
        .map_err(|_| t!("validator_producer_ref_required").to_string())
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
