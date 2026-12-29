use std::sync::Arc;

use egui_select2::select2::{Configuration, EguiSelect2};
use rust_i18n::t;

use crate::types::{
    GenericOrder, ProductsOrderBy, SharedChangedItemId, SharedEntityAndCountList,
    SharedPersonAndCountList, SharedProductAndCountList, SharedProductId,
    SharedPubchemAutocomplete, SharedPubchemProduct, SharedStock, SharedStorageAndCountList,
    SharedStorageIds, SharedStoreLocationAndCountList, SharedString, StoragesOrderBy,
    StoreLocationsOrderBy,
};

/// State for the product list page.
#[derive(Default)]
pub struct ProductState {
    pub products: SharedProductAndCountList,
    pub products_order_by: ProductsOrderBy,
    pub products_order: GenericOrder,
    pub product_cards_shown: Vec<u64>,
    pub product_cards_actions_shown: Vec<u64>,
    /// Id of the product the backend just created or updated, taken by the
    /// application to show this product only in the product list.
    pub saved_product_id: SharedProductId,
    /// Stock of the product whose compute stock button was clicked, shown in
    /// a popup until it is closed.
    pub stock: SharedStock,
    /// Name of the product of `stock`.
    pub stock_product_name: String,
    /// CSV export of the products, downloaded once the backend sent it.
    pub export_products: SharedString,
    /// Id of the product the backend just deleted, taken by the application
    /// to reload the products.
    pub deleted_product_id: SharedChangedItemId,
    /// Product to delete, with its name, waiting for the user to confirm it.
    pub delete_product: Option<(u64, String)>,
}

/// State for the storage list page.
#[derive(Default)]
pub struct StorageState {
    pub storages: SharedStorageAndCountList,
    pub storages_order_by: StoragesOrderBy,
    pub storages_order: GenericOrder,
    pub storages_show_archives: bool,
    pub storage_cards_shown: Vec<u64>,
    pub export_storages: SharedString,
    /// Ids of the storages the backend just created, taken by the application
    /// to show the storages of their product in the storage list.
    pub saved_storage_ids: SharedStorageIds,
    /// Storage whose history the storage list shows, instead of the storages
    /// of the search form, if any.
    pub history_storage_id: Option<u64>,
    /// Storage to delete, with its description, waiting for the user to
    /// confirm it.
    pub delete_storage: Option<(u64, String)>,
}

/// State for the store-location list page.
#[derive(Default)]
pub struct StoreLocationState {
    pub store_locations: SharedStoreLocationAndCountList,
    pub store_locations_order_by: StoreLocationsOrderBy,
    pub store_locations_order: GenericOrder,
    pub search_store_location: String,
    pub search_store_location_last_edit: f64,
    pub search_store_location_action_triggered: bool,
    /// Id of the store location the backend just created, updated or deleted,
    /// taken by the application to reload the store locations.
    pub changed_store_location_id: SharedChangedItemId,
    /// Store location to delete, with its name, waiting for the user to
    /// confirm it.
    pub delete_store_location: Option<(u64, String)>,
    /// Entity, with its name, the store locations are limited to.
    pub filter_entity: Option<(u64, String)>,
}

/// State for the entity list page.
#[derive(Default)]
pub struct EntityState {
    pub entities: SharedEntityAndCountList,
    pub entities_order: GenericOrder,
    pub search_entity: String,
    pub search_entity_last_edit: f64,
    pub search_entity_action_triggered: bool,
    /// Id of the entity the backend just created, updated or deleted, taken
    /// by the application to reload the entities.
    pub changed_entity_id: SharedChangedItemId,
    /// Entity to delete, with its name, waiting for the user to confirm it.
    pub delete_entity: Option<(u64, String)>,
    /// Person, with their email, the entities are limited to.
    pub filter_person: Option<(u64, String)>,
}

/// State for the people list page.
#[derive(Default)]
pub struct PeopleState {
    pub people: SharedPersonAndCountList,
    pub people_order: GenericOrder,
    pub search_person: String,
    pub search_person_last_edit: f64,
    pub search_person_action_triggered: bool,
    /// Entity, with its name, the people are limited to.
    pub filter_entity: Option<(u64, String)>,
    /// Id of the person the backend just created, updated or deleted, taken
    /// by the application to reload the people.
    pub changed_person_id: SharedChangedItemId,
    /// Person to delete, with their email, waiting for the user to confirm
    /// it.
    pub delete_person: Option<(u64, String)>,
}

/// State for the `PubChem` search page.
pub struct PubchemState {
    pub pubchem_autocomplete: SharedPubchemAutocomplete,
    pub pubchem_product: SharedPubchemProduct,
    pub pubchem_search: String,
    pub pubchem_search_name_clicked: String,
    pub pubchem_results_expanded: bool,
    /// The product the `PubChem` product replaces when it is imported.
    pub replaced_product_widget: EguiSelect2,
}

impl Default for PubchemState {
    fn default() -> Self {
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

        Self {
            pubchem_autocomplete: SharedPubchemAutocomplete::default(),
            pubchem_product: SharedPubchemProduct::default(),
            pubchem_search: String::new(),
            pubchem_search_name_clicked: String::new(),
            pubchem_results_expanded: false,
            // One of the products the connected user can read.
            replaced_product_widget: EguiSelect2::new(
                Arc::new(crate::api::product::load_suggestions),
                &t!("select2_hint_replaced_product"),
                Some(translations),
                None,
                None,
                None,
                Some(Configuration {
                    read_only: true,
                    ..Default::default()
                }),
                None,
            ),
        }
    }
}
