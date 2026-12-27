use crate::{api::storage::send_and_update_storages, types::SharedStorageAndCountList};
use chimitheque_types::{borrowing::Borrowing, person::Person};
use std::fmt::Write;
use wasm_rs_shared_channel::spsc::Sender;

/// Lends the storage `storage_id` to the person `borrower_id`, of email
/// `borrower_email`, with the `comment`, or returns it when it is borrowed,
/// then sets or clears its borrowing, and its borrowed flag, in
/// `shared_storages`.
pub fn toggle_borrowing(
    storage_id: u64,
    borrower_id: u64,
    borrower_email: String,
    comment: &str,
    shared_storages: SharedStorageAndCountList,
    channel_sender: Sender<i32>,
) {
    // The comment, percent-encoded for the query.
    let comment_query = comment.bytes().fold(String::new(), |mut query, byte| {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            query.push(char::from(byte));
        } else {
            let _ = write!(query, "%{byte:02X}");
        }
        query
    });
    let comment = (!comment.is_empty()).then(|| comment.to_string());

    send_and_update_storages(
        ehttp::Method::PUT,
        format!(
            "{}{}borrows/{storage_id}?borrower_id={borrower_id}&borrowing_comment={comment_query}",
            crate::config::BACKEND_BASE_URL.as_str(),
            crate::config::BACKEND_PATH.as_str(),
        ),
        format!("toggling borrowing of storage {storage_id}"),
        shared_storages,
        channel_sender,
        move |storages| {
            if let Some(storage) = storages
                .0
                .iter_mut()
                .find(|storage| storage.storage_id == Some(storage_id))
            {
                storage.storage_borrowed = storage.borrowing.is_none();
                storage.borrowing = match storage.borrowing {
                    Some(_) => None,
                    None => Some(Borrowing {
                        borrowing_comment: comment,
                        storage: storage_id,
                        borrower: Person {
                            person_id: Some(borrower_id),
                            person_email: borrower_email,
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                };
            }
        },
    );
}
