use crate::api::{check_empty_response, fetch, json_request, parse_json_response, request, set};
use crate::elog;
use crate::types::{LoadingCounter, SharedStorageAndCountList, SharedStorageIds};
use chimitheque_types::storage::Storage;

/// Sends `storage` to the backend to update it when it has an id, or to
/// create `nb_items` copies of it, sharing the same barcode with
/// `identical_barecode`, and sets `shared_saved_storage_ids` to the ids of the
/// saved storages.
pub fn save_storage(
    storage: &Storage,
    nb_items: u64,
    identical_barecode: bool,
    shared_saved_storage_ids: SharedStorageIds,
    loading: LoadingCounter,
) {
    let product_name = &storage.product.name.name_label;
    let (method, path, verb) = match storage.storage_id {
        Some(storage_id) => (
            ehttp::Method::PUT,
            format!("storages/{storage_id}"),
            "updating",
        ),
        None => (
            ehttp::Method::POST,
            format!("storages?nb_items={nb_items}&identical_barecode={identical_barecode}"),
            "creating",
        ),
    };

    match json_request(method, &path, storage) {
        Ok(request) => fetch(
            request,
            format!("{verb} storage(s) of {product_name}"),
            loading,
            parse_json_response,
            move |storage_ids: Vec<u64>| set(&shared_saved_storage_ids, storage_ids),
        ),
        Err(e) => elog!(error, format!("{e}")),
    }
}

/// Archives the storage `storage_id`, or restores it when it is `archived`,
/// then updates it in `shared_storages`: removed when the archives are not
/// shown (`show_archives`).
pub fn toggle_storage_archive(
    storage_id: u64,
    archived: bool,
    show_archives: bool,
    shared_storages: SharedStorageAndCountList,
    loading: LoadingCounter,
) {
    let (method, path, verb) = if archived {
        (ehttp::Method::PUT, "unarchive", "restoring")
    } else {
        (ehttp::Method::DELETE, "archive", "archiving")
    };

    send_and_update_storages(
        method,
        &format!("storages/{storage_id}/{path}"),
        format!("{verb} storage {storage_id}"),
        shared_storages,
        loading,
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
    loading: LoadingCounter,
) {
    send_and_update_storages(
        ehttp::Method::DELETE,
        &format!("storages/{storage_id}"),
        format!("deleting storage {storage_id}"),
        shared_storages,
        loading,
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

/// Sends the request `method` to the backend endpoint `path`, without body
/// nor result, named `what` in the logs, and once the backend did it, applies
/// `update` to the listed storages of `shared_storages`, if any.
pub(crate) fn send_and_update_storages(
    method: ehttp::Method,
    path: &str,
    what: String,
    shared_storages: SharedStorageAndCountList,
    loading: LoadingCounter,
    update: impl FnOnce(&mut (Vec<Storage>, u64)) + Send + 'static,
) {
    fetch(
        request(method, path),
        what,
        loading,
        check_empty_response,
        move |()| match shared_storages.lock() {
            Ok(mut storages) => {
                if let Some(storages) = storages.as_mut() {
                    update(storages);
                }
            }
            Err(e) => elog!(error, format!("{e}")),
        },
    );
}
