use crate::{
    elog,
    error::apperror::AppError,
    keycloak::get_token,
    types::{SharedStorageAndCountList, SharedStorageIds, SharedString},
};
use chimitheque_types::{requestfilter::RequestFilter, storage::Storage};
use wasm_rs_shared_channel::spsc::Sender;

fn build_request(request_filter: &RequestFilter) -> ehttp::Request {
    ehttp::Request::get(format!(
        "{}{}storages{request_filter}",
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

fn build_export_request(request_filter: &RequestFilter) -> ehttp::Request {
    ehttp::Request::get(format!(
        "{}{}exportstorages{request_filter}",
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

pub fn export_storages(
    request_filter: &RequestFilter,
    shared_maybe_string: SharedString,
    channel_sender: Sender<i32>,
) {
    let mut request_filter = request_filter.clone();
    request_filter.offset = None;
    request_filter.limit = None;
    let request = build_export_request(&request_filter);

    let _ = channel_sender.send(&1_i32);

    elog!(info, "exporting storages");

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => {
                // Acquire lock on current storages.
                let mut maybe_string = match shared_maybe_string.lock() {
                    Ok(locked) => locked,
                    Err(e) => {
                        elog!(error, format!("{e}"));
                        return;
                    }
                };

                match match response.status {
                    200 => response
                        .text()
                        .map(std::string::ToString::to_string)
                        .ok_or(AppError::UnexpectedEmptyResponse),
                    _ => Err(AppError::NotOkHTTPResponse(response.text().map_or_else(
                        || response.status.to_string(),
                        std::string::ToString::to_string,
                    ))),
                } {
                    Ok(response_string) => {
                        *maybe_string = Some(response_string);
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

        elog!(info, "exporting storages \u{E06C} done".to_string());
    });
}

pub fn get_storages(
    request_filter: &RequestFilter,
    shared_maybe_storages_and_count: SharedStorageAndCountList,
    append: bool,
    channel_sender: Sender<i32>,
) {
    let offset = request_filter.offset.unwrap_or_default();
    let request = build_request(request_filter);

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("getting storages (offset: {offset})"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => {
                // Acquire lock on current storages.
                let mut maybe_current_storages_and_count =
                    match shared_maybe_storages_and_count.lock() {
                        Ok(locked) => locked,
                        Err(e) => {
                            elog!(error, format!("{e}"));
                            return;
                        }
                    };

                match crate::api::parse_json_response::<(Vec<Storage>, u64)>(&response) {
                    Ok(mut response_storages_and_count) => {
                        if append {
                            if let Some(current_storages_and_count) =
                                maybe_current_storages_and_count.as_mut()
                            {
                                current_storages_and_count
                                    .0
                                    .append(&mut response_storages_and_count.0);
                            } else {
                                *maybe_current_storages_and_count =
                                    Some(response_storages_and_count);
                            }
                        } else {
                            *maybe_current_storages_and_count = Some(response_storages_and_count);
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
            format!("getting storages (offset: {offset}) \u{E06C} done")
        );
    });
}

/// Sends `storage` to the backend to update it when it has an id, or to
/// create `nb_items` copies of it, sharing the same barcode with
/// `identical_barecode`, and sets `shared_saved_storage_ids` to the ids of the
/// saved storages.
pub fn save_storage(
    storage: &Storage,
    nb_items: u64,
    identical_barecode: bool,
    shared_saved_storage_ids: SharedStorageIds,
    channel_sender: Sender<i32>,
) {
    let product_name = storage.product.name.name_label.clone();
    let (verb, url) = match storage.storage_id {
        Some(storage_id) => (
            "updating",
            format!(
                "{}{}storages/{storage_id}",
                crate::config::BACKEND_BASE_URL.as_str(),
                crate::config::BACKEND_PATH.as_str(),
            ),
        ),
        None => (
            "creating",
            format!(
                "{}{}storages?nb_items={nb_items}&identical_barecode={identical_barecode}",
                crate::config::BACKEND_BASE_URL.as_str(),
                crate::config::BACKEND_PATH.as_str(),
            ),
        ),
    };

    let body = match serde_json::to_vec(storage) {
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
    let request = if storage.storage_id.is_some() {
        ehttp::Request::put(url, body)
    } else {
        ehttp::Request::post(url, body)
    }
    .with_headers(headers);

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("{verb} storage(s) of {product_name}"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => match crate::api::parse_json_response::<Vec<u64>>(&response) {
                Ok(storage_ids) => {
                    elog!(
                        info,
                        format!("storage(s) of {product_name} saved (ids: {storage_ids:?})")
                    );

                    match shared_saved_storage_ids.lock() {
                        Ok(mut saved_storage_ids) => *saved_storage_ids = Some(storage_ids),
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

        elog!(
            info,
            format!("{verb} storage(s) of {product_name} \u{E06C} done")
        );
    });
}

/// Archives the storage `storage_id`, or restores it when it is `archived`,
/// then updates it in `shared_storages`: removed when the archives are not
/// shown (`show_archives`).
pub fn toggle_storage_archive(
    storage_id: u64,
    archived: bool,
    show_archives: bool,
    shared_storages: SharedStorageAndCountList,
    channel_sender: Sender<i32>,
) {
    let (method, path, verb) = if archived {
        (ehttp::Method::PUT, "unarchive", "restoring")
    } else {
        (ehttp::Method::DELETE, "archive", "archiving")
    };

    send_and_update_storages(
        method,
        format!(
            "{}{}storages/{storage_id}/{path}",
            crate::config::BACKEND_BASE_URL.as_str(),
            crate::config::BACKEND_PATH.as_str(),
        ),
        format!("{verb} storage {storage_id}"),
        shared_storages,
        channel_sender,
        move |storages| {
            if archived || show_archives {
                if let Some(storage) = storages
                    .0
                    .iter_mut()
                    .find(|storage| storage.storage_id == Some(storage_id))
                {
                    storage.storage_archive = !archived;
                }
            } else {
                remove_storage(storages, storage_id);
            }
        },
    );
}

/// Deletes the storage `storage_id`, and its history, then removes it from
/// `shared_storages`.
pub fn delete_storage(
    storage_id: u64,
    shared_storages: SharedStorageAndCountList,
    channel_sender: Sender<i32>,
) {
    send_and_update_storages(
        ehttp::Method::DELETE,
        format!(
            "{}{}storages/{storage_id}",
            crate::config::BACKEND_BASE_URL.as_str(),
            crate::config::BACKEND_PATH.as_str(),
        ),
        format!("deleting storage {storage_id}"),
        shared_storages,
        channel_sender,
        move |storages| remove_storage(storages, storage_id),
    );
}

/// Removes the storage `storage_id` from the listed `storages`, and from their
/// count.
fn remove_storage(storages: &mut (Vec<Storage>, u64), storage_id: u64) {
    let length = storages.0.len();
    storages
        .0
        .retain(|storage| storage.storage_id != Some(storage_id));
    if storages.0.len() < length {
        storages.1 = storages.1.saturating_sub(1);
    }
}

/// Sends the request `method` `url`, without body nor result, described by
/// `what` in the logs, and once the backend did it, applies `update` to the
/// listed storages of `shared_storages`, if any.
pub(crate) fn send_and_update_storages(
    method: ehttp::Method,
    url: String,
    what: String,
    shared_storages: SharedStorageAndCountList,
    channel_sender: Sender<i32>,
    update: impl FnOnce(&mut (Vec<Storage>, u64)) + Send + 'static,
) {
    let mut request = ehttp::Request::get(url).with_headers(ehttp::Headers::new(&[(
        "Authorization",
        format!("Bearer {}", get_token().unwrap_or_default()).as_str(),
    )]));
    request.method = method;

    let _ = channel_sender.send(&1_i32);

    elog!(info, what.clone());

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response
            .map_err(AppError::InternalError)
            .and_then(|response| crate::api::check_empty_response(&response))
        {
            Ok(()) => match shared_storages.lock() {
                Ok(mut storages) => {
                    if let Some(storages) = storages.as_mut() {
                        update(storages);
                    }
                }
                Err(e) => elog!(error, format!("{e}")),
            },
            Err(e) => elog!(error, format!("{e}")),
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(info, format!("{what} \u{E06C} done"));
    });
}
