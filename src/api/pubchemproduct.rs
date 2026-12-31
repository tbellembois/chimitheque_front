use crate::api::send_item;
use crate::types::{LoadingCounter, SharedProductId};
use chimitheque_types::pubchemproduct::PubchemProduct;

/// Imports `pubchem_product` as a new product, or as the product
/// `replaced_product_id` whose data it replaces, and sets
/// `shared_saved_product_id` to the id of the product.
pub fn import_pubchem_product(
    pubchem_product: &PubchemProduct,
    replaced_product_id: Option<u64>,
    shared_saved_product_id: SharedProductId,
    loading: LoadingCounter,
) {
    let name = pubchem_product.name.clone().unwrap_or_default();
    match replaced_product_id {
        Some(product_id) => send_item(
            pubchem_product,
            ehttp::Method::POST,
            &format!("products/pubchemproduct/{product_id}"),
            format!("replacing product {product_id} with pubchem {name}"),
            shared_saved_product_id,
            loading,
        ),
        None => send_item(
            pubchem_product,
            ehttp::Method::POST,
            "products/pubchemproduct",
            format!("importing from pubchem {name}"),
            shared_saved_product_id,
            loading,
        ),
    }
}
