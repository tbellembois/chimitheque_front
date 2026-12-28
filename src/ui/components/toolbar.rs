//! The action toolbar of the list pages.

use egui_taffy::{
    Tui,
    taffy::{self, prelude::length},
    tui,
};

/// Shows the action toolbar `id_salt` of a list page, aligned to the right of
/// the page: `add_buttons` adds its buttons, in the order they are shown.
pub fn toolbar(ui: &mut egui::Ui, id_salt: &str, add_buttons: impl FnOnce(&mut Tui)) {
    let gap = ui.spacing().item_spacing.x;

    tui(ui, ui.scope_id().with(id_salt))
        .reserve_available_width()
        .style(taffy::Style {
            display: taffy::Display::Flex,
            flex_direction: taffy::FlexDirection::Row,
            flex_wrap: taffy::FlexWrap::Wrap,
            justify_content: taffy::JustifyContent::END,
            align_items: taffy::AlignItems::CENTER,
            gap: taffy::Size {
                width: length(gap),
                height: length(gap),
            },
            size: taffy::Size {
                width: taffy::Dimension::percent(1.0),
                height: taffy::Dimension::auto(),
            },
            ..Default::default()
        })
        .show(add_buttons);
}
