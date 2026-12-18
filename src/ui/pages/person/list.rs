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
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 32.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            if app.has_permission(
                &chimitheque_types::permission::ProtectedItem::People,
                None,
                &ehttp::Method::POST,
                &app.permissions.clone(),
            ) && ui
                .add(
                    Button::icon_text(
                        first_char(icons::MAGIC_WAND),
                        t!("person_create").to_string(),
                    )
                    .size(ButtonSize::Medium),
                )
                .clicked()
            {}
        },
    );

    ui.vertical(|ui| {
        if let Ok(maybe_people_and_count) = app.get_people_and_count()
            && let Some((people, count)) = maybe_people_and_count
        {
            if list_search_bar(
                ui,
                count,
                &t!("person_search_hint"),
                &mut app.people_state.search_person,
                &mut app.people_state.search_person_last_edit,
                &mut app.people_state.search_person_action_triggered,
            ) {
                app.state.action.push_back(Action::GetPeople);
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
                        if ui.link(t!("person_name")).clicked() {
                            app.people_state.people_order = match app.people_state.people_order {
                                GenericOrder::Asc => GenericOrder::Desc,
                                GenericOrder::Desc => GenericOrder::Asc,
                            };

                            app.state.action.push_back(Action::GetPeople);
                        }
                    });

                    header.col(|_ui| {
                        // actions
                    });
                })
                .body(|mut body| {
                    for person in people {
                        body.row(100.0, |mut row| {
                            row.col(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(person.person_email.clone());

                                    ui.horizontal_wrapped(|ui| {
                                        if let Some(entities) = person.entities
                                            && !entities.is_empty()
                                        {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}:",
                                                        t!("person_entities")
                                                    ))
                                                    .underline(),
                                                );
                                                for entity in entities {
                                                    ui.label(
                                                        egui::RichText::new(
                                                            entity.entity_name.clone(),
                                                        )
                                                        .italics(),
                                                    );
                                                }
                                            });
                                        }
                                    });

                                    ui.horizontal_wrapped(|ui| {
                                        if let Some(entities) = person.managed_entities
                                            && !entities.is_empty()
                                        {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}:",
                                                        t!("person_managed_entities")
                                                    ))
                                                    .underline(),
                                                );
                                                for entity in entities {
                                                    ui.label(
                                                        egui::RichText::new(
                                                            entity.entity_name.clone(),
                                                        )
                                                        .italics(),
                                                    );
                                                }
                                            });
                                        }
                                    });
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
