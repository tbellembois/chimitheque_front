use chimitheque_types::entity::Entity;
use rust_i18n::t;

/// Validates the whole `entity` with the rules of `chimitheque_types`, before
/// sending it to the backend: its name is required.
///
/// Returns the cleaned entity, or the localized error.
pub fn validate(mut entity: Entity) -> Result<Entity, String> {
    entity
        .sanitize_and_validate()
        .map(|()| entity)
        .map_err(|_| t!("validator_name_required").to_string())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::validate;
    use chimitheque_types::entity::Entity;

    fn entity(name: &str, description: &str) -> Entity {
        Entity {
            entity_name: name.to_string(),
            entity_description: Some(description.to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn test_validate_accepts_and_cleans() {
        let entity = validate(entity(" Chemistry ", "  ")).unwrap();
        assert_eq!(entity.entity_name, "Chemistry");
        assert_eq!(entity.entity_description, None);
    }

    #[test]
    fn test_validate_rejects_empty_name() {
        assert_eq!(
            validate(entity("  ", "")).err(),
            Some("the name is required".to_string())
        );
    }
}
