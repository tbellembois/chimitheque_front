//! The tables of the list pages (entities, people, store locations).
//!
//! Each row is a grid with the same columns, so the rows line up and each one
//! is as high as its content.

use egui_taffy::{
    Tui, TuiBuilderLogic,
    taffy::{self, GridTemplateComponent, prelude::length},
    tui,
};

use crate::types::GenericOrder;

/// The width of the actions column of a list table.
pub const LIST_TABLE_ACTIONS_WIDTH: f32 = 120.0;
/// The width of the actions column of a list table whose actions are behind
/// a toggle button: the toggle and 4 small action buttons.
pub const LIST_TABLE_TOGGLED_ACTIONS_WIDTH: f32 = LIST_TABLE_ACTIONS_WIDTH + 50.0;
/// The horizontal gap between the columns of a list table.
const LIST_TABLE_COLUMN_GAP: f32 = 20.0;
/// The space around the content of a list table row.
const LIST_TABLE_ROW_PADDING: f32 = 10.0;

/// Shows the header row `id_salt` of a list table with `columns`:
/// `add_cells` adds its cells, one per column.
pub fn list_table_header(
    ui: &mut egui::Ui,
    id_salt: &str,
    columns: &[GridTemplateComponent<String>],
    add_cells: impl FnOnce(&mut Tui),
) {
    tui(ui, ui.scope_id().with(id_salt))
        .reserve_available_width()
        .style(row_style(columns))
        .show(add_cells);
}

/// Shows the `rows` of a list table with `columns`, striped, inside a
/// vertical scroll area named `id_salt`: `add_cells` adds the cells of a row,
/// one per column.
pub fn list_table_rows<T>(
    ui: &mut egui::Ui,
    id_salt: &str,
    columns: &[GridTemplateComponent<String>],
    rows: impl IntoIterator<Item = T>,
    mut add_cells: impl FnMut(&mut Tui, T),
) {
    let stripe_color = ui.visuals().faint_bg_color;

    egui::ScrollArea::vertical()
        .id_salt(id_salt)
        .show(ui, |ui| {
            tui(ui, ui.scope_id().with(id_salt))
                .reserve_available_width()
                .style(taffy::Style {
                    display: taffy::Display::Flex,
                    flex_direction: taffy::FlexDirection::Column,
                    size: taffy::Size {
                        width: taffy::Dimension::percent(1.0),
                        height: taffy::Dimension::auto(),
                    },
                    ..Default::default()
                })
                .show(|tui| {
                    for (index, row) in rows.into_iter().enumerate() {
                        let striped = index % 2 == 1;
                        tui.style(row_style(columns)).add_with_background_ui(
                            |ui, container| {
                                if striped {
                                    ui.painter().rect_filled(
                                        container.full_container(),
                                        0.0,
                                        stripe_color,
                                    );
                                }
                            },
                            |tui, ()| add_cells(tui, row),
                        );
                    }
                });
        });
}

/// Adds the `label` header cell of a column that sorts the list, and toggles
/// `order` when it is clicked.
///
/// Returns whether it was clicked, and the list must be fetched again.
pub fn sort_header_cell(tui: &mut Tui, label: &str, order: &mut GenericOrder) -> bool {
    let clicked = tui.ui(|ui| ui.link(label).clicked());
    if clicked {
        order.toggle();
    }
    clicked
}

/// The `egui_taffy` style of a list table row: `columns` filling the
/// available width.
fn row_style(columns: &[GridTemplateComponent<String>]) -> taffy::Style {
    taffy::Style {
        display: taffy::Display::Grid,
        grid_template_columns: columns.to_vec(),
        gap: taffy::Size {
            width: length(LIST_TABLE_COLUMN_GAP),
            height: length(0.0),
        },
        padding: length(LIST_TABLE_ROW_PADDING),
        size: taffy::Size {
            width: taffy::Dimension::percent(1.0),
            height: taffy::Dimension::auto(),
        },
        align_items: taffy::AlignItems::CENTER,
        ..Default::default()
    }
}
