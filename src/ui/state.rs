use std::collections::VecDeque;

use egui::{Pos2, Rect};
use elegance::BuiltInTheme;

// Applications pages.
#[derive(Debug, Default)]
pub enum Page {
    #[default]
    ProductList,
    /// The products bookmarked by the connected user.
    BookmarkList,
    ProductCreate,
    ProductUpdate,
    StorageList,
    StorageCreate,
    StorelocationList,
    StorelocationCreate,
    EntityList,
    EntityCreate,
    PersonUpdate,
    Pubchem,
    PeopleList,
}

#[derive(Debug, Default)]
pub enum Action {
    #[default]
    None,
    GetProducts(bool), // append?
    GetStorages(bool), // append?
    GetStorelocations,
    GetEntities,
    GetPubchemAutocomplete,
    GetPubchemProduct,
    GetPermissions,
    GetPeople,
    ExportProducts,
    ExportStorages,
    /// Prints the labels of the storages of the storage list, all of them.
    PrintStorageLabels,
    CreateProduct(Box<chimitheque_types::product::Product>),
    UpdateProduct(Box<chimitheque_types::product::Product>),
    CreateStorage {
        storage: Box<chimitheque_types::storage::Storage>,
        /// Number of copies of the storage to create.
        nb_items: u64,
        /// Whether the copies share the same barcode.
        identical_barecode: bool,
    },
    ResetSearchFilters,
    /// Bookmarks the product of this id, or removes its bookmark.
    ToggleBookmark(u64),
    /// Computes the stock of the product of this id.
    GetStock(u64),
    UpdateStorage(Box<chimitheque_types::storage::Storage>),
    /// Archives the storage, or restores it when it is `archived`.
    ToggleStorageArchive {
        storage_id: u64,
        archived: bool,
    },
    DeleteStorage(u64),
    DeleteProduct(u64),
    /// Imports the shown `PubChem` product as a new product, or as the
    /// product of the given id whose data it replaces.
    ImportPubchemProduct(Option<u64>),
    /// Creates the store location, or updates it when it has an id.
    SaveStoreLocation(Box<chimitheque_types::storelocation::StoreLocation>),
    DeleteStoreLocation(u64),
    /// Creates the entity, or updates it when it has an id.
    SaveEntity(Box<chimitheque_types::entity::Entity>),
    DeleteEntity(u64),
    /// Creates the person, or updates them when they have an id.
    SavePerson(Box<chimitheque_types::person::Person>),
    DeletePerson(u64),
    /// Lends the storage to the borrower, or returns it when it is borrowed.
    ToggleBorrowing {
        storage_id: u64,
        borrower_id: u64,
        borrower_email: String,
        comment: String,
    },
}

/// Application state.
#[derive(Debug)]
pub struct ApplicationState {
    // The currently selected page.
    pub active_page: Page,
    // The active locale.
    pub active_locale: String,
    // The active theme.
    pub active_theme: BuiltInTheme,
    // The active tab.
    pub active_tab: usize,
    // The previous tab.
    pub previous_tab: usize,
    // Full window size and position.
    pub window_rect: Rect,
    // Top panel size and position.
    pub top_panel_rect: Rect,
    // Bottom panel size and position.
    pub bottom_panel_rect: Rect,
    // Central panel (ie. window minus top and bottombar) available size and position (without margin and padding).
    pub central_panel_rect: Rect,
    // Search form size and position.
    pub search_rect: Rect,
    // Whether the scroll area (product and storage lists) was near the bottom.
    pub scrollarea_was_near_bottom: bool,
    // Zoom factor.
    pub zoom_factor: f32,
    // The current action.
    pub action: VecDeque<Action>,
    // Whether dark mode is enabled.
    pub darkmode: bool,
}

impl Page {
    /// The menu tab of the page.
    #[must_use]
    pub fn tab(&self) -> usize {
        match self {
            Page::BookmarkList => 0,
            Page::ProductList | Page::ProductCreate | Page::ProductUpdate => 1,
            Page::StorageList | Page::StorageCreate => 2,
            Page::Pubchem => 3,
            Page::StorelocationList | Page::StorelocationCreate => 4,
            Page::EntityList | Page::EntityCreate => 5,
            Page::PeopleList | Page::PersonUpdate => 6,
        }
    }
}

impl Default for ApplicationState {
    fn default() -> ApplicationState {
        Self {
            active_page: Page::ProductList,
            active_locale: String::from("fr-FR"),
            active_theme: BuiltInTheme::Paper,
            active_tab: 1,
            previous_tab: 1,
            window_rect: Rect {
                min: Pos2 { x: 0.0, y: 0.0 },
                max: Pos2 { x: 0.0, y: 0.0 },
            },
            central_panel_rect: Rect {
                min: Pos2 { x: 0.0, y: 0.0 },
                max: Pos2 { x: 0.0, y: 0.0 },
            },
            bottom_panel_rect: Rect {
                min: Pos2 { x: 0.0, y: 0.0 },
                max: Pos2 { x: 0.0, y: 0.0 },
            },
            top_panel_rect: Rect {
                min: Pos2 { x: 0.0, y: 0.0 },
                max: Pos2 { x: 0.0, y: 0.0 },
            },
            search_rect: Rect {
                min: Pos2 { x: 0.0, y: 0.0 },
                max: Pos2 { x: 0.0, y: 0.0 },
            },
            scrollarea_was_near_bottom: false,
            action: VecDeque::new(),
            darkmode: false,
            zoom_factor: 1.0,
        }
    }
}

impl ApplicationState {
    #[must_use]
    pub fn new(active_locale: &str) -> Self {
        Self {
            active_locale: active_locale.to_string(),
            ..Default::default()
        }
    }
}
