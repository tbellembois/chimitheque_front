use egui_phosphor::regular as icons;
use egui_taffy::TuiBuilderLogic;
use elegance::{Accent, Button, ButtonSize, Modal};
use rust_i18n::t;

use crate::{
    types::StoragesOrderBy,
    ui::{
        app::App,
        components::{
            card::card_list,
            orderbar::order_bar,
            storagelabel::render_storage_label,
            toolbar::{toolbar, toolbar_spacer},
        },
        state::{Action, Page},
    },
    utils::first_char,
};

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    if let Ok(maybe_storages_and_count) = app.get_storages_and_count()
        && let Some((storages, count)) = maybe_storages_and_count
    {
        toolbar(ui, "storages_toolbar", |tui| {
            if !app.search_form.is_expanded
                && tui.ui(|ui| {
                    ui.add(
                        Button::icon_text(
                            first_char(icons::ARROWS_OUT),
                            t!("search_form_expand").to_string(),
                        )
                        .accent(Accent::Green)
                        .size(ButtonSize::Large),
                    )
                    .clicked()
                })
            {
                app.search_form.is_expanded = true;
            }

            // Back to the storages of the search form from a storage history.
            if app.storage_state.history_storage_id.is_some()
                && tui.ui(|ui| {
                    ui.add(
                        Button::icon_text(
                            first_char(icons::ARROW_U_UP_LEFT),
                            t!("storages_leave_history").to_string(),
                        )
                        .accent(Accent::Amber)
                        .size(ButtonSize::Large),
                    )
                    .clicked()
                })
            {
                app.storage_state.history_storage_id = None;
                app.search_form.search_offset = 0;
                app.state.action.push_back(Action::GetStorages(false));
            }

            toolbar_spacer(tui);

            if tui.ui(|ui| {
                ui.add(
                    Button::icon_text(first_char(icons::EXPORT), t!("export").to_string())
                        .size(ButtonSize::Medium),
                )
                .clicked()
            }) {
                app.state.action.push_back(Action::ExportStorages);
            }

            if app.has_permission(
                &chimitheque_types::permission::ProtectedItem::Products,
                None,
                &ehttp::Method::GET,
                &app.permissions.clone(),
            ) && tui.ui(|ui| {
                ui.add(
                    Button::icon_text(
                        first_char(icons::TAG),
                        t!("switch_to_product_view").to_string(),
                    )
                    .size(ButtonSize::Medium),
                )
                .clicked()
            }) {
                app.state.action.push_back(Action::GetProducts(false));
                app.state.active_page = Page::ProductList;
            }

            let archives_label = if app.storage_state.storages_show_archives {
                t!("storages_hide_archives")
            } else {
                t!("storages_show_archives")
            };
            if tui.ui(|ui| {
                ui.add(Button::icon_text(
                    first_char(icons::ARCHIVE),
                    archives_label.to_string(),
                ))
                .clicked()
            }) {
                app.state.action.push_back(Action::GetStorages(false));
                app.storage_state.storages_show_archives =
                    !app.storage_state.storages_show_archives;
            }
        });

        ui.add_space(20.0);

        let showing = t!(
            "search_results_showing",
            showing = app.search_form.search_limit + app.search_form.search_offset,
            total = count,
        );
        if order_bar(
            ui,
            "storages_order_bar",
            &showing,
            &mut app.storage_state.storages_order_by,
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
            &mut app.storage_state.storages_order,
        ) {
            app.state.action.push_back(Action::GetStorages(false));
        }

        ui.add_space(20.0);

        let near_bottom = card_list(ui, "storages", storages, |ui, storage| {
            render_storage_label(app, ui, &storage);
        });

        if near_bottom && !app.state.scrollarea_was_near_bottom && count > 0 {
            app.search_form.search_offset += app.search_form.search_limit;

            app.state.action.push_back(Action::GetStorages(true));
        }

        app.state.scrollarea_was_near_bottom = near_bottom;
    }

    // The storage to delete, once the user confirms it.
    if let Some((storage_id, description)) = app.storage_state.delete_storage.clone() {
        let mut open = true;
        let mut confirmed = false;
        let mut cancelled = false;
        Modal::new("delete_storage", &mut open)
            .heading(t!("storage_delete_title").to_string())
            .header_icon(icons::TRASH)
            .header_accent(Accent::Red)
            .alert(true)
            .show(ui.ctx(), |ui| {
                ui.label(t!("storage_delete_confirm", storage = description));
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    confirmed = ui
                        .add(
                            Button::icon_text(
                                first_char(icons::TRASH),
                                t!("storage_delete_action_delete").to_string(),
                            )
                            .accent(Accent::Red),
                        )
                        .clicked();
                    cancelled = ui
                        .add(Button::icon_text(
                            first_char(icons::X),
                            t!("storage_delete_action_cancel").to_string(),
                        ))
                        .clicked();
                });
            });
        if confirmed {
            app.state
                .action
                .push_back(Action::DeleteStorage(storage_id));
        }
        if confirmed || cancelled || !open {
            app.storage_state.delete_storage = None;
        }
    }

    // The storage to lend, if any.
    let state = &mut app.state;
    app.borrow_storage_form.render(ui.ctx(), state);
}
