use crate::{
    elog, error::apperror::AppError, keycloak::get_token, types::SharedProductAndCountList,
};
use wasm_rs_shared_channel::spsc::Sender;

/// Bookmarks the product `product_id` for the connected user, or removes its
/// bookmark, and once the backend did it, toggles `product_has_bookmark` of
/// the product in `shared_products`, or removes the product from them when
/// they are `bookmarks_only` and it is no longer bookmarked.
pub fn toggle_bookmark(
    product_id: u64,
    shared_products: SharedProductAndCountList,
    bookmarks_only: bool,
    channel_sender: Sender<i32>,
) {
    let request = ehttp::Request::put(
        format!(
            "{}{}bookmarks/{product_id}",
            crate::config::BACKEND_BASE_URL.as_str(),
            crate::config::BACKEND_PATH.as_str(),
        ),
        Vec::new(),
    )
    .with_headers(ehttp::Headers::new(&[(
        "Authorization",
        format!("Bearer {}", get_token().unwrap_or_default()).as_str(),
    )]));

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("toggling bookmark of product {product_id}"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response
            .map_err(AppError::InternalError)
            .and_then(|response| crate::api::check_empty_response(&response))
        {
            Ok(()) => match shared_products.lock() {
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
            Err(e) => elog!(error, format!("{e}")),
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(
            info,
            format!("toggling bookmark of product {product_id} \u{E06C} done")
        );
    });
}
