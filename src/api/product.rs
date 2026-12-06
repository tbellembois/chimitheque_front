use crate::{elog, keycloak::get_token, types::SharedProductAndCountList};
use chimitheque_types::{product::Product, requestfilter::RequestFilter};
use wasm_rs_shared_channel::spsc::Sender;

fn build_request(request_filter: &RequestFilter) -> ehttp::Request {
    ehttp::Request::get(format!(
        "{}/back/products{request_filter}",
        crate::config::BASE_URL.as_str(),
    ))
    .with_headers(ehttp::Headers::new(&[
        (
            "Authorization",
            format!("Bearer {}", get_token().unwrap_or_default()).as_str(),
        ),
        ("Content-Type", "application/json; charset=UTF-8;"),
    ]))
}

/// Sends `product` to the backend to create it, and logs the id of the
/// created product.
pub fn create_product(product: &Product, channel_sender: Sender<i32>) {
    let product_name = product.name.name_label.clone();

    let body = match serde_json::to_vec(product) {
        Ok(body) => body,
        Err(e) => {
            elog!(error, format!("{e}"));
            return;
        }
    };

    let request = ehttp::Request::post(
        format!("{}/back/products", crate::config::BASE_URL.as_str()),
        body,
    )
    .with_headers(ehttp::Headers::new(&[
        (
            "Authorization",
            format!("Bearer {}", get_token().unwrap_or_default()).as_str(),
        ),
        ("Content-Type", "application/json; charset=UTF-8;"),
    ]));

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("creating product {product_name}"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => match crate::api::parse_json_response::<u64>(&response) {
                Ok(product_id) => {
                    elog!(
                        info,
                        format!("product {product_name} created (id: {product_id})")
                    );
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

        elog!(
            info,
            format!("creating product {product_name} \u{E06C} done")
        );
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
