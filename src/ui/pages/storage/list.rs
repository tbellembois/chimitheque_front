use egui_phosphor::regular as icons;
use egui_taffy::TuiBuilderLogic;
use elegance::{Accent, Button, ButtonSize};
use rust_i18n::t;

use crate::{
    labels::MAX_PRINTED_LABELS,
    types::StoragesOrderBy,
    ui::{
        app::App,
        components::{
            card::card_list,
            confirmdelete::confirm_delete,
            orderbar::{group_spacer, order_bar},
            storagelabel::render_storage_label,
            toolbar::toolbar,
        },
        state::Action,
    },
    utils::first_char,
};

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    if let Ok(maybe_storages_and_count) = app.get_storages_and_count()
        && let Some((storages, count)) = maybe_storages_and_count
    {
        // The toolbar only holds the button that leaves a storage history.
        if app.storage_state.history_storage_id.is_some() {
            toolbar(ui, "storages_toolbar", |tui| {
                // Back to the storages of the search form from a storage history.
                if tui.ui(|ui| {
                    ui.add(
                        Button::icon_text(
                            first_char(icons::ARROW_U_UP_LEFT),
                            t!("storages_leave_history").to_string(),
                        )
                        .accent(Accent::Amber)
                        .size(ButtonSize::Medium),
                    )
                    .clicked()
                }) {
                    app.storage_state.history_storage_id = None;
                    app.search_form.search_offset = 0;
                    app.state.action.push_back(Action::GetStorages(false));
                }
            });

            ui.add_space(20.0);
        }

        let showing = t!(
            "search_results_showing",
            showing = storages.len(),
            total = count,
        );
        // Copied, as the buttons of the bar need the whole app.
        let mut order_by = app.storage_state.storages_order_by.clone();
        let mut order = app.storage_state.storages_order.clone();
        if order_bar(
            ui,
            "storages_order_bar",
            &showing,
            &mut order_by,
            &[
                (StoragesOrderBy::Product, t!("storage_card_product")),
                (
                    StoragesOrderBy::StoreLocation,
                    t!("storage_card_store_location"),
                ),
                (
                    StoragesOrderBy::BatchNumber,
                    t!("storage_card_batch_number"),
                ),
                (
                    StoragesOrderBy::ModificationDate,
                    t!("storage_card_modification_date"),
                ),
            ],
            &mut order,
            |tui| {
                if tui.ui(|ui| {
                    ui.add(
                        Button::icon_text(first_char(icons::EXPORT), t!("export").to_string())
                            .outline()
                            .accent(Accent::Blue)
                            .size(ButtonSize::Medium),
                    )
                    .clicked()
                }) {
                    app.state.action.push_back(Action::ExportStorages);
                }

                // The labels of all the storages of the list, not of a
                // storage history, up to `MAX_PRINTED_LABELS`: beyond, the list
                // is to be filtered first.
                if app.storage_state.history_storage_id.is_none()
                    && tui.ui(|ui| {
                        ui.add(
                            Button::icon_text(
                                first_char(icons::PRINTER),
                                t!("storage_print_labels").to_string(),
                            )
                            .outline()
                            .accent(Accent::Blue)
                            .size(ButtonSize::Medium)
                            .disabled_reason(
                                (count > MAX_PRINTED_LABELS).then(|| {
                                    t!("storage_print_labels_too_many", max = MAX_PRINTED_LABELS)
                                        .to_string()
                                }),
                            ),
                        )
                        .clicked()
                    })
                {
                    app.state.action.push_back(Action::PrintStorageLabels);
                }

                let archives_label = if app.storage_state.storages_show_archives {
                    t!("storages_hide_archives")
                } else {
                    t!("storages_show_archives")
                };
                if tui.ui(|ui| {
                    ui.add(
                        Button::icon_text(first_char(icons::ARCHIVE), archives_label.to_string())
                            .outline()
                            .accent(Accent::Blue),
                    )
                    .clicked()
                }) {
                    app.state.action.push_back(Action::GetStorages(false));
                    app.storage_state.storages_show_archives =
                        !app.storage_state.storages_show_archives;
                }

                // The search form buttons, apart from the list buttons.
                if !app.search_form.is_expanded {
                    group_spacer(tui);
                }

                if !app.search_form.is_expanded
                    && tui.ui(|ui| {
                        ui.add(
                            Button::icon(
                                first_char(icons::ARROWS_OUT),
                                t!("search_form_expand").to_string(),
                            )
                            .outline()
                            .accent(Accent::Blue)
                            .size(ButtonSize::Medium),
                        )
                        .clicked()
                    })
                {
                    app.search_form.is_expanded = true;
                }

                if !app.search_form.is_expanded
                    && tui.ui(|ui| {
                        ui.add(
                            Button::icon(
                                first_char(icons::ERASER),
                                t!("search_form_action_reset_filter").to_string(),
                            )
                            .outline()
                            .accent(Accent::Blue)
                            .size(ButtonSize::Medium),
                        )
                        .clicked()
                    })
                {
                    app.search_form.reset_filters();
                    app.state.action.push_back(Action::GetStorages(false));
                }
            },
        ) {
            app.storage_state.storages_order_by = order_by;
            app.storage_state.storages_order = order;
            app.state.action.push_back(Action::GetStorages(false));
        }

        ui.add_space(20.0);

        // The filters of the search, as badges that remove them. A storage
        // history does not depend on the search.
        if app.storage_state.history_storage_id.is_none() {
            let product_name = storages
                .iter()
                .find(|storage| {
                    storage.product.product_id.is_some()
                        && storage.product.product_id == app.search_form.search_product_id
                })
                .map(|storage| storage.product.name.name_label.as_str());
            if app.search_form.render_filter_badges(ui, product_name) {
                app.state.action.push_back(Action::GetStorages(false));
            }
        }

        let loaded = storages.len();
        let near_bottom = card_list(ui, "storages", storages, |ui, storage| {
            render_storage_label(app, ui, &storage);
        });

        if near_bottom && !app.state.scrollarea_was_near_bottom && count > 0 {
            // After the loaded ones, some of which may have left the list.
            app.search_form.search_offset = loaded;

            app.state.action.push_back(Action::GetStorages(true));
        }

        app.state.scrollarea_was_near_bottom = near_bottom;
    }

    // The storage to delete, once the user confirms it.
    let message = app
        .storage_state
        .delete_storage
        .as_ref()
        .map(|(_, description)| t!("storage_delete_confirm", storage = description).to_string())
        .unwrap_or_default();
    if let Some(storage_id) = confirm_delete(
        ui,
        "delete_storage",
        &mut app.storage_state.delete_storage,
        &t!("storage_delete_title"),
        &message,
    ) {
        app.state
            .action
            .push_back(Action::DeleteStorage(storage_id));
    }

    // The storage to lend, if any.
    let state = &mut app.state;
    app.borrow_storage_form.render(ui.ctx(), state);
}
