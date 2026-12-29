use chimitheque_types::{permission::ProtectedItem, storage::Storage};
use egui::{RichText, TextBuffer};
use egui_phosphor::regular as icons;
use egui_taffy::{TuiBuilderLogic, tui};
use elegance::{Accent, Button, Theme};
use rust_i18n::t;

use crate::ui::app::App;
use crate::ui::components::card::{
    card_summary_grid_cell, card_summary_grid_style, card_title, card_toggle, grid_field, list_card,
};
use crate::ui::state::{Action, Page};
use crate::utils::{first_char, hint_color};

pub fn render_storage_label(app: &mut App, ui: &mut egui::Ui, storage: &Storage) {
    let storage_id = storage.storage_id.unwrap_or_default();
    let storage_card_shown = app.storage_state.storage_cards_shown.contains(&storage_id);
    // A history row, an earlier version of a storage, can not be changed.
    let is_history = storage.storage.is_some();

    let hint_color = hint_color(ui);

    list_card(ui).show(ui, |ui| {
        ui.vertical(|ui| {
            // The button to toggle the storage card shown state, then the
            // product name, and its barecode, as the number of storages of a
            // product card, and the states of the storage: archived, earlier
            // version, borrowed.
            ui.horizontal(|ui| {
                card_toggle(ui, &mut app.storage_state.storage_cards_shown, storage_id);

                let mut states = Vec::new();
                if let Some(storage_barecode) = &storage.storage_barecode
                    && !storage_barecode.is_empty()
                {
                    states.push(
                        RichText::new(format!(
                            "[ {}: {storage_barecode} ]",
                            t!("storage_label_barecode")
                        ))
                        .color(hint_color),
                    );
                }
                if storage.storage_archive {
                    states.push(
                        RichText::new(format!("{} {}", icons::ARCHIVE, t!("storage_card_archive")))
                            .color(hint_color),
                    );
                }
                if is_history {
                    states.push(
                        RichText::new(format!(
                            "{} {}",
                            icons::CLOCK_COUNTER_CLOCKWISE,
                            t!("storage_card_history_version")
                        ))
                        .color(hint_color),
                    );
                }
                if let Some(borrowing) = &storage.borrowing {
                    states.push(
                        RichText::new(format!(
                            "{} {}",
                            icons::HAND_ARROW_DOWN,
                            t!(
                                "storage_card_borrowed_by",
                                person = borrowing.borrower.person_email
                            )
                        ))
                        .color(Theme::current(ui.ctx()).palette.amber),
                    );
                } else if storage.storage_borrowed {
                    // Lent by someone else, who alone sees the borrower.
                    states.push(
                        RichText::new(format!(
                            "{} {}",
                            icons::HAND_ARROW_DOWN,
                            t!("storage_card_borrowed")
                        ))
                        .color(hint_color),
                    );
                }
                card_title(ui, &storage.product.name.name_label, states);
            });

            // The summary fields, in a grid with the same columns in every
            // card, so that the cards of the list line up: batch number,
            // store location, quantity and modification date. Its
            // first column, under the toggle button, is left empty.
            tui(ui, ui.scope_id().with(("storage_label_grid", storage_id)))
                .reserve_available_width()
                .style(card_summary_grid_style(&[1.0, 1.5, 1.0, 1.5]))
                .show(|tui| {
                    if let Some(storage_batch_number) = &storage.storage_batch_number
                        && !storage_batch_number.is_empty()
                    {
                        tui.style(card_summary_grid_cell(1, 2)).ui(|ui| {
                            grid_field(
                                ui,
                                &t!("storage_label_batch_number"),
                                storage_batch_number.as_str(),
                            );
                        });
                    }

                    tui.style(card_summary_grid_cell(1, 3)).ui(|ui| {
                        ui.add(
                            egui::Label::new(storage.store_location.store_location_name.as_str())
                                .truncate(),
                        );
                    });

                    if let Some(quantity) = storage.storage_quantity {
                        tui.style(card_summary_grid_cell(1, 4)).ui(|ui| {
                            ui.add(
                                egui::Label::new(format!(
                                    "{} {}",
                                    quantity,
                                    storage
                                        .unit_quantity
                                        .as_ref()
                                        .map_or("", |unit| unit.unit_label.as_str())
                                ))
                                .truncate(),
                            );
                        });
                    }

                    // On a single line, truncated rather than wrapped: egui_taffy
                    // measures a wrapped label as narrow as its longest word.
                    tui.style(card_summary_grid_cell(1, 5)).ui(|ui| {
                        ui.add(
                            egui::Label::new(
                                storage
                                    .storage_modification_date
                                    .format(t!("date_format").as_str())
                                    .to_string(),
                            )
                            .truncate(),
                        );
                    });
                });

            if storage_card_shown {
                ui.separator();

                // History rows have no actions.
                if !is_history {
                    // The action buttons, from right to left: history, delete,
                    // archive or restore, borrow or return, clone and edit, each
                    // if the connected user may do it. On more lines when they
                    // do not fit, for the card to keep the width of its column.
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true),
                        |ui| {
                            // The storage, as named in the confirmation and borrow dialogs.
                            let description = match &storage.storage_barecode {
                                Some(barecode) if !barecode.is_empty() => {
                                    format!("{} ({barecode})", storage.product.name.name_label)
                                }
                                _ => storage.product.name.name_label.clone(),
                            };
                            let permissions = app.permissions.clone();

                            // The storage and its earlier versions, in the storage list.
                            if storage.storage_hc > 0
                                && app.has_permission(
                                    &ProtectedItem::Storages,
                                    None,
                                    &ehttp::Method::GET,
                                    &permissions,
                                )
                                && ui
                                    .add(
                                        Button::icon_text(
                                            first_char(icons::CLOCK_COUNTER_CLOCKWISE),
                                            t!(
                                                "storage_label_action_history",
                                                count = storage.storage_hc
                                            )
                                            .to_string(),
                                        )
                                        .outline()
                                        .accent(Accent::Blue),
                                    )
                                    .clicked()
                            {
                                app.storage_state.history_storage_id = Some(storage_id);
                                app.search_form.search_offset = 0;
                                app.state.action.push_back(Action::GetStorages(false));
                            }

                            // Deleting asks for a confirmation, in the storage list page.
                            if app.has_permission(
                                &ProtectedItem::Storages,
                                Some(storage_id),
                                &ehttp::Method::DELETE,
                                &permissions,
                            ) && ui
                                .add(
                                    Button::icon_text(
                                        first_char(icons::TRASH),
                                        t!("storage_label_action_delete").to_string(),
                                    )
                                    .outline()
                                    .accent(Accent::Red),
                                )
                                .clicked()
                            {
                                app.storage_state.delete_storage =
                                    Some((storage_id, description.clone()));
                            }

                            // Archiving is checked on the backend like deleting.
                            let (archive_icon, archive_label, archive_accent) =
                                if storage.storage_archive {
                                    (
                                        icons::ARROW_COUNTER_CLOCKWISE,
                                        t!("storage_label_action_restore"),
                                        Accent::Green,
                                    )
                                } else {
                                    (
                                        icons::ARCHIVE,
                                        t!("storage_label_action_archive"),
                                        Accent::Amber,
                                    )
                                };
                            if app.has_permission(
                                &ProtectedItem::Storages,
                                Some(storage_id),
                                &ehttp::Method::DELETE,
                                &permissions,
                            ) && ui
                                .add(
                                    Button::icon_text(
                                        first_char(archive_icon),
                                        archive_label.to_string(),
                                    )
                                    .accent(archive_accent),
                                )
                                .clicked()
                            {
                                app.state.action.push_back(Action::ToggleStorageArchive {
                                    storage_id,
                                    archived: storage.storage_archive,
                                });
                            }

                            // A storage is borrowed by the people who read it; the backend checks it
                            // like reading the storage. A borrowed storage is returned with its
                            // borrower; an archived storage can not be lent.
                            if app.has_permission(
                                &ProtectedItem::Storages,
                                Some(storage_id),
                                &ehttp::Method::GET,
                                &permissions,
                            ) {
                                if let Some(borrowing) = &storage.borrowing {
                                    if ui
                                        .add(
                                            Button::icon_text(
                                                first_char(icons::HAND_ARROW_UP),
                                                t!("storage_label_action_return").to_string(),
                                            )
                                            .accent(Accent::Amber),
                                        )
                                        .clicked()
                                    {
                                        app.state.action.push_back(Action::ToggleBorrowing {
                                            storage_id,
                                            borrower_id: borrowing
                                                .borrower
                                                .person_id
                                                .unwrap_or_default(),
                                            borrower_email: borrowing.borrower.person_email.clone(),
                                            comment: String::new(),
                                        });
                                    }
                                } else if !storage.storage_archive
                                    && !storage.storage_borrowed
                                    && ui
                                        .add(
                                            Button::icon_text(
                                                first_char(icons::HAND_ARROW_DOWN),
                                                t!("storage_label_action_borrow").to_string(),
                                            )
                                            .outline()
                                            .accent(Accent::Blue),
                                        )
                                        .clicked()
                                {
                                    app.borrow_storage_form.open(
                                        storage_id,
                                        description,
                                        storage
                                            .store_location
                                            .entity
                                            .as_ref()
                                            .and_then(|entity| entity.entity_id),
                                    );
                                }
                            }

                            if app.has_permission(
                                &ProtectedItem::Storages,
                                None,
                                &ehttp::Method::POST,
                                &permissions,
                            ) && ui
                                .add(
                                    Button::icon_text(
                                        first_char(icons::COPY),
                                        t!("storage_label_action_clone").to_string(),
                                    )
                                    .outline()
                                    .accent(Accent::Blue),
                                )
                                .clicked()
                            {
                                app.create_storage_form.fill_from_storage(storage, true);
                                app.state.active_page = Page::StorageCreate;
                            }

                            if app.has_permission(
                                &ProtectedItem::Storages,
                                Some(storage_id),
                                &ehttp::Method::PUT,
                                &permissions,
                            ) && ui
                                .add(
                                    Button::icon_text(
                                        first_char(icons::PENCIL),
                                        t!("storage_label_action_edit").to_string(),
                                    )
                                    .outline()
                                    .accent(Accent::Blue),
                                )
                                .clicked()
                            {
                                app.create_storage_form.fill_from_storage(storage, false);
                                app.state.active_page = Page::StorageCreate;
                            }
                        },
                    );

                    ui.separator();
                }

                ui.label(t!("storage_label_details"));
            }
        });
    });
}
