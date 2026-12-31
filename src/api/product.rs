use chimitheque_types::product::Product;

/// The label of `product` in a select: its name, followed by its specificity
/// and its CAS number when it has them, to tell apart the products of the
/// same name.
#[must_use]
pub fn product_select_label(product: &Product) -> String {
    let mut label = product.name.name_label.clone();
    if let Some(specificity) = product
        .product_specificity
        .as_ref()
        .filter(|specificity| !specificity.is_empty())
    {
        label.push(' ');
        label.push_str(specificity);
    }
    if let Some(cas_number) = &product.cas_number {
        label.push_str(" (");
        label.push_str(&cas_number.cas_number_label);
        label.push(')');
    }
    label
}

#[cfg(test)]
mod tests {
    use super::product_select_label;
    use chimitheque_types::{casnumber::CasNumber, name::Name, product::Product};

    fn product(specificity: Option<&str>, cas_number: Option<&str>) -> Product {
        Product {
            name: Name {
                name_label: "ethanol".to_string(),
                ..Default::default()
            },
            product_specificity: specificity.map(str::to_string),
            cas_number: cas_number.map(|cas_number| CasNumber {
                cas_number_label: cas_number.to_string(),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn test_product_select_label() {
        assert_eq!(product_select_label(&product(None, None)), "ethanol");
        assert_eq!(product_select_label(&product(Some(""), None)), "ethanol");
        assert_eq!(
            product_select_label(&product(Some("absolute"), Some("64-17-5"))),
            "ethanol absolute (64-17-5)"
        );
    }
}
