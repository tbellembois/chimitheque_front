//! Create storage form, also to update or clone a storage.
use chimitheque_types::{
    product::Product, producttype::ProductType, storage::Storage, storelocation::StoreLocation,
    supplier::Supplier, unit::Unit,
};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use egui::{Response, TextBuffer};
use egui_extras::DatePickerButton;
use egui_phosphor::regular as icons;
use egui_select2::select2::{Configuration, EguiSelect2, SelectItem};
use egui_taffy::{TuiBuilderLogic, tui};
use elegance::{Button, ButtonSize, Card, Checkbox, Theme};
use jiff::civil::Date;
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
    utils::first_char,
};

pub struct CreateStorageForm {
    /// Product to store, set when its store button is clicked, or the
    /// product of the storage to update or clone.
    pub create_storage_product: Option<Product>,
    /// Id of the storage to update, `None` to create storages.
    pub update_storage_id: Option<u64>,
    /// Whether the form was opened from the storage list, to go back to it
    /// on Cancel; from the product list otherwise.
    pub back_to_storage_list: bool,
    pub create_storage_store_location_widget: EguiSelect2,
    pub create_storage_supplier_widget: EguiSelect2,
    pub create_storage_quantity: f64,
    pub create_storage_unit_quantity_widget: EguiSelect2,
    pub create_storage_concentration: f64,
    pub create_storage_unit_concentration_widget: EguiSelect2,
    pub create_storage_number_of_bag: u64,
    pub create_storage_number_of_carton: u64,
    pub create_storage_entry_date: Option<Date>,
    pub create_storage_opening_date: Option<Date>,
    pub create_storage_expiration_date: Option<Date>,
    pub create_storage_exit_date: Option<Date>,
    pub create_storage_reference: String,
    pub create_storage_batch_number: String,
    pub create_storage_barecode: String,
    pub create_storage_comment: String,
    pub create_storage_to_destroy: bool,
    /// Number of copies of the storage to create.
    pub create_storage_nb_items: u64,
    /// Whether the copies share the same barcode.
    pub create_storage_identical_barecode: bool,

    /// Validation error of the whole storage, shown when the user clicks
    /// Create.
    pub storage_error: Option<String>,
}

impl CreateStorageForm {
    pub fn apply_layout(&mut self) {
        let layout = select2_selected_layout();

        self.create_storage_store_location_widget.selected_layout = layout.clone();
        self.create_storage_supplier_widget.selected_layout = layout.clone();
        self.create_storage_unit_quantity_widget.selected_layout = layout.clone();
        self.create_storage_unit_concentration_widget
            .selected_layout = layout;
    }

    /// Clears all the fields of the form, and its product.
    pub fn reset_form(&mut self) {
        *self = Self::new();
        self.apply_layout();
    }

    /// Fills in the form with the fields of `storage`, to update it, or to
    /// create a new storage like it when `clone` is set, with an empty
    /// barcode for the backend to generate the next one.
    ///
    /// The form is cleared first. A `None` field leaves its widget empty.
    pub fn fill_from_storage(&mut self, storage: &Storage, clone: bool) {
        self.reset_form();

        self.update_storage_id = if clone { None } else { storage.storage_id };
        self.back_to_storage_list = true;
        self.create_storage_product = Some(storage.product.clone());

        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        let date = |value: Option<DateTime<Utc>>| {
            let value = value?;
            Date::new(
                i16::try_from(value.year()).ok()?,
                i8::try_from(value.month()).ok()?,
                i8::try_from(value.day()).ok()?,
            )
            .ok()
        };
        let item = |id: Option<u64>, label: &str| {
            vec![SelectItem {
                id,
                label: label.to_string(),
            }]
        };

        self.create_storage_store_location_widget.selected = item(
            storage.store_location.store_location_id,
            &storage.store_location.store_location_name,
        );
        if let Some(supplier) = &storage.supplier {
            self.create_storage_supplier_widget.selected =
                item(supplier.supplier_id, &supplier.supplier_label);
        }
        if let Some(unit) = &storage.unit_quantity {
            self.create_storage_unit_quantity_widget.selected =
                item(unit.unit_id, &unit.unit_label);
        }
        if let Some(unit) = &storage.unit_concentration {
            self.create_storage_unit_concentration_widget.selected =
                item(unit.unit_id, &unit.unit_label);
        }

        self.create_storage_quantity = storage.storage_quantity.unwrap_or_default();
        self.create_storage_concentration = storage.storage_concentration.unwrap_or_default();
        self.create_storage_number_of_bag = storage.storage_number_of_bag.unwrap_or_default();
        self.create_storage_number_of_carton = storage.storage_number_of_carton.unwrap_or_default();
        self.create_storage_entry_date = date(storage.storage_entry_date);
        self.create_storage_opening_date = date(storage.storage_opening_date);
        self.create_storage_expiration_date = date(storage.storage_expiration_date);
        self.create_storage_exit_date = date(storage.storage_exit_date);
        self.create_storage_reference = text(&storage.storage_reference);
        self.create_storage_batch_number = text(&storage.storage_batch_number);
        if !clone {
            self.create_storage_barecode = text(&storage.storage_barecode);
        }
        self.create_storage_comment = text(&storage.storage_comment);
        self.create_storage_to_destroy = storage.storage_to_destroy;
    }

    /// Builds the storage to create from the fields of the form.
    ///
    /// An empty text, a number equal to 0 and an empty select become `None`.
    /// A date is at midnight UTC. The storage is not validated: use
    /// `validators::storage::validate`.
    #[must_use]
    pub fn to_storage(&self) -> Storage {
        let text = |value: &str| (!value.is_empty()).then(|| value.to_string());
        let number = |value: f64| (value.abs() > 0.0).then_some(value);
        let count = |value: u64| (value != 0).then_some(value);
        let date = |value: Option<Date>| {
            let value = value?;
            NaiveDate::from_ymd_opt(
                i32::from(value.year()),
                u32::try_from(value.month()).ok()?,
                u32::try_from(value.day()).ok()?,
            )?
            .and_hms_opt(0, 0, 0)
            .map(|datetime| datetime.and_utc())
        };
        let unit = |widget: &EguiSelect2| {
            widget.selected.first().map(|item| Unit {
                unit_id: item.id,
                unit_label: item.label.clone(),
                ..Default::default()
            })
        };

        Storage {
            storage_id: self.update_storage_id,
            storage_entry_date: date(self.create_storage_entry_date),
            storage_exit_date: date(self.create_storage_exit_date),
            storage_opening_date: date(self.create_storage_opening_date),
            storage_expiration_date: date(self.create_storage_expiration_date),
            storage_comment: text(&self.create_storage_comment),
            storage_reference: text(&self.create_storage_reference),
            storage_batch_number: text(&self.create_storage_batch_number),
            storage_quantity: number(self.create_storage_quantity),
            storage_barecode: text(&self.create_storage_barecode),
            storage_to_destroy: self.create_storage_to_destroy,
            storage_concentration: number(self.create_storage_concentration),
            storage_number_of_bag: count(self.create_storage_number_of_bag),
            storage_number_of_carton: count(self.create_storage_number_of_carton),
            product: self.create_storage_product.clone().unwrap_or_default(),
            store_location: self
                .create_storage_store_location_widget
                .selected
                .first()
                .map(|item| StoreLocation {
                    store_location_id: item.id,
                    store_location_name: item.label.clone(),
                    ..Default::default()
                })
                .unwrap_or_default(),
            supplier: self
                .create_storage_supplier_widget
                .selected
                .first()
                .map(|item| Supplier {
                    supplier_id: item.id,
                    supplier_label: item.label.clone(),
                    ..Default::default()
                }),
            unit_quantity: unit(&self.create_storage_unit_quantity_widget),
            unit_concentration: unit(&self.create_storage_unit_concentration_widget),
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
        // All the selects take a single existing item.
        let configuration = || Configuration {
            multiple: false,
            read_only: true,
            ..Default::default()
        };

        // We can not set selected_layout as when new is called statics (in config.rs) have not been initialized yet.
        CreateStorageForm {
            create_storage_product: None,
            update_storage_id: None,
            back_to_storage_list: false,
            // Only the store locations that can store.
            create_storage_store_location_widget: EguiSelect2::new(
                Arc::new(|shared_suggestions, limit, offset, query| {
                    crate::api::storelocation::load_suggestions(
                        true,
                        shared_suggestions,
                        limit,
                        offset,
                        query,
                    );
                }),
                t!("select2_hint_store_location").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                Some(configuration()),
                None,
            ),
            create_storage_supplier_widget: EguiSelect2::new(
                Arc::new(crate::api::supplier::load_suggestions),
                t!("select2_hint_supplier").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                Some(configuration()),
                None,
            ),
            create_storage_quantity: 0.0,
            create_storage_unit_quantity_widget: EguiSelect2::new(
                Arc::new(crate::api::unitquantity::load_suggestions),
                t!("select2_hint_unit_quantity").as_str(),
                Some(translations.clone()),
                None,
                None,
                None,
                Some(configuration()),
                None,
            ),
            create_storage_concentration: 0.0,
            create_storage_unit_concentration_widget: EguiSelect2::new(
                Arc::new(crate::api::unitconcentration::load_suggestions),
                t!("select2_hint_unit_concentration").as_str(),
                Some(translations),
                None,
                None,
                None,
                Some(configuration()),
                None,
            ),
            create_storage_number_of_bag: 0,
            create_storage_number_of_carton: 0,
            create_storage_entry_date: None,
            create_storage_opening_date: None,
            create_storage_expiration_date: None,
            create_storage_exit_date: None,
            create_storage_reference: String::new(),
            create_storage_batch_number: String::new(),
            create_storage_barecode: String::new(),
            create_storage_comment: String::new(),
            create_storage_to_destroy: false,
            create_storage_nb_items: 1,
            create_storage_identical_barecode: false,

            storage_error: None,
        }
    }

    /// Renders the storage form of the product to store.
    ///
    /// It shows the product name, then the fields of the storage: the
    /// concentration for a biological product, the numbers of bags and
    /// cartons for a consumable, the other fields for all; then the number of
    /// storages to create, except to update a storage, and the Cancel and
    /// Create (or Update) buttons.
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

        // Fields shown for the product type, as documented above. The
        // storages of the storage list come with the product name only, not
        // its type: a field with a value is shown too, to update or clone it.
        let product_type = self
            .create_storage_product
            .as_ref()
            .map(|product| &product.product_type);
        let is_biological = matches!(product_type, Some(ProductType::Bio))
            || self.create_storage_concentration.abs() > 0.0
            || !self
                .create_storage_unit_concentration_widget
                .selected
                .is_empty();
        let is_consumable = matches!(product_type, Some(ProductType::Cons))
            || self.create_storage_number_of_bag != 0
            || self.create_storage_number_of_carton != 0;
        let is_update = self.update_storage_id.is_some();

        let response = ui.vertical(|ui| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(form_rect), |ui| {
                ui.add_space(20.0);

                Card::new().show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("storage_create")
                        .show(ui, |ui| {
                            // The product to store.
                            if let Some(product) = &self.create_storage_product {
                                ui.label(
                                    Theme::current(ui.ctx())
                                        .heading_text(product.name.name_label.clone()),
                                );
                            }

                            ui.add_space(form_vertical_spacing);

                            // The form fields, in 2 columns. The first cell of each row
                            // starts at the first column, so a row with one cell, or a
                            // row hidden for the product type, needs no padding cell.
                            tui(ui, ui.scope_id().with("create_storage_form_grid"))
                                .reserve_available_width()
                                .style(form_grid_style(2))
                                .show(|tui| {
                                    // Store location, required, and supplier.
                                    tui.style(form_grid_column(1)).ui(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(icons::ASTERISK);
                                            self.create_storage_store_location_widget
                                                .configuration
                                                .min_size = egui::vec2(ui.available_width(), 0.0);
                                            self.create_storage_store_location_widget.ui(ui);
                                        });
                                    });
                                    tui.ui(|ui| {
                                        self.create_storage_supplier_widget
                                            .configuration
                                            .min_size = egui::vec2(ui.available_width(), 0.0);
                                        self.create_storage_supplier_widget.ui(ui);
                                    });

                                    // Quantity (all) and concentration (biological), with their units.
                                    tui.style(form_grid_column(1)).ui(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(t!("create_storage_form_quantity"));
                                            filled_frame(ui, self.create_storage_quantity.abs() > 0.0, |ui| {
                                                ui.add(egui::DragValue::new(&mut self.create_storage_quantity).speed(0.1).range(0.0..=f64::MAX))
                                            });
                                            self.create_storage_unit_quantity_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                            self.create_storage_unit_quantity_widget.ui(ui);
                                        });
                                    });
                                    if is_biological {
                                        tui.ui(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(t!("create_storage_form_concentration"));
                                                filled_frame(ui, self.create_storage_concentration.abs() > 0.0, |ui| {
                                                    ui.add(egui::DragValue::new(&mut self.create_storage_concentration).speed(0.1).range(0.0..=f64::MAX))
                                                });
                                                self.create_storage_unit_concentration_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_storage_unit_concentration_widget.ui(ui);
                                            });
                                        });
                                    }

                                    if is_consumable {
                                        // Numbers of bags and cartons.
                                        tui.style(form_grid_column(1)).ui(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(t!("create_storage_form_number_of_bag"));
                                                filled_frame(ui, self.create_storage_number_of_bag != 0, |ui| {
                                                    ui.add(egui::DragValue::new(&mut self.create_storage_number_of_bag).range(0..=u64::MAX))
                                                });
                                            });
                                        });
                                        tui.ui(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(t!("create_storage_form_number_of_carton"));
                                                filled_frame(ui, self.create_storage_number_of_carton != 0, |ui| {
                                                    ui.add(egui::DragValue::new(&mut self.create_storage_number_of_carton).range(0..=u64::MAX))
                                                });
                                            });
                                        });
                                    }

                                    // Dates.
                                    tui.style(form_grid_column(1)).ui(|ui| {
                                        date_field(ui, "create_storage_form_entry_date", &mut self.create_storage_entry_date);
                                    });
                                    tui.ui(|ui| {
                                        date_field(ui, "create_storage_form_opening_date", &mut self.create_storage_opening_date);
                                    });
                                    tui.style(form_grid_column(1)).ui(|ui| {
                                        date_field(ui, "create_storage_form_expiration_date", &mut self.create_storage_expiration_date);
                                    });
                                    tui.ui(|ui| {
                                        date_field(ui, "create_storage_form_exit_date", &mut self.create_storage_exit_date);
                                    });

                                    // Reference and batch number.
                                    tui.style(form_grid_column(1)).ui(|ui| {
                                        filled_frame(ui, !self.create_storage_reference.is_empty(), |ui| {
                                            ui.add(egui::TextEdit::singleline(&mut self.create_storage_reference).hint_text(t!("create_storage_form_reference")).desired_width(ui.available_width()))
                                        });
                                    });
                                    tui.ui(|ui| {
                                        filled_frame(ui, !self.create_storage_batch_number.is_empty(), |ui| {
                                            ui.add(egui::TextEdit::singleline(&mut self.create_storage_batch_number).hint_text(t!("create_storage_form_batch_number")).desired_width(ui.available_width()))
                                        });
                                    });

                                    // Barcode and to destroy.
                                    tui.style(form_grid_column(1)).ui(|ui| {
                                        filled_frame(ui, !self.create_storage_barecode.is_empty(), |ui| {
                                            ui.add(egui::TextEdit::singleline(&mut self.create_storage_barecode).hint_text(t!("create_storage_form_barecode")).desired_width(ui.available_width()))
                                        });
                                    });
                                    tui.ui(|ui| {
                                        filled_frame(ui, self.create_storage_to_destroy, |ui| {
                                            ui.add(Checkbox::new(&mut self.create_storage_to_destroy, t!("create_storage_form_to_destroy")))
                                        });
                                    });

                                    // Comment.
                                    tui.style(form_grid_column(1)).ui(|ui| {
                                        filled_frame(ui, !self.create_storage_comment.is_empty(), |ui| {
                                            ui.add(egui::TextEdit::multiline(&mut self.create_storage_comment).hint_text(t!("create_storage_form_comment")).desired_width(ui.available_width()))
                                        });
                                    });

                                    // Number of storages to create, and whether they share
                                    // the same barcode; one storage is updated.
                                    if !is_update {
                                        tui.ui(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(t!("create_storage_form_nb_items"));
                                                ui.add(egui::DragValue::new(&mut self.create_storage_nb_items).range(1..=u64::MAX));
                                                ui.add_enabled(
                                                    self.create_storage_nb_items > 1,
                                                    Checkbox::new(&mut self.create_storage_identical_barecode, t!("create_storage_form_identical_barecode")),
                                                );
                                            });
                                        });
                                    }
                                });

                            ui.add_space(form_vertical_spacing);

                            // Action buttons (Cancel/Create) aligned to the right.
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                                if ui
                                    .add(
                                        Button::icon_text(
                                            first_char(icons::X),
                                            t!("create_storage_form_action_cancel").to_string(),
                                        )
                                        .size(ButtonSize::Large)
                                        .accent(elegance::Accent::Red),
                                    )
                                    .clicked()
                                {
                                    // Drop the storage and go back to the list it came from.
                                    application_state.active_page = if self.back_to_storage_list {
                                        Page::StorageList
                                    } else {
                                        Page::ProductList
                                    };
                                    self.reset_form();
                                }

                                if ui
                                    .add(
                                        Button::icon_text(
                                            first_char(icons::BOX_ARROW_DOWN),
                                            if is_update {
                                                t!("create_storage_form_action_update")
                                            } else {
                                                t!("create_storage_form_action_create")
                                            }
                                            .to_string(),
                                        )
                                        .size(ButtonSize::Large),
                                    )
                                    .clicked()
                                {
                                    match validators::storage::validate(self.to_storage()) {
                                        Ok(storage) => {
                                            self.storage_error = None;
                                            let storage = Box::new(storage);
                                            application_state.action.push_back(if is_update {
                                                Action::UpdateStorage(storage)
                                            } else {
                                                Action::CreateStorage {
                                                    storage,
                                                    nb_items: self.create_storage_nb_items,
                                                    identical_barecode: self
                                                        .create_storage_nb_items
                                                        > 1
                                                        && self.create_storage_identical_barecode,
                                                }
                                            });
                                        }
                                        Err(error) => self.storage_error = Some(error),
                                    }
                                }

                                if let Some(error) = &self.storage_error {
                                    error_badge(ui, error);
                                }
                            });
                        });
                });
            });
        });

        response.response
    }
}

/// Shows the optional date `date` with its localized `label` key: a date picker
/// and a button to clear it when it is set, a button to set it to today
/// otherwise.
fn date_field(ui: &mut egui::Ui, label: &str, date: &mut Option<Date>) {
    ui.horizontal(|ui| {
        ui.label(t!(label));
        filled_frame(ui, date.is_some(), |ui| {
            let mut clear = false;
            if let Some(selected) = date.as_mut() {
                ui.add(DatePickerButton::new(selected).id_salt(label));
                clear = ui
                    .add(
                        Button::icon(
                            first_char(icons::X),
                            t!("create_storage_form_clear_date").to_string(),
                        )
                        .size(ButtonSize::Small),
                    )
                    .clicked();
            } else if ui
                .add(
                    Button::icon_text(
                        first_char(icons::CALENDAR_PLUS),
                        t!("create_storage_form_set_date").to_string(),
                    )
                    .size(ButtonSize::Small),
                )
                .clicked()
            {
                *date = Some(jiff::ZonedDateTime::now().date());
            }
            if clear {
                *date = None;
            }
        });
    });
}
