//! Create store location form, also to update one or to add a child to one.
use chimitheque_types::{entity::Entity, storelocation::StoreLocation};
use egui::{Color32, Response, TextBuffer};
use egui_phosphor::regular as icons;
use egui_select2::select2::{Configuration, EguiSelect2, SelectItem};
use egui_taffy::{TuiBuilderLogic, tui};
use elegance::{Button, ButtonSize, Card, Checkbox, ColorPicker};
use rust_i18n::t;
use std::sync::Arc;

use crate::{
    config::{CREATE_PRODUCT_FORM_DESIRED_WIDTH, CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING},
    ui::{
        forms::createproduct::{
            error_badge, filled_frame, form_grid_column, form_grid_style, select2_selected_layout,
        },
        state::{Action, ApplicationState, Page},
        validators,
    },
    utils::{first_char, html_color_to_egui},
};

pub struct CreateStoreLocationForm {
    /// Id of the store location to update, `None` to create one.
    pub update_store_location_id: Option<u64>,
    pub create_store_location_name: String,
    pub create_store_location_can_store: bool,
    pub create_store_location_color: Option<Color32>,
    pub create_store_location_entity_widget: EguiSelect2,
    pub create_store_location_parent_widget: EguiSelect2,
    /// Entity whose store locations the parent select lists.
    pub create_store_location_parent_entity_id: Option<u64>,

    /// Validation error of the whole store location, shown when the user
    /// clicks Create.
    pub store_location_error: Option<String>,
}

impl CreateStoreLocationForm {
    pub fn apply_layout(&mut self) {
        let layout = select2_selected_layout();

        self.create_store_location_entity_widget.selected_layout = layout.clone();
        self.create_store_location_parent_widget.selected_layout = layout;
    }

    /// Clears all the fields of the form.
    pub fn reset_form(&mut self) {
        *self = Self::new();
        self.apply_layout();
    }

    /// Fills in the form from `store_location`: to update it, or, with
    /// `as_child`, to create a new store location in it, in its entity.
    ///
    /// The form is cleared first. An updated store location keeps its entity.
    pub fn fill(&mut self, store_location: &StoreLocation, as_child: bool) {
        self.reset_form();

        let item = |id: Option<u64>, label: &str| {
            vec![SelectItem {
                id,
                label: label.to_string(),
            }]
        };

        let entity_id = store_location
            .entity
            .as_ref()
            .and_then(|entity| entity.entity_id);
        if let Some(entity) = &store_location.entity {
            self.create_store_location_entity_widget.selected =
                item(entity.entity_id, &entity.entity_name);
        }
        // The parent is selected after its entity, as selecting it clears the
        // parent.
        self.set_parent_entity(entity_id);

        if as_child {
            self.create_store_location_parent_widget.selected = item(
                store_location.store_location_id,
                &store_location.store_location_name,
            );
        } else {
            self.update_store_location_id = store_location.store_location_id;
            self.create_store_location_name
                .clone_from(&store_location.store_location_name);
            self.create_store_location_can_store = store_location.store_location_can_store;
            self.create_store_location_color = store_location
                .store_location_color
                .as_deref()
                .and_then(html_color_to_egui);
            if let Some(parent) = &store_location.store_location {
                self.create_store_location_parent_widget.selected =
                    item(parent.store_location_id, &parent.store_location_name);
            }
            self.create_store_location_entity_widget
                .configuration
                .disabled = true;
        }
    }

    /// Makes the parent select list the store locations of the entity
    /// `entity_id` only, clearing its selection, or disables it when no
    /// entity is selected.
    fn set_parent_entity(&mut self, entity_id: Option<u64>) {
        self.create_store_location_parent_entity_id = entity_id;
        let widget = &mut self.create_store_location_parent_widget;
        widget.clear_selected_items();
        if let Ok(mut suggestions) = widget.suggestions.lock() {
            *suggestions = None;
        }
        widget.configuration.disabled = entity_id.is_none();
        widget.load_suggestions = Arc::new(move |shared_suggestions, limit, offset, query| {
            crate::api::storelocation::load_suggestions(
                false,
                entity_id,
                shared_suggestions,
                limit,
                offset,
                query,
            );
        });
    }

    /// Builds the store location to save from the fields of the form.
    ///
    /// The store location is not validated: use
    /// `validators::storelocation::validate`.
    #[must_use]
    pub fn to_store_location(&self) -> StoreLocation {
        StoreLocation {
            store_location_id: self.update_store_location_id,
            store_location_name: self.create_store_location_name.clone(),
            store_location_can_store: self.create_store_location_can_store,
            store_location_color: self
                .create_store_location_color
                .map(|color| format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b())),
            entity: self
                .create_store_location_entity_widget
                .selected
                .first()
                .map(|item| Entity {
                    entity_id: item.id,
                    entity_name: item.label.clone(),
                    ..Default::default()
                }),
            store_location: self
                .create_store_location_parent_widget
                .selected
                .first()
                .map(|item| {
                    Box::new(StoreLocation {
                        store_location_id: item.id,
                        store_location_name: item.label.clone(),
                        ..Default::default()
                    })
                }),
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
            clear_all: t!("select2_clear_all").to_string(),
            load_more: t!("select2_load_more").to_string(),
            multi_valued: t!("select2_multi_valued").to_string(),
            ..Default::default()
        };
        // Both selects take a single existing item.
        let configuration = || Configuration {
            multiple: false,
            read_only: true,
            ..Default::default()
        };

        // We can not set selected_layout as when new is called statics (in config.rs) have not been initialized yet.
        CreateStoreLocationForm {
            update_store_location_id: None,
            create_store_location_name: String::new(),
            // Most new store locations, e.g. shelves, store.
            create_store_location_can_store: true,
            create_store_location_color: None,
            create_store_location_entity_widget: EguiSelect2::new(
                Arc::new(crate::api::entity::load_suggestions),
                t!("select2_hint_entity").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                Some(configuration()),
                None,
            ),
            // Enabled, with its loader, once an entity is selected.
            create_store_location_parent_widget: EguiSelect2::new(
                Arc::new(|_, _, _, _| ()),
                t!("select2_hint_parent_store_location").as_str(),
                Some(translations),
                None,
                None,
                None,
                Some(Configuration {
                    disabled: true,
                    ..configuration()
                }),
                None,
            ),
            create_store_location_parent_entity_id: None,

            store_location_error: None,
        }
    }

    /// Renders the store location form: the name, required, whether it can
    /// store, the entity, required, the parent, in the entity, and the color;
    /// then the Cancel and Create (or Update) buttons.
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

        let is_update = self.update_store_location_id.is_some();

        let response = ui.vertical(|ui| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(form_rect), |ui| {
                ui.add_space(20.0);

                Card::new().show(ui, |ui| {
                    // The form fields, in 2 columns.
                    tui(ui, ui.scope_id().with("create_store_location_form_grid"))
                        .reserve_available_width()
                        .style(form_grid_style(2))
                        .show(|tui| {
                            // Name, required, and whether it can store.
                            tui.style(form_grid_column(1)).ui(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(icons::ASTERISK);
                                    filled_frame(ui, !self.create_store_location_name.is_empty(), |ui| {
                                        ui.add(egui::TextEdit::singleline(&mut self.create_store_location_name).hint_text(t!("storelocation_name")).desired_width(ui.available_width()))
                                    });
                                });
                            });
                            tui.ui(|ui| {
                                filled_frame(ui, self.create_store_location_can_store, |ui| {
                                    ui.add(Checkbox::new(&mut self.create_store_location_can_store, t!("storelocation_canstore")))
                                });
                            });

                            // Entity, required (kept by an update), then the parent,
                            // one of its store locations.
                            tui.style(form_grid_column(1)).ui(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(icons::ASTERISK);
                                    self.create_store_location_entity_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                    self.create_store_location_entity_widget.ui(ui);
                                });
                            });
                            let entity_id = self
                                .create_store_location_entity_widget
                                .selected
                                .first()
                                .and_then(|entity| entity.id);
                            if entity_id != self.create_store_location_parent_entity_id {
                                self.set_parent_entity(entity_id);
                            }
                            tui.ui(|ui| {
                                self.create_store_location_parent_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                self.create_store_location_parent_widget.ui(ui);
                            });

                            // Color: a picker and a button to clear it when it is
                            // set, a button to set it otherwise.
                            tui.style(form_grid_column(1)).ui(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(t!("storelocation_color"));
                                    filled_frame(ui, self.create_store_location_color.is_some(), |ui| {
                                        let mut clear = false;
                                        if let Some(color) = self.create_store_location_color.as_mut() {
                                            ui.add(ColorPicker::new("create_store_location_color", color).alpha(false));
                                            clear = ui
                                                .add(Button::icon(first_char(icons::X), t!("create_store_location_form_clear_color").to_string()).size(ButtonSize::Small))
                                                .clicked();
                                        } else if ui
                                            .add(Button::icon_text(first_char(icons::PAINT_BUCKET), t!("create_store_location_form_set_color").to_string()).size(ButtonSize::Small))
                                            .clicked()
                                        {
                                            self.create_store_location_color = Some(Color32::GRAY);
                                        }
                                        if clear {
                                            self.create_store_location_color = None;
                                        }
                                    });
                                });
                            });
                        });

                    ui.add_space(form_vertical_spacing);

                    // Action buttons (Cancel/Create) aligned to the right.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        if ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::X),
                                    t!("create_store_location_form_action_cancel").to_string(),
                                )
                                .size(ButtonSize::Large)
                                .accent(elegance::Accent::Red),
                            )
                            .clicked()
                        {
                            self.reset_form();
                            application_state.active_page = Page::StorelocationList;
                        }

                        if ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::WAREHOUSE),
                                    if is_update {
                                        t!("create_store_location_form_action_update")
                                    } else {
                                        t!("create_store_location_form_action_create")
                                    }
                                    .to_string(),
                                )
                                .size(ButtonSize::Large),
                            )
                            .clicked()
                        {
                            match validators::storelocation::validate(self.to_store_location()) {
                                Ok(store_location) => {
                                    self.store_location_error = None;
                                    application_state
                                        .action
                                        .push_back(Action::SaveStoreLocation(Box::new(store_location)));
                                }
                                Err(error) => self.store_location_error = Some(error),
                            }
                        }

                        if let Some(error) = &self.store_location_error {
                            error_badge(ui, error);
                        }
                    });
                });
            });
        });

        response.response
    }
}
