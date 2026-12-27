use crate::{elog, keycloak::get_token, types::SharedStock};
use chimitheque_types::stock::Stock;
use wasm_rs_shared_channel::spsc::Sender;

/// Gets the stock of the product `product_id`, one line per store location
/// and base unit, and sets `shared_stock` to it.
pub fn get_stock(product_id: u64, shared_stock: SharedStock, channel_sender: Sender<i32>) {
    let request = ehttp::Request::get(format!(
        "{}{}stocks/{product_id}",
        crate::config::BACKEND_BASE_URL.as_str(),
        crate::config::BACKEND_PATH.as_str(),
    ))
    .with_headers(ehttp::Headers::new(&[
        (
            "Authorization",
            format!("Bearer {}", get_token().unwrap_or_default()).as_str(),
        ),
        ("Content-Type", "application/json; charset=UTF-8;"),
    ]));

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("getting stock of product {product_id}"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => match crate::api::parse_json_response::<Vec<Stock>>(&response) {
                Ok(stock) => match shared_stock.lock() {
                    Ok(mut shared_stock) => *shared_stock = Some(stock),
                    Err(e) => elog!(error, format!("{e}")),
                },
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
            format!("getting stock of product {product_id} \u{E06C} done")
        );
    });
}
