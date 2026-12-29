use chimitheque_types::permission::ProtectedItem;

use crate::{
    types::StoreLocationsOrderBy,
    ui::{
        app::App,
        components::{
            card::card_toggle,
            confirmdelete::confirm_delete,
            listsearch::{entity_filter_chip, list_search_bar},
            listtable::{
                LIST_TABLE_TOGGLED_ACTIONS_WIDTH, list_table_header, list_table_rows,
                sort_header_cell,
            },
            toolbar::toolbar,
        },
        state::{Action, Page},
    },
    utils::{first_char, hint_color, html_color_to_egui},
};
use egui::RichText;
use egui_phosphor::regular as icons;
use egui_select2::select2::SelectItem;
use egui_taffy::{
    TuiBuilderLogic,
    taffy::prelude::{flex, length, percent},
};
use elegance::{Accent, Button, ButtonSize};
use rust_i18n::t;

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    let hint_color = hint_color(ui);

    toolbar(ui, "storelocations_toolbar", |tui| {
        if app.has_permission(
            &chimitheque_types::permission::ProtectedItem::StoreLocations,
            None,
            &ehttp::Method::POST,
            &app.permissions.clone(),
        ) && tui.ui(|ui| {
            ui.add(
                Button::icon_text(
                    first_char(icons::MAGIC_WAND),
                    t!("storelocation_create").to_string(),
                )
                .size(ButtonSize::Medium),
            )
            .clicked()
        }) {
            app.create_store_location_form.reset_form();
            app.state.active_page = Page::StorelocationCreate;
        }
    });

    ui.add_space(20.0);

    if let Ok(maybe_store_locations_and_count) = app.get_store_locations_and_count()
        && let Some((store_locations, count)) = maybe_store_locations_and_count
    {
        let state = &mut app.store_location_state;

        if list_search_bar(
            ui,
            count,
            &t!("storelocation_search_hint"),
            &mut state.search_store_location,
            &mut state.search_store_location_last_edit,
            &mut state.search_store_location_action_triggered,
        ) {
            app.state.action.push_back(Action::GetStorelocations);
        }

        if entity_filter_chip(ui, &mut state.filter_entity) {
            app.state.action.push_back(Action::GetStorelocations);
        }

        ui.add_space(20.0);

        // The parent, the name, the entity, and the actions.
        let columns = [
            percent(0.25),
            flex(1.0),
            percent(0.2),
            length(LIST_TABLE_TOGGLED_ACTIONS_WIDTH),
        ];

        list_table_header(ui, "storelocations_header", &columns, |tui| {
            for (order_by, label) in [
                (StoreLocationsOrderBy::Parent, t!("storelocation_parent")),
                (StoreLocationsOrderBy::Name, t!("storelocation_name")),
                (StoreLocationsOrderBy::Entity, t!("storelocation_entity")),
            ] {
                if sort_header_cell(tui, &label, &mut state.store_locations_order) {
                    state.store_locations_order_by = order_by;
                    app.state.action.push_back(Action::GetStorelocations);
                }
            }
            tui.add_empty();
        });

        list_table_rows(
            ui,
            "storelocations",
            &columns,
            store_locations,
            |tui, store_location| {
                tui.ui(|ui| {
                    if let Some(parent) = &store_location.store_location {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(parent.store_location_name.clone());
                        });
                    }
                });

                tui.ui(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(store_location.store_location_name.clone());

                        if let Some(color) = &store_location.store_location_color {
                            let color = html_color_to_egui(color).unwrap_or_default();
                            ui.label(RichText::new(icons::PAINT_BUCKET).color(color));
                        }
                    });

                    ui.horizontal(|ui| {
                        if let Some(nb_storages) = store_location.store_location_nb_storages
                            && nb_storages > 0
                        {
                            ui.label(
                                RichText::new(format!(
                                    "[ {}: {nb_storages} ]",
                                    t!("storelocation_storages")
                                ))
                                .color(hint_color),
                            );
                        }

                        ui.add_space(5.0);

                        if let Some(nb_children) = store_location.store_location_nb_children
                            && nb_children > 0
                        {
                            ui.label(
                                RichText::new(format!(
                                    "[ {}: {nb_children} ]",
                                    t!("storelocation_children")
                                ))
                                .color(hint_color),
                            );
                        }

                        if !store_location.store_location_can_store {
                            ui.label(format!("{}{}", icons::X, t!("storelocation_cannotstore")));
                        }
                    });
                });

                tui.ui(|ui| {
                    if let Some(entity) = &store_location.entity {
                        ui.label(entity.entity_name.clone());
                    }
                });

                // The actions, behind a toggle button as in the product and
                // storage cards, so that their permissions are asked only for
                // the rows the user opens; each if the connected user may do
                // it: edit, add a child, show the storages and delete. The
                // backend only allows deleting a store location without
                // storages nor children.
                let store_location_id = store_location.store_location_id;
                let permissions = app.permissions.clone();
                tui.ui(|ui| {
                    ui.horizontal(|ui| {
                        let actions_shown =
                            &mut app.store_location_state.store_location_actions_shown;
                        let toggle_id = store_location_id.unwrap_or_default();
                        card_toggle(ui, actions_shown, toggle_id);
                        if !actions_shown.contains(&toggle_id) {
                            return;
                        }

                        if app.has_permission(
                            &ProtectedItem::StoreLocations,
                            store_location_id,
                            &ehttp::Method::PUT,
                            &permissions,
                        ) && ui
                            .add(
                                Button::icon(
                                    first_char(icons::PENCIL),
                                    t!("storelocation_action_edit").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue)
                                .size(ButtonSize::Small),
                            )
                            .clicked()
                        {
                            app.create_store_location_form.fill(&store_location, false);
                            app.state.active_page = Page::StorelocationCreate;
                        }

                        if app.has_permission(
                            &ProtectedItem::StoreLocations,
                            None,
                            &ehttp::Method::POST,
                            &permissions,
                        ) && ui
                            .add(
                                Button::icon(
                                    first_char(icons::TREE_STRUCTURE),
                                    t!("storelocation_action_add_child").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue)
                                .size(ButtonSize::Small),
                            )
                            .clicked()
                        {
                            app.create_store_location_form.fill(&store_location, true);
                            app.state.active_page = Page::StorelocationCreate;
                        }

                        // Its storages, with the store location filter of the search
                        // form, where it can be cleared.
                        if store_location
                            .store_location_nb_storages
                            .is_some_and(|nb_storages| nb_storages > 0)
                            && app.has_permission(
                                &ProtectedItem::Storages,
                                None,
                                &ehttp::Method::GET,
                                &permissions,
                            )
                            && ui
                                .add(
                                    Button::icon(
                                        first_char(icons::PACKAGE),
                                        t!("storelocation_action_storages").to_string(),
                                    )
                                    .outline()
                                    .accent(Accent::Blue)
                                    .size(ButtonSize::Small),
                                )
                                .clicked()
                        {
                            app.search_form.search_store_location_widget.selected =
                                vec![SelectItem {
                                    id: store_location_id,
                                    label: store_location.store_location_name.clone(),
                                }];
                            app.search_form.search_product_id = None;
                            app.search_form.search_offset = 0;
                            app.storage_state.history_storage_id = None;
                            app.state.action.push_back(Action::GetStorages(false));
                            app.state.active_page = Page::StorageList;
                        }

                        if let Some(store_location_id) = store_location_id
                            && app.has_permission(
                                &ProtectedItem::StoreLocations,
                                Some(store_location_id),
                                &ehttp::Method::DELETE,
                                &permissions,
                            )
                            && ui
                                .add(
                                    Button::icon(
                                        first_char(icons::TRASH),
                                        t!("storelocation_action_delete").to_string(),
                                    )
                                    .outline()
                                    .accent(Accent::Red)
                                    .size(ButtonSize::Small),
                                )
                                .clicked()
                        {
                            app.store_location_state.delete_store_location = Some((
                                store_location_id,
                                store_location.store_location_name.clone(),
                            ));
                        }
                    });
                });
            },
        );
    }

    // The store location to delete, once the user confirms it.
    let message = app
        .store_location_state
        .delete_store_location
        .as_ref()
        .map(|(_, name)| t!("storelocation_delete_confirm", store_location = name).to_string())
        .unwrap_or_default();
    if let Some(store_location_id) = confirm_delete(
        ui,
        "delete_store_location",
        &mut app.store_location_state.delete_store_location,
        &t!("storelocation_delete_title"),
        &message,
    ) {
        app.state
            .action
            .push_back(Action::DeleteStoreLocation(store_location_id));
    }
}
