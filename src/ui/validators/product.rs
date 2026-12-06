use chimitheque_types::{error::ValidationError, product::Product};
use rust_i18n::t;

/// Validates the whole `product` with the rules of `chimitheque_types`, before
/// sending it to the backend.
///
/// Returns the cleaned product, or the localized error of the first invalid
/// field.
pub fn validate(mut product: Product) -> Result<Product, String> {
    product
        .sanitize_and_validate()
        .map(|()| product)
        .map_err(|error| {
            let field = field_label(error.field());
            match error {
                ValidationError::Empty { .. } | ValidationError::Required { .. } => {
                    t!("validator_product_required", field = field).to_string()
                }
                _ => t!("validator_product_invalid", field = field).to_string(),
            }
        })
}

/// Returns the localized label of the product field `field`, as named by
/// `ValidationError::field`, or `field` itself for an unknown field.
fn field_label(field: &str) -> String {
    let key = match field {
        "name_label" => "product_card_name",
        "tag_label" => "product_card_tags",
        "category_label" => "product_card_category",
        "class_of_compound_label" => "product_card_classes_of_compound",
        "cas_number_label" => "product_card_cas_number",
        "ce_number_label" => "product_card_ce_number",
        "empirical_formula_label" => "product_card_empirical_formula",
        "linear_formula_label" => "product_card_linear_formula",
        "product_inchi" => "product_card_product_inchi",
        "product_inchikey" => "product_card_product_inchikey",
        "product_canonical_smiles" => "product_card_product_canonical_smiles",
        "product_molecular_weight" => "product_card_product_molecular_weight",
        "product_temperature" => "product_card_product_temperature",
        "product_concentration" => "product_card_product_concentration",
        "product_number_per_carton" => "product_card_product_number_per_carton",
        "product_number_per_bag" => "product_card_product_number_per_bag",
        "unit_molecular_weight" => "validator_product_unit_molecular_weight",
        "unit_temperature" => "validator_product_unit_temperature",
        "unit_concentration" => "validator_product_unit_concentration",
        "producer_label" => "select2_hint_producer",
        "producer_ref" | "producer_ref_label" => "product_card_producer_ref",
        "supplier_label" => "select2_hint_supplier",
        "supplier_ref_label" => "product_card_supplier_refs",
        _ => return field.to_string(),
    };
    t!(key).to_string()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::validate;
    use chimitheque_types::{
        name::Name, producer::Producer, producerref::ProducerRef, product::Product,
        producttype::ProductType,
    };

    fn product(name: &str) -> Product {
        Product {
            name: Name {
                name_label: name.to_string(),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn test_validate_accepts_and_cleans() {
        let product = validate(product(" ethanol ")).unwrap();
        assert_eq!(product.name.name_label, "ETHANOL");
    }

    #[test]
    fn test_validate_rejects_empty_name() {
        assert_eq!(
            validate(product("  ")).err(),
            Some("the name is required".to_string())
        );
    }

    #[test]
    fn test_validate_rejects_missing_producer_ref() {
        let mut bio = product("antibody");
        bio.product_type = ProductType::Bio;
        assert_eq!(
            validate(bio.clone()).err(),
            Some("the producer ref is required".to_string())
        );

        bio.producer_ref = Some(ProducerRef {
            producer_ref_label: "REF 1".to_string(),
            producer: Producer {
                producer_id: Some(1),
                ..Default::default()
            },
            ..Default::default()
        });
        assert!(validate(bio).is_ok());
    }

    #[test]
    fn test_validate_rejects_missing_unit() {
        let mut chem = product("ethanol");
        chem.product_temperature = Some(20.0);
        assert_eq!(
            validate(chem).err(),
            Some("the storage temperature unit is required".to_string())
        );
    }

    #[test]
    fn test_validate_rejects_invalid_field() {
        let mut chem = product("ethanol");
        chem.product_inchikey = Some("not an inchikey".to_string());
        assert_eq!(validate(chem).err(), Some("invalid inchikey".to_string()));
    }
}
