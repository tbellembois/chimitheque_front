use chimitheque_types::person::Person;
use rust_i18n::t;

/// Validates the whole `person` with the rules of `chimitheque_types`, before
/// sending it to the backend: their email is required and valid. Their
/// permissions are built valid by the form.
///
/// Returns the cleaned person, or the localized error.
pub fn validate(mut person: Person) -> Result<Person, String> {
    person
        .sanitize_and_validate()
        .map(|()| person)
        .map_err(|_| t!("validator_email_invalid").to_string())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::validate;
    use chimitheque_types::person::Person;

    fn person(email: &str) -> Person {
        Person {
            person_email: email.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn test_validate_accepts_and_cleans() {
        let person = validate(person(" User@Example.com ")).unwrap();
        assert_eq!(person.person_email, "user@example.com");
    }

    #[test]
    fn test_validate_rejects_invalid_email() {
        for email in ["", "  ", "not an email"] {
            assert_eq!(
                validate(person(email)).err(),
                Some("invalid email".to_string()),
                "{email}"
            );
        }
    }
}
