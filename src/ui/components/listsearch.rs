//! The search bar of the list pages (entities, people, store locations).

use egui_phosphor::regular as icons;
use elegance::{Button, ButtonSize};
use rust_i18n::t;

use crate::utils::first_char;

/// The delay, in seconds, between the last edit of the search and the
/// search itself.
pub(crate) const LIST_SEARCH_DEBOUNCE_DELAY: f64 = 0.5;

/// What the user asked for with the search bar of a list page.
pub struct ListSearchBarResponse {
    /// The list must be fetched again: the search was reset, or edited
    /// `LIST_SEARCH_DEBOUNCE_DELAY` ago.
    pub fetch: bool,
    /// The create button was clicked.
    pub create: bool,
}

/// Shows the search bar of a list page: the `total` number of items, the
/// `search` input with its `hint`, a button to reset it, and on the right,
/// when `create_label` is given, the button that creates an item.
///
/// `last_edit` and `action_triggered` keep the time of the last edit and
/// whether it was searched for, between frames.
pub fn list_search_bar(
    ui: &mut egui::Ui,
    total: impl std::fmt::Display,
    hint: &str,
    search: &mut String,
    last_edit: &mut f64,
    action_triggered: &mut bool,
    create_label: Option<&str>,
) -> ListSearchBarResponse {
    ui.horizontal(|ui| {
        let mut fetch = false;

        ui.label(t!("total", total = total));

        ui.add_space(20.0);

        let response = ui.add(egui::TextEdit::singleline(search).hint_text(hint));
        if ui
            .add(
                Button::icon_text(
                    first_char(icons::ERASER),
                    t!("search_form_action_reset_filter").to_string(),
                )
                .outline()
                .accent(elegance::Accent::Blue)
                .size(ButtonSize::Small),
            )
            .clicked()
        {
            search.clear();
            fetch = true;
        }

        let ctx = ui.ctx();
        let now = ctx.input(|i| i.time);

        // Detect changes.
        if response.changed() {
            *last_edit = now;
            *action_triggered = false;
        }

        // Debounce logic.
        if !*action_triggered && (now - *last_edit) >= LIST_SEARCH_DEBOUNCE_DELAY {
            *action_triggered = true;
            fetch = true;
        }

        ctx.request_repaint();

        let create = create_label.is_some_and(|create_label| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    Button::icon_text(first_char(icons::MAGIC_WAND), create_label)
                        .size(ButtonSize::Medium),
                )
                .clicked()
            })
            .inner
        });

        ListSearchBarResponse { fetch, create }
    })
    .inner
}

/// Shows the `filter` of a list page, an id and its name, when it is set, as
/// a button that removes it, labelled with `label` from the name.
///
/// Returns whether the filter was removed, and so the list must be fetched
/// again.
pub fn list_filter_chip(
    ui: &mut egui::Ui,
    filter: &mut Option<(u64, String)>,
    label: impl FnOnce(&str) -> String,
) -> bool {
    let Some((_, name)) = filter.as_ref() else {
        return false;
    };

    let removed = ui
        .add(
            Button::icon_text(first_char(icons::X), label(name))
                .outline()
                .accent(elegance::Accent::Blue)
                .size(ButtonSize::Small),
        )
        .on_hover_text(t!("list_filter_remove"))
        .clicked();
    if removed {
        *filter = None;
    }
    removed
}
