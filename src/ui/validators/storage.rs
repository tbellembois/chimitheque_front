use chimitheque_types::{error::ValidationError, storage::Storage};
use rust_i18n::t;

/// Validates the whole `storage` with the rules of `chimitheque_types`, before
/// sending it to the backend. The store location is required too.
///
/// Returns the cleaned storage, or the localized error of the first invalid
/// field.
pub fn validate(mut storage: Storage) -> Result<Storage, String> {
    if storage.store_location.store_location_id.is_none() {
        return Err(t!(
            "validator_storage_required",
            field = field_label("store_location")
        )
        .to_string());
    }

    storage
        .sanitize_and_validate()
        .map(|()| storage)
        .map_err(|error| {
            let field = field_label(error.field());
            match error {
                ValidationError::Empty { .. } | ValidationError::Required { .. } => {
                    t!("validator_storage_required", field = field).to_string()
                }
                // The only out of range dates are before the entry date.
                ValidationError::OutOfRange {
                    field: "storage_exit_date" | "storage_opening_date" | "storage_expiration_date",
                    ..
                } => t!("validator_storage_before_entry_date", field = field).to_string(),
                _ => t!("validator_storage_invalid", field = field).to_string(),
            }
        })
}

/// Returns the localized label of the storage field `field`, as named by
/// `ValidationError::field`, or `field` itself for an unknown field.
fn field_label(field: &str) -> String {
    let key = match field {
        "store_location" => "create_storage_form_store_location",
        "storage_quantity" => "create_storage_form_quantity",
        "storage_concentration" => "create_storage_form_concentration",
        "storage_number_of_bag" => "create_storage_form_number_of_bag",
        "storage_number_of_carton" => "create_storage_form_number_of_carton",
        "unit_quantity" => "validator_storage_unit_quantity",
        "unit_concentration" => "validator_storage_unit_concentration",
        "storage_exit_date" => "create_storage_form_exit_date",
        "storage_opening_date" => "create_storage_form_opening_date",
        "storage_expiration_date" => "create_storage_form_expiration_date",
        "supplier_label" => "select2_hint_supplier",
        _ => return field.to_string(),
    };
    t!(key).to_string()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::validate;
    use chimitheque_types::{storage::Storage, storelocation::StoreLocation};
    use chrono::{TimeZone, Utc};

    fn storage() -> Storage {
        Storage {
            store_location: StoreLocation {
                store_location_id: Some(1),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn test_validate_accepts_and_cleans() {
        let mut s = storage();
        s.storage_batch_number = Some("  ".to_string());
        let s = validate(s).unwrap();
        assert_eq!(s.storage_batch_number, None);
    }

    #[test]
    fn test_validate_rejects_missing_store_location() {
        assert_eq!(
            validate(Storage::default()).err(),
            Some("the store location is required".to_string())
        );
    }

    #[test]
    fn test_validate_rejects_missing_unit() {
        let mut s = storage();
        s.storage_quantity = Some(1.0);
        assert_eq!(
            validate(s).err(),
            Some("the quantity unit is required".to_string())
        );
    }

    #[test]
    fn test_validate_rejects_date_before_entry_date() {
        let mut s = storage();
        s.storage_entry_date = Utc.with_ymd_and_hms(2026, 6, 1, 0, 0, 0).single();
        s.storage_opening_date = Utc.with_ymd_and_hms(2026, 5, 1, 0, 0, 0).single();
        assert_eq!(
            validate(s).err(),
            Some("the opening date can not be before the entry date".to_string())
        );
    }
}
