use crate::{
    ui::{
        app::App,
        components::{
            confirmdelete::confirm_delete,
            filterbadges::optional_filter_badge,
            listsearch::list_search_bar,
            listtable::{list_table_header, list_table_rows, sort_header_cell},
        },
        state::{Action, Page},
    },
    utils::first_char,
};
use chimitheque_types::{entity::Entity, permission::ProtectedItem};
use egui::RichText;
use egui_phosphor::regular as icons;
use egui_taffy::{
    TuiBuilderLogic,
    taffy::prelude::{flex, percent},
};
use elegance::{Accent, Button};
use rust_i18n::t;

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    if let Ok(maybe_people_and_count) = app.get_people_and_count()
        && let Some((people, count)) = maybe_people_and_count
    {
        let search_bar = list_search_bar(
            ui,
            count,
            &t!("person_search_hint"),
            &mut app.people_state.search_person,
            &mut app.people_state.search_person_last_edit,
            &mut app.people_state.search_person_action_triggered,
            // The people are created by the backend, at their first login.
            None,
        );
        if search_bar.reset {
            app.people_state.filter_entity = None;
        }
        if search_bar.fetch {
            app.state.action.push_back(Action::GetPeople);
        }

        ui.add_space(20.0);

        if optional_filter_badge(
            ui,
            &mut app.people_state.filter_entity,
            "search_filter_entity",
        ) {
            app.state.action.push_back(Action::GetPeople);
        }

        // The email and entities, and the actions.
        let columns = [flex(1.0), percent(0.4)];

        list_table_header(ui, "people_header", &columns, |tui| {
            if sort_header_cell(tui, &t!("person_name"), &mut app.people_state.people_order) {
                app.state.action.push_back(Action::GetPeople);
            }
            tui.add_empty();
        });

        list_table_rows(ui, "people", &columns, people, |tui, person| {
            tui.ui(|ui| {
                ui.label(person.person_email.clone());
                entity_names(ui, &t!("person_entities"), person.entities.as_deref());
                entity_names(
                    ui,
                    &t!("person_managed_entities"),
                    person.managed_entities.as_deref(),
                );
            });

            // The actions, at the right as in the product cards, on more
            // lines when they do not fit, from right to left: delete, show
            // the entities and edit, each if the connected user may do it.
            // The backend does not allow deleting nor editing yourself, a
            // manager or an admin.
            let person_id = person.person_id;
            let permissions = app.permissions.clone();
            tui.ui(|ui| {
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true),
                    |ui| {
                        if let Some(person_id) = person_id
                            && app.has_permission(
                                &ProtectedItem::People,
                                Some(person_id),
                                &ehttp::Method::DELETE,
                                &permissions,
                            )
                            && ui
                                .add(
                                    Button::icon_text(
                                        first_char(icons::TRASH),
                                        t!("person_action_delete").to_string(),
                                    )
                                    .outline()
                                    .accent(Accent::Red),
                                )
                                .clicked()
                        {
                            app.people_state.delete_person =
                                Some((person_id, person.person_email.clone()));
                        }

                        // Their entities, with the person filter of the
                        // entity list, where it can be removed.
                        if let Some(person_id) = person_id
                            && person
                                .entities
                                .as_ref()
                                .is_some_and(|entities| !entities.is_empty())
                            && app.has_permission(
                                &ProtectedItem::Entities,
                                None,
                                &ehttp::Method::GET,
                                &permissions,
                            )
                            && ui
                                .add(
                                    Button::icon_text(
                                        first_char(icons::BUILDINGS),
                                        t!("person_action_entities").to_string(),
                                    )
                                    .outline()
                                    .accent(Accent::Blue),
                                )
                                .clicked()
                        {
                            app.entity_state.filter_person =
                                Some((person_id, person.person_email.clone()));
                            app.state.action.push_back(Action::GetEntities);
                            app.state.active_page = Page::EntityList;
                        }

                        if person_id.is_some()
                            && app.has_permission(
                                &ProtectedItem::People,
                                person_id,
                                &ehttp::Method::PUT,
                                &permissions,
                            )
                            && ui
                                .add(
                                    Button::icon_text(
                                        first_char(icons::PENCIL),
                                        t!("person_action_edit").to_string(),
                                    )
                                    .outline()
                                    .accent(Accent::Blue),
                                )
                                .clicked()
                        {
                            app.update_person_form.fill(&person);
                            app.state.active_page = Page::PersonUpdate;
                        }
                    },
                );
            });
        });
    }

    // The person to delete, once the user confirms it.
    let message = app
        .people_state
        .delete_person
        .as_ref()
        .map(|(_, email)| t!("person_delete_confirm", person = email).to_string())
        .unwrap_or_default();
    if let Some(person_id) = confirm_delete(
        ui,
        "delete_person",
        &mut app.people_state.delete_person,
        &t!("person_delete_title"),
        &message,
    ) {
        app.state.action.push_back(Action::DeletePerson(person_id));
    }
}

/// Shows the `name` of a list of entities followed by their names, when
/// there are some.
fn entity_names(ui: &mut egui::Ui, name: &str, entities: Option<&[Entity]>) {
    if let Some(entities) = entities
        && !entities.is_empty()
    {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{name}:")).underline());
            for entity in entities {
                ui.label(RichText::new(entity.entity_name.clone()).italics());
            }
        });
    }
}
