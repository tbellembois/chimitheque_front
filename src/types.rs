use chimitheque_types::permission::ProtectedItem;
use chimitheque_types::person::Person;
use chimitheque_types::pubchem::Autocomplete;
use chimitheque_types::pubchemproduct::PubchemProduct;
use chimitheque_types::stock::Stock;
use chimitheque_types::storage::Storage;
use chimitheque_types::versioninfo::VersionInfo;
use chimitheque_types::{entity::Entity, product::Product, storelocation::StoreLocation};
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub type SharedString = Arc<Mutex<Option<String>>>;
/// Listed items, with the count of all the items matching their filter.
pub type SharedList<T> = Arc<Mutex<Option<(Vec<T>, u64)>>>;
pub type SharedStoreLocationAndCountList = SharedList<StoreLocation>;
pub type SharedEntityAndCountList = SharedList<Entity>;
pub type SharedProductAndCountList = SharedList<Product>;
pub type SharedStorageAndCountList = SharedList<Storage>;
pub type SharedPubchemAutocomplete = Arc<Mutex<Option<Autocomplete>>>;
pub type SharedPubchemProduct = Arc<Mutex<Option<PubchemProduct>>>;
pub type SharedPerson = Arc<Mutex<Option<Person>>>;
pub type SharedPermissionList = Arc<Mutex<Vec<Permission>>>;
pub type SharedPersonAndCountList = SharedList<Person>;
pub type SharedVersionInfo = Arc<Mutex<Option<VersionInfo>>>;
/// Id of the last created or updated product, set when the backend saved it.
pub type SharedProductId = Arc<Mutex<Option<u64>>>;
/// Ids of the last created storages, set when the backend saved them.
pub type SharedStorageIds = Arc<Mutex<Option<Vec<u64>>>>;
/// Id of the last item (store location, entity…) the backend created,
/// updated or deleted.
pub type SharedChangedItemId = Arc<Mutex<Option<u64>>>;
/// Stock of a product, set when the backend computed it.
pub type SharedStock = Arc<Mutex<Option<Vec<Stock>>>>;

#[derive(Clone, PartialEq, Default)]
pub enum PermissionStatus {
    #[default]
    ToRetrieve,
    InProgress,
    Done,
}

#[derive(Clone)]
pub struct Permission {
    pub unique_id: usize,
    pub status: PermissionStatus,
    pub item: ProtectedItem,
    pub entity: Option<u64>,
    pub http_method: ehttp::Method,
    pub granted: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ProductType {
    Chemical,
    Biological,
    Consumable,
    #[default]
    All,
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
pub enum StoragesOrderBy {
    #[default]
    Product,
    BatchNumber,
    StoreLocation,
    ModificationDate,
}

impl Display for StoragesOrderBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoragesOrderBy::Product => write!(f, "product"),
            StoragesOrderBy::BatchNumber => write!(f, "batch_number"),
            StoragesOrderBy::StoreLocation => write!(f, "store_location"),
            StoragesOrderBy::ModificationDate => write!(f, "modification_date"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
pub enum ProductsOrderBy {
    #[default]
    Name,
    CasNumber,
    EmpiricalFormula,
}

impl Display for ProductsOrderBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProductsOrderBy::Name => write!(f, "name"),
            ProductsOrderBy::CasNumber => write!(f, "cas_number"),
            ProductsOrderBy::EmpiricalFormula => write!(f, "empirical_formula"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
pub enum StoreLocationsOrderBy {
    #[default]
    Name,
    Entity,
    Parent,
}

impl Display for StoreLocationsOrderBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreLocationsOrderBy::Name => write!(f, "store_location_name"),
            StoreLocationsOrderBy::Entity => write!(f, "entity.entity_name"),
            StoreLocationsOrderBy::Parent => write!(f, "store_location.store_location_name"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
pub enum GenericOrder {
    #[default]
    Asc,
    Desc,
}

impl GenericOrder {
    /// Switches between the ascending and the descending order.
    pub fn toggle(&mut self) {
        *self = match self {
            GenericOrder::Asc => GenericOrder::Desc,
            GenericOrder::Desc => GenericOrder::Asc,
        };
    }
}

impl Display for GenericOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GenericOrder::Asc => write!(f, "asc"),
            GenericOrder::Desc => write!(f, "desc"),
        }
    }
}

impl From<&GenericOrder> for chimitheque_types::sortorder::SortOrder {
    fn from(order: &GenericOrder) -> Self {
        match order {
            GenericOrder::Asc => Self::Asc,
            GenericOrder::Desc => Self::Desc,
        }
    }
}

/// The number of backend requests in progress, for the loading spinner. The
/// API functions call [`Self::start`] when they send a request and
/// [`Self::done`] when its answer arrives.
#[derive(Clone, Default)]
pub struct LoadingCounter(Arc<AtomicUsize>);

impl LoadingCounter {
    /// Counts a request sent.
    pub fn start(&self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }

    /// Counts a request answered.
    pub fn done(&self) {
        // Never below zero.
        let _ = self
            .0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1));
    }

    /// Whether requests are in progress.
    pub fn is_loading(&self) -> bool {
        self.0.load(Ordering::Relaxed) > 0
    }
}
