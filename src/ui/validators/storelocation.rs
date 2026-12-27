use chimitheque_types::{error::ValidationError, storelocation::StoreLocation};
use rust_i18n::t;

/// Validates the whole `store_location` with the rules of `chimitheque_types`,
/// before sending it to the backend. The entity is required too.
///
/// Returns the cleaned store location, or the localized error of the first
/// invalid field.
pub fn validate(mut store_location: StoreLocation) -> Result<StoreLocation, String> {
    if store_location
        .entity
        .as_ref()
        .and_then(|entity| entity.entity_id)
        .is_none()
    {
        return Err(t!(
            "validator_store_location_required",
            field = field_label("entity")
        )
        .to_string());
    }

    store_location
        .sanitize_and_validate()
        .map(|()| store_location)
        .map_err(|error| {
            let field = field_label(error.field());
            match error {
                ValidationError::Empty { .. } | ValidationError::Required { .. } => {
                    t!("validator_store_location_required", field = field).to_string()
                }
                _ => t!("validator_store_location_invalid", field = field).to_string(),
            }
        })
}

/// Returns the localized label of the store location field `field`, as named
/// by `ValidationError::field`, or `field` itself for an unknown field.
fn field_label(field: &str) -> String {
    let key = match field {
        "store_location_name" => "storelocation_name",
        "store_location_color" => "storelocation_color",
        "store_location" => "storelocation_parent",
        "entity" => "storelocation_entity",
        _ => return field.to_string(),
    };
    t!(key).to_string()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::validate;
    use chimitheque_types::{entity::Entity, storelocation::StoreLocation};

    fn store_location(name: &str) -> StoreLocation {
        StoreLocation {
            store_location_name: name.to_string(),
            entity: Some(Entity {
                entity_id: Some(1),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn test_validate_accepts_and_cleans() {
        let store_location = validate(store_location(" Shelf ")).unwrap();
        assert_eq!(store_location.store_location_name, "Shelf");
    }

    #[test]
    fn test_validate_rejects_missing_entity() {
        let mut no_entity = store_location("Shelf");
        no_entity.entity = None;
        assert_eq!(
            validate(no_entity).err(),
            Some("the entity is required".to_string())
        );
    }

    #[test]
    fn test_validate_rejects_empty_name() {
        assert_eq!(
            validate(store_location("  ")).err(),
            Some("the name is required".to_string())
        );
    }

    #[test]
    fn test_validate_rejects_invalid_color() {
        let mut red = store_location("Shelf");
        red.store_location_color = Some("red".to_string());
        assert_eq!(validate(red).err(), Some("invalid color".to_string()));
    }
}
