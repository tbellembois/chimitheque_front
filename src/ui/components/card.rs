//! Shared building blocks of the product and storage cards.

use egui::{RichText, WidgetText};
use egui_phosphor::regular as icons;
use egui_taffy::{
    TuiBuilderLogic,
    taffy::{
        self,
        prelude::{TaffyAuto, flex, length, line},
    },
    tui,
};
use elegance::{Button, Card, Theme};

use crate::utils::first_char;

/// The horizontal gap between the columns of a card summary grid.
const CARD_SUMMARY_GRID_COLUMN_GAP: f32 = 40.0;

/// The number of columns of the card lists.
const CARD_LIST_COLUMNS: usize = 2;
/// The horizontal gap between the columns of a card list.
const CARD_LIST_COLUMN_GAP: f32 = 20.0;
/// The vertical gap between the rows of a card list.
const CARD_LIST_ROW_GAP: f32 = 10.0;
/// The distance from the bottom of a card list under which it is scrolled
/// near its bottom.
const CARD_LIST_NEAR_BOTTOM_DISTANCE: f32 = 50.0;

/// The top and bottom padding of a card of a card list.
const CARD_VERTICAL_PADDING: f32 = 10.0;

/// A card of a card list (products, storages): compact, with less vertical
/// padding than the default.
pub fn list_card(ui: &egui::Ui) -> Card {
    let padding = Theme::current(ui.ctx()).card_padding;
    Card::new().padding(egui::vec2(padding, CARD_VERTICAL_PADDING))
}

/// Shows the `title` of a card as a heading, followed by the `hints` (e.g.
/// counts or states). The title is truncated to leave the hints their room,
/// and shown whole on hover.
pub fn card_title(ui: &mut egui::Ui, title: &str, hints: Vec<RichText>) {
    let spacing = ui.spacing().item_spacing.x;
    let hints_width: f32 = hints
        .iter()
        .map(|hint| {
            WidgetText::from(hint.clone())
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Body,
                )
                .size()
                .x
                + spacing
        })
        .sum();
    ui.scope(|ui| {
        ui.set_max_width((ui.available_width() - hints_width).max(0.0));
        ui.add(egui::Label::new(Theme::current(ui.ctx()).heading_text(title)).truncate());
    });
    for hint in hints {
        ui.label(hint);
    }
}

/// Shows the button that expands (+) or shrinks (-) the card `id`, and
/// updates the `cards_shown` ids when it is clicked.
pub fn card_toggle(ui: &mut egui::Ui, cards_shown: &mut Vec<u64>, id: u64) {
    let shown = cards_shown.contains(&id);
    let icon = if shown { icons::MINUS } else { icons::PLUS };
    if ui
        .add(
            Button::icon(first_char(icon), String::new())
                .outline()
                .accent(elegance::Accent::Blue),
        )
        .clicked()
    {
        if shown {
            cards_shown.retain(|shown_id| *shown_id != id);
        } else {
            cards_shown.push(id);
        }
    }
}

/// The `egui_taffy` style of a card summary grid: a first column sized to the
/// expand button, followed by `columns` sized in proportion to their weight.
/// The columns do not depend on their content, so the summary grids of the
/// cards of a list line up.
pub fn card_summary_grid_style(columns: &[f32]) -> taffy::Style {
    let mut grid_template_columns = vec![TaffyAuto::AUTO];
    grid_template_columns.extend(columns.iter().map(|weight| flex(*weight)));
    taffy::Style {
        display: taffy::Display::Grid,
        grid_template_columns,
        gap: taffy::Size {
            width: length(CARD_SUMMARY_GRID_COLUMN_GAP),
            height: length(0.0),
        },
        size: taffy::Size {
            width: taffy::Dimension::percent(1.0),
            height: taffy::Dimension::auto(),
        },
        align_items: taffy::AlignItems::CENTER,
        ..Default::default()
    }
}

/// Shows the `items` cards, drawn by `render`, in columns of the same width
/// inside a vertical scroll area named `id_salt`.
///
/// Returns whether the list is scrolled near its bottom, to load the next
/// cards.
pub fn card_list<T>(
    ui: &mut egui::Ui,
    id_salt: &str,
    items: impl IntoIterator<Item = T>,
    mut render: impl FnMut(&mut egui::Ui, T),
) -> bool {
    let output = egui::ScrollArea::vertical()
        .id_salt(id_salt)
        .show(ui, |ui| {
            tui(ui, ui.scope_id().with(id_salt))
                .reserve_available_width()
                .style(card_list_grid_style())
                .show(|tui| {
                    for item in items {
                        tui.ui(|ui| render(ui, item));
                    }
                });
        });

    let offset = output.state.clamped_offset().y;
    let max_offset = output.content_size.y - output.inner_rect.height();
    offset >= max_offset - CARD_LIST_NEAR_BOTTOM_DISTANCE
}

/// The `egui_taffy` style of a card list: equal columns filling the available
/// width, each card taking the width of its column.
fn card_list_grid_style() -> taffy::Style {
    taffy::Style {
        display: taffy::Display::Grid,
        grid_template_columns: vec![flex(1.0); CARD_LIST_COLUMNS],
        gap: taffy::Size {
            width: length(CARD_LIST_COLUMN_GAP),
            height: length(CARD_LIST_ROW_GAP),
        },
        size: taffy::Size {
            width: taffy::Dimension::percent(1.0),
            height: taffy::Dimension::auto(),
        },
        align_items: taffy::AlignItems::START,
        justify_items: taffy::AlignItems::STRETCH,
        ..Default::default()
    }
}

/// The `egui_taffy` style of a card summary grid cell, placed at `row` and
/// `column` (from 1), so that a missing field leaves its cell empty.
pub fn card_summary_grid_cell(row: i16, column: i16) -> taffy::Style {
    taffy::Style {
        grid_row: line(row),
        grid_column: line(column),
        ..Default::default()
    }
}

/// Shows a card field: its name in italics, followed by its value.
pub fn field(ui: &mut egui::Ui, name: &str, value: impl Into<WidgetText>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(name).italics());
        ui.label(value);
    });
}

/// Shows a card field on a single line, in the width the grid gives it: a
/// value too long for it is truncated, and shown whole on hover, so that it
/// does not overlap the next field.
pub fn grid_field(ui: &mut egui::Ui, name: &str, value: impl Into<WidgetText>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(name).italics());
        ui.add(egui::Label::new(value).truncate());
    });
}

/// Shows an optional text field of a card, when it is set and not empty.
pub fn optional_field(ui: &mut egui::Ui, name: &str, value: Option<String>) {
    if let Some(value) = value
        && !value.is_empty()
    {
        field(ui, name, value);
    }
}
