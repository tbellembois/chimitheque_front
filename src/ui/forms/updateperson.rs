//! Update person form: the people are created by the backend, at their
//! first login.
use crate::ui::forms::select2_translations;
use std::{collections::BTreeMap, sync::Arc};

use chimitheque_types::{
    entity::Entity,
    permission::{Permission, PermissionItem, PermissionName},
    person::Person,
};
use egui::Response;
use egui_phosphor::regular as icons;
use egui_select2::select2::{Configuration, EguiSelect2, SelectItem};
use egui_taffy::{TuiBuilderLogic, tui};
use elegance::{Accent, Button, ButtonSize, Card, SegmentedControl, SegmentedSize};
use rust_i18n::t;

use crate::{
    config::{CREATE_PRODUCT_FORM_DESIRED_WIDTH, CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING},
    ui::{
        forms::createproduct::{
            error_badge, filled_frame, form_grid_style, select2_selected_layout,
        },
        state::{Action, ApplicationState, Page},
        validators,
    },
    utils::{first_char, hint_color},
};

/// The storages permissions of an entity, in the order of the segments of
/// their selector: none, read and write.
const STORAGES_PERMISSIONS: [Option<PermissionName>; 3] = [
    None,
    Some(PermissionName::Read),
    Some(PermissionName::Write),
];

pub struct UpdatePersonForm {
    /// Id of the person to update.
    pub update_person_id: Option<u64>,
    pub person_email: String,
    /// The entities the person is a member of.
    pub person_entities_widget: EguiSelect2,
    pub person_write_products: bool,
    pub person_read_restricted_products: bool,
    /// The storages permission of the person in each of their entities, by
    /// entity id; an entity without one has none.
    pub person_storages_permissions: BTreeMap<u64, PermissionName>,
    /// The entities the person manages: set on the entities, by an admin, they
    /// are not changed here. Their role gives managers the products, and the
    /// storages of the entities they manage.
    pub managed_entity_ids: Vec<u64>,

    /// Validation error of the whole person, shown when the user clicks
    /// Update.
    pub person_error: Option<String>,
}

impl UpdatePersonForm {
    pub fn apply_layout(&mut self) {
        self.person_entities_widget.selected_layout = select2_selected_layout();
    }

    /// Clears all the fields of the form.
    pub fn reset_form(&mut self) {
        *self = Self::new();
        self.apply_layout();
    }

    /// Fills in the form from `person`, to update them. The form is cleared
    /// first.
    pub fn fill(&mut self, person: &Person) {
        self.reset_form();

        self.update_person_id = person.person_id;
        self.person_email.clone_from(&person.person_email);
        self.person_entities_widget.selected = person
            .entities
            .iter()
            .flatten()
            .map(|entity| SelectItem {
                id: entity.entity_id,
                label: entity.entity_name.clone(),
            })
            .collect();
        self.managed_entity_ids = person
            .managed_entities
            .iter()
            .flatten()
            .filter_map(|entity| entity.entity_id)
            .collect();

        for permission in person.permissions.iter().flatten() {
            match (&permission.permission_item, permission.permission_entity) {
                (PermissionItem::Products, _) => self.person_write_products = true,
                (PermissionItem::RestrictedProducts, _) => {
                    self.person_read_restricted_products = true;
                }
                (PermissionItem::Storages, Some(entity_id)) => {
                    // `w` includes `r`.
                    let name = self
                        .person_storages_permissions
                        .entry(entity_id)
                        .or_insert(permission.permission_name);
                    if permission.permission_name == PermissionName::Write {
                        *name = PermissionName::Write;
                    }
                }
                (PermissionItem::Storages, None) => {}
            }
        }
    }

    /// Whether the person manages an entity: their role then gives them the
    /// products permissions.
    fn is_manager(&self) -> bool {
        !self.managed_entity_ids.is_empty()
    }

    /// Builds the person to save from the fields of the form. Their entities
    /// and permissions are always sent: an empty list removes them. A person
    /// with no entity has no permission, and a manager none on the products,
    /// nor on the storages of the entities they manage.
    ///
    /// The person is not validated: use `validators::person::validate`.
    #[must_use]
    pub fn to_person(&self) -> Person {
        let person = Person {
            person_id: self.update_person_id,
            person_email: self.person_email.clone(),
            ..Default::default()
        };
        let permission = |permission_name, permission_item, permission_entity| Permission {
            person: person.clone(),
            permission_name,
            permission_item,
            permission_entity,
        };

        let entities: Vec<Entity> = self
            .person_entities_widget
            .selected
            .iter()
            .map(|item| Entity {
                entity_id: item.id,
                entity_name: item.label.clone(),
                ..Default::default()
            })
            .collect();

        let mut permissions = vec![];
        if !entities.is_empty() {
            if !self.is_manager() {
                if self.person_write_products {
                    permissions.push(permission(
                        PermissionName::Write,
                        PermissionItem::Products,
                        None,
                    ));
                }
                if self.person_read_restricted_products {
                    permissions.push(permission(
                        PermissionName::Read,
                        PermissionItem::RestrictedProducts,
                        None,
                    ));
                }
            }
            for entity_id in entities.iter().filter_map(|entity| entity.entity_id) {
                if let Some(name) = self.person_storages_permissions.get(&entity_id)
                    && !self.managed_entity_ids.contains(&entity_id)
                {
                    permissions.push(permission(*name, PermissionItem::Storages, Some(entity_id)));
                }
            }
        }

        Person {
            entities: Some(entities),
            permissions: Some(permissions),
            ..person
        }
    }

    #[must_use]
    pub fn new() -> Self {
        // We can not set selected_layout as when new is called statics (in config.rs) have not been initialized yet.
        UpdatePersonForm {
            update_person_id: None,
            person_email: String::new(),
            // The entities the connected user can read, several of them.
            person_entities_widget: EguiSelect2::new(
                Arc::new(crate::api::entity::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: true,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_entities")),
            person_write_products: false,
            person_read_restricted_products: false,
            person_storages_permissions: BTreeMap::new(),
            managed_entity_ids: vec![],

            person_error: None,
        }
    }

    /// Renders the person form: the email, that can not be changed, the
    /// entities and the permissions; then the Cancel and Update buttons.
    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        application_state: &mut ApplicationState,
    ) -> Response {
        let form_vertical_spacing = CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING;
        let hint_color = hint_color(ui);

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

        let is_manager = self.is_manager();

        let response = ui.vertical(|ui| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(form_rect), |ui| {
                ui.add_space(20.0);

                Card::new().show(ui, |ui| {
                    // The form fields, one per row.
                    tui(ui, ui.scope_id().with("update_person_form_grid"))
                        .reserve_available_width()
                        .style(form_grid_style(1))
                        .show(|tui| {
                            // The email of a person can not be changed: it
                            // is set by the backend when they are created.
                            tui.ui(|ui| {
                                ui.label(egui::RichText::new(&self.person_email).strong());
                            });
                            tui.ui(|ui| {
                                self.person_entities_widget.configuration.min_size =
                                    egui::vec2(ui.available_width(), 0.0);
                                self.person_entities_widget.ui(ui);
                            });
                        });

                    ui.add_space(form_vertical_spacing);

                    // The permissions: on the products, then on the storages
                    // of each entity of the person.
                    ui.label(egui::RichText::new(t!("update_person_form_permissions")).strong());

                    let entities: Vec<(u64, String)> = self
                        .person_entities_widget
                        .selected
                        .iter()
                        .filter_map(|item| item.id.map(|id| (id, item.label.clone())))
                        .collect();

                    if entities.is_empty() {
                        ui.label(
                            egui::RichText::new(t!("update_person_form_no_entity"))
                                .color(hint_color),
                        );
                    } else {
                        if is_manager {
                            ui.label(
                                egui::RichText::new(t!("update_person_form_manager_role"))
                                    .color(hint_color),
                            );
                        } else {
                            // The restricted products are written too when
                            // the products are.
                            let restricted_products_label = if self.person_write_products {
                                t!("update_person_form_read_write_restricted_products")
                            } else {
                                t!("update_person_form_read_restricted_products")
                            };
                            ui.horizontal_wrapped(|ui| {
                                for (checked, label) in [
                                    (
                                        &mut self.person_write_products,
                                        t!("update_person_form_write_products"),
                                    ),
                                    (
                                        &mut self.person_read_restricted_products,
                                        restricted_products_label,
                                    ),
                                ] {
                                    filled_frame(ui, *checked, |ui| {
                                        ui.add(egui::Checkbox::new(checked, label));
                                    });
                                }
                            });
                        }

                        egui::Grid::new("update_person_form_storages_permissions")
                            .num_columns(2)
                            .spacing(egui::vec2(20.0, 6.0))
                            .show(ui, |ui| {
                                for (entity_id, entity_name) in &entities {
                                    ui.label(t!(
                                        "update_person_form_storages",
                                        entity = entity_name
                                    ));
                                    if self.managed_entity_ids.contains(entity_id) {
                                        ui.label(
                                            egui::RichText::new(t!("update_person_form_manager"))
                                                .color(hint_color),
                                        );
                                    } else {
                                        let mut index = STORAGES_PERMISSIONS
                                            .iter()
                                            .position(|name| {
                                                *name
                                                    == self
                                                        .person_storages_permissions
                                                        .get(entity_id)
                                                        .copied()
                                            })
                                            .unwrap_or_default();
                                        ui.push_id(entity_id, |ui| {
                                            ui.add(
                                                SegmentedControl::new(
                                                    &mut index,
                                                    [
                                                        t!("update_person_form_storages_none"),
                                                        t!("update_person_form_storages_read"),
                                                        t!("update_person_form_storages_write"),
                                                    ],
                                                )
                                                .size(SegmentedSize::Small),
                                            );
                                        });
                                        match STORAGES_PERMISSIONS.get(index).copied().flatten() {
                                            Some(name) => {
                                                self.person_storages_permissions
                                                    .insert(*entity_id, name);
                                            }
                                            None => {
                                                self.person_storages_permissions.remove(entity_id);
                                            }
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    }

                    ui.add_space(form_vertical_spacing);

                    // Action buttons (Cancel/Create) aligned to the right.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        if ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::X),
                                    t!("update_person_form_action_cancel").to_string(),
                                )
                                .outline()
                                .size(ButtonSize::Large),
                            )
                            .clicked()
                        {
                            self.reset_form();
                            application_state.active_page = Page::PeopleList;
                        }

                        if ui
                            .add(
                                Button::icon_text(
                                    first_char(icons::USER),
                                    t!("update_person_form_action_update").to_string(),
                                )
                                .accent(Accent::Green)
                                .size(ButtonSize::Large),
                            )
                            .clicked()
                        {
                            match validators::person::validate(self.to_person()) {
                                Ok(person) => {
                                    self.person_error = None;
                                    application_state
                                        .action
                                        .push_back(Action::SavePerson(Box::new(person)));
                                }
                                Err(error) => self.person_error = Some(error),
                            }
                        }

                        if let Some(error) = &self.person_error {
                            error_badge(ui, error);
                        }
                    });
                });
            });
        });

        response.response
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::UpdatePersonForm;
    use chimitheque_types::{
        entity::Entity,
        permission::{Permission, PermissionItem, PermissionName},
        person::Person,
    };
    use egui_select2::select2::SelectItem;

    fn entity(entity_id: u64) -> Entity {
        Entity {
            entity_id: Some(entity_id),
            entity_name: format!("entity {entity_id}"),
            ..Default::default()
        }
    }

    fn permission(name: PermissionName, item: PermissionItem, entity: Option<u64>) -> Permission {
        Permission {
            permission_name: name,
            permission_item: item,
            permission_entity: entity,
            ..Default::default()
        }
    }

    /// The (name, item, entity) of the permissions of `person`.
    fn grants(person: &Person) -> Vec<(PermissionName, PermissionItem, Option<u64>)> {
        person
            .permissions
            .iter()
            .flatten()
            .map(|permission| {
                (
                    permission.permission_name,
                    permission.permission_item.clone(),
                    permission.permission_entity,
                )
            })
            .collect()
    }

    #[test]
    fn test_fill_and_to_person_round_trip() {
        let person = Person {
            person_id: Some(5),
            person_email: "user@example.com".to_string(),
            entities: Some(vec![entity(1), entity(2)]),
            permissions: Some(vec![
                permission(PermissionName::Write, PermissionItem::Products, None),
                permission(PermissionName::Read, PermissionItem::Storages, Some(1)),
                permission(PermissionName::Write, PermissionItem::Storages, Some(2)),
                permission(PermissionName::Read, PermissionItem::Storages, Some(2)),
            ]),
            ..Default::default()
        };

        let mut form = UpdatePersonForm::new();
        form.fill(&person);
        let saved = form.to_person();

        assert_eq!(saved.person_id, Some(5));
        assert_eq!(saved.person_email, "user@example.com");
        assert_eq!(saved.entities.unwrap().len(), 2);
        assert_eq!(
            grants(&form.to_person()),
            [
                (PermissionName::Write, PermissionItem::Products, None),
                (PermissionName::Read, PermissionItem::Storages, Some(1)),
                (PermissionName::Write, PermissionItem::Storages, Some(2)),
            ]
        );
    }

    #[test]
    fn test_to_person_drops_the_permissions_outside_the_entities() {
        let mut form = UpdatePersonForm::new();
        form.person_email = "user@example.com".to_string();
        form.person_write_products = true;
        form.person_storages_permissions
            .insert(3, PermissionName::Read);

        // No entity: no permission at all.
        let person = form.to_person();
        assert!(person.entities.unwrap().is_empty());
        assert_eq!(person.permissions, Some(vec![]));

        // The storages permission of a removed entity is dropped.
        form.person_entities_widget.selected = vec![SelectItem {
            id: Some(1),
            label: "entity 1".to_string(),
        }];
        assert_eq!(
            grants(&form.to_person()),
            [(PermissionName::Write, PermissionItem::Products, None)]
        );
    }

    #[test]
    fn test_to_person_keeps_the_role_permissions_of_a_manager_out() {
        let person = Person {
            person_id: Some(2),
            person_email: "manager@example.com".to_string(),
            entities: Some(vec![entity(1), entity(2)]),
            managed_entities: Some(vec![entity(1)]),
            ..Default::default()
        };

        let mut form = UpdatePersonForm::new();
        form.fill(&person);
        form.person_write_products = true;
        form.person_storages_permissions
            .insert(1, PermissionName::Write);
        form.person_storages_permissions
            .insert(2, PermissionName::Read);

        let saved = form.to_person();
        assert!(saved.managed_entities.is_none());
        assert_eq!(
            grants(&saved),
            [(PermissionName::Read, PermissionItem::Storages, Some(2))]
        );
    }
}
