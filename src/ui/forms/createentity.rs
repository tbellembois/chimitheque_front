//! Create entity form, also to update one.
use chimitheque_types::{entity::Entity, person::Person};
use egui::{Response, TextBuffer};
use egui_phosphor::regular as icons;
use egui_select2::select2::{Configuration, EguiSelect2, SelectItem};
use egui_taffy::{TuiBuilderLogic, tui};
use elegance::{Button, ButtonSize, Card};
use rust_i18n::t;
use std::sync::Arc;

use crate::{
    config::{CREATE_PRODUCT_FORM_DESIRED_WIDTH, CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING},
    ui::{
        forms::createproduct::{
            error_badge, filled_frame, form_grid_style, select2_selected_layout,
        },
        state::{Action, ApplicationState, Page},
        validators,
    },
    utils::first_char,
};

pub struct CreateEntityForm {
    /// Id of the entity to update, `None` to create one.
    pub update_entity_id: Option<u64>,
    pub create_entity_name: String,
    pub create_entity_description: String,
    pub create_entity_managers_widget: EguiSelect2,

    /// Validation error of the whole entity, shown when the user clicks
    /// Create.
    pub entity_error: Option<String>,
}

impl CreateEntityForm {
    pub fn apply_layout(&mut self) {
        self.create_entity_managers_widget.selected_layout = select2_selected_layout();
    }

    /// Clears all the fields of the form.
    pub fn reset_form(&mut self) {
        *self = Self::new();
        self.apply_layout();
    }

    /// Fills in the form from `entity`, to update it. The form is cleared
    /// first.
    pub fn fill(&mut self, entity: &Entity) {
        self.reset_form();

        self.update_entity_id = entity.entity_id;
        self.create_entity_name.clone_from(&entity.entity_name);
        self.create_entity_description = entity.entity_description.clone().unwrap_or_default();
        self.create_entity_managers_widget.selected = entity
            .managers
            .iter()
            .flatten()
            .map(|manager| SelectItem {
                id: manager.person_id,
                label: manager.person_email.clone(),
            })
            .collect();
    }

    /// Builds the entity to save from the fields of the form. Its managers
    /// are always sent: an empty list removes them.
    ///
    /// The entity is not validated: use `validators::entity::validate`.
    #[must_use]
    pub fn to_entity(&self) -> Entity {
        Entity {
            entity_id: self.update_entity_id,
            entity_name: self.create_entity_name.clone(),
            entity_description: Some(self.create_entity_description.clone()),
            managers: Some(
                self.create_entity_managers_widget
                    .selected
                    .iter()
                    .map(|item| Person {
                        person_id: item.id,
                        person_email: item.label.clone(),
                        ..Default::default()
                    })
                    .collect(),
            ),
            ..Default::default()
        }
    }

    #[must_use]
    pub fn new() -> Self {
        let translations = egui_select2::select2::Translations {
            loading: t!("select2_loading").to_string(),
            no_results: t!("select2_no_results").to_string(),
            add: t!("select2_add").to_string(),
            new: t!("select2_new").to_string(),
            remove: t!("select2_remove").to_string(),
            load_more: t!("select2_load_more").to_string(),
            multi_valued: t!("select2_multi_valued").to_string(),
            ..Default::default()
        };

        // We can not set selected_layout as when new is called statics (in config.rs) have not been initialized yet.
        CreateEntityForm {
            update_entity_id: None,
            create_entity_name: String::new(),
            create_entity_description: String::new(),
            // Any existing person, several of them.
            create_entity_managers_widget: EguiSelect2::new(
                Arc::new(|shared_suggestions, limit, offset, query| {
                    crate::api::people::load_suggestions(
                        None,
                        shared_suggestions,
                        limit,
                        offset,
                        query,
                    );
                }),
                t!("select2_hint_managers").as_str(),
                Some(translations),
                None,
                None,
                None,
                Some(Configuration {
                    multiple: true,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            ),

            entity_error: None,
        }
    }

    /// Renders the entity form: the name, required, the description and the
    /// managers; then the Cancel and Create (or Update) buttons.
    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        application_state: &mut ApplicationState,
    ) -> Response {
        let form_vertical_spacing = CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING;

        // Center the form horizontally in the central panel.
        let form_outer_x_margin = (application_state.central_panel_rect.width()
            - CREATE_PRODUCT_FORM_DESIRED_WIDTH)
            / 2.0;
        let form_rect = egui::Rect::from_two_pos(
            application_state.central_panel_rect.left_top() + egui::vec2(form_outer_x_margin, 0.0),
            application_state.central_panel_rect.right_bottom()
                - egui::vec2(form_outer_x_margin, 0.0),
        );

        application_state.search_rect = form_rect;

        let is_update = self.update_entity_id.is_some();

        let response = ui.vertical(|ui| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(form_rect), |ui| {
                ui.add_space(20.0);

                Card::new().show(ui, |ui| {
                    // The form fields, one per row.
                    tui(ui, ui.scope_id().with("create_entity_form_grid"))
                        .reserve_available_width()
                        .style(form_grid_style(1))
                        .show(|tui| {
                            tui.ui(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(icons::ASTERISK);
                                    filled_frame(ui, !self.create_entity_name.is_empty(), |ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(
                                                &mut self.create_entity_name,
                                            )
                                            .hint_text(t!("entity_name"))
                                            .desired_width(ui.available_width()),
                                        )
                                    });
                                });
                            });
                            tui.ui(|ui| {
                                filled_frame(
                                    ui,
                                    !self.create_entity_description.is_empty(),
                                    |ui| {
                                        ui.add(
                                            egui::TextEdit::multiline(
                                                &mut self.create_entity_description,
                                            )
                                            .hint_text(t!("entity_description"))
                                            .desired_rows(2)
                                            .desired_width(ui.available_width()),
                                        )
                                    },
                                );
                            });
                            tui.ui(|ui| {
                                self.create_entity_managers_widget.configuration.min_size =
                                    egui::vec2(ui.available_width(), 0.0);
                                self.create_entity_managers_widget.ui(ui);
                            });
                        });

                    ui.add_space(form_vertical_spacing);

                    // Action buttons (Cancel/Create) aligned to the right.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        if ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::X),
                                    t!("create_entity_form_action_cancel").to_string(),
                                )
                                .outline()
                                .size(ButtonSize::Large),
                            )
                            .clicked()
                        {
                            self.reset_form();
                            application_state.active_page = Page::EntityList;
                        }

                        if ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::BUILDINGS),
                                    if is_update {
                                        t!("create_entity_form_action_update")
                                    } else {
                                        t!("create_entity_form_action_create")
                                    }
                                    .to_string(),
                                )
                                .accent(elegance::Accent::Green)
                                .size(ButtonSize::Large),
                            )
                            .clicked()
                        {
                            match validators::entity::validate(self.to_entity()) {
                                Ok(entity) => {
                                    self.entity_error = None;
                                    application_state
                                        .action
                                        .push_back(Action::SaveEntity(Box::new(entity)));
                                }
                                Err(error) => self.entity_error = Some(error),
                            }
                        }

                        if let Some(error) = &self.entity_error {
                            error_badge(ui, error);
                        }
                    });
                });
            });
        });

        response.response
    }
}
