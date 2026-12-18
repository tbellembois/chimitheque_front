use crate::{
    types::GenericOrder,
    ui::{app::App, components::listsearch::list_search_bar, state::Action},
    utils::first_char,
};
use egui::RichText;
use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as icons;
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
                &chimitheque_types::permission::ProtectedItem::Entities,
                None,
                &ehttp::Method::POST,
                &app.permissions.clone(),
            ) && ui
                .add(
                    Button::icon_text(
                        first_char(icons::MAGIC_WAND),
                        t!("entity_create").to_string(),
                    )
                    .size(ButtonSize::Medium),
                )
                .clicked()
            {}
        },
    );

    ui.vertical(|ui| {
        if let Ok(maybe_entities_and_count) = app.get_entities_and_count()
            && let Some((entities, count)) = maybe_entities_and_count
        {
            if list_search_bar(
                ui,
                count,
                &t!("entity_search_hint"),
                &mut app.entity_state.search_entity,
                &mut app.entity_state.search_entity_last_edit,
                &mut app.entity_state.search_entity_action_triggered,
            ) {
                app.state.action.push_back(Action::GetEntities);
            }

            ui.add_space(20.0);

            let available_height = ui.available_height();
            let table = TableBuilder::new(ui)
                .striped(true)
                .resizable(false)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::remainder())
                .column(Column::auto())
                .min_scrolled_height(0.0)
                .max_scroll_height(available_height);

            table
                .header(60.0, |mut header| {
                    header.col(|ui| {
                        if ui.link(t!("entity_name")).clicked() {
                            app.entity_state.entities_order = match app.entity_state.entities_order
                            {
                                GenericOrder::Asc => GenericOrder::Desc,
                                GenericOrder::Desc => GenericOrder::Asc,
                            };

                            app.state.action.push_back(Action::GetEntities);
                        }
                    });

                    header.col(|_ui| {
                        // actions
                    });
                })
                .body(|mut body| {
                    for entity in entities {
                        body.row(100.0, |mut row| {
                            row.col(|ui| {
                                ui.vertical(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(entity.entity_name.clone());

                                        if let Some(description) = entity.entity_description
                                            && !description.is_empty()
                                        {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "( {} )",
                                                    description.clone()
                                                ))
                                                .italics(),
                                            );
                                        }

                                        if let Some(nb_people) = entity.entity_nb_people
                                            && nb_people > 0
                                        {
                                            ui.label(
                                                RichText::new(format!(
                                                    "[ {}: {nb_people} ]",
                                                    t!("entity_people")
                                                ))
                                                .color(hint_color),
                                            );
                                        }

                                        ui.add_space(5.0);

                                        if let Some(nb_store_locations) =
                                            entity.entity_nb_store_locations
                                            && nb_store_locations > 0
                                        {
                                            ui.label(
                                                RichText::new(format!(
                                                    "[ {}: {nb_store_locations} ]",
                                                    t!("entity_store_locations")
                                                ))
                                                .color(hint_color),
                                            );
                                        }
                                    });

                                    ui.add_space(10.0);

                                    if let Some(managers) = &entity.managers {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}:",
                                                    t!("entity_managers")
                                                ))
                                                .underline(),
                                            );
                                            for manager in managers {
                                                ui.label(
                                                    RichText::new(manager.clone().person_email)
                                                        .italics(),
                                                );
                                            }
                                        });
                                    }
                                });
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
