use chimitheque_types::storage::Storage;
use egui::{RichText, TextBuffer};
use egui_phosphor_icons::icons;
use egui_taffy::{TuiBuilderLogic, tui};
use elegance::Card;
use rust_i18n::t;

use crate::ui::app::App;
use crate::ui::components::card::{
    card_summary_grid_cell, card_summary_grid_style, card_toggle, grid_field,
};

pub fn render_storage_label(app: &mut App, ui: &mut egui::Ui, storage: Storage) {
    let storage_id = storage.storage_id.unwrap_or_default();
    let storage_card_shown = app.storage_state.storage_cards_shown.contains(&storage_id);

    let hint_color = ui.visuals().weak_text_color.unwrap_or_else(|| {
        let text_color = ui.visuals().text_color();
        text_color.gamma_multiply(ui.visuals().weak_text_alpha)
    });

    Card::new().show(ui, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [ui.available_width(), 0.0],
                    egui::Label::new(storage.product.name.name_label)
                        .wrap_mode(egui::TextWrapMode::Truncate),
                );

                if storage.storage_archive {
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            icons::ARCHIVE.fill().text(),
                            t!("storage_card_archive")
                        ))
                        .color(hint_color),
                    );
                }
            });

            // The summary fields, in a grid with the same columns in every
            // card, so that the cards of the list line up: batch number,
            // barecode, store location, quantity and modification date.
            tui(ui, ui.scope_id().with(("storage_label_grid", storage_id)))
                .reserve_available_width()
                .style(card_summary_grid_style(&[1.0, 1.0, 2.0, 1.0, 1.0]))
                .show(|tui| {
                    tui.style(card_summary_grid_cell(1, 1)).ui(|ui| {
                        card_toggle(
                            ui,
                            &mut app.storage_state.storage_cards_shown,
                            storage_id,
                            true,
                        );
                    });

                    if let Some(storage_batch_number) = storage.storage_batch_number
                        && !storage_batch_number.is_empty()
                    {
                        tui.style(card_summary_grid_cell(1, 2)).ui(|ui| {
                            grid_field(ui, &t!("storage_label_batch_number"), storage_batch_number);
                        });
                    }

                    if let Some(storage_barecode) = storage.storage_barecode
                        && !storage_barecode.is_empty()
                    {
                        tui.style(card_summary_grid_cell(1, 3)).ui(|ui| {
                            grid_field(ui, &t!("storage_label_barecode"), storage_barecode);
                        });
                    }

                    tui.style(card_summary_grid_cell(1, 4)).ui(|ui| {
                        ui.label(storage.store_location.store_location_name);
                    });

                    if let Some(quantity) = storage.storage_quantity {
                        tui.style(card_summary_grid_cell(1, 5)).ui(|ui| {
                            ui.label(format!(
                                "{} {}",
                                quantity,
                                storage.unit_quantity.unwrap_or_default().unit_label
                            ));
                        });
                    }

                    tui.style(card_summary_grid_cell(1, 6)).ui(|ui| {
                        ui.label(
                            storage
                                .storage_modification_date
                                .format(t!("date_format").as_str())
                                .to_string(),
                        );
                    });
                });

            if storage_card_shown {
                ui.separator();

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(t!("storage_label_actions"));
                });

                ui.separator();

                ui.label(t!("storage_label_details"));
            }
        });
    });
}
