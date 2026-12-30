//! The filters of a list, shown above it as badges that remove them: the
//! search form filters of the product and storage lists, and the entity or
//! person filter of the entity, person and store location lists.

use egui_phosphor::regular as icons;
use elegance::{Button, ButtonSize};
use rust_i18n::t;

use crate::utils::first_char;

/// The number of characters of a badge label beyond which it is cut.
const FILTER_BADGE_MAX_CHARS: usize = 40;

/// The space under the badges, the same as between a list bar and its list.
const FILTER_BADGES_BOTTOM_MARGIN: f32 = 20.0;

/// The label of the badge of the filter named by the locale key `filter_key`,
/// with the value `value`, e.g. `entity: chemistry`.
#[must_use]
pub fn filter_label(filter_key: &str, value: &str) -> String {
    t!("search_filter", filter = t!(filter_key), value = value).to_string()
}

/// Shows the filters labelled `labels` as badges that remove them, on one
/// wrapped line, followed by the space up to the list. Shows nothing without
/// a filter. Long labels, like the statements, are cut, and shown whole in
/// the tooltip.
///
/// Returns the index in `labels` of the filter whose badge was clicked.
pub fn filter_badges(ui: &mut egui::Ui, labels: &[String]) -> Option<usize> {
    if labels.is_empty() {
        return None;
    }

    let remove = t!("list_filter_remove");
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for (index, label) in labels.iter().enumerate() {
            let cut = label.chars().count() > FILTER_BADGE_MAX_CHARS;
            let (text, tooltip) = if cut {
                let mut text: String = label.chars().take(FILTER_BADGE_MAX_CHARS).collect();
                text.push('…');
                (text, format!("{label}\n{remove}"))
            } else {
                (label.clone(), remove.to_string())
            };

            if ui
                .add(
                    Button::icon_text(first_char(icons::X), text)
                        .outline()
                        .accent(elegance::Accent::Blue)
                        .size(ButtonSize::Small),
                )
                .on_hover_text(tooltip)
                .clicked()
            {
                clicked = Some(index);
            }
        }
    });

    ui.add_space(FILTER_BADGES_BOTTOM_MARGIN);

    clicked
}

/// Shows the `filter` of a list page, an id and its name, when it is set, as
/// a badge that removes it, named by the locale key `filter_key`.
///
/// Returns whether the filter was removed, and so the list must be fetched
/// again.
pub fn optional_filter_badge(
    ui: &mut egui::Ui,
    filter: &mut Option<(u64, String)>,
    filter_key: &str,
) -> bool {
    let Some((_, name)) = filter.as_ref() else {
        return false;
    };

    let removed = filter_badges(ui, &[filter_label(filter_key, name)]).is_some();
    if removed {
        *filter = None;
    }
    removed
}
