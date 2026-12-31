//! The suggestions of the select widgets: each function loads into
//! `shared_suggestions` the items matching `query`, from `offset`, at most
//! `limit`, as the select widgets ask for them.

use crate::api::{load_suggestions, product::product_select_label, symbol::select_label};
use chimitheque_types::{
    casnumber::CasNumber, category::Category, cenumber::CeNumber, classofcompound::ClassOfCompound,
    empiricalformula::EmpiricalFormula, entity::Entity, hazardstatement::HazardStatement,
    linearformula::LinearFormula, name::Name, person::Person, physicalstate::PhysicalState,
    precautionarystatement::PrecautionaryStatement, producer::Producer, producerref::ProducerRef,
    product::Product, requestfilter::RequestFilter, signalword::SignalWord,
    storelocation::StoreLocation, supplier::Supplier, supplierref::SupplierRef, symbol::Symbol,
    tag::Tag, unit::Unit, unittype::UnitType,
};
use egui_select2::select2::{SelectItem, SharedSelect2Items};

/// The filter of the items matching `query`, from `offset`, at most `limit`.
fn search(limit: usize, offset: usize, query: &str) -> RequestFilter {
    RequestFilter {
        search: Some(query.to_string()),
        limit: Some(limit),
        offset: Some(offset),
        ..Default::default()
    }
}

/// A select item of id `id` and label `label`.
fn item(id: Option<u64>, label: String) -> SelectItem {
    SelectItem { id, label }
}

pub fn cas_numbers(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/casnumbers",
        &search(limit, offset, query),
        shared_suggestions,
        |cas_number: CasNumber| item(cas_number.cas_number_id, cas_number.cas_number_label),
    );
}

pub fn categories(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/categories",
        &search(limit, offset, query),
        shared_suggestions,
        |category: Category| item(category.category_id, category.category_label),
    );
}

pub fn ce_numbers(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/cenumbers",
        &search(limit, offset, query),
        shared_suggestions,
        |ce_number: CeNumber| item(ce_number.ce_number_id, ce_number.ce_number_label),
    );
}

pub fn classes_of_compounds(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/classesofcompounds",
        &search(limit, offset, query),
        shared_suggestions,
        |class: ClassOfCompound| item(class.class_of_compound_id, class.class_of_compound_label),
    );
}

pub fn empirical_formulas(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/empiricalformulas",
        &search(limit, offset, query),
        shared_suggestions,
        |formula: EmpiricalFormula| {
            item(
                formula.empirical_formula_id,
                formula.empirical_formula_label,
            )
        },
    );
}

pub fn entities(shared_suggestions: &SharedSelect2Items, limit: usize, offset: usize, query: &str) {
    load_suggestions(
        "entities",
        &search(limit, offset, query),
        shared_suggestions,
        |entity: Entity| item(entity.entity_id, entity.entity_name),
    );
}

/// The hazard statements, labeled `[ reference ] label`.
pub fn hazard_statements(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/hazardstatements",
        &search(limit, offset, query),
        shared_suggestions,
        |statement: HazardStatement| {
            item(
                statement.hazard_statement_id,
                format!(
                    "[ {} ] {}",
                    statement.hazard_statement_reference, statement.hazard_statement_label
                ),
            )
        },
    );
}

pub fn linear_formulas(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/linearformulas",
        &search(limit, offset, query),
        shared_suggestions,
        |formula: LinearFormula| item(formula.linear_formula_id, formula.linear_formula_label),
    );
}

pub fn names(shared_suggestions: &SharedSelect2Items, limit: usize, offset: usize, query: &str) {
    load_suggestions(
        "products/names",
        &search(limit, offset, query),
        shared_suggestions,
        |name: Name| item(name.name_id, name.name_label),
    );
}

/// The people, only those of the `entity` when it is set.
pub fn people(
    entity: Option<u64>,
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "people",
        &RequestFilter {
            entity,
            ..search(limit, offset, query)
        },
        shared_suggestions,
        |person: Person| item(person.person_id, person.person_email),
    );
}

pub fn physical_states(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/physicalstates",
        &search(limit, offset, query),
        shared_suggestions,
        |state: PhysicalState| item(state.physical_state_id, state.physical_state_label),
    );
}

/// The precautionary statements, labeled `[ reference ] label`.
pub fn precautionary_statements(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/precautionarystatements",
        &search(limit, offset, query),
        shared_suggestions,
        |statement: PrecautionaryStatement| {
            item(
                statement.precautionary_statement_id,
                format!(
                    "[ {} ] {}",
                    statement.precautionary_statement_reference,
                    statement.precautionary_statement_label
                ),
            )
        },
    );
}

pub fn producers(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/producers",
        &search(limit, offset, query),
        shared_suggestions,
        |producer: Producer| item(producer.producer_id, producer.producer_label),
    );
}

/// The producer references, only those of the `producer` when it is set.
pub fn producer_refs(
    producer: Option<u64>,
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/producerrefs",
        &RequestFilter {
            producer,
            ..search(limit, offset, query)
        },
        shared_suggestions,
        |reference: ProducerRef| item(reference.producer_ref_id, reference.producer_ref_label),
    );
}

/// The products whose name contains `query`.
pub fn products(shared_suggestions: &SharedSelect2Items, limit: usize, offset: usize, query: &str) {
    load_suggestions(
        "products",
        &RequestFilter {
            custom_name_part_of: Some(query.to_string()),
            limit: Some(limit),
            offset: Some(offset),
            ..Default::default()
        },
        shared_suggestions,
        |product: Product| item(product.product_id, product_select_label(&product)),
    );
}

pub fn signal_words(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/signalwords",
        &search(limit, offset, query),
        shared_suggestions,
        |word: SignalWord| item(word.signal_word_id, word.signal_word_label),
    );
}

/// The store locations, only those that can store when `can_store` is set,
/// and those of the `entity` when it is set.
pub fn store_locations(
    can_store: bool,
    entity: Option<u64>,
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "store_locations",
        &RequestFilter {
            store_location_can_store: can_store,
            entity,
            ..search(limit, offset, query)
        },
        shared_suggestions,
        |location: StoreLocation| item(location.store_location_id, location.store_location_name),
    );
}

pub fn suppliers(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/suppliers",
        &search(limit, offset, query),
        shared_suggestions,
        |supplier: Supplier| item(supplier.supplier_id, supplier.supplier_label),
    );
}

/// The supplier references, only those of the `supplier` when it is set.
pub fn supplier_refs(
    supplier: Option<u64>,
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "products/supplierrefs",
        &RequestFilter {
            supplier,
            ..search(limit, offset, query)
        },
        shared_suggestions,
        |reference: SupplierRef| item(reference.supplier_ref_id, reference.supplier_ref_label),
    );
}

/// The symbols, labeled by [`select_label`].
pub fn symbols(shared_suggestions: &SharedSelect2Items, limit: usize, offset: usize, query: &str) {
    load_suggestions(
        "products/symbols",
        &search(limit, offset, query),
        shared_suggestions,
        |symbol: Symbol| item(symbol.symbol_id, select_label(&symbol.symbol_label)),
    );
}

pub fn tags(shared_suggestions: &SharedSelect2Items, limit: usize, offset: usize, query: &str) {
    load_suggestions(
        "products/tags",
        &search(limit, offset, query),
        shared_suggestions,
        |tag: Tag| item(tag.tag_id, tag.tag_label),
    );
}

/// The units of the type `unit_type`.
fn units(
    unit_type: UnitType,
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    load_suggestions(
        "storages/units",
        &RequestFilter {
            unit_type: Some(unit_type.to_string()),
            ..search(limit, offset, query)
        },
        shared_suggestions,
        |unit: Unit| item(unit.unit_id, unit.unit_label),
    );
}

pub fn concentration_units(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    units(
        UnitType::Concentration,
        shared_suggestions,
        limit,
        offset,
        query,
    );
}

pub fn molecular_weight_units(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    units(
        UnitType::MolecularWeight,
        shared_suggestions,
        limit,
        offset,
        query,
    );
}

pub fn quantity_units(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    units(UnitType::Quantity, shared_suggestions, limit, offset, query);
}

pub fn temperature_units(
    shared_suggestions: &SharedSelect2Items,
    limit: usize,
    offset: usize,
    query: &str,
) {
    units(
        UnitType::Temperature,
        shared_suggestions,
        limit,
        offset,
        query,
    );
}
