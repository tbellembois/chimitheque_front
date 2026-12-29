use crate::{
    elog,
    error::apperror::AppError,
    keycloak::get_token,
    types::{SharedChangedItemId, SharedString},
};
use chimitheque_types::requestfilter::RequestFilter;
use wasm_rs_shared_channel::spsc::Sender;

/// The URL of the backend `path`, e.g. `entities/1`.
fn backend_url(path: &str) -> String {
    format!(
        "{}{}{path}",
        crate::config::BACKEND_BASE_URL.as_str(),
        crate::config::BACKEND_PATH.as_str(),
    )
}

/// The authorization header of the connected user.
fn authorization_header() -> (&'static str, String) {
    (
        "Authorization",
        format!("Bearer {}", get_token().unwrap_or_default()),
    )
}

/// Sends `item`, named `name` in the logs, to the backend endpoint `path`
/// (e.g. `entities`) to create it, or to update the item `id` when it is set,
/// and sets `shared_changed_id` to the id the backend answers.
pub(crate) fn save_item(
    item: &impl serde::Serialize,
    path: &str,
    id: Option<u64>,
    name: String,
    shared_changed_id: SharedChangedItemId,
    channel_sender: Sender<i32>,
) {
    match id {
        Some(id) => send_item(
            item,
            ehttp::Request::put,
            &format!("{path}/{id}"),
            "updating",
            name,
            shared_changed_id,
            channel_sender,
        ),
        None => send_item(
            item,
            ehttp::Request::post,
            path,
            "creating",
            name,
            shared_changed_id,
            channel_sender,
        ),
    }
}

/// Sends `item`, named `name` in the logs, as JSON to the backend endpoint
/// `path` with the request built by `method` (e.g. `ehttp::Request::post`),
/// logging the `verb` that names what is done, and sets `shared_changed_id`
/// to the id the backend answers.
pub(crate) fn send_item(
    item: &impl serde::Serialize,
    method: fn(String, Vec<u8>) -> ehttp::Request,
    path: &str,
    verb: &'static str,
    name: String,
    shared_changed_id: SharedChangedItemId,
    channel_sender: Sender<i32>,
) {
    let body = match serde_json::to_vec(item) {
        Ok(body) => body,
        Err(e) => {
            elog!(error, format!("{e}"));
            return;
        }
    };

    let (authorization, token) = authorization_header();
    let headers = ehttp::Headers::new(&[
        (authorization, token.as_str()),
        ("Content-Type", "application/json; charset=UTF-8;"),
    ]);
    let request = method(backend_url(path), body).with_headers(headers);

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("{verb} {path} {name}"));

    let path = path.to_string();
    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response
            .map_err(AppError::InternalError)
            .and_then(|response| parse_json_response::<u64>(&response))
        {
            Ok(saved_id) => match shared_changed_id.lock() {
                Ok(mut changed_id) => *changed_id = Some(saved_id),
                Err(e) => elog!(error, format!("{e}")),
            },
            Err(e) => elog!(error, format!("{e}")),
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(info, format!("{verb} {path} {name} \u{E06C} done"));
    });
}

/// Asks the backend endpoint `path` (e.g. `exportproducts`) for the CSV
/// export of all the items matching `request_filter`, whatever its offset and
/// limit, and sets `shared_csv` to it.
pub(crate) fn export_csv(
    path: &'static str,
    request_filter: &RequestFilter,
    shared_csv: SharedString,
    channel_sender: Sender<i32>,
) {
    let mut request_filter = request_filter.clone();
    request_filter.offset = None;
    request_filter.limit = None;
    let (authorization, token) = authorization_header();
    let request = ehttp::Request::get(backend_url(&format!("{path}{request_filter}")))
        .with_headers(ehttp::Headers::new(&[(authorization, token.as_str())]));

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("exporting {path}"));

    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response {
            Ok(response) => match match response.status {
                200 => response
                    .text()
                    .map(std::string::ToString::to_string)
                    .ok_or(AppError::UnexpectedEmptyResponse),
                _ => Err(AppError::NotOkHTTPResponse(response.text().map_or_else(
                    || response.status.to_string(),
                    std::string::ToString::to_string,
                ))),
            } {
                Ok(csv) => match shared_csv.lock() {
                    Ok(mut maybe_csv) => *maybe_csv = Some(csv),
                    Err(e) => elog!(error, format!("{e}")),
                },
                Err(e) => elog!(error, format!("{e}")),
            },
            Err(e) => elog!(error, e.clone()),
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(info, format!("exporting {path} \u{E06C} done"));
    });
}

/// Deletes the item `id` of the backend endpoint `path` (e.g. `entities`),
/// and sets `shared_changed_id` to its id.
pub(crate) fn delete_item(
    path: &str,
    id: u64,
    shared_changed_id: SharedChangedItemId,
    channel_sender: Sender<i32>,
) {
    let (authorization, token) = authorization_header();
    let mut request = ehttp::Request::get(backend_url(&format!("{path}/{id}")))
        .with_headers(ehttp::Headers::new(&[(authorization, token.as_str())]));
    request.method = ehttp::Method::DELETE;

    let _ = channel_sender.send(&1_i32);

    elog!(info, format!("deleting {path} {id}"));

    let path = path.to_string();
    ehttp::fetch(request, move |mayerr_response| {
        match mayerr_response
            .map_err(AppError::InternalError)
            .and_then(|response| check_empty_response(&response))
        {
            Ok(()) => match shared_changed_id.lock() {
                Ok(mut changed_id) => *changed_id = Some(id),
                Err(e) => elog!(error, format!("{e}")),
            },
            Err(e) => elog!(error, format!("{e}")),
        }

        let _ = channel_sender.send(&(-1_i32));

        elog!(info, format!("deleting {path} {id} \u{E06C} done"));
    });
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

pub(crate) mod bookmark;
pub(crate) mod borrowing;
pub(crate) mod casnumber;
pub(crate) mod category;
pub(crate) mod cenumber;
pub(crate) mod classofcompound;
pub(crate) mod connecteduser;
pub(crate) mod empiricalformula;
pub(crate) mod entity;
pub(crate) mod hazardstatement;
pub(crate) mod linearformula;
pub(crate) mod name;
pub(crate) mod people;
pub(crate) mod permission;
pub(crate) mod physicalstate;
pub(crate) mod precautionarystatement;
pub(crate) mod producer;
pub(crate) mod producerref;
pub(crate) mod product;
pub(crate) mod pubchemproduct;
pub(crate) mod pubchemsearch;
pub(crate) mod signalword;
pub(crate) mod stock;
pub(crate) mod storage;
pub(crate) mod storelocation;
pub(crate) mod supplier;
pub(crate) mod supplierref;
pub(crate) mod symbol;
pub(crate) mod tag;
pub(crate) mod unitconcentration;
pub(crate) mod unitmolecularweight;
pub(crate) mod unitquantity;
pub(crate) mod unittemperature;
pub(crate) mod versioninfo;
