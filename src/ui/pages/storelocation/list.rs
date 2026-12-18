use crate::{
    types::StoreLocationsOrderBy,
    ui::{
        app::App,
        components::{
            listsearch::list_search_bar,
            listtable::{
                LIST_TABLE_ACTIONS_WIDTH, list_table_header, list_table_rows, sort_header_cell,
            },
            toolbar::toolbar,
        },
        state::Action,
    },
    utils::{first_char, html_color_to_egui},
};
use egui::RichText;
use egui_phosphor::regular as icons;
use egui_taffy::{
    TuiBuilderLogic,
    taffy::prelude::{flex, length, percent},
};
use elegance::{Button, ButtonSize};
use rust_i18n::t;

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    let hint_color = ui.visuals().weak_text_color.unwrap_or_else(|| {
        let text_color = ui.visuals().text_color();
        text_color.gamma_multiply(ui.visuals().weak_text_alpha)
    });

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
        }) {}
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

        ui.add_space(20.0);

        // The parent, the name, the entity, and the actions.
        let columns = [
            percent(0.25),
            flex(1.0),
            percent(0.2),
            length(LIST_TABLE_ACTIONS_WIDTH),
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

                tui.ui(|ui| {
                    ui.label("todo");
                });
            },
        );
    }
}
