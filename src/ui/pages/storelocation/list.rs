use crate::{
    types::{GenericOrder, StoreLocationsOrderBy},
    ui::{app::App, components::listsearch::list_search_bar, state::Action},
    utils::{first_char, html_color_to_egui},
};
use egui::RichText;
use egui_extras::{Column, TableBuilder};
use egui_phosphor_icons::icons;
use elegance::{Button, ButtonSize};
use rust_i18n::t;

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    let hint_color = ui.visuals().weak_text_color.unwrap_or_else(|| {
        let text_color = ui.visuals().text_color();
        text_color.gamma_multiply(ui.visuals().weak_text_alpha)
    });

    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 32.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            if app.has_permission(
                &chimitheque_types::permission::ProtectedItem::StoreLocations,
                None,
                &ehttp::Method::POST,
                &app.permissions.clone(),
            ) && ui
                .add(
                    Button::icon_text(
                        first_char(&icons::MAGIC_WAND),
                        t!("storelocation_create").to_string(),
                    )
                    .size(ButtonSize::Medium),
                )
                .clicked()
            {}
        },
    );

    ui.add_space(20.0);

    ui.vertical(|ui| {
        if let Ok(maybe_store_locations_and_count) = app.get_store_locations_and_count()
            && let Some((store_locations, count)) = maybe_store_locations_and_count
        {
            if list_search_bar(
                ui,
                count,
                &t!("storelocation_search_hint"),
                &mut app.store_location_state.search_store_location,
                &mut app.store_location_state.search_store_location_last_edit,
                &mut app
                    .store_location_state
                    .search_store_location_action_triggered,
            ) {
                app.state.action.push_back(Action::GetStorelocations);
            }

            ui.add_space(20.0);

            let available_width = ui.available_width();
            let available_height = ui.available_height();
            let table = TableBuilder::new(ui)
                .striped(true)
                .resizable(false)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::exact(available_width * 25.0 / 100.0))
                .column(Column::remainder())
                .column(Column::exact(available_width * 20.0 / 100.0))
                .column(Column::auto())
                .min_scrolled_height(0.0)
                .max_scroll_height(available_height);

            table
                .header(60.0, |mut header| {
                    header.col(|ui| {
                        if ui.link(t!("storelocation_parent")).clicked() {
                            app.store_location_state.store_locations_order_by =
                                StoreLocationsOrderBy::Parent;
                            app.store_location_state.store_locations_order =
                                match app.store_location_state.store_locations_order {
                                    GenericOrder::Asc => GenericOrder::Desc,
                                    GenericOrder::Desc => GenericOrder::Asc,
                                };

                            app.state.action.push_back(Action::GetStorelocations);
                        }
                    });
                    header.col(|ui| {
                        if ui.link(t!("storelocation_name")).clicked() {
                            app.store_location_state.store_locations_order_by =
                                StoreLocationsOrderBy::Name;
                            app.store_location_state.store_locations_order =
                                match app.store_location_state.store_locations_order {
                                    GenericOrder::Asc => GenericOrder::Desc,
                                    GenericOrder::Desc => GenericOrder::Asc,
                                };

                            app.state.action.push_back(Action::GetStorelocations);
                        }
                    });
                    header.col(|ui| {
                        if ui.link(t!("storelocation_entity")).clicked() {
                            app.store_location_state.store_locations_order_by =
                                StoreLocationsOrderBy::Entity;
                            app.store_location_state.store_locations_order =
                                match app.store_location_state.store_locations_order {
                                    GenericOrder::Asc => GenericOrder::Desc,
                                    GenericOrder::Desc => GenericOrder::Asc,
                                };

                            app.state.action.push_back(Action::GetStorelocations);
                        }
                    });

                    header.col(|_ui| {
                        // actions
                    });
                })
                .body(|mut body| {
                    for store_location in store_locations {
                        body.row(80.0, |mut row| {
                            row.col(|ui| {
                                if let Some(parent) = &store_location.store_location {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(parent.store_location_name.clone());
                                    });
                                }
                            });

                            row.col(|ui| {
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(store_location.store_location_name.clone());

                                        if let Some(color) = &store_location.store_location_color {
                                            let color =
                                                html_color_to_egui(color).unwrap_or_default();
                                            ui.label(
                                                RichText::new(icons::PAINT_BUCKET.fill().text())
                                                    .color(color),
                                            );
                                        }
                                    });

                                    ui.horizontal(|ui| {
                                        if let Some(nb_storages) =
                                            store_location.store_location_nb_storages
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

                                        if let Some(nb_children) =
                                            store_location.store_location_nb_children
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
                                            ui.label(RichText::new(format!(
                                                "{}{}",
                                                icons::X.fill().text(),
                                                t!("storelocation_cannotstore"),
                                            )));
                                        }
                                    });
                                });
                            });

                            row.col(|ui| {
                                if let Some(entity) = &store_location.entity {
                                    ui.label(entity.entity_name.clone());
                                }
                            });

                            row.col(|ui| {
                                ui.label("todo");
                            });
                        });
                    }
                });
        }
    });
}
