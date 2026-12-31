use crate::ui::forms::select2_translations;
use egui::{ImageSource, Response, Ui, Vec2};
use egui_select2::select2::{Configuration, EguiSelect2, SelectItem};
use rust_i18n::t;
use std::sync::Arc;

/// The select2 label of the symbol with the pictogram code `code`, e.g.
/// `[ GHS01 ] explosive`, like the hazard and precautionary statements. An
/// unknown code is shown alone.
#[must_use]
pub fn select_label(code: &str) -> String {
    let name = match code {
        "GHS01" => t!("symbol_name_ghs01"),
        "GHS02" => t!("symbol_name_ghs02"),
        "GHS03" => t!("symbol_name_ghs03"),
        "GHS04" => t!("symbol_name_ghs04"),
        "GHS05" => t!("symbol_name_ghs05"),
        "GHS06" => t!("symbol_name_ghs06"),
        "GHS07" => t!("symbol_name_ghs07"),
        "GHS08" => t!("symbol_name_ghs08"),
        "GHS09" => t!("symbol_name_ghs09"),
        _ => return code.to_string(),
    };
    format!("[ {code} ] {name}")
}

/// The pictogram code of the select2 label `label` built by `select_label`.
#[must_use]
pub fn code(label: &str) -> &str {
    label
        .strip_prefix("[ ")
        .and_then(|rest| rest.split_once(" ]"))
        .map_or(label, |(code, _)| code)
}

/// The pictogram of the symbol `select_item`, in the select drop down and in
/// its selected chip.
#[must_use]
pub fn pictogram(select_item: &SelectItem) -> ImageSource<'static> {
    match code(&select_item.label) {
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

/// A select of symbols with `configuration`, showing their pictograms in the
/// drop down and in the selected chips.
#[must_use]
pub fn symbol_select(configuration: Configuration) -> EguiSelect2 {
    let mut select = EguiSelect2::new(
        Arc::new(crate::api::suggestions::symbols),
        "",
        None,
        Some(Box::new(format_suggestion)),
        None,
        None,
        Some(configuration),
        None,
    )
    .with_translations_fn(select2_translations("select2_hint_symbol"));
    select.selected_item_image = Some(Box::new(|select_item| Some(pictogram(select_item))));
    select
}

#[cfg(test)]
mod tests {
    use super::{code, select_label};

    #[test]
    fn test_select_label_and_code() {
        rust_i18n::set_locale("en");
        assert_eq!(select_label("GHS01"), "[ GHS01 ] explosive");
        assert_eq!(code(&select_label("GHS09")), "GHS09");
        assert_eq!(select_label("XYZ"), "XYZ");
        assert_eq!(code("GHS05"), "GHS05");
    }
}
