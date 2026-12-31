use crate::api::{check_empty_response, fetch, request};
use crate::elog;
use crate::types::{LoadingCounter, SharedProductAndCountList};

/// Bookmarks the product `product_id` for the connected user, or removes its
/// bookmark, and once the backend did it, toggles `product_has_bookmark` of
/// the product in `shared_products`, or removes the product from them when
/// they are `bookmarks_only` and it is no longer bookmarked.
pub fn toggle_bookmark(
    product_id: u64,
    shared_products: SharedProductAndCountList,
    bookmarks_only: bool,
    loading: LoadingCounter,
) {
    fetch(
        request(ehttp::Method::PUT, &format!("bookmarks/{product_id}")),
        format!("toggling bookmark of product {product_id}"),
        loading,
        check_empty_response,
        move |()| match shared_products.lock() {
            Ok(mut products) => {
                if let Some((products, count)) = products.as_mut()
                    && let Some(index) = products
                        .iter()
                        .position(|product| product.product_id == Some(product_id))
                {
                    let product = &mut products[index];
                    product.product_has_bookmark = !product.product_has_bookmark;
                    if bookmarks_only && !product.product_has_bookmark {
                        products.remove(index);
                        *count = count.saturating_sub(1);
                    }
                }
            }
            Err(e) => elog!(error, format!("{e}")),
        },
    );
}
