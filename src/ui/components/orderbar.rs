//! The bar of the card list pages (products, storages) that shows the number
//! of results and chooses their order.

use std::borrow::Cow;

use egui::{RichText, TextWrapMode};
use egui_taffy::{
    Tui, TuiBuilderLogic,
    taffy::{self, prelude::length},
    tui,
};
use rust_i18n::t;

use crate::types::GenericOrder;

/// The horizontal gap between the groups of the order bar.
const ORDER_BAR_GROUP_GAP: f32 = 20.0;

/// Shows the order bar `id_salt`: the `showing` number of results, then
/// the `order_by_options` (value and label) to choose `order_by` from, and
/// the ascending or descending `order`.
///
/// Returns whether the order changed, and the list must be fetched again.
pub fn order_bar<T: PartialEq + Clone>(
    ui: &mut egui::Ui,
    id_salt: &str,
    showing: &str,
    order_by: &mut T,
    order_by_options: &[(T, Cow<'_, str>)],
    order: &mut GenericOrder,
) -> bool {
    let item_gap = ui.spacing().item_spacing.x;
    let mut changed = false;

    // A single row, so that it wraps between items rather than inside groups.
    // The labels and buttons do not wrap their text: egui_taffy measures them
    // by drawing them, and a wrapped text would make them as narrow as their
    // longest word.
    tui(ui, ui.scope_id().with(id_salt))
        .reserve_available_width()
        .style(bar_style(item_gap))
        .show(|tui| {
            tui.wrap_mode(TextWrapMode::Extend).label(showing);
            group_spacer(tui);
            tui.wrap_mode(TextWrapMode::Extend)
                .label(RichText::new(t!("order_by")).underline());
            group_spacer(tui);

            for (value, label) in order_by_options {
                changed |= tui.wrap_mode(TextWrapMode::Extend).ui(|ui| {
                    ui.selectable_value(order_by, value.clone(), label.as_ref())
                        .clicked()
                });
            }

            group_spacer(tui);

            for (value, label) in [
                (GenericOrder::Asc, t!("order_asc")),
                (GenericOrder::Desc, t!("order_desc")),
            ] {
                changed |= tui
                    .wrap_mode(TextWrapMode::Extend)
                    .ui(|ui| ui.selectable_value(order, value, label.as_ref()).clicked());
            }
        });

    changed
}

/// Adds a space of `ORDER_BAR_GROUP_GAP` between two groups of the order bar.
fn group_spacer(tui: &mut Tui) {
    tui.style(taffy::Style {
        size: taffy::Size {
            width: length(ORDER_BAR_GROUP_GAP),
            height: taffy::Dimension::auto(),
        },
        ..Default::default()
    })
    .add_empty();
}

/// The `egui_taffy` style of the order bar: a row of items separated by
/// `gap`, wrapped when it does not fit the page.
fn bar_style(gap: f32) -> taffy::Style {
    taffy::Style {
        display: taffy::Display::Flex,
        flex_direction: taffy::FlexDirection::Row,
        flex_wrap: taffy::FlexWrap::Wrap,
        align_items: taffy::AlignItems::CENTER,
        gap: taffy::Size {
            width: length(gap),
            height: length(gap),
        },
        ..Default::default()
    }
}
