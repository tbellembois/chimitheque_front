use crate::{elog, keycloak::get_token};
use chimitheque_types::{requestfilter::RequestFilter, symbol::Symbol};
use egui::{ImageSource, Response, Ui, Vec2};
use egui_select2::select2::{
    Configuration, EguiSelect2, SelectItem, SelectItems, SharedSelect2Items, Translations,
};
use rust_i18n::t;
use std::sync::Arc;

fn build_request(request_filter: &RequestFilter) -> ehttp::Request {
    ehttp::Request::get(format!(
        "{}{}products/symbols{request_filter}",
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

/// The pictogram of the symbol `select_item`, in the select drop down and in
/// its selected chip.
#[must_use]
pub fn pictogram(select_item: &SelectItem) -> ImageSource<'static> {
    match select_item.label.as_str() {
        "GHS01" => egui::include_image!("../assets/GHS01.svg"),
        "GHS02" => egui::include_image!("../assets/GHS02.svg"),
        "GHS03" => egui::include_image!("../assets/GHS03.svg"),
        "GHS04" => egui::include_image!("../assets/GHS04.svg"),
        "GHS05" => egui::include_image!("../assets/GHS05.svg"),
        "GHS06" => egui::include_image!("../assets/GHS06.svg"),
        "GHS07" => egui::include_image!("../assets/GHS07.svg"),
        "GHS08" => egui::include_image!("../assets/GHS08.svg"),
        "GHS09" => egui::include_image!("../assets/GHS09.svg"),
        _ => egui::include_image!("../assets/wrong.svg"),
    }
}

/// Shows the symbol `select_item` in a select drop down: its pictogram, then
/// its label, over the whole width like the other suggestions.
pub fn format_suggestion(ui: &mut Ui, selected: bool, select_item: &SelectItem) -> Response {
    let image = egui::Image::new(pictogram(select_item))
        .corner_radius(5.0)
        .fit_to_exact_size(Vec2::new(32.0, 32.0));

    ui.add(
        egui::Button::image_and_text(image, select_item.label.clone())
            .selected(selected)
            .stroke(egui::Stroke::NONE)
            .min_size(Vec2::new(ui.available_width(), 0.0)),
    )
}

/// A select of symbols with `translations` and `configuration`, showing
/// their pictograms in the drop down and in the selected chips.
#[must_use]
pub fn symbol_select(translations: Translations, configuration: Configuration) -> EguiSelect2 {
    let mut select = EguiSelect2::new(
        Arc::new(load_suggestions),
        &t!("select2_hint_symbol"),
        Some(translations),
        Some(Box::new(format_suggestion)),
        None,
        None,
        Some(configuration),
        None,
    );
    select.selected_item_image = Some(Box::new(|select_item| Some(pictogram(select_item))));
    select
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

            match crate::api::parse_json_response::<(Vec<Symbol>, u64)>(&response) {
                Ok(response_symbolss_and_count) => {
                    let items: Vec<SelectItem> = response_symbolss_and_count
                        .0
                        .into_iter()
                        .map(|symbol| SelectItem {
                            id: symbol.symbol_id,
                            label: symbol.symbol_label,
                        })
                        .collect();
                    let total = match usize::try_from(response_symbolss_and_count.1) {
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
