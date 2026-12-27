use crate::{
    elog,
    error::apperror::AppError,
    keycloak::get_token,
    types::{SharedStoreLocationAndCountList, SharedStoreLocationId},
};
use chimitheque_types::{requestfilter::RequestFilter, storelocation::StoreLocation};
use egui_select2::select2::{SelectItem, SelectItems, SharedSelect2Items};
use wasm_rs_shared_channel::spsc::Sender;

fn build_request(request_filter: &RequestFilter) -> ehttp::Request {
    ehttp::Request::get(format!(
        "{}{}store_locations{request_filter}",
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

pub fn get_store_locations(
    request_filter: &RequestFilter,
    shared_maybe_store_locations_and_count: SharedStoreLocationAndCountList,
    append: bool,
    channel_sender: Sender<i32>,
) {
    let offset = request_filter.offset.unwrap_or_default();
    let request = build_request(request_filter);

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("getting store_locations (offset: {offset})"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => {
                // Acquire lock on current store_locations.
                let mut maybe_current_store_locations_and_count =
                    match shared_maybe_store_locations_and_count.lock() {
                        Ok(locked) => locked,
                        Err(e) => {
                            elog!(error, format!("{e}"));
                            return;
                        }
                    };

                match crate::api::parse_json_response::<(Vec<StoreLocation>, u64)>(&response) {
                    Ok(mut response_store_locations_and_count) => {
                        if append {
                            if let Some(current_store_locations_and_count) =
                                maybe_current_store_locations_and_count.as_mut()
                            {
                                current_store_locations_and_count
                                    .0
                                    .append(&mut response_store_locations_and_count.0);
                            } else {
                                *maybe_current_store_locations_and_count =
                                    Some(response_store_locations_and_count);
                            }
                        } else {
                            *maybe_current_store_locations_and_count =
                                Some(response_store_locations_and_count);
                        }
                    }
                    Err(e) => {
                        elog!(error, format!("{e}"));
                        return;
                    }
                }
            }
            Err(e) => {
                elog!(error, e.clone());
                return;
            }
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(
            info,
            format!("getting store locations (offset: {offset}) \u{E06C} done")
        );
    });
}

/// Loads the store locations matching `query` as select2 suggestions, only
/// those that can store when `can_store` is set, and those of the `entity`
/// when it is set.
pub fn load_suggestions(
    can_store: bool,
    entity: Option<u64>,
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    let request = build_request(&RequestFilter {
        search: Some(query.to_string()),
        limit: Some(limit),
        offset: Some(offset),
        store_location_can_store: can_store,
        entity,
        ..Default::default()
    });

    let shared_suggestions = shared_suggestions.clone();

    ehttp::fetch(request, move |mayerr_response| match mayerr_response {
        Ok(response) => {
            // Acquire lock on current suggestions.
            let mut maybe_current_suggestions = match shared_suggestions.lock() {
                Ok(locked) => locked,
                Err(e) => {
                    elog!(error, format!("{e}"));
                    return;
                }
            };

            match crate::api::parse_json_response::<(Vec<StoreLocation>, u64)>(&response) {
                Ok(response_store_locations_and_count) => {
                    let items: Vec<SelectItem> = response_store_locations_and_count
                        .0
                        .into_iter()
                        .map(|store_location| SelectItem {
                            id: store_location.store_location_id,
                            label: store_location.store_location_name,
                        })
                        .collect();
                    let total = match usize::try_from(response_store_locations_and_count.1) {
                        Ok(total) => total,
                        Err(e) => {
                            elog!(error, format!("{e}"));
                            return;
                        }
                    };
                    *maybe_current_suggestions = Some(SelectItems { items, total });
                }
                Err(e) => {
                    elog!(error, format!("{e}"));
                }
            }
        }
        Err(e) => {
            elog!(error, e.clone());
        }
    });
}

/// Sends `store_location` to the backend to create it, or to update it when it
/// has an id, and sets `shared_changed_store_location_id` to its id.
pub fn save_store_location(
    store_location: &StoreLocation,
    shared_changed_store_location_id: SharedStoreLocationId,
    channel_sender: Sender<i32>,
) {
    let name = store_location.store_location_name.clone();
    let (verb, url) = match store_location.store_location_id {
        Some(store_location_id) => (
            "updating",
            format!(
                "{}{}store_locations/{store_location_id}",
                crate::config::BACKEND_BASE_URL.as_str(),
                crate::config::BACKEND_PATH.as_str(),
            ),
        ),
        None => (
            "creating",
            format!(
                "{}{}store_locations",
                crate::config::BACKEND_BASE_URL.as_str(),
                crate::config::BACKEND_PATH.as_str(),
            ),
        ),
    };

    let body = match serde_json::to_vec(store_location) {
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
    let request = if store_location.store_location_id.is_some() {
        ehttp::Request::put(url, body)
    } else {
        ehttp::Request::post(url, body)
    }
    .with_headers(headers);

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("{verb} store location {name}"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response
            .map_err(AppError::InternalError)
            .and_then(|response| crate::api::parse_json_response::<u64>(&response))
        {
            Ok(store_location_id) => match shared_changed_store_location_id.lock() {
                Ok(mut changed_id) => *changed_id = Some(store_location_id),
                Err(e) => elog!(error, format!("{e}")),
            },
            Err(e) => elog!(error, format!("{e}")),
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(info, format!("{verb} store location {name} \u{E06C} done"));
    });
}

/// Deletes the store location `store_location_id`, and sets
/// `shared_changed_store_location_id` to its id.
pub fn delete_store_location(
    store_location_id: u64,
    shared_changed_store_location_id: SharedStoreLocationId,
    channel_sender: Sender<i32>,
) {
    let mut request = ehttp::Request::get(format!(
        "{}{}store_locations/{store_location_id}",
        crate::config::BACKEND_BASE_URL.as_str(),
        crate::config::BACKEND_PATH.as_str(),
    ))
    .with_headers(ehttp::Headers::new(&[(
        "Authorization",
        format!("Bearer {}", get_token().unwrap_or_default()).as_str(),
    )]));
    request.method = ehttp::Method::DELETE;

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("deleting store location {store_location_id}"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response
            .map_err(AppError::InternalError)
            .and_then(|response| crate::api::check_empty_response(&response))
        {
            Ok(()) => match shared_changed_store_location_id.lock() {
                Ok(mut changed_id) => *changed_id = Some(store_location_id),
                Err(e) => elog!(error, format!("{e}")),
            },
            Err(e) => elog!(error, format!("{e}")),
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(
            info,
            format!("deleting store location {store_location_id} \u{E06C} done")
        );
    });
}
