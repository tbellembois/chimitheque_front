use crate::{
    elog,
    keycloak::get_token,
    types::{SharedProductAndCountList, SharedProductId},
};
use chimitheque_types::{product::Product, requestfilter::RequestFilter};
use wasm_rs_shared_channel::spsc::Sender;

fn build_request(request_filter: &RequestFilter) -> ehttp::Request {
    ehttp::Request::get(format!(
        "{}{}products{request_filter}",
        crate::config::BACKEND_BASE_URL.as_str(),
        crate::config::BACKEND_PATH.as_str(),
    ))
    .with_headers(ehttp::Headers::new(&[
        (
            "Authorization",
            format!("Bearer {}", get_token().unwrap_or_default()).as_str(),
        ),
        ("Content-Type", "application/json; charset=UTF-8;"),
    ]))
}

/// Sends `product` to the backend to create it, or to update it when it has
/// an id, and sets `shared_saved_product_id` to the id of the saved product.
pub fn save_product(
    product: &Product,
    shared_saved_product_id: SharedProductId,
    channel_sender: Sender<i32>,
) {
    let product_name = product.name.name_label.clone();
    let (verb, url) = match product.product_id {
        Some(product_id) => (
            "updating",
            format!(
                "{}{}products/{product_id}",
                crate::config::BACKEND_BASE_URL.as_str(),
                crate::config::BACKEND_PATH.as_str(),
            ),
        ),
        None => (
            "creating",
            format!(
                "{}{}products",
                crate::config::BACKEND_BASE_URL.as_str(),
                crate::config::BACKEND_PATH.as_str(),
            ),
        ),
    };

    let body = match serde_json::to_vec(product) {
        Ok(body) => body,
        Err(e) => {
            elog!(error, format!("{e}"));
            return;
        }
    };

    let headers = ehttp::Headers::new(&[
        (
            "Authorization",
            format!("Bearer {}", get_token().unwrap_or_default()).as_str(),
        ),
        ("Content-Type", "application/json; charset=UTF-8;"),
    ]);
    let request = if product.product_id.is_some() {
        ehttp::Request::put(url, body)
    } else {
        ehttp::Request::post(url, body)
    }
    .with_headers(headers);

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("{verb} product {product_name}"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => match crate::api::parse_json_response::<u64>(&response) {
                Ok(product_id) => {
                    elog!(
                        info,
                        format!("product {product_name} saved (id: {product_id})")
                    );

                    match shared_saved_product_id.lock() {
                        Ok(mut saved_product_id) => *saved_product_id = Some(product_id),
                        Err(e) => elog!(error, format!("{e}")),
                    }
                }
                Err(e) => {
                    elog!(error, format!("{e}"));
                }
            },
            Err(e) => {
                elog!(error, e.clone());
            }
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(info, format!("{verb} product {product_name} \u{E06C} done"));
    });
}

pub fn get_products(
    request_filter: &RequestFilter,
    shared_maybe_products_and_count: SharedProductAndCountList,
    append: bool,
    channel_sender: Sender<i32>,
) {
    let offset = request_filter.offset.unwrap_or_default();
    let request = build_request(request_filter);

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("getting products (offset: {offset})"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => {
                // Acquire lock on current products.
                let mut maybe_current_products_and_count =
                    match shared_maybe_products_and_count.lock() {
                        Ok(locked) => locked,
                        Err(e) => {
                            elog!(error, format!("{e}"));
                            return;
                        }
                    };

                match crate::api::parse_json_response::<(Vec<Product>, u64)>(&response) {
                    Ok(mut response_products_and_count) => {
                        if append {
                            if let Some(current_products_and_count) =
                                maybe_current_products_and_count.as_mut()
                            {
                                current_products_and_count
                                    .0
                                    .append(&mut response_products_and_count.0);
                            } else {
                                *maybe_current_products_and_count =
                                    Some(response_products_and_count);
                            }
                        } else {
                            *maybe_current_products_and_count = Some(response_products_and_count);
                        }
                    }
                    Err(e) => {
                        elog!(error, format!("{e}"));
                    }
                }
            }
            Err(e) => {
                elog!(error, e.clone());
            }
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(
            info,
            format!("getting products (offset: {offset}) \u{E06C} done")
        );
    });
}
