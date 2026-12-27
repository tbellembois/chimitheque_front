use crate::{
    ui::{
        app::App,
        components::{
            listsearch::{entity_filter_chip, list_search_bar},
            listtable::{
                LIST_TABLE_ACTIONS_WIDTH, list_table_header, list_table_rows, sort_header_cell,
            },
            toolbar::toolbar,
        },
        state::Action,
    },
    utils::first_char,
};
use chimitheque_types::entity::Entity;
use egui::RichText;
use egui_phosphor::regular as icons;
use egui_taffy::{
    TuiBuilderLogic,
    taffy::prelude::{flex, length},
};
use elegance::{Button, ButtonSize};
use rust_i18n::t;

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    toolbar(ui, "people_toolbar", |tui| {
        if app.has_permission(
            &chimitheque_types::permission::ProtectedItem::People,
            None,
            &ehttp::Method::POST,
            &app.permissions.clone(),
        ) && tui.ui(|ui| {
            ui.add(
                Button::icon_text(
                    first_char(icons::MAGIC_WAND),
                    t!("person_create").to_string(),
                )
                .size(ButtonSize::Medium),
            )
            .clicked()
        }) {}
    });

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

        if entity_filter_chip(ui, &mut app.people_state.filter_entity) {
            app.state.action.push_back(Action::GetPeople);
        }

        ui.add_space(20.0);

        // The email and entities, and the actions.
        let columns = [flex(1.0), length(LIST_TABLE_ACTIONS_WIDTH)];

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

            tui.ui(|ui| {
                ui.label("todo");
            });
        });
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
