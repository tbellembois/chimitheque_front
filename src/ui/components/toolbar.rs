//! The action toolbar of the list pages.

use egui_taffy::{
    Tui, TuiBuilderLogic,
    taffy::{self, prelude::length},
    tui,
};

/// The width of the space between two groups of toolbar buttons.
pub const TOOLBAR_GROUP_GAP: f32 = 20.0;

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

/// Adds a space of `TOOLBAR_GROUP_GAP` between two groups of toolbar buttons.
pub fn toolbar_spacer(tui: &mut Tui) {
    tui.style(taffy::Style {
        size: taffy::Size {
            width: length(TOOLBAR_GROUP_GAP),
            height: taffy::Dimension::auto(),
        },
        ..Default::default()
    })
    .add_empty();
}
