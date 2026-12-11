use crate::{elog, keycloak::get_token};
use chimitheque_types::{
    precautionarystatement::PrecautionaryStatement, requestfilter::RequestFilter,
};
use egui_select2::select2::{SelectItem, SelectItems, SharedSelect2Items};

fn build_request(request_filter: &RequestFilter) -> ehttp::Request {
    ehttp::Request::get(format!(
        "{}{}products/precautionarystatements{request_filter}",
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

pub fn load_suggestions(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    let request = build_request(&RequestFilter {
        search: Some(query.to_string()),
        limit: Some(limit),
        offset: Some(offset),
        ..Default::default()
    });

    let shared_suggestions = shared_suggestions.clone();

    ehttp::fetch(request, move |mayerr_response| match mayerr_response {
        Ok(response) => {
            // Acquire lock on current suggestions.
            let mut maybe_current_suggestions = match shared_suggestions.lock() {
                Ok(locked) => locked,
                Err(e) => {
                    elog!(error, e.to_string());
                    return;
                }
            };

            match crate::api::parse_json_response::<(Vec<PrecautionaryStatement>, u64)>(&response) {
                Ok(response_precautionary_statements_and_count) => {
                    let items: Vec<SelectItem> = response_precautionary_statements_and_count
                        .0
                        .into_iter()
                        .map(|precautionary_statement| SelectItem {
                            id: precautionary_statement.precautionary_statement_id,
                            label: format!(
                                "[ {} ] {}",
                                precautionary_statement.precautionary_statement_reference,
                                precautionary_statement.precautionary_statement_label
                            ),
                        })
                        .collect();
                    let total = match usize::try_from(response_precautionary_statements_and_count.1)
                    {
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
