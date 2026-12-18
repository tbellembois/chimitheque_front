use crate::{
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
    utils::first_char,
};
use egui::RichText;
use egui_phosphor::regular as icons;
use egui_taffy::{
    TuiBuilderLogic,
    taffy::prelude::{flex, length},
};
use elegance::{Button, ButtonSize};
use rust_i18n::t;

pub fn update(app: &mut App, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    let hint_color = ui.visuals().weak_text_color.unwrap_or_else(|| {
        let text_color = ui.visuals().text_color();
        text_color.gamma_multiply(ui.visuals().weak_text_alpha)
    });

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
        }) {}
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
        let columns = [flex(1.0), length(LIST_TABLE_ACTIONS_WIDTH)];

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

            tui.ui(|ui| {
                ui.label("todo");
            });
        });
    }
}
