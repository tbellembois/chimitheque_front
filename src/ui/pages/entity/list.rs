use chimitheque_types::permission::ProtectedItem;

use crate::{
    ui::{
        app::App,
        components::{
            card::card_toggle,
            confirmdelete::confirm_delete,
            listsearch::list_search_bar,
            listtable::{
                LIST_TABLE_TOGGLED_ACTIONS_WIDTH, list_table_header, list_table_rows,
                sort_header_cell,
            },
            toolbar::toolbar,
        },
        state::{Action, Page},
    },
    utils::{first_char, hint_color},
};
use egui::RichText;
use egui_phosphor::regular as icons;
use egui_taffy::{
    TuiBuilderLogic,
    taffy::prelude::{flex, length},
};
use elegance::{Accent, Button, ButtonSize};
use rust_i18n::t;

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    let hint_color = hint_color(ui);

    toolbar(ui, "entities_toolbar", |tui| {
        if app.has_permission(
            &chimitheque_types::permission::ProtectedItem::Entities,
            None,
            &ehttp::Method::POST,
            &app.permissions.clone(),
        ) && tui.ui(|ui| {
            ui.add(
                Button::icon_text(
                    first_char(icons::MAGIC_WAND),
                    t!("entity_create").to_string(),
                )
                .size(ButtonSize::Medium),
            )
            .clicked()
        }) {
            app.create_entity_form.reset_form();
            app.state.active_page = Page::EntityCreate;
        }
    });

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

        // The name, and the actions.
        let columns = [flex(1.0), length(LIST_TABLE_TOGGLED_ACTIONS_WIDTH)];

        list_table_header(ui, "entities_header", &columns, |tui| {
            if sort_header_cell(
                tui,
                &t!("entity_name"),
                &mut app.entity_state.entities_order,
            ) {
                app.state.action.push_back(Action::GetEntities);
            }
            tui.add_empty();
        });

        list_table_rows(ui, "entities", &columns, entities, |tui, entity| {
            tui.ui(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(entity.entity_name.clone());

                    if let Some(description) = &entity.entity_description
                        && !description.is_empty()
                    {
                        ui.label(RichText::new(format!("( {description} )")).italics());
                    }

                    if let Some(nb_people) = entity.entity_nb_people
                        && nb_people > 0
                    {
                        ui.label(
                            RichText::new(format!("[ {}: {nb_people} ]", t!("entity_people")))
                                .color(hint_color),
                        );
                    }

                    ui.add_space(5.0);

                    if let Some(nb_store_locations) = entity.entity_nb_store_locations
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
                        ui.label(RichText::new(format!("{}:", t!("entity_managers"))).underline());
                        for manager in managers {
                            ui.label(RichText::new(manager.person_email.clone()).italics());
                        }
                    });
                }
            });

            // The actions, behind a toggle button as in the product and
            // storage cards, so that their permissions are asked only for the
            // rows the user opens; each if the connected user may do it:
            // edit, show the store locations, show the people and delete.
            // The backend only allows deleting an entity without members nor
            // store locations.
            let entity_id = entity.entity_id;
            let permissions = app.permissions.clone();
            tui.ui(|ui| {
                ui.horizontal(|ui| {
                    let actions_shown = &mut app.entity_state.entity_actions_shown;
                    let toggle_id = entity_id.unwrap_or_default();
                    card_toggle(ui, actions_shown, toggle_id);
                    if !actions_shown.contains(&toggle_id) {
                        return;
                    }

                    if app.has_permission(
                        &ProtectedItem::Entities,
                        entity_id,
                        &ehttp::Method::PUT,
                        &permissions,
                    ) && ui
                        .add(
                            Button::icon(
                                first_char(icons::PENCIL),
                                t!("entity_action_edit").to_string(),
                            )
                            .outline()
                            .accent(Accent::Blue)
                            .size(ButtonSize::Small),
                        )
                        .clicked()
                    {
                        app.create_entity_form.fill(&entity);
                        app.state.active_page = Page::EntityCreate;
                    }

                    // Its store locations and its people, with the entity
                    // filter of their list, where it can be removed.
                    let Some(entity_id) = entity_id else {
                        return;
                    };
                    let filter = Some((entity_id, entity.entity_name.clone()));

                    if entity
                        .entity_nb_store_locations
                        .is_some_and(|nb_store_locations| nb_store_locations > 0)
                        && app.has_permission(
                            &ProtectedItem::StoreLocations,
                            None,
                            &ehttp::Method::GET,
                            &permissions,
                        )
                        && ui
                            .add(
                                Button::icon(
                                    first_char(icons::WAREHOUSE),
                                    t!("entity_action_store_locations").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue)
                                .size(ButtonSize::Small),
                            )
                            .clicked()
                    {
                        app.store_location_state.filter_entity.clone_from(&filter);
                        app.state.action.push_back(Action::GetStorelocations);
                        app.state.active_page = Page::StorelocationList;
                    }

                    if entity
                        .entity_nb_people
                        .is_some_and(|nb_people| nb_people > 0)
                        && app.has_permission(
                            &ProtectedItem::People,
                            None,
                            &ehttp::Method::GET,
                            &permissions,
                        )
                        && ui
                            .add(
                                Button::icon(
                                    first_char(icons::USERS),
                                    t!("entity_action_people").to_string(),
                                )
                                .outline()
                                .accent(Accent::Blue)
                                .size(ButtonSize::Small),
                            )
                            .clicked()
                    {
                        app.people_state.filter_entity.clone_from(&filter);
                        app.state.action.push_back(Action::GetPeople);
                        app.state.active_page = Page::PeopleList;
                    }

                    if app.has_permission(
                        &ProtectedItem::Entities,
                        Some(entity_id),
                        &ehttp::Method::DELETE,
                        &permissions,
                    ) && ui
                        .add(
                            Button::icon(
                                first_char(icons::TRASH),
                                t!("entity_action_delete").to_string(),
                            )
                            .outline()
                            .accent(Accent::Red)
                            .size(ButtonSize::Small),
                        )
                        .clicked()
                    {
                        app.entity_state.delete_entity =
                            Some((entity_id, entity.entity_name.clone()));
                    }
                });
            });
        });
    }

    // The entity to delete, once the user confirms it.
    let message = app
        .entity_state
        .delete_entity
        .as_ref()
        .map(|(_, name)| t!("entity_delete_confirm", entity = name).to_string())
        .unwrap_or_default();
    if let Some(entity_id) = confirm_delete(
        ui,
        "delete_entity",
        &mut app.entity_state.delete_entity,
        &t!("entity_delete_title"),
        &message,
    ) {
        app.state.action.push_back(Action::DeleteEntity(entity_id));
    }
}
