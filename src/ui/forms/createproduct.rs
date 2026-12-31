//! Create product form.
use crate::ui::forms::select2_translations;
use base64::{Engine, engine::general_purpose};
use chimitheque_types::{
    casnumber::CasNumber, category::Category, cenumber::CeNumber, classofcompound::ClassOfCompound,
    empiricalformula::EmpiricalFormula, hazardstatement::HazardStatement,
    linearformula::LinearFormula, name::Name, physicalstate::PhysicalState,
    precautionarystatement::PrecautionaryStatement, producer::Producer, producerref::ProducerRef,
    product::Product, signalword::SignalWord, supplier::Supplier, supplierref::SupplierRef,
    symbol::Symbol, tag::Tag, unit::Unit,
};
use egui::{Color32, Response, Stroke};
use egui_phosphor::regular as icons;
use egui_select2::select2::{Configuration, EguiSelect2, SelectItem, ValidateNewItemFn};
use egui_taffy::{
    TuiBuilderLogic,
    taffy::{
        self,
        prelude::{flex, length, line},
    },
    tui,
};
use elegance::{Badge, BadgeTone, Button, ButtonSize, Card, Checkbox};
use rust_i18n::t;
use std::sync::{Arc, Mutex};

use crate::{
    config::{
        CREATE_PRODUCT_FORM_DESIRED_WIDTH, CREATE_PRODUCT_FORM_WIDGET_HORIZONTAL_SPACING,
        CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING, SELECT2_BORDER_WHEN_SELECTED_CORNER_RADIUS,
        SELECT2_BORDER_WHEN_SELECTED_MARGIN, SELECT2_BORDER_WHEN_SELECTED_STROKE,
    },
    elog,
    types::ProductType,
    ui::{
        state::{Action, ApplicationState, Page},
        validators::{self, inchi, inchikey, smiles},
    },
    utils::first_char,
};

#[derive(Default)]
pub struct CreateProductForm {
    pub create_product_type: ProductType,
    pub create_product_tag_widget: EguiSelect2,
    pub create_product_category_widget: EguiSelect2,
    pub create_product_name_widget: EguiSelect2,
    pub create_product_synonym_widget: EguiSelect2,
    pub create_product_empirical_formula_widget: EguiSelect2,
    pub create_product_linear_formula_widget: EguiSelect2,
    pub create_product_cas_number_widget: EguiSelect2,
    pub create_product_ce_number_widget: EguiSelect2,
    pub create_product_specificity: String,
    pub create_product_inchi: String,
    pub create_product_inchikey: String,
    pub create_product_smiles: String,
    pub create_product_molecular_weight: f64,
    pub create_product_unit_molecular_weight_widget: EguiSelect2,
    pub create_product_temperature: f64,
    pub create_product_unit_temperature_widget: EguiSelect2,
    pub create_product_3d_formula_link: String,
    pub create_product_molecule_picture: Arc<Mutex<Option<Vec<u8>>>>,
    pub create_product_molecule_base64_picture: Option<String>, // base64 encoded image
    pub create_product_msds_link: String,
    pub create_product_producer_sheet: String,
    pub create_product_physical_state_widget: EguiSelect2,
    pub create_product_class_of_compound_widget: EguiSelect2,

    pub create_product_signal_word_widget: EguiSelect2,
    pub create_product_symbol_widget: EguiSelect2,
    pub create_product_hazard_statement_widget: EguiSelect2,
    pub create_product_precautionary_statement_widget: EguiSelect2,
    pub create_product_disposal_comment: String,
    pub create_product_remark: String,
    pub create_product_restricted: bool,
    pub create_product_radioactive: bool,

    pub create_product_concentration: f64,
    pub create_product_unit_concentration_widget: EguiSelect2,
    pub create_product_number_per_carton: i64,
    pub create_product_number_per_bag: i64,

    pub create_product_producer_widget: EguiSelect2,
    pub create_product_producer_ref_widget: EguiSelect2,
    /// Producer whose references the producer reference select lists.
    pub create_product_producer_ref_producer_id: Option<u64>,
    pub create_product_supplier_widget: EguiSelect2,
    pub create_product_supplier_refs_widget: EguiSelect2,
    /// Supplier whose references the supplier references select lists.
    pub create_product_supplier_refs_supplier_id: Option<u64>,

    /// Id of the product to update, `None` to create a new product.
    pub update_product_id: Option<u64>,

    /// Validation error of the `InChI` field, if any.
    pub inchi_error: Option<String>,
    /// Validation error of the `InChIKey` field, if any.
    pub inchikey_error: Option<String>,
    /// Validation error of the SMILES field, if any.
    pub smiles_error: Option<String>,
    /// Validation error of the whole product, shown when the user clicks
    /// Create.
    pub product_error: Option<String>,
}

impl CreateProductForm {
    pub fn apply_layout(&mut self) {
        let layout = select2_selected_layout();

        self.create_product_tag_widget.selected_layout = layout.clone();
        self.create_product_category_widget.selected_layout = layout.clone();
        self.create_product_name_widget.selected_layout = layout.clone();
        self.create_product_synonym_widget.selected_layout = layout.clone();
        self.create_product_empirical_formula_widget.selected_layout = layout.clone();
        self.create_product_linear_formula_widget.selected_layout = layout.clone();
        self.create_product_cas_number_widget.selected_layout = layout.clone();
        self.create_product_ce_number_widget.selected_layout = layout.clone();
        self.create_product_unit_molecular_weight_widget
            .selected_layout = layout.clone();
        self.create_product_unit_temperature_widget.selected_layout = layout.clone();
        self.create_product_physical_state_widget.selected_layout = layout.clone();
        self.create_product_class_of_compound_widget.selected_layout = layout.clone();
        self.create_product_signal_word_widget.selected_layout = layout.clone();
        self.create_product_symbol_widget.selected_layout = layout.clone();
        self.create_product_hazard_statement_widget.selected_layout = layout.clone();
        self.create_product_precautionary_statement_widget
            .selected_layout = layout.clone();
        self.create_product_unit_concentration_widget
            .selected_layout = layout.clone();
        self.create_product_producer_widget.selected_layout = layout.clone();
        self.create_product_producer_ref_widget.selected_layout = layout.clone();
        self.create_product_supplier_widget.selected_layout = layout.clone();
        self.create_product_supplier_refs_widget.selected_layout = layout;
    }

    /// Clears all the fields of the form, keeping the selected product type
    /// and the product to update.
    ///
    /// The form is replaced by a new one, which also clears the state of its
    /// select2 widgets, e.g. the producer and supplier references that depend
    /// on the selected producer and supplier.
    pub fn reset_form(&mut self) {
        let product_type = std::mem::take(&mut self.create_product_type);
        let update_product_id = self.update_product_id;
        *self = Self::new();
        self.apply_layout();
        self.create_product_type = product_type;
        self.update_product_id = update_product_id;
    }

    /// Makes the producer reference select list the references of the
    /// producer `producer_id` only, clearing its selection, or disables it
    /// when no producer is selected.
    fn set_producer_ref_producer(&mut self, producer_id: Option<u64>) {
        self.create_product_producer_ref_producer_id = producer_id;
        let widget = &mut self.create_product_producer_ref_widget;
        widget.clear_selected_items();
        if let Ok(mut suggestions) = widget.suggestions.lock() {
            *suggestions = None;
        }
        widget.configuration.disabled = producer_id.is_none();
        widget.validate_new_item = producer_id.map(|producer_id| {
            Arc::new(move |s: &str| validators::producerref::validate(producer_id, s))
                as ValidateNewItemFn
        });
        widget.load_suggestions = Arc::new(move |shared_suggestions, limit, offset, query| {
            crate::api::producerref::load_suggestions(
                producer_id,
                shared_suggestions,
                limit,
                offset,
                query,
            );
        });
    }

    /// Makes the supplier references select list the references of the
    /// supplier `supplier_id` only, clearing its selection, or disables it
    /// when no supplier is selected.
    fn set_supplier_refs_supplier(&mut self, supplier_id: Option<u64>) {
        self.create_product_supplier_refs_supplier_id = supplier_id;
        let widget = &mut self.create_product_supplier_refs_widget;
        widget.clear_selected_items();
        if let Ok(mut suggestions) = widget.suggestions.lock() {
            *suggestions = None;
        }
        widget.configuration.disabled = supplier_id.is_none();
        widget.validate_new_item = supplier_id.map(|supplier_id| {
            Arc::new(move |s: &str| validators::supplierref::validate(supplier_id, s))
                as ValidateNewItemFn
        });
        widget.load_suggestions = Arc::new(move |shared_suggestions, limit, offset, query| {
            crate::api::supplierref::load_suggestions(
                supplier_id,
                shared_suggestions,
                limit,
                offset,
                query,
            );
        });
    }

    /// Fills in the form with the fields of `product`, to update it.
    ///
    /// The form is cleared first. A `None` field leaves its widget empty.
    pub fn fill_from_product(&mut self, product: &Product) {
        *self = Self::new();
        self.apply_layout();

        self.update_product_id = product.product_id;

        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        let item = |id: Option<u64>, label: &str| SelectItem {
            id,
            label: label.to_string(),
        };

        self.create_product_type = match product.product_type {
            chimitheque_types::producttype::ProductType::Chem => ProductType::Chemical,
            chimitheque_types::producttype::ProductType::Bio => ProductType::Biological,
            chimitheque_types::producttype::ProductType::Cons => ProductType::Consumable,
        };

        self.create_product_inchi = text(&product.product_inchi);
        self.create_product_inchikey = text(&product.product_inchikey);
        self.create_product_smiles = text(&product.product_canonical_smiles);
        self.create_product_specificity = text(&product.product_specificity);
        self.create_product_msds_link = text(&product.product_msds);
        self.create_product_restricted = product.product_restricted;
        self.create_product_radioactive = product.product_radioactive;
        self.create_product_3d_formula_link = text(&product.product_threed_formula);
        self.create_product_disposal_comment = text(&product.product_disposal_comment);
        self.create_product_remark = text(&product.product_remark);
        self.create_product_molecular_weight = product.product_molecular_weight.unwrap_or_default();
        self.create_product_temperature = product.product_temperature.unwrap_or_default();
        self.create_product_concentration = product.product_concentration.unwrap_or_default();
        self.create_product_producer_sheet = text(&product.product_sheet);
        self.create_product_number_per_carton =
            product.product_number_per_carton.unwrap_or_default();
        self.create_product_number_per_bag = product.product_number_per_bag.unwrap_or_default();

        // The molecule picture is a `data:image/...;base64,...` URL: show its
        // bytes, which `render` encodes back into the URL.
        self.create_product_molecule_base64_picture
            .clone_from(&product.product_twod_formula);
        if let Some(picture) = &product.product_twod_formula
            && let Some((_, base64_picture)) = picture.split_once(',')
        {
            match general_purpose::STANDARD.decode(base64_picture) {
                Ok(bytes) => match self.create_product_molecule_picture.lock() {
                    Ok(mut data) => *data = Some(bytes),
                    Err(e) => elog!(error, e.to_string()),
                },
                Err(e) => elog!(error, e.to_string()),
            }
        }

        self.create_product_name_widget.selected =
            vec![item(product.name.name_id, &product.name.name_label)];
        if let Some(value) = &product.empirical_formula {
            self.create_product_empirical_formula_widget.selected = vec![item(
                value.empirical_formula_id,
                &value.empirical_formula_label,
            )];
        }
        if let Some(value) = &product.linear_formula {
            self.create_product_linear_formula_widget.selected =
                vec![item(value.linear_formula_id, &value.linear_formula_label)];
        }
        if let Some(value) = &product.physical_state {
            self.create_product_physical_state_widget.selected =
                vec![item(value.physical_state_id, &value.physical_state_label)];
        }
        if let Some(value) = &product.signal_word {
            self.create_product_signal_word_widget.selected =
                vec![item(value.signal_word_id, &value.signal_word_label)];
        }
        if let Some(value) = &product.cas_number {
            self.create_product_cas_number_widget.selected =
                vec![item(value.cas_number_id, &value.cas_number_label)];
        }
        if let Some(value) = &product.ce_number {
            self.create_product_ce_number_widget.selected =
                vec![item(value.ce_number_id, &value.ce_number_label)];
        }
        if let Some(value) = &product.category {
            self.create_product_category_widget.selected =
                vec![item(value.category_id, &value.category_label)];
        }
        if let Some(value) = &product.unit_temperature {
            self.create_product_unit_temperature_widget.selected =
                vec![item(value.unit_id, &value.unit_label)];
        }
        if let Some(value) = &product.unit_molecular_weight {
            self.create_product_unit_molecular_weight_widget.selected =
                vec![item(value.unit_id, &value.unit_label)];
        }
        if let Some(value) = &product.unit_concentration {
            self.create_product_unit_concentration_widget.selected =
                vec![item(value.unit_id, &value.unit_label)];
        }

        self.create_product_class_of_compound_widget.selected =
            items(product.classes_of_compound.as_ref(), |value| {
                item(value.class_of_compound_id, &value.class_of_compound_label)
            });
        self.create_product_synonym_widget.selected = items(product.synonyms.as_ref(), |value| {
            item(value.name_id, &value.name_label)
        });
        self.create_product_symbol_widget.selected = items(product.symbols.as_ref(), |value| {
            item(
                value.symbol_id,
                &crate::api::symbol::select_label(&value.symbol_label),
            )
        });
        self.create_product_hazard_statement_widget.selected =
            items(product.hazard_statements.as_ref(), |value| {
                item(
                    value.hazard_statement_id,
                    &format!(
                        "[ {} ] {}",
                        value.hazard_statement_reference, value.hazard_statement_label
                    ),
                )
            });
        self.create_product_precautionary_statement_widget.selected =
            items(product.precautionary_statements.as_ref(), |value| {
                item(
                    value.precautionary_statement_id,
                    &format!(
                        "[ {} ] {}",
                        value.precautionary_statement_reference,
                        value.precautionary_statement_label
                    ),
                )
            });
        self.create_product_tag_widget.selected = items(product.tags.as_ref(), |value| {
            item(value.tag_id, &value.tag_label)
        });

        // The references are selected after their producer and supplier, as
        // selecting these clears the references.
        if let Some(producer_ref) = &product.producer_ref {
            let producer = &producer_ref.producer;
            self.create_product_producer_widget.selected =
                vec![item(producer.producer_id, &producer.producer_label)];
            self.set_producer_ref_producer(producer.producer_id);
            self.create_product_producer_ref_widget.selected = vec![item(
                producer_ref.producer_ref_id,
                &producer_ref.producer_ref_label,
            )];
        }
        if let Some(supplier_refs) = &product.supplier_refs
            && let Some(first_supplier_ref) = supplier_refs.first()
        {
            let supplier = &first_supplier_ref.supplier;
            self.create_product_supplier_widget.selected =
                vec![item(supplier.supplier_id, &supplier.supplier_label)];
            self.set_supplier_refs_supplier(supplier.supplier_id);
            self.create_product_supplier_refs_widget.selected = supplier_refs
                .iter()
                .map(|value| item(value.supplier_ref_id, &value.supplier_ref_label))
                .collect();
        }
    }

    /// Builds the product to create from the fields of the form.
    ///
    /// An empty text, a number equal to 0 and an empty select become `None`.
    /// The product is not validated: the backend does it with
    /// `Product::sanitize_and_validate`.
    #[must_use]
    pub fn to_product(&self) -> Product {
        let text = |value: &str| (!value.is_empty()).then(|| value.to_string());
        let number = |value: f64| (value.abs() > 0.0).then_some(value);
        let count = |value: i64| (value != 0).then_some(value);
        let unit = |widget: &EguiSelect2| {
            widget.selected.first().map(|item| Unit {
                unit_id: item.id,
                unit_label: item.label.clone(),
                ..Default::default()
            })
        };
        let producer = self
            .create_product_producer_widget
            .selected
            .first()
            .map(|item| Producer {
                producer_id: item.id,
                producer_label: item.label.clone(),
                ..Default::default()
            })
            .unwrap_or_default();
        let supplier = self
            .create_product_supplier_widget
            .selected
            .first()
            .map(|item| Supplier {
                supplier_id: item.id,
                supplier_label: item.label.clone(),
                ..Default::default()
            })
            .unwrap_or_default();

        Product {
            product_id: self.update_product_id,
            product_type: match self.create_product_type {
                // The form starts on chemical products and has no "all" type.
                ProductType::Chemical | ProductType::All => {
                    chimitheque_types::producttype::ProductType::Chem
                }
                ProductType::Biological => chimitheque_types::producttype::ProductType::Bio,
                ProductType::Consumable => chimitheque_types::producttype::ProductType::Cons,
            },
            product_inchi: text(&self.create_product_inchi),
            product_inchikey: text(&self.create_product_inchikey),
            product_canonical_smiles: text(&self.create_product_smiles),
            product_specificity: text(&self.create_product_specificity),
            product_msds: text(&self.create_product_msds_link),
            product_restricted: self.create_product_restricted,
            product_radioactive: self.create_product_radioactive,
            product_twod_formula: self.create_product_molecule_base64_picture.clone(),
            product_threed_formula: text(&self.create_product_3d_formula_link),
            product_disposal_comment: text(&self.create_product_disposal_comment),
            product_remark: text(&self.create_product_remark),
            product_molecular_weight: number(self.create_product_molecular_weight),
            product_temperature: number(self.create_product_temperature),
            product_concentration: number(self.create_product_concentration),
            product_sheet: text(&self.create_product_producer_sheet),
            product_number_per_carton: count(self.create_product_number_per_carton),
            product_number_per_bag: count(self.create_product_number_per_bag),
            name: self
                .create_product_name_widget
                .selected
                .first()
                .map(|item| Name {
                    name_id: item.id,
                    name_label: item.label.clone(),
                    ..Default::default()
                })
                .unwrap_or_default(),
            empirical_formula: self
                .create_product_empirical_formula_widget
                .selected
                .first()
                .map(|item| EmpiricalFormula {
                    empirical_formula_id: item.id,
                    empirical_formula_label: item.label.clone(),
                    ..Default::default()
                }),
            linear_formula: self
                .create_product_linear_formula_widget
                .selected
                .first()
                .map(|item| LinearFormula {
                    linear_formula_id: item.id,
                    linear_formula_label: item.label.clone(),
                    ..Default::default()
                }),
            physical_state: self
                .create_product_physical_state_widget
                .selected
                .first()
                .map(|item| PhysicalState {
                    physical_state_id: item.id,
                    physical_state_label: item.label.clone(),
                    ..Default::default()
                }),
            signal_word: self
                .create_product_signal_word_widget
                .selected
                .first()
                .map(|item| SignalWord {
                    signal_word_id: item.id,
                    signal_word_label: item.label.clone(),
                    ..Default::default()
                }),
            cas_number: self
                .create_product_cas_number_widget
                .selected
                .first()
                .map(|item| CasNumber {
                    cas_number_id: item.id,
                    cas_number_label: item.label.clone(),
                    ..Default::default()
                }),
            ce_number: self
                .create_product_ce_number_widget
                .selected
                .first()
                .map(|item| CeNumber {
                    ce_number_id: item.id,
                    ce_number_label: item.label.clone(),
                    ..Default::default()
                }),
            producer_ref: self
                .create_product_producer_ref_widget
                .selected
                .first()
                .map(|item| ProducerRef {
                    producer_ref_id: item.id,
                    producer_ref_label: item.label.clone(),
                    producer: producer.clone(),
                    ..Default::default()
                }),
            category: self
                .create_product_category_widget
                .selected
                .first()
                .map(|item| Category {
                    category_id: item.id,
                    category_label: item.label.clone(),
                    ..Default::default()
                }),
            unit_temperature: unit(&self.create_product_unit_temperature_widget),
            unit_molecular_weight: unit(&self.create_product_unit_molecular_weight_widget),
            unit_concentration: unit(&self.create_product_unit_concentration_widget),
            classes_of_compound: selected_items(
                &self.create_product_class_of_compound_widget,
                |item| ClassOfCompound {
                    class_of_compound_id: item.id,
                    class_of_compound_label: item.label.clone(),
                    ..Default::default()
                },
            ),
            synonyms: selected_items(&self.create_product_synonym_widget, |item| Name {
                name_id: item.id,
                name_label: item.label.clone(),
                ..Default::default()
            }),
            symbols: selected_items(&self.create_product_symbol_widget, |item| Symbol {
                symbol_id: item.id,
                symbol_label: crate::api::symbol::code(&item.label).to_string(),
                ..Default::default()
            }),
            hazard_statements: selected_items(
                &self.create_product_hazard_statement_widget,
                |item| HazardStatement {
                    hazard_statement_id: item.id,
                    hazard_statement_label: item.label.clone(),
                    ..Default::default()
                },
            ),
            precautionary_statements: selected_items(
                &self.create_product_precautionary_statement_widget,
                |item| PrecautionaryStatement {
                    precautionary_statement_id: item.id,
                    precautionary_statement_label: item.label.clone(),
                    ..Default::default()
                },
            ),
            supplier_refs: selected_items(&self.create_product_supplier_refs_widget, |item| {
                SupplierRef {
                    supplier_ref_id: item.id,
                    supplier_ref_label: item.label.clone(),
                    supplier: supplier.clone(),
                    ..Default::default()
                }
            }),
            tags: selected_items(&self.create_product_tag_widget, |item| Tag {
                tag_id: item.id,
                tag_label: item.label.clone(),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    pub fn new() -> Self {
        // We can not set selected_layout as when new is called statics (in config.rs) have not been initialized yet.
        CreateProductForm {
            create_product_tag_widget: EguiSelect2::new(
                Arc::new(crate::api::tag::load_suggestions),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                Some(Arc::new(validators::tag::validate)),
                Some(Configuration {
                    multiple: true,
                    read_only: false,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_tag")),
            create_product_category_widget: EguiSelect2::new(
                Arc::new(crate::api::category::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_category")),
            create_product_name_widget: EguiSelect2::new(
                Arc::new(crate::api::name::load_suggestions),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                Some(Arc::new(validators::name::validate)),
                Some(Configuration {
                    multiple: false,
                    read_only: false,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_name")),
            create_product_synonym_widget: EguiSelect2::new(
                Arc::new(crate::api::name::load_suggestions),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                Some(Arc::new(validators::name::validate)),
                Some(Configuration {
                    multiple: true,
                    read_only: false,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_synonym")),
            create_product_empirical_formula_widget: EguiSelect2::new(
                Arc::new(crate::api::empiricalformula::load_suggestions),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                Some(Arc::new(validators::empiricalformula::validate)),
                Some(Configuration {
                    multiple: false,
                    read_only: false,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_empirical_formula")),
            create_product_linear_formula_widget: EguiSelect2::new(
                Arc::new(crate::api::linearformula::load_suggestions),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                Some(Arc::new(validators::linearformula::validate)),
                Some(Configuration {
                    multiple: false,
                    read_only: false,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_linear_formula")),
            create_product_cas_number_widget: EguiSelect2::new(
                Arc::new(crate::api::casnumber::load_suggestions),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                Some(Arc::new(validators::casnumber::validate)),
                Some(Configuration {
                    multiple: false,
                    read_only: false,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_cas_number")),
            create_product_ce_number_widget: EguiSelect2::new(
                Arc::new(crate::api::cenumber::load_suggestions),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                Some(Arc::new(validators::cenumber::validate)),
                Some(Configuration {
                    multiple: false,
                    read_only: false,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_ce_number")),
            create_product_unit_molecular_weight_widget: EguiSelect2::new(
                Arc::new(crate::api::unitmolecularweight::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_unit_molecular_weight")),
            create_product_unit_temperature_widget: EguiSelect2::new(
                Arc::new(crate::api::unittemperature::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_unit_temperature")),
            create_product_physical_state_widget: EguiSelect2::new(
                Arc::new(crate::api::physicalstate::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_physical_state")),
            create_product_class_of_compound_widget: EguiSelect2::new(
                Arc::new(crate::api::classofcompound::load_suggestions),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                Some(Arc::new(validators::classofcompound::validate)),
                Some(Configuration {
                    multiple: true,
                    read_only: false,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_class_of_compound")),
            create_product_signal_word_widget: EguiSelect2::new(
                Arc::new(crate::api::signalword::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_signal_word")),
            create_product_symbol_widget: crate::api::symbol::symbol_select(Configuration {
                multiple: true,
                read_only: true,
                ..Default::default()
            }),
            create_product_hazard_statement_widget: EguiSelect2::new(
                Arc::new(crate::api::hazardstatement::load_suggestions),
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
            .with_translations_fn(select2_translations("select2_hint_hazard_statement")),
            create_product_precautionary_statement_widget: EguiSelect2::new(
                Arc::new(crate::api::precautionarystatement::load_suggestions),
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
            .with_translations_fn(select2_translations("select2_hint_precautionary_statement")),
            create_product_unit_concentration_widget: EguiSelect2::new(
                Arc::new(crate::api::unitconcentration::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_unit_concentration")),
            create_product_producer_widget: EguiSelect2::new(
                Arc::new(crate::api::producer::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_producer")),
            // Enabled, with its loader, once a producer is selected.
            create_product_producer_ref_widget: EguiSelect2::new(
                Arc::new(|_, _, _, _| ()),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: false,
                    disabled: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_producer_ref")),
            create_product_supplier_widget: EguiSelect2::new(
                Arc::new(crate::api::supplier::load_suggestions),
                "",
                None,
                None,
                None,
                None,
                Some(Configuration {
                    multiple: false,
                    read_only: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_supplier")),
            // Enabled, with its loader, once a supplier is selected.
            create_product_supplier_refs_widget: EguiSelect2::new(
                Arc::new(|_, _, _, _| ()),
                "",
                None,
                None,
                Some(Box::new(error_badge)),
                None,
                Some(Configuration {
                    multiple: true,
                    read_only: false,
                    disabled: true,
                    ..Default::default()
                }),
                None,
            )
            .with_translations_fn(select2_translations("select2_hint_supplier_ref")),

            // Initialize all remaining fields
            create_product_type: ProductType::Chemical,
            create_product_msds_link: String::default(),
            create_product_producer_sheet: String::default(),
            create_product_disposal_comment: String::default(),
            create_product_remark: String::default(),
            create_product_specificity: String::default(),
            create_product_inchi: String::default(),
            create_product_inchikey: String::default(),
            create_product_smiles: String::default(),
            create_product_temperature: 0.0,
            create_product_molecular_weight: 0.0,
            create_product_restricted: false,
            create_product_radioactive: false,
            create_product_3d_formula_link: String::default(),
            create_product_molecule_picture: Arc::new(Mutex::new(None)),
            create_product_molecule_base64_picture: None,
            create_product_concentration: 0.0,
            create_product_number_per_carton: 0,
            create_product_number_per_bag: 0,
            create_product_producer_ref_producer_id: None,
            create_product_supplier_refs_supplier_id: None,

            update_product_id: None,

            inchi_error: None,
            inchikey_error: None,
            smiles_error: None,
            product_error: None,
        }
    }

    /// Fills the empirical formula in, when it is empty, with the one computed
    /// from the linear formula, once the linear formula changed from
    /// `linear_formula_before`. It is computed like a typed new empirical
    /// formula, and saved as such: the backend reuses an existing one with the
    /// same label. Nothing is filled in from an invalid linear formula.
    fn fill_empirical_formula(&mut self, linear_formula_before: Option<&str>) {
        let Some(linear_formula) = self.create_product_linear_formula_widget.selected.first()
        else {
            return;
        };
        if Some(linear_formula.label.as_str()) == linear_formula_before
            || !self
                .create_product_empirical_formula_widget
                .selected
                .is_empty()
        {
            return;
        }

        if let Ok(empirical_formula) = validators::empiricalformula::validate(&linear_formula.label)
        {
            self.create_product_empirical_formula_widget.selected = vec![SelectItem {
                id: None,
                label: empirical_formula,
            }];
        }
    }

    /// Renders the complete create product form UI component.
    /// This function is responsible for:
    /// 1. Calculating and positioning the form container within the application window
    /// 2. Rendering all form widgets including:
    ///    - Product type selection (Chemical/Biological/Consumable)
    ///    - The fields of the selected product type, as documented in
    ///      `chimitheque_types::product::Product`: tags, category, name and
    ///      synonyms for all types; chemical identifiers (`InChI`, `InChIKey`,
    ///      SMILES), formulas, molecular weight and concentration for chemicals;
    ///      temperature and supplier references for biologicals; numbers per
    ///      carton and per bag for consumables; the required producer and
    ///      producer reference for biologicals and consumables
    ///    - File upload for molecule images
    ///    - Action buttons (Cancel/Create)
    /// 3. Handling user interactions and validation states
    /// 4. Returning the egui Response for event handling by the caller
    ///
    /// The form is rendered as a vertically centered panel with a light background
    /// and rounded corners, following the application's visual theme.
    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        application_state: &mut ApplicationState,
    ) -> Response {
        // Get config values from static OnceLock variables
        let create_product_form_desired_width = CREATE_PRODUCT_FORM_DESIRED_WIDTH;
        let create_product_form_widget_vertical_spacing =
            CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING;

        // Calculate create product form outer x margin to center it horizontally.
        let create_product_form_outer_x_margin = (application_state.central_panel_rect.width()
            - create_product_form_desired_width)
            / 2.0;

        // Calculate search form size and position (ie. rect).
        let create_product_form_top_left = application_state.central_panel_rect.left_top()
            + egui::vec2(create_product_form_outer_x_margin, 0.0);
        let create_product_form_bottom_right = application_state.central_panel_rect.right_bottom()
            - egui::vec2(create_product_form_outer_x_margin, 0.0);
        let create_product_form_rec = egui::Rect::from_two_pos(
            create_product_form_top_left,
            create_product_form_bottom_right,
        );

        application_state.search_rect = create_product_form_rec;

        let response = ui.vertical(|ui| {
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(create_product_form_rec),
                |ui| {
                    ui.add_space(20.0);

                    Card::new().show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("product_create")
                            .show(ui, |ui| {
                                // Radio buttons for selecting the product type (Chemical/Biological/Consumable)
                                // Changing the product type clears the form.
                                let mut product_type_changed = false;
                                // In 3 equal columns.
                                tui(ui, ui.scope_id().with("create_product_form_product_type_grid"))
                                    .reserve_available_width()
                                    .style(form_grid_style(3))
                                    .show(|tui| {
                                        tui.ui(|ui| {
                                        product_type_changed |= ui
                                            .radio_value(
                                                &mut self.create_product_type,
                                                ProductType::Chemical,
                                                format!(
                                                    "{} {}",
                                                    icons::ATOM,
                                                    t!("create_product_form_product_type_chemical")
                                                ),
                                            )
                                            .changed();
                                        });
                                        tui.ui(|ui| {
                                        product_type_changed |= ui
                                            .radio_value(
                                                &mut self.create_product_type,
                                                ProductType::Biological,
                                                format!(
                                                    "{} {}",
                                                    icons::DNA,
                                                    t!("create_product_form_product_type_biological")
                                                ),
                                            )
                                            .changed();
                                        });
                                        tui.ui(|ui| {
                                        product_type_changed |= ui
                                            .radio_value(
                                                &mut self.create_product_type,
                                                ProductType::Consumable,
                                                format!(
                                                    "{} {}",
                                                    icons::PACKAGE,
                                                    t!("create_product_form_product_type_consumable")
                                                ),
                                            )
                                            .changed();
                                        });
                                    });
                                if product_type_changed {
                                    self.reset_form();
                                }

                                ui.add_space(create_product_form_widget_vertical_spacing);

                                // Fields shown for each product type, as documented in the
                                // `chimitheque_types::product::Product` struct.
                                let is_chemical =
                                    self.create_product_type == ProductType::Chemical;
                                let is_biological =
                                    self.create_product_type == ProductType::Biological;
                                let is_consumable =
                                    self.create_product_type == ProductType::Consumable;
                                let is_chemical_or_biological = is_chemical || is_biological;

                                // The main form fields, in 2 columns. The cells stretch to the
                                // column width, so the widgets only fill `available_width`.
                                // The first cell of each row starts at the first column, so a row
                                // with one cell, or a row hidden for the product type, needs no
                                // padding cell.
                                tui(ui, ui.scope_id().with("create_product_form_grid"))
                                    .reserve_available_width()
                                    .style(form_grid_style(2))
                                    .show(|tui| {
                                        // Tags and category (all).
                                        tui.style(form_grid_column(1)).ui(|ui| {
                                            self.create_product_tag_widget.configuration.min_size =
                                                egui::vec2(ui.available_width(), 0.0);
                                            self.create_product_tag_widget.ui(ui);
                                        });
                                        tui.ui(|ui| {
                                            self.create_product_category_widget
                                                .configuration
                                                .min_size = egui::vec2(ui.available_width(), 0.0);
                                            self.create_product_category_widget.ui(ui);
                                        });

                                        // Name, required, and synonyms (all).
                                        tui.style(form_grid_column(1)).ui(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(icons::ASTERISK);
                                                self.create_product_name_widget
                                                    .configuration
                                                    .min_size =
                                                    egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_name_widget.ui(ui);
                                            });
                                        });
                                        tui.ui(|ui| {
                                            self.create_product_synonym_widget
                                                .configuration
                                                .min_size = egui::vec2(ui.available_width(), 0.0);
                                            self.create_product_synonym_widget.ui(ui);
                                        });

                                        if is_chemical {
                                            // Formulas.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                self.create_product_empirical_formula_widget
                                                    .configuration
                                                    .min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_empirical_formula_widget.ui(ui);
                                            });
                                            tui.ui(|ui| {
                                                self.create_product_linear_formula_widget
                                                    .configuration
                                                    .min_size = egui::vec2(ui.available_width(), 0.0);
                                                let linear_formula_before = self
                                                    .create_product_linear_formula_widget
                                                    .selected
                                                    .first()
                                                    .map(|item| item.label.clone());
                                                self.create_product_linear_formula_widget.ui(ui);
                                                self.fill_empirical_formula(
                                                    linear_formula_before.as_deref(),
                                                );
                                            });

                                            // CAS and CE numbers.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                self.create_product_cas_number_widget
                                                    .configuration
                                                    .min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_cas_number_widget.ui(ui);
                                            });
                                            tui.ui(|ui| {
                                                self.create_product_ce_number_widget
                                                    .configuration
                                                    .min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_ce_number_widget.ui(ui);
                                            });

                                            // Specificity.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                filled_frame(ui, !self.create_product_specificity.is_empty(), |ui| {
                                                    ui.add(egui::TextEdit::singleline(&mut self.create_product_specificity).hint_text(t!("create_product_form_specificity")).desired_width(ui.available_width()))
                                                });
                                            });

                                            // InChI, with validation.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                let response = filled_frame(ui, !self.create_product_inchi.is_empty(), |ui| {
                                                    ui.add(egui::TextEdit::singleline(&mut self.create_product_inchi).hint_text(t!("create_product_form_inchi")).desired_width(ui.available_width()))
                                                });
                                                if response.inner.changed() {
                                                    self.inchi_error = inchi::validate(&self.create_product_inchi).err();
                                                }
                                                if let Some(error) = &self.inchi_error {
                                                    error_badge(ui, error);
                                                }
                                            });

                                            // InChIKey, with validation.
                                            tui.ui(|ui| {
                                                let response = filled_frame(ui, !self.create_product_inchikey.is_empty(), |ui| {
                                                    ui.add(egui::TextEdit::singleline(&mut self.create_product_inchikey).hint_text(t!("create_product_form_inchikey")).desired_width(ui.available_width()))
                                                });
                                                if response.inner.changed() {
                                                    self.inchikey_error = inchikey::validate(&self.create_product_inchikey).err();
                                                }
                                                if let Some(error) = &self.inchikey_error {
                                                    error_badge(ui, error);
                                                }
                                            });

                                            // SMILES, with validation.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                let response = filled_frame(ui, !self.create_product_smiles.is_empty(), |ui| {
                                                    ui.add(egui::TextEdit::singleline(&mut self.create_product_smiles).hint_text(t!("create_product_form_smiles")).desired_width(ui.available_width()))
                                                });
                                                if response.inner.changed() {
                                                    self.smiles_error = smiles::validate(&self.create_product_smiles).err();
                                                }
                                                if let Some(error) = &self.smiles_error {
                                                    error_badge(ui, error);
                                                }
                                            });

                                            // Molecular weight and concentration, with their units.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(t!("create_product_form_molecular_weight"));
                                                    filled_frame(ui, self.create_product_molecular_weight.abs() > 0.0, |ui| {
                                                        ui.add(egui::DragValue::new(&mut self.create_product_molecular_weight).speed(0.1))
                                                    });
                                                    self.create_product_unit_molecular_weight_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                    self.create_product_unit_molecular_weight_widget.ui(ui);
                                                });
                                            });
                                            tui.ui(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(t!("create_product_form_concentration"));
                                                    filled_frame(ui, self.create_product_concentration.abs() > 0.0, |ui| {
                                                        ui.add(egui::DragValue::new(&mut self.create_product_concentration).speed(0.1).range(0.0..=f64::MAX))
                                                    });
                                                    self.create_product_unit_concentration_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                    self.create_product_unit_concentration_widget.ui(ui);
                                                });
                                            });

                                            // 3D formula link and molecule picture upload.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                filled_frame(ui, !self.create_product_3d_formula_link.is_empty(), |ui| {
                                                    ui.add(egui::TextEdit::singleline(&mut self.create_product_3d_formula_link).hint_text(t!("create_product_form_3d_formula_link")).desired_width(ui.available_width()))
                                                });
                                            });
                                            tui.ui(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(t!("create_product_form_molecule_picture"));
                                                    if ui.button(t!("open_file")).clicked() {
                                                        let create_product_molecule_picture_clone =
                                                            Arc::clone(&self.create_product_molecule_picture);

                                                        // 1. Create the dialog asynchronously
                                                        let task = async move {
                                                            let file = rfd::AsyncFileDialog::new()
                                                                .add_filter("image", &["png"])
                                                                .add_filter("image", &["jpg"])
                                                                .add_filter("image", &["jpeg"])
                                                                .pick_file()
                                                                .await;

                                                            if let Some(file) = file {
                                                                // Read image bytes
                                                                let image_bytes = file.read().await;

                                                                match create_product_molecule_picture_clone.lock() {
                                                                    Ok(mut data) => {
                                                                        *data = Some(image_bytes);
                                                                    }
                                                                    Err(e) => {
                                                                        elog!(error, e.to_string());
                                                                    }
                                                                }
                                                            }
                                                        };

                                                        #[cfg(target_arch = "wasm32")]
                                                        {
                                                            wasm_bindgen_futures::spawn_local(task);
                                                        }
                                                        #[cfg(not(target_arch = "wasm32"))]
                                                        {
                                                            std::thread::spawn(move || {
                                                                pollster::block_on(task);
                                                            });
                                                        }
                                                    }
                                                });
                                            });

                                            // Molecule picture preview, under the upload button.
                                            tui.style(form_grid_column(2)).ui(|ui| {
                                                match self.create_product_molecule_picture.lock() {
                                                    Ok(data) => {
                                                        let maybe_image_bytes = data.clone();

                                                        if let Some(image_bytes) = maybe_image_bytes {
                                                            // Encode image bytes to Base64
                                                            let base64_encoded =
                                                                general_purpose::STANDARD.encode(&image_bytes);

                                                            // Format image data URL
                                                            let image_data_url =
                                                                format!("data:image/png;base64,{base64_encoded}");

                                                            // Set the base64 picture URL
                                                            self.create_product_molecule_base64_picture =
                                                                Some(image_data_url);

                                                            // Display the image from image_bytes
                                                            // Use a unique URI string so egui can cache the image texture internally
                                                            ui.add(
                                                                egui::Image::from_bytes(
                                                                    "bytes://product_image.png",
                                                                    image_bytes,
                                                                )
                                                                .fit_to_exact_size(egui::vec2(150.0, 150.0)),
                                                            );
                                                        }
                                                    }
                                                    Err(e) => {
                                                        elog!(error, e.to_string());
                                                    }
                                                }
                                            });
                                        }

                                        if is_biological || is_consumable {
                                            // Producer, required, then one of its references, required.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(icons::ASTERISK);
                                                    self.create_product_producer_widget
                                                        .configuration
                                                        .min_size = egui::vec2(ui.available_width(), 0.0);
                                                    self.create_product_producer_widget.ui(ui);
                                                });
                                            });
                                            let producer_id = self
                                                .create_product_producer_widget
                                                .selected
                                                .first()
                                                .and_then(|producer| producer.id);
                                            if producer_id
                                                != self.create_product_producer_ref_producer_id
                                            {
                                                self.set_producer_ref_producer(producer_id);
                                            }
                                            tui.ui(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(icons::ASTERISK);
                                                    self.create_product_producer_ref_widget
                                                        .configuration
                                                        .min_size = egui::vec2(ui.available_width(), 0.0);
                                                    self.create_product_producer_ref_widget.ui(ui);
                                                });
                                            });
                                        }

                                        if is_biological {
                                            // Temperature, with its unit.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(t!("create_product_form_temperature"));
                                                    filled_frame(ui, self.create_product_temperature.abs() > 0.0, |ui| {
                                                        ui.add(egui::DragValue::new(&mut self.create_product_temperature).speed(0.1))
                                                    });
                                                    self.create_product_unit_temperature_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                    self.create_product_unit_temperature_widget.ui(ui);
                                                });
                                            });

                                            // Supplier, then some of its references.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                self.create_product_supplier_widget
                                                    .configuration
                                                    .min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_supplier_widget.ui(ui);
                                            });
                                            let supplier_id = self
                                                .create_product_supplier_widget
                                                .selected
                                                .first()
                                                .and_then(|supplier| supplier.id);
                                            if supplier_id
                                                != self.create_product_supplier_refs_supplier_id
                                            {
                                                self.set_supplier_refs_supplier(supplier_id);
                                            }
                                            tui.ui(|ui| {
                                                self.create_product_supplier_refs_widget
                                                    .configuration
                                                    .min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_supplier_refs_widget.ui(ui);
                                            });
                                        }

                                        if is_consumable {
                                            // Numbers per carton and per bag.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(t!("create_product_form_number_per_carton"));
                                                    filled_frame(ui, self.create_product_number_per_carton != 0, |ui| {
                                                        ui.add(egui::DragValue::new(&mut self.create_product_number_per_carton).range(0..=i64::MAX))
                                                    });
                                                });
                                            });
                                            tui.ui(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(t!("create_product_form_number_per_bag"));
                                                    filled_frame(ui, self.create_product_number_per_bag != 0, |ui| {
                                                        ui.add(egui::DragValue::new(&mut self.create_product_number_per_bag).range(0..=i64::MAX))
                                                    });
                                                });
                                            });
                                        }

                                        // MSDS link (all) and producer sheet (chemical, biological).
                                        tui.style(form_grid_column(1)).ui(|ui| {
                                            filled_frame(ui, !self.create_product_msds_link.is_empty(), |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut self.create_product_msds_link).hint_text(t!("create_product_form_msds_link")).desired_width(ui.available_width()))
                                            });
                                        });
                                        if is_chemical_or_biological {
                                            tui.ui(|ui| {
                                                filled_frame(ui, !self.create_product_producer_sheet.is_empty(), |ui| {
                                                    ui.add(egui::TextEdit::singleline(&mut self.create_product_producer_sheet).hint_text(t!("create_product_form_producer_sheet")).desired_width(ui.available_width()))
                                                });
                                            });
                                        }

                                        if is_chemical_or_biological {
                                            // Physical state and classes of compound.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                self.create_product_physical_state_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_physical_state_widget.ui(ui);
                                            });
                                            tui.ui(|ui| {
                                                self.create_product_class_of_compound_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_class_of_compound_widget.ui(ui);
                                            });

                                            // Signal word and symbols.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                self.create_product_signal_word_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_signal_word_widget.ui(ui);
                                            });
                                            tui.ui(|ui| {
                                                self.create_product_symbol_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_symbol_widget.ui(ui);
                                            });

                                            // Hazard and precautionary statements.
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                self.create_product_hazard_statement_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_hazard_statement_widget.ui(ui);
                                            });
                                            tui.ui(|ui| {
                                                self.create_product_precautionary_statement_widget.configuration.min_size = egui::vec2(ui.available_width(), 0.0);
                                                self.create_product_precautionary_statement_widget.ui(ui);
                                            });

                                            // Restricted (chemical, biological) and radioactive (chemical).
                                            tui.style(form_grid_column(1)).ui(|ui| {
                                                filled_frame(ui, self.create_product_restricted, |ui| {
                                                    ui.add(Checkbox::new(&mut self.create_product_restricted, t!("create_product_form_restricted")))
                                                });
                                            });
                                            if is_chemical {
                                                tui.ui(|ui| {
                                                    filled_frame(ui, self.create_product_radioactive, |ui| {
                                                        ui.add(Checkbox::new(&mut self.create_product_radioactive, t!("create_product_form_radioactive")))
                                                    });
                                                });
                                            }
                                        }

                                        // Disposal comment and remark (all).
                                        tui.style(form_grid_column(1)).ui(|ui| {
                                            filled_frame(ui, !self.create_product_disposal_comment.is_empty(), |ui| {
                                                ui.add(egui::TextEdit::multiline(&mut self.create_product_disposal_comment).hint_text(t!("create_product_form_disposal_comment")).desired_width(ui.available_width()))
                                            });
                                        });
                                        tui.ui(|ui| {
                                            filled_frame(ui, !self.create_product_remark.is_empty(), |ui| {
                                                ui.add(egui::TextEdit::multiline(&mut self.create_product_remark).hint_text(t!("create_product_form_remark")).desired_width(ui.available_width()))
                                            });
                                        });
                                    });

                                ui.add_space(create_product_form_widget_vertical_spacing);

                                // ===== ACTION BUTTONS SECTION =====
                                // Layout for action buttons (Cancel/Create) aligned to the right
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::TOP),
                                    |ui| {
                                        if ui.add(Button::icon_text(first_char(icons::X), t!("create_product_form_action_cancel").to_string()).outline().size(ButtonSize::Large))
                                        .clicked()
                                        {
                                            // Drop the product and go back to all the products.
                                            self.reset_form();
                                            self.update_product_id = None;

                                            application_state.action.push_back(Action::ResetSearchFilters);
                                            application_state.action.push_back(Action::GetProducts(false));
                                            application_state.active_page = Page::ProductList;
                                        }

                                        let save_label = if self.update_product_id.is_some() {
                                            t!("create_product_form_action_update")
                                        } else {
                                            t!("create_product_form_action_create")
                                        };
                                        if ui.add(Button::icon_text(first_char(icons::MAGIC_WAND), save_label.to_string()).accent(elegance::Accent::Green).size(ButtonSize::Large))
                                        .clicked()
                                        {
                                            match validators::product::validate(self.to_product()) {
                                                Ok(product) => {
                                                    self.product_error = None;
                                                    let product = Box::new(product);
                                                    application_state.action.push_back(
                                                        if self.update_product_id.is_some() {
                                                            Action::UpdateProduct(product)
                                                        } else {
                                                            Action::CreateProduct(product)
                                                        },
                                                    );
                                                }
                                                Err(error) => self.product_error = Some(error),
                                            }
                                        }

                                        if let Some(error) = &self.product_error {
                                            error_badge(ui, error);
                                        }
                                    },
                                );
                            });
                    });
                },
            );
        });

        response.response
    }
}

/// The layout of the select2 widgets of the forms: a border around a widget
/// with a selection, like the filled in text fields.
pub(crate) fn select2_selected_layout() -> egui_select2::select2::SelectedLayout {
    egui_select2::select2::SelectedLayout {
        show_border_when_selected: true,
        border_when_selected_stroke: *SELECT2_BORDER_WHEN_SELECTED_STROKE.get().unwrap_or(
            &Stroke {
                width: 0.0,
                color: Color32::TRANSPARENT,
            },
        ),
        border_when_selected_margin: SELECT2_BORDER_WHEN_SELECTED_MARGIN,
        border_when_selected_corner_radius: SELECT2_BORDER_WHEN_SELECTED_CORNER_RADIUS,
    }
}

/// The `egui_taffy` style of a form grid of `columns` equal columns, whose cells
/// stretch to fill their column, spaced like the rest of the form.
pub(crate) fn form_grid_style(columns: usize) -> taffy::Style {
    taffy::Style {
        display: taffy::Display::Grid,
        grid_template_columns: vec![flex(1.0); columns],
        gap: taffy::Size {
            width: length(CREATE_PRODUCT_FORM_WIDGET_HORIZONTAL_SPACING),
            height: length(CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING),
        },
        size: taffy::Size {
            width: taffy::Dimension::percent(1.0),
            height: taffy::Dimension::auto(),
        },
        align_items: taffy::AlignItems::STRETCH,
        justify_items: taffy::AlignItems::STRETCH,
        ..Default::default()
    }
}

/// The `egui_taffy` style of a form grid cell placed in the `column` (from 1).
/// A cell placed before the current column starts a new row.
pub(crate) fn form_grid_column(column: i16) -> taffy::Style {
    taffy::Style {
        grid_column: line(column),
        ..Default::default()
    }
}

/// Shows `add_contents` with the border of the select2 widgets with a
/// selection when the field is `filled` in, and without a border otherwise.
pub(crate) fn filled_frame<R>(
    ui: &mut egui::Ui,
    filled: bool,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let frame = if filled {
        egui::Frame::new()
            .stroke(
                SELECT2_BORDER_WHEN_SELECTED_STROKE
                    .get()
                    .copied()
                    .unwrap_or(Stroke::NONE),
            )
            .inner_margin(SELECT2_BORDER_WHEN_SELECTED_MARGIN)
            .corner_radius(SELECT2_BORDER_WHEN_SELECTED_CORNER_RADIUS)
    } else {
        egui::Frame::new()
    };
    frame.show(ui, add_contents)
}

/// The selected items of a select2 widget, built with `item`, or `None` when
/// none is selected.
fn selected_items<T>(widget: &EguiSelect2, item: impl Fn(&SelectItem) -> T) -> Option<Vec<T>> {
    (!widget.selected.is_empty()).then(|| widget.selected.iter().map(item).collect())
}

/// The select2 items of a list field of a product, built with `item`, or no
/// item when the field is `None`.
fn items<T>(values: Option<&Vec<T>>, item: impl Fn(&T) -> SelectItem) -> Vec<SelectItem> {
    values.into_iter().flatten().map(item).collect()
}

/// Shows a validation error as a red badge, for the text fields and the
/// select2 widgets of the form.
pub(crate) fn error_badge(ui: &mut egui::Ui, error: &str) -> egui::Response {
    ui.add(Badge::new(error, BadgeTone::Danger).preserve_case())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::CreateProductForm;
    use crate::types::ProductType;
    use egui_select2::select2::SelectItem;

    fn item(id: Option<u64>, label: &str) -> SelectItem {
        SelectItem {
            id,
            label: label.to_string(),
        }
    }

    #[test]
    fn test_to_product() {
        let mut form = CreateProductForm::new();
        form.create_product_type = ProductType::Biological;
        form.create_product_name_widget.selected = vec![item(None, "bovine serum albumin")];
        form.create_product_tag_widget.selected = vec![item(Some(3), "fridge"), item(None, "new")];
        form.create_product_producer_widget.selected = vec![item(Some(1), "Acros Organics")];
        form.create_product_producer_ref_widget.selected = vec![item(Some(2), "ETOH-99")];
        form.create_product_temperature = -20.0;
        form.create_product_unit_temperature_widget.selected = vec![item(Some(14), "°C")];
        form.create_product_specificity = "pure".to_string();
        form.create_product_restricted = true;

        let mut product = form.to_product();

        assert!(matches!(
            product.product_type,
            chimitheque_types::producttype::ProductType::Bio
        ));
        assert_eq!(product.name.name_id, None);
        assert_eq!(product.name.name_label, "bovine serum albumin");
        let tags = product.tags.as_ref().unwrap();
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].tag_id, Some(3));
        let producer_ref = product.producer_ref.as_ref().unwrap();
        assert_eq!(producer_ref.producer_ref_id, Some(2));
        assert_eq!(producer_ref.producer.producer_id, Some(1));
        assert_eq!(product.product_temperature, Some(-20.0));
        assert_eq!(product.unit_temperature.as_ref().unwrap().unit_id, Some(14));
        assert_eq!(product.product_specificity.as_deref(), Some("pure"));
        assert!(product.product_restricted);
        // Empty fields are not set.
        assert_eq!(product.product_inchi, None);
        assert_eq!(product.product_molecular_weight, None);
        assert_eq!(product.product_number_per_carton, None);
        assert!(product.synonyms.is_none());
        assert!(product.supplier_refs.is_none());

        // The product passes the validation of the backend.
        product.sanitize_and_validate().unwrap();
        assert_eq!(product.name.name_label, "BOVINE SERUM ALBUMIN");
    }

    #[test]
    fn test_fill_from_product() {
        let mut form = CreateProductForm::new();
        form.create_product_type = ProductType::Biological;
        form.create_product_name_widget.selected = vec![item(Some(5), "bovine serum albumin")];
        form.create_product_tag_widget.selected = vec![item(Some(3), "fridge")];
        form.create_product_producer_widget.selected = vec![item(Some(1), "Acros Organics")];
        form.create_product_producer_ref_widget.selected = vec![item(Some(2), "ETOH-99")];
        form.create_product_supplier_widget.selected = vec![item(Some(7), "Sigma")];
        form.create_product_supplier_refs_widget.selected =
            vec![item(Some(8), "S-1"), item(Some(9), "S-2")];
        form.create_product_temperature = -20.0;
        form.create_product_specificity = "pure".to_string();
        let mut product = form.to_product();
        product.product_id = Some(42);

        let mut filled_form = CreateProductForm::new();
        filled_form.fill_from_product(&product);

        assert_eq!(filled_form.create_product_type, ProductType::Biological);
        // The product is updated, not created.
        assert_eq!(filled_form.update_product_id, Some(42));
        assert_eq!(
            filled_form.create_product_name_widget.selected,
            vec![item(Some(5), "bovine serum albumin")]
        );
        assert_eq!(
            filled_form.create_product_tag_widget.selected,
            vec![item(Some(3), "fridge")]
        );
        assert_eq!(filled_form.create_product_specificity, "pure");
        // The references are kept, and their select lists the references of
        // their producer and supplier.
        assert_eq!(
            filled_form.create_product_producer_ref_widget.selected,
            vec![item(Some(2), "ETOH-99")]
        );
        assert_eq!(filled_form.create_product_producer_ref_producer_id, Some(1));
        assert!(
            !filled_form
                .create_product_producer_ref_widget
                .configuration
                .disabled
        );
        assert_eq!(
            filled_form.create_product_supplier_widget.selected,
            vec![item(Some(7), "Sigma")]
        );
        assert_eq!(
            filled_form
                .create_product_supplier_refs_widget
                .selected
                .len(),
            2
        );
        assert_eq!(
            filled_form.create_product_supplier_refs_supplier_id,
            Some(7)
        );
        // Filling in the form back gives the same product.
        assert_eq!(
            serde_json::to_value(filled_form.to_product()).unwrap(),
            serde_json::to_value(&product).unwrap()
        );
    }

    #[test]
    fn test_reset_form() {
        let mut form = CreateProductForm::new();
        form.create_product_type = ProductType::Biological;
        form.create_product_specificity = "pure".to_string();
        form.create_product_temperature = -20.0;
        form.create_product_restricted = true;
        form.inchi_error = Some("invalid inchi".to_string());
        form.create_product_producer_widget.selected = vec![SelectItem {
            id: Some(1),
            label: "Acros Organics".to_string(),
        }];
        form.create_product_producer_ref_producer_id = Some(1);
        form.create_product_producer_ref_widget
            .configuration
            .disabled = false;

        form.reset_form();

        // The product type is kept, the fields are cleared.
        assert_eq!(form.create_product_type, ProductType::Biological);
        assert_eq!(form.create_product_specificity, "");
        assert!(form.create_product_temperature.abs() < f64::EPSILON);
        assert!(!form.create_product_restricted);
        assert_eq!(form.inchi_error, None);
        assert_eq!(form.create_product_producer_widget.selected, Vec::new());
        // The producer reference waits for a producer again.
        assert_eq!(form.create_product_producer_ref_producer_id, None);
        assert!(
            form.create_product_producer_ref_widget
                .configuration
                .disabled
        );
    }

    #[test]
    fn test_fill_empirical_formula() {
        let mut form = CreateProductForm::new();

        // A new linear formula fills the empty empirical formula in.
        form.create_product_linear_formula_widget.selected = vec![item(None, "CH3CH2OH")];
        form.fill_empirical_formula(None);
        let empirical = &form.create_product_empirical_formula_widget.selected;
        assert_eq!(empirical.len(), 1);
        assert_eq!(empirical[0].id, None);
        assert_eq!(empirical[0].label, "C2H6O");

        // An empirical formula already there is kept.
        form.create_product_linear_formula_widget.selected = vec![item(Some(3), "H2O")];
        form.fill_empirical_formula(Some("CH3CH2OH"));
        assert_eq!(
            form.create_product_empirical_formula_widget.selected[0].label,
            "C2H6O"
        );

        // An unchanged or invalid linear formula fills nothing in.
        form.create_product_empirical_formula_widget
            .selected
            .clear();
        form.fill_empirical_formula(Some("H2O"));
        assert_eq!(form.create_product_empirical_formula_widget.selected, []);
        form.create_product_linear_formula_widget.selected = vec![item(None, "(CH3")];
        form.fill_empirical_formula(Some("H2O"));
        assert_eq!(form.create_product_empirical_formula_widget.selected, []);
    }
}
