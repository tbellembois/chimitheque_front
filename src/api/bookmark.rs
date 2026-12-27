use crate::{elog, keycloak::get_token, types::SharedProductAndCountList};
use wasm_rs_shared_channel::spsc::Sender;

/// Bookmarks the product `product_id` for the connected user, or removes its
/// bookmark, and once the backend did it, toggles `product_has_bookmark` of
/// the product in `shared_products`.
pub fn toggle_bookmark(
    product_id: u64,
    shared_products: SharedProductAndCountList,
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
        match mayerr_response {
            // The backend answers 200 with an empty body.
            Ok(response) if response.status == 200 => match shared_products.lock() {
                Ok(mut products) => {
                    if let Some(product) = products.as_mut().and_then(|(products, _)| {
                        products
                            .iter_mut()
                            .find(|product| product.product_id == Some(product_id))
                    }) {
                        product.product_has_bookmark = !product.product_has_bookmark;
                    }
                }
                Err(e) => elog!(error, format!("{e}")),
            },
            Ok(response) => {
                elog!(
                    error,
                    response
                        .text()
                        .map_or_else(|| response.status.to_string(), ToString::to_string)
                );
            }
            Err(e) => {
                elog!(error, e.clone());
            }
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(
            info,
            format!("toggling bookmark of product {product_id} \u{E06C} done")
        );
    });
}
