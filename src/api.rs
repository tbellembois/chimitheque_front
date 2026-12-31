//! The requests to the backend.
//!
//! Every request is sent as the connected user. Most are counted by a
//! [`LoadingCounter`] until their answer arrives, for the loading spinner, and
//! logged; their answer is given to a callback, and their errors are logged.

use crate::{
    config::{BACKEND_BASE_URL, BACKEND_PATH},
    elog,
    error::apperror::AppError,
    keycloak::get_token,
    types::{LoadingCounter, SharedChangedItemId, SharedList, SharedString},
};
use chimitheque_types::requestfilter::RequestFilter;
use egui_select2::select2::{SelectItem, SelectItems, SharedSelect2Items};
use serde::de::DeserializeOwned;
use std::sync::{Arc, Mutex};

pub(crate) mod bookmark;
pub(crate) mod borrowing;
pub(crate) mod permission;
pub(crate) mod product;
pub(crate) mod pubchemproduct;
pub(crate) mod storage;
pub(crate) mod suggestions;
pub(crate) mod symbol;

/// A request `method` to the backend endpoint `path`, e.g. `entities/1`, as
/// the connected user.
pub(crate) fn request(method: ehttp::Method, path: &str) -> ehttp::Request {
    let url = format!(
        "{}{}{path}",
        BACKEND_BASE_URL.as_str(),
        BACKEND_PATH.as_str()
    );
    let authorization = format!("Bearer {}", get_token().unwrap_or_default());
    let mut request = ehttp::Request::get(url)
        .with_headers(ehttp::Headers::new(&[("Authorization", &authorization)]));
    request.method = method;
    request
}

/// A request `method` to the backend endpoint `path`, with `item` as its JSON
/// body.
pub(crate) fn json_request(
    method: ehttp::Method,
    path: &str,
    item: &impl serde::Serialize,
) -> Result<ehttp::Request, AppError> {
    let mut request = request(method, path);
    request.body = serde_json::to_vec(item).map_err(|e| AppError::InternalError(e.to_string()))?;
    request
        .headers
        .insert("Content-Type", "application/json; charset=UTF-8;");
    Ok(request)
}

/// Sends `request`, named `what` in the logs and counted by `loading`, reads
/// its answer with `read` (e.g. [`parse_json_response`]), and gives it to
/// `on_answer`.
pub(crate) fn fetch<T: 'static>(
    request: ehttp::Request,
    what: String,
    loading: LoadingCounter,
    read: fn(&ehttp::Response) -> Result<T, AppError>,
    on_answer: impl FnOnce(T) + Send + 'static,
) {
    loading.start();
    elog!(info, what.clone());

    ehttp::fetch(request, move |result| {
        match result
            .map_err(AppError::InternalError)
            .and_then(|response| read(&response))
        {
            Ok(answer) => on_answer(answer),
            Err(e) => elog!(error, format!("{e}")),
        }

        loading.done();
        elog!(info, format!("{what} \u{E06C} done"));
    });
}

/// Sets the value shared by `shared` to `value`.
pub(crate) fn set<T>(shared: &Mutex<Option<T>>, value: T) {
    match shared.lock() {
        Ok(mut shared) => *shared = Some(value),
        Err(e) => elog!(error, format!("{e}")),
    }
}

/// Gets the JSON value of the backend endpoint `path`, named `what` in the
/// logs, into `shared`.
pub(crate) fn get<T: DeserializeOwned + Send + 'static>(
    path: &str,
    what: impl Into<String>,
    shared: Arc<Mutex<Option<T>>>,
    loading: LoadingCounter,
) {
    fetch(
        request(ehttp::Method::GET, path),
        what.into(),
        loading,
        parse_json_response,
        move |value| set(&shared, value),
    );
}

/// Gets the items of the backend endpoint `path`, e.g. `entities`, matching
/// `request_filter`, with their count, into `shared`: after the items it
/// holds when `append`, for the next page of a list, else instead of them.
pub(crate) fn get_list<T: DeserializeOwned + Send + 'static>(
    path: &str,
    request_filter: &RequestFilter,
    shared: SharedList<T>,
    append: bool,
    loading: LoadingCounter,
) {
    let offset = request_filter.offset.unwrap_or_default();
    fetch(
        request(ehttp::Method::GET, &format!("{path}{request_filter}")),
        format!("getting {path} (offset: {offset})"),
        loading,
        parse_json_response,
        move |(mut items, count): (Vec<T>, u64)| match shared.lock() {
            Ok(mut list) => match list.as_mut() {
                Some((listed, _)) if append => listed.append(&mut items),
                _ => *list = Some((items, count)),
            },
            Err(e) => elog!(error, format!("{e}")),
        },
    );
}

/// Loads into `shared_suggestions` the items of the backend endpoint `path`,
/// e.g. `products/tags`, matching `request_filter`, made select items by
/// `to_item`. These requests are neither counted nor logged: the select shows
/// its own loading state.
pub(crate) fn load_suggestions<T: DeserializeOwned>(
    path: &str,
    request_filter: &RequestFilter,
    shared_suggestions: &SharedSelect2Items,
    to_item: impl Fn(T) -> SelectItem + Send + 'static,
) {
    let request = request(ehttp::Method::GET, &format!("{path}{request_filter}"));
    let shared_suggestions = Arc::clone(shared_suggestions);

    ehttp::fetch(request, move |result| {
        match result
            .map_err(AppError::InternalError)
            .and_then(|response| parse_json_response::<(Vec<T>, u64)>(&response))
        {
            Ok((items, total)) => set(
                &shared_suggestions,
                SelectItems {
                    items: items.into_iter().map(to_item).collect(),
                    total: usize::try_from(total).unwrap_or(usize::MAX),
                },
            ),
            Err(e) => elog!(error, format!("{e}")),
        }
    });
}

/// Sends `item`, named `name` in the logs, to the backend endpoint `path`
/// (e.g. `entities`) to create it, or to update the item `id` when it is set,
/// and sets `shared_changed_id` to the id the backend answers.
pub(crate) fn save_item(
    item: &impl serde::Serialize,
    path: &str,
    id: Option<u64>,
    name: &str,
    shared_changed_id: SharedChangedItemId,
    loading: LoadingCounter,
) {
    match id {
        Some(id) => send_item(
            item,
            ehttp::Method::PUT,
            &format!("{path}/{id}"),
            format!("updating {path} {name}"),
            shared_changed_id,
            loading,
        ),
        None => send_item(
            item,
            ehttp::Method::POST,
            path,
            format!("creating {path} {name}"),
            shared_changed_id,
            loading,
        ),
    }
}

/// Sends `item` as JSON to the backend endpoint `path` with the request
/// `method`, named `what` in the logs, and sets `shared_changed_id` to the id
/// the backend answers.
pub(crate) fn send_item(
    item: &impl serde::Serialize,
    method: ehttp::Method,
    path: &str,
    what: String,
    shared_changed_id: SharedChangedItemId,
    loading: LoadingCounter,
) {
    match json_request(method, path, item) {
        Ok(request) => fetch(request, what, loading, parse_json_response, move |id| {
            set(&shared_changed_id, id);
        }),
        Err(e) => elog!(error, format!("{e}")),
    }
}

/// Asks the backend endpoint `path` (e.g. `exportproducts`) for the CSV
/// export of all the items matching `request_filter`, whatever its offset and
/// limit, and sets `shared_csv` to it.
pub(crate) fn export_csv(
    path: &str,
    request_filter: &RequestFilter,
    shared_csv: SharedString,
    loading: LoadingCounter,
) {
    let mut request_filter = request_filter.clone();
    request_filter.offset = None;
    request_filter.limit = None;

    fetch(
        request(ehttp::Method::GET, &format!("{path}{request_filter}")),
        format!("exporting {path}"),
        loading,
        read_text_response,
        move |csv| set(&shared_csv, csv),
    );
}

/// Deletes the item `id` of the backend endpoint `path` (e.g. `entities`),
/// and sets `shared_changed_id` to its id.
pub(crate) fn delete_item(
    path: &str,
    id: u64,
    shared_changed_id: SharedChangedItemId,
    loading: LoadingCounter,
) {
    fetch(
        request(ehttp::Method::DELETE, &format!("{path}/{id}")),
        format!("deleting {path} {id}"),
        loading,
        check_empty_response,
        move |()| set(&shared_changed_id, id),
    );
}

/// Reads the text of a 200 response, or maps the HTTP error to `AppError`.
fn read_text_response(response: &ehttp::Response) -> Result<String, AppError> {
    match response.status {
        200 => response
            .text()
            .map(ToString::to_string)
            .ok_or(AppError::UnexpectedEmptyResponse),
        _ => Err(AppError::NotOkHTTPResponse(response.text().map_or_else(
            || response.status.to_string(),
            ToString::to_string,
        ))),
    }
}

/// Generic response parser: deserializes a 200 JSON body into `T`,
/// or maps HTTP errors to `AppError`.
pub(crate) fn parse_json_response<T>(response: &ehttp::Response) -> Result<T, AppError>
where
    T: serde::de::DeserializeOwned,
{
    match response.status {
        200 => {
            if let Some(text) = response.text() {
                serde_json::from_str(text).map_err(|e| AppError::InternalError(e.to_string()))
            } else {
                Err(AppError::UnexpectedEmptyResponse)
            }
        }
        _ => {
            if let Some(text) = response.text() {
                Err(AppError::NotOkHTTPResponse(text.to_string()))
            } else {
                Err(AppError::NotOkHTTPResponse(response.status.to_string()))
            }
        }
    }
}

/// Checks that the response of a request without result is a 200, or maps
/// the HTTP error to `AppError`.
pub(crate) fn check_empty_response(response: &ehttp::Response) -> Result<(), AppError> {
    match response.status {
        200 => Ok(()),
        _ => Err(AppError::NotOkHTTPResponse(response.text().map_or_else(
            || response.status.to_string(),
            std::string::ToString::to_string,
        ))),
    }
}
