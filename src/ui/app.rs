use super::state::ApplicationState;
use crate::api::bookmark::toggle_bookmark;
use crate::api::borrowing::toggle_borrowing;
use crate::api::connecteduser::get_connected_user;
use crate::api::entity::get_entities;
use crate::api::people::get_people;
use crate::api::permission::get_permissions;
use crate::api::product::{get_products, save_product};
use crate::api::pubchemproduct::{get_pubchem_product, import_pubchem_product};
use crate::api::pubchemsearch::get_pubchem_autocomplete;
use crate::api::stock::get_stock;
use crate::api::storage::{delete_storage, get_storages, save_storage, toggle_storage_archive};
use crate::api::storelocation::get_store_locations;
use crate::api::versioninfo::get_version_info;
use crate::api::{delete_item, export_csv, save_item};
use crate::config::{
    FAINT_BG_COLOR, HOVERED_BG_COLOR, HOVERED_STROKE, INPUT_FILLED_STROKE, NORMAL_BG_COLOR,
    NORMAL_STROKE, SELECT2_BORDER_WHEN_SELECTED_STROKE, SELECTED_BG_COLOR, SELECTED_STROKE,
    WEAK_TEXT_COLOR,
};
use crate::download::download_csv;
use crate::types::{
    Permission, PermissionStatus, ProductType, SharedPermissionList, SharedPerson,
    SharedVersionInfo,
};
use crate::ui::components::scanner::StorageScanner;
use crate::ui::domain_state::{
    EntityState, PeopleState, ProductState, PubchemState, StorageState, StoreLocationState,
};
use crate::ui::forms::borrowstorage::BorrowStorageForm;
use crate::ui::forms::createentity::CreateEntityForm;
use crate::ui::forms::createproduct::CreateProductForm;
use crate::ui::forms::createproduct::select2_selected_layout;
use crate::ui::forms::createstorage::CreateStorageForm;
use crate::ui::forms::createstorelocation::CreateStoreLocationForm;
use crate::ui::forms::search::SearchForm;
use crate::ui::forms::updateperson::UpdatePersonForm;
use crate::ui::pages::main;
use crate::ui::state::{Action, Page};
use crate::{atomic, elog};
use chimitheque_types::entity::Entity;
use chimitheque_types::permission::ProtectedItem;
use chimitheque_types::person::Person;
use chimitheque_types::product::Product;
use chimitheque_types::pubchem::Autocomplete;
use chimitheque_types::pubchemproduct::PubchemProduct;
use chimitheque_types::requestfilter::RequestFilter;
use chimitheque_types::sortorder::SortOrder;
use chimitheque_types::storage::Storage;
use chimitheque_types::storelocation::StoreLocation;
use chimitheque_types::versioninfo::VersionInfo;
use eframe::CreationContext;
use egui::{Id, Stroke, TextureHandle};
use rust_i18n::t;
use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;
use std::sync::Once;
use std::time::Duration;
use wasm_rs_shared_channel::spsc::{Receiver, Sender, channel};

static START: Once = Once::new();

pub struct App {
    // Application state.
    pub state: ApplicationState,

    // Channel for communication between application and functions.
    pub channel_sender: Sender<i32>,
    pub channel_receiver: Receiver<i32>,

    // Image textures.
    pub textures: HashMap<String, TextureHandle>,

    // Search form.
    pub search_form: SearchForm,

    // Create product form.
    pub create_product_form: CreateProductForm,

    // Create storage form.
    pub create_storage_form: CreateStorageForm,

    // Borrow storage form.
    pub borrow_storage_form: BorrowStorageForm,
    /// The dialog that scans the QR code of a storage, while it is open.
    pub storage_scanner: Option<StorageScanner>,

    // Create store location form.
    pub create_store_location_form: CreateStoreLocationForm,

    // Create entity form.
    pub create_entity_form: CreateEntityForm,

    // Update person form.
    pub update_person_form: UpdatePersonForm,

    // Version info.
    pub version_info: SharedVersionInfo,
    // User information.
    pub connected_user: SharedPerson,
    // Permissions.
    pub permissions: SharedPermissionList,

    // Domain sub-structs.
    pub product_state: ProductState,
    pub storage_state: StorageState,
    pub store_location_state: StoreLocationState,
    pub entity_state: EntityState,
    pub people_state: PeopleState,
    pub pubchem_state: PubchemState,

    // Loading state.
    pub in_flight: i32,
}

impl App {
    /// # Panics
    ///
    /// Will panic if svg pictures cannot be loaded, or if custom fonts cannot be set.
    #[allow(clippy::unwrap_used)]
    #[must_use]
    pub fn new(cc: &CreationContext) -> Self {
        // Setup custom fonts.
        let mut fonts = egui::FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        cc.egui_ctx.set_fonts(fonts);

        log::set_max_level(log::LevelFilter::Debug);

        // Create application channel.
        let channel_channel = channel::<i32>(1024);
        let (channel_sender, channel_receiver) = channel_channel.split();

        // Create application state and visual.
        let state = ApplicationState::new(&rust_i18n::locale());

        // Create search form.
        let search_form = SearchForm::new();

        // Create create product form.
        let create_product_form = CreateProductForm::new();

        // Create create storage form.
        let create_storage_form = CreateStorageForm::new();

        // Create borrow storage form.
        let borrow_storage_form = BorrowStorageForm::new();

        // Create create store location form.
        let create_store_location_form = CreateStoreLocationForm::new();

        // Create create entity form.
        let create_entity_form = CreateEntityForm::new();

        // Create update person form.
        let update_person_form = UpdatePersonForm::new();

        // Initialize textures.
        let mut textures = HashMap::new();
        // The simple logo, drawn black with white highlights, as a mask: its
        // black parts are opaque and its highlights transparent, so that it
        // is drawn tinted with a color of the theme, visible on all of them.
        textures.insert(
            "chimitheque_logo_simple".to_string(),
            render_svg(include_bytes!("../assets/chimitheque_logo_simple.svg"))
                .map(|mut image| {
                    for pixel in image.pixels_mut() {
                        // Premultiplied: the alpha of a black pixel, minus
                        // its lightness.
                        let alpha = pixel.a().saturating_sub(pixel.g());
                        *pixel = egui::Color32::from_white_alpha(alpha);
                    }
                    cc.egui_ctx.load_texture(
                        "chimitheque_logo_simple",
                        image,
                        egui::TextureOptions::LINEAR,
                    )
                })
                .unwrap(),
        );
        textures.insert(
            "flag_fr".to_string(),
            load_svg_texture(&cc.egui_ctx, "flag_fr", include_bytes!("../assets/fr.svg")).unwrap(),
        );
        textures.insert(
            "flag_gb".to_string(),
            load_svg_texture(&cc.egui_ctx, "flag_gb", include_bytes!("../assets/gb.svg")).unwrap(),
        );
        textures.insert(
            "ghs01".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs01", include_bytes!("../assets/GHS01.svg")).unwrap(),
        );
        textures.insert(
            "ghs02".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs02", include_bytes!("../assets/GHS02.svg")).unwrap(),
        );
        textures.insert(
            "ghs03".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs03", include_bytes!("../assets/GHS03.svg")).unwrap(),
        );
        textures.insert(
            "ghs04".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs04", include_bytes!("../assets/GHS04.svg")).unwrap(),
        );
        textures.insert(
            "ghs05".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs05", include_bytes!("../assets/GHS05.svg")).unwrap(),
        );
        textures.insert(
            "ghs06".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs06", include_bytes!("../assets/GHS06.svg")).unwrap(),
        );
        textures.insert(
            "ghs07".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs07", include_bytes!("../assets/GHS07.svg")).unwrap(),
        );
        textures.insert(
            "ghs08".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs08", include_bytes!("../assets/GHS08.svg")).unwrap(),
        );
        textures.insert(
            "ghs09".to_string(),
            load_svg_texture(&cc.egui_ctx, "ghs09", include_bytes!("../assets/GHS09.svg")).unwrap(),
        );

        // Create application.
        Self {
            state,

            search_form,
            create_product_form,
            create_storage_form,
            borrow_storage_form,
            storage_scanner: None,
            create_store_location_form,
            create_entity_form,
            update_person_form,

            channel_sender,
            channel_receiver,
            textures,

            version_info: SharedVersionInfo::default(),
            connected_user: SharedPerson::default(),
            permissions: SharedPermissionList::default(),

            product_state: ProductState::default(),
            storage_state: StorageState::default(),
            store_location_state: StoreLocationState::default(),
            entity_state: EntityState::default(),
            people_state: PeopleState::default(),
            pubchem_state: PubchemState::default(),

            in_flight: 0,
        }
    }

    /// Returns the in-flight counter sender.
    fn sender(&self) -> Sender<i32> {
        self.channel_sender.clone()
    }

    // Check if the user has permission to perform an action on a given entity.
    pub fn has_permission(
        &mut self,
        permission_item: &ProtectedItem,
        permission_entity: Option<u64>,
        http_method: &ehttp::Method,
        shared_permissions: &SharedPermissionList,
    ) -> bool {
        let mut permissions_lock = match shared_permissions.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return false;
            }
        };

        let maybe_permission = permissions_lock.iter().find(|p| {
            p.http_method == *http_method
                && p.item == *permission_item
                && p.entity == permission_entity
        });

        if let Some(permission) = maybe_permission {
            if permission.status == PermissionStatus::Done {
                return permission.granted;
            }

            return false;
        }
        permissions_lock.push(Permission {
            unique_id: atomic::get_next_id(),
            status: PermissionStatus::ToRetrieve,
            item: *permission_item,
            entity: permission_entity,
            http_method: http_method.clone(),
            granted: false,
        });

        self.state.action.push_back(Action::GetPermissions);

        false
    }

    /// Shows the storage of id `storage_id`, whose QR code was scanned, with
    /// the storages of the same barcode, in the storage list, whatever the
    /// earlier search.
    pub fn show_scanned_storage(&mut self, storage_id: u64) {
        self.search_form.reset_filters();
        self.search_form.reset_pagination();
        self.search_form.search_storage_id = Some(storage_id);
        self.storage_state.history_storage_id = None;
        self.state.action.push_back(Action::GetStorages(false));
        self.state.active_page = Page::StorageList;
    }

    #[must_use]
    pub fn get_request_filter(&self) -> RequestFilter {
        let hazard_statements: Vec<_> = self
            .search_form
            .search_hazard_statement_widget
            .selected
            .iter()
            .filter_map(|s| s.id)
            .collect();

        let precautionary_statements: Vec<_> = self
            .search_form
            .search_precautionary_statement_widget
            .selected
            .iter()
            .filter_map(|s| s.id)
            .collect();

        let symbols: Vec<_> = self
            .search_form
            .search_symbol_widget
            .selected
            .iter()
            .filter_map(|s| s.id)
            .collect();

        let tags: Vec<_> = self
            .search_form
            .search_tag_widget
            .selected
            .iter()
            .filter_map(|s| s.id)
            .collect();

        let mut filter = RequestFilter {
            id: self.search_form.search_product_id,
            storage: self.search_form.search_storage_id,
            offset: Some(self.search_form.search_offset),
            limit: Some(self.search_form.search_limit),
            borrowing: self.search_form.search_product_borrowed,
            cas_number: self
                .search_form
                .search_cas_number_widget
                .selected
                .first()
                .and_then(|s| s.id),
            is_cmr: self.search_form.search_product_cmr,
            category: self
                .search_form
                .search_category_widget
                .selected
                .first()
                .and_then(|s| s.id),
            custom_name_part_of: (!self.search_form.search_part_of_name.is_empty())
                .then(|| self.search_form.search_part_of_name.clone()),
            empirical_formula: self
                .search_form
                .search_empirical_formula_widget
                .selected
                .first()
                .and_then(|s| s.id),
            entity: self
                .search_form
                .search_entity_widget
                .selected
                .first()
                .and_then(|s| s.id),
            hazard_statements: (!hazard_statements.is_empty()).then_some(hazard_statements),
            name: self
                .search_form
                .search_name_widget
                .selected
                .first()
                .and_then(|s| s.id),
            precautionary_statements: (!precautionary_statements.is_empty())
                .then_some(precautionary_statements),
            producer_ref: self
                .search_form
                .search_producer_ref_widget
                .selected
                .first()
                .and_then(|s| s.id),
            signal_word: self
                .search_form
                .search_signal_word_widget
                .selected
                .first()
                .and_then(|s| s.id),
            storage_barecode: (!self.search_form.search_barecode.is_empty())
                .then(|| self.search_form.search_barecode.clone()),
            storage_to_destroy: self.search_form.search_product_to_destroy,
            store_location: self
                .search_form
                .search_store_location_widget
                .selected
                .first()
                .and_then(|s| s.id),
            symbols: (!symbols.is_empty()).then_some(symbols),
            tags: (!tags.is_empty()).then_some(tags),
            bookmark: matches!(self.state.active_page, Page::BookmarkList),
            ..Default::default()
        };

        match self.search_form.search_product_type {
            ProductType::Chemical => {
                filter.show_chem = true;
            }
            ProductType::Biological => {
                filter.show_bio = true;
            }
            ProductType::Consumable => {
                filter.show_consu = true;
            }
            ProductType::All => (),
        }

        filter
    }

    /// Builds a `RequestFilter` for storage-related requests, applying the
    /// current sort order and archive-visibility preference.
    fn build_storages_filter(&self) -> RequestFilter {
        // A storage and its earlier versions, whatever the search form.
        if let Some(storage_id) = self.storage_state.history_storage_id {
            return RequestFilter {
                id: Some(storage_id),
                history: true,
                offset: Some(self.search_form.search_offset),
                limit: Some(self.search_form.search_limit),
                order_by: Some(self.storage_state.storages_order_by.to_string()),
                order: SortOrder::from(&self.storage_state.storages_order),
                ..Default::default()
            };
        }

        let mut filter = self.get_request_filter();
        filter.order_by = Some(self.storage_state.storages_order_by.to_string());
        filter.order = SortOrder::from(&self.storage_state.storages_order);
        filter.storage_archive = Some(self.storage_state.storages_show_archives);
        // The product id of the search form selects the storages of the
        // product, not a storage, and its storage id the storage, with the
        // storages of the same barcode, archived or not.
        filter.product = filter.id.take();
        filter.id = filter.storage.take();
        if filter.id.is_some() {
            filter.storage_archive = None;
        }
        filter
    }

    pub fn get_version_info(&self) -> Result<Option<VersionInfo>, String> {
        let version_info_lock = match self.version_info.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<VersionInfo> = (*version_info_lock).clone();

        Ok(result)
    }

    pub fn get_connected_user(&self) -> Result<Option<Person>, String> {
        let connected_user_lock = match self.connected_user.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<Person> = (*connected_user_lock).clone();

        Ok(result)
    }

    pub fn get_pubchem_product(&self) -> Result<Option<PubchemProduct>, String> {
        let pubchem_product_lock = match self.pubchem_state.pubchem_product.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<PubchemProduct> = (*pubchem_product_lock).clone();

        Ok(result)
    }

    pub fn get_pubchem_autocomplete(&self) -> Result<Option<Autocomplete>, String> {
        let pubchem_autocomplete_lock = match self.pubchem_state.pubchem_autocomplete.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<Autocomplete> = (*pubchem_autocomplete_lock).clone();

        Ok(result)
    }

    pub fn get_store_locations_and_count(
        &self,
    ) -> Result<Option<(Vec<StoreLocation>, u64)>, String> {
        let store_locations_and_count_lock = match self.store_location_state.store_locations.lock()
        {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<(Vec<StoreLocation>, u64)> = (*store_locations_and_count_lock).clone();

        Ok(result)
    }

    pub fn get_people_and_count(&self) -> Result<Option<(Vec<Person>, u64)>, String> {
        let people_and_count_lock = match self.people_state.people.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<(Vec<Person>, u64)> = (*people_and_count_lock).clone();

        Ok(result)
    }

    pub fn get_entities_and_count(&self) -> Result<Option<(Vec<Entity>, u64)>, String> {
        let entities_and_count_lock = match self.entity_state.entities.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<(Vec<Entity>, u64)> = (*entities_and_count_lock).clone();

        Ok(result)
    }

    pub fn get_products_and_count(&self) -> Result<Option<(Vec<Product>, u64)>, String> {
        let products_and_count_lock = match self.product_state.products.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<(Vec<Product>, u64)> = (*products_and_count_lock).clone();

        Ok(result)
    }

    pub fn get_storages_and_count(&self) -> Result<Option<(Vec<Storage>, u64)>, String> {
        let storages_and_count_lock = match self.storage_state.storages.lock() {
            Ok(locked) => locked,
            Err(e) => {
                elog!(error, e.to_string());
                return Err(e.to_string());
            }
        };

        let result: Option<(Vec<Storage>, u64)> = (*storages_and_count_lock).clone();

        Ok(result)
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // Update window size.
        self.state.window_rect = ui.max_rect();

        // Set zoom factor.
        let ctx = ui.ctx();
        ctx.set_zoom_factor(self.state.zoom_factor);

        // Do one time startup job.
        START.call_once(|| {
            // Init statics.
            let visual = &ui.visuals();
            let widgets = &visual.widgets;
            let selection = &visual.selection;

            HOVERED_BG_COLOR.get_or_init(|| visual.widgets.inactive.bg_fill);
            SELECTED_BG_COLOR.get_or_init(|| visual.selection.bg_fill);
            NORMAL_BG_COLOR.get_or_init(|| visual.window_fill);
            FAINT_BG_COLOR.get_or_init(|| visual.faint_bg_color);
            WEAK_TEXT_COLOR.get_or_init(|| visual.weak_text_color.unwrap_or_default());
            NORMAL_STROKE.get_or_init(|| widgets.noninteractive.bg_stroke);
            HOVERED_STROKE.get_or_init(|| widgets.hovered.fg_stroke);
            SELECTED_STROKE.get_or_init(|| selection.stroke);
            SELECT2_BORDER_WHEN_SELECTED_STROKE.get_or_init(|| Stroke {
                width: 4.0,
                color: selection.bg_fill,
            });
            INPUT_FILLED_STROKE.get_or_init(|| Stroke {
                width: 4.0,
                color: selection.bg_fill,
            });

            // Set forms layout.
            self.search_form.apply_layout();
            self.create_product_form.apply_layout();
            self.create_storage_form.apply_layout();
            self.create_store_location_form.apply_layout();
            self.create_entity_form.apply_layout();
            self.update_person_form.apply_layout();
            self.pubchem_state.replaced_product_widget.selected_layout = select2_selected_layout();

            // Get connected user.
            get_connected_user(Arc::clone(&self.connected_user), self.sender());

            // Get products.
            let mut request_filter = self.get_request_filter();
            request_filter.order_by = Some(self.product_state.products_order_by.to_string());
            request_filter.order = SortOrder::from(&self.product_state.products_order);

            get_products(
                &request_filter,
                Arc::clone(&self.product_state.products),
                false,
                self.sender(),
            );

            // Get version info.
            get_version_info(Arc::clone(&self.version_info), self.sender());
        });

        // Drain all pending loading-counter messages.
        while let Ok(Some(delta)) = self.channel_receiver.recv(Some(Duration::ZERO)) {
            self.in_flight += delta;
            if self.in_flight < 0 {
                self.in_flight = 0;
            }
        }
        if self.in_flight == 0 {
            let ctx = ui.ctx();
            ctx.request_repaint();
        }

        // Once a product is created or updated, show it alone in the product
        // list, and clear the form for the next product.
        let saved_product_id = match self.product_state.saved_product_id.lock() {
            Ok(mut saved_product_id) => saved_product_id.take(),
            Err(e) => {
                elog!(error, e.to_string());
                None
            }
        };
        if let Some(product_id) = saved_product_id {
            self.create_product_form.reset_form();
            self.create_product_form.update_product_id = None;

            self.search_form.search_offset = 0;
            self.search_form.search_product_id = Some(product_id);
            self.search_form.search_storage_id = None;
            self.state.action.push_back(Action::GetProducts(false));
            self.state.active_page = Page::ProductList;
        }

        // Once a product is deleted, reload the products from the first one,
        // without it when it was shown alone.
        let deleted_product_id = match self.product_state.deleted_product_id.lock() {
            Ok(mut deleted_product_id) => deleted_product_id.take(),
            Err(e) => {
                elog!(error, e.to_string());
                None
            }
        };
        if deleted_product_id.is_some() {
            if self.search_form.search_product_id == deleted_product_id {
                self.search_form.search_product_id = None;
            }
            self.search_form.search_offset = 0;
            self.state.action.push_back(Action::GetProducts(false));
        }

        // Once storages are created, show the storages of their product in the
        // storage list, and clear the form.
        let saved_storage_ids = match self.storage_state.saved_storage_ids.lock() {
            Ok(mut saved_storage_ids) => saved_storage_ids.take(),
            Err(e) => {
                elog!(error, e.to_string());
                None
            }
        };
        if saved_storage_ids.is_some() {
            let product_id = self
                .create_storage_form
                .create_storage_product
                .as_ref()
                .and_then(|product| product.product_id);
            self.create_storage_form.reset_form();

            self.search_form.search_offset = 0;
            self.search_form.search_product_id = product_id;
            self.search_form.search_storage_id = None;
            self.storage_state.history_storage_id = None;
            self.state.action.push_back(Action::GetStorages(false));
            self.state.active_page = Page::StorageList;
        }

        // Once a store location is created, updated or deleted, reload the
        // store locations, and leave the form for the list.
        let changed_store_location_id =
            match self.store_location_state.changed_store_location_id.lock() {
                Ok(mut changed_id) => changed_id.take(),
                Err(e) => {
                    elog!(error, e.to_string());
                    None
                }
            };
        if changed_store_location_id.is_some() {
            if matches!(self.state.active_page, Page::StorelocationCreate) {
                self.create_store_location_form.reset_form();
                self.state.active_page = Page::StorelocationList;
            }
            self.state.action.push_back(Action::GetStorelocations);
        }

        // Once an entity is created, updated or deleted, reload the
        // entities, and leave the form for the list.
        let changed_entity_id = match self.entity_state.changed_entity_id.lock() {
            Ok(mut changed_id) => changed_id.take(),
            Err(e) => {
                elog!(error, e.to_string());
                None
            }
        };
        if changed_entity_id.is_some() {
            if matches!(self.state.active_page, Page::EntityCreate) {
                self.create_entity_form.reset_form();
                self.state.active_page = Page::EntityList;
            }
            self.state.action.push_back(Action::GetEntities);
        }

        // Once a person is created, updated or deleted, reload the people,
        // and leave the form for the list.
        let changed_person_id = match self.people_state.changed_person_id.lock() {
            Ok(mut changed_id) => changed_id.take(),
            Err(e) => {
                elog!(error, e.to_string());
                None
            }
        };
        if changed_person_id.is_some() {
            if matches!(self.state.active_page, Page::PersonUpdate) {
                self.update_person_form.reset_form();
                self.state.active_page = Page::PeopleList;
            }
            self.state.action.push_back(Action::GetPeople);
        }

        // Handle actions.
        while let Some(action) = self.state.action.pop_front() {
            match action {
                Action::GetProducts(append) => {
                    let mut request_filter = self.get_request_filter();
                    request_filter.order_by =
                        Some(self.product_state.products_order_by.to_string());
                    request_filter.order = SortOrder::from(&self.product_state.products_order);

                    get_products(
                        &request_filter,
                        Arc::clone(&self.product_state.products),
                        append,
                        self.sender(),
                    );
                }
                Action::GetStorages(append) => {
                    let request_filter = self.build_storages_filter();

                    get_storages(
                        &request_filter,
                        Arc::clone(&self.storage_state.storages),
                        append,
                        self.sender(),
                    );
                }
                Action::GetStorelocations => {
                    get_store_locations(
                        &RequestFilter {
                            // limit: Some(SEARCH_LIMIT),
                            search: Some(self.store_location_state.search_store_location.clone()),
                            entity: self
                                .store_location_state
                                .filter_entity
                                .as_ref()
                                .map(|(entity_id, _)| *entity_id),
                            order: SortOrder::from(
                                &self.store_location_state.store_locations_order,
                            ),
                            order_by: Some(
                                self.store_location_state
                                    .store_locations_order_by
                                    .to_string(),
                            ),
                            ..Default::default()
                        },
                        Arc::clone(&self.store_location_state.store_locations),
                        false,
                        self.sender(),
                    );
                }
                Action::GetEntities => {
                    get_entities(
                        &RequestFilter {
                            // limit: Some(SEARCH_LIMIT),
                            search: Some(self.entity_state.search_entity.clone()),
                            person: self
                                .entity_state
                                .filter_person
                                .as_ref()
                                .map(|(person_id, _)| *person_id),
                            order: SortOrder::from(&self.entity_state.entities_order),
                            // order_by: Some(self.store_locations_order_by.to_string()),
                            ..Default::default()
                        },
                        Arc::clone(&self.entity_state.entities),
                        false,
                        self.sender(),
                    );
                }
                Action::None => {}
                Action::GetPubchemAutocomplete => {
                    get_pubchem_autocomplete(
                        &self.pubchem_state.pubchem_search,
                        Arc::clone(&self.pubchem_state.pubchem_autocomplete),
                        self.sender(),
                    );
                }
                Action::GetPubchemProduct => {
                    get_pubchem_product(
                        &self.pubchem_state.pubchem_search_name_clicked,
                        Arc::clone(&self.pubchem_state.pubchem_product),
                        self.sender(),
                    );
                }
                Action::GetPermissions => {
                    get_permissions(&Arc::clone(&self.permissions));
                }
                Action::ExportProducts => {
                    let mut request_filter = self.get_request_filter();
                    request_filter.order_by =
                        Some(self.product_state.products_order_by.to_string());
                    request_filter.order = SortOrder::from(&self.product_state.products_order);

                    export_csv(
                        "exportproducts",
                        &request_filter,
                        Arc::clone(&self.product_state.export_products),
                        self.sender(),
                    );
                }
                Action::ResetSearchFilters => {
                    self.search_form.reset_filters();
                }
                Action::CreateProduct(product) | Action::UpdateProduct(product) => {
                    save_product(
                        &product,
                        Arc::clone(&self.product_state.saved_product_id),
                        self.sender(),
                    );
                }
                Action::CreateStorage {
                    storage,
                    nb_items,
                    identical_barecode,
                } => {
                    save_storage(
                        &storage,
                        nb_items,
                        identical_barecode,
                        Arc::clone(&self.storage_state.saved_storage_ids),
                        self.sender(),
                    );
                }
                Action::UpdateStorage(storage) => {
                    save_storage(
                        &storage,
                        1,
                        false,
                        Arc::clone(&self.storage_state.saved_storage_ids),
                        self.sender(),
                    );
                }
                Action::ToggleStorageArchive {
                    storage_id,
                    archived,
                } => {
                    toggle_storage_archive(
                        storage_id,
                        archived,
                        self.storage_state.storages_show_archives,
                        Arc::clone(&self.storage_state.storages),
                        self.sender(),
                    );
                }
                Action::DeleteStorage(storage_id) => {
                    delete_storage(
                        storage_id,
                        Arc::clone(&self.storage_state.storages),
                        self.sender(),
                    );
                }
                Action::ToggleBorrowing {
                    storage_id,
                    borrower_id,
                    borrower_email,
                    comment,
                } => {
                    toggle_borrowing(
                        storage_id,
                        borrower_id,
                        borrower_email,
                        &comment,
                        Arc::clone(&self.storage_state.storages),
                        self.sender(),
                    );
                }
                Action::ToggleBookmark(product_id) => {
                    toggle_bookmark(
                        product_id,
                        Arc::clone(&self.product_state.products),
                        matches!(self.state.active_page, Page::BookmarkList),
                        self.sender(),
                    );
                }
                Action::GetStock(product_id) => {
                    get_stock(
                        product_id,
                        Arc::clone(&self.product_state.stock),
                        self.sender(),
                    );
                }
                Action::SaveStoreLocation(store_location) => {
                    save_item(
                        &store_location,
                        "store_locations",
                        store_location.store_location_id,
                        store_location.store_location_name.clone(),
                        Arc::clone(&self.store_location_state.changed_store_location_id),
                        self.sender(),
                    );
                }
                Action::DeleteStoreLocation(store_location_id) => {
                    delete_item(
                        "store_locations",
                        store_location_id,
                        Arc::clone(&self.store_location_state.changed_store_location_id),
                        self.sender(),
                    );
                }
                Action::SaveEntity(entity) => {
                    save_item(
                        &entity,
                        "entities",
                        entity.entity_id,
                        entity.entity_name.clone(),
                        Arc::clone(&self.entity_state.changed_entity_id),
                        self.sender(),
                    );
                }
                Action::ImportPubchemProduct(replaced_product_id) => {
                    let pubchem_product = self
                        .pubchem_state
                        .pubchem_product
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .clone();
                    if let Some(pubchem_product) = pubchem_product {
                        import_pubchem_product(
                            &pubchem_product,
                            replaced_product_id,
                            Arc::clone(&self.product_state.saved_product_id),
                            self.sender(),
                        );
                    }
                }
                Action::DeleteProduct(product_id) => {
                    delete_item(
                        "products",
                        product_id,
                        Arc::clone(&self.product_state.deleted_product_id),
                        self.sender(),
                    );
                }
                Action::DeleteEntity(entity_id) => {
                    delete_item(
                        "entities",
                        entity_id,
                        Arc::clone(&self.entity_state.changed_entity_id),
                        self.sender(),
                    );
                }
                Action::SavePerson(person) => {
                    save_item(
                        &person,
                        "people",
                        person.person_id,
                        person.person_email.clone(),
                        Arc::clone(&self.people_state.changed_person_id),
                        self.sender(),
                    );
                }
                Action::DeletePerson(person_id) => {
                    delete_item(
                        "people",
                        person_id,
                        Arc::clone(&self.people_state.changed_person_id),
                        self.sender(),
                    );
                }
                Action::ExportStorages => {
                    let request_filter = self.build_storages_filter();

                    export_csv(
                        "exportstorages",
                        &request_filter,
                        Arc::clone(&self.storage_state.export_storages),
                        self.sender(),
                    );
                }
                Action::PrintStorageLabels => {
                    // The button is disabled beyond the limit; the request is
                    // limited too.
                    let mut request_filter = self.build_storages_filter();
                    request_filter.offset = None;
                    request_filter.limit = usize::try_from(crate::labels::MAX_PRINTED_LABELS).ok();

                    get_storages(
                        &request_filter,
                        Arc::clone(&self.storage_state.label_storages),
                        false,
                        self.sender(),
                    );
                }
                Action::GetPeople => {
                    get_people(
                        &RequestFilter {
                            // limit: Some(SEARCH_LIMIT),
                            search: Some(self.people_state.search_person.clone()),
                            entity: self
                                .people_state
                                .filter_entity
                                .as_ref()
                                .map(|(entity_id, _)| *entity_id),
                            order: SortOrder::from(&self.people_state.people_order),
                            // order_by: Some(self.store_locations_order_by.to_string()),
                            ..Default::default()
                        },
                        Arc::clone(&self.people_state.people),
                        false,
                        self.sender(),
                    );
                }
            }
        }

        // Check loading state of select2 widgets.
        self.search_form
            .search_store_location_widget
            .check_loading();
        self.search_form.search_name_widget.check_loading();
        self.search_form.search_entity_widget.check_loading();
        self.search_form.search_category_widget.check_loading();
        self.search_form
            .search_empirical_formula_widget
            .check_loading();
        self.search_form
            .search_hazard_statement_widget
            .check_loading();
        self.search_form
            .search_precautionary_statement_widget
            .check_loading();
        self.search_form.search_symbol_widget.check_loading();
        self.search_form.search_tag_widget.check_loading();
        self.search_form.search_cas_number_widget.check_loading();
        self.search_form.search_producer_ref_widget.check_loading();
        self.search_form.search_signal_word_widget.check_loading();

        self.create_product_form
            .create_product_tag_widget
            .check_loading();
        self.create_product_form
            .create_product_category_widget
            .check_loading();
        self.create_product_form
            .create_product_name_widget
            .check_loading();
        self.create_product_form
            .create_product_synonym_widget
            .check_loading();
        self.create_product_form
            .create_product_empirical_formula_widget
            .check_loading();
        self.create_product_form
            .create_product_linear_formula_widget
            .check_loading();
        self.create_product_form
            .create_product_cas_number_widget
            .check_loading();
        self.create_product_form
            .create_product_ce_number_widget
            .check_loading();
        self.create_product_form
            .create_product_unit_molecular_weight_widget
            .check_loading();
        self.create_product_form
            .create_product_unit_temperature_widget
            .check_loading();
        self.create_product_form
            .create_product_physical_state_widget
            .check_loading();
        self.create_product_form
            .create_product_class_of_compound_widget
            .check_loading();
        self.create_product_form
            .create_product_signal_word_widget
            .check_loading();
        self.create_product_form
            .create_product_symbol_widget
            .check_loading();
        self.create_product_form
            .create_product_hazard_statement_widget
            .check_loading();
        self.create_product_form
            .create_product_precautionary_statement_widget
            .check_loading();
        self.create_product_form
            .create_product_unit_concentration_widget
            .check_loading();
        self.create_product_form
            .create_product_producer_widget
            .check_loading();
        self.create_product_form
            .create_product_producer_ref_widget
            .check_loading();
        self.create_product_form
            .create_product_supplier_widget
            .check_loading();
        self.create_product_form
            .create_product_supplier_refs_widget
            .check_loading();

        self.create_storage_form
            .create_storage_store_location_widget
            .check_loading();
        self.create_storage_form
            .create_storage_supplier_widget
            .check_loading();
        self.create_storage_form
            .create_storage_unit_quantity_widget
            .check_loading();
        self.create_storage_form
            .create_storage_unit_concentration_widget
            .check_loading();
        self.borrow_storage_form
            .borrow_storage_borrower_widget
            .check_loading();
        self.create_store_location_form
            .create_store_location_entity_widget
            .check_loading();
        self.create_store_location_form
            .create_store_location_parent_widget
            .check_loading();
        self.create_entity_form
            .create_entity_managers_widget
            .check_loading();
        self.update_person_form
            .person_entities_widget
            .check_loading();
        self.pubchem_state.replaced_product_widget.check_loading();

        // Print the labels of the storages the backend sent.
        let label_storages = self
            .storage_state
            .label_storages
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some((storages, _)) = label_storages {
            crate::labels::print_storage_labels(&storages);
        }

        // Download the exports the backend sent.
        for (export, filename) in [
            (&self.product_state.export_products, "export_products.csv"),
            (&self.storage_state.export_storages, "export_storages.csv"),
        ] {
            let csv = export
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take();
            if let Some(csv) = csv {
                download_csv(&csv, filename);
            }
        }

        let ctx = ui.ctx();

        // Foreground loading overlay.
        if self.in_flight > 0 {
            let screen_rect = ctx.viewport_rect();

            // keep repainting so spinner animates
            ctx.request_repaint_after(std::time::Duration::from_millis(16));

            egui::Area::new(Id::unique("spinner_overlay"))
                .order(egui::Order::Foreground)
                .fixed_pos(screen_rect.center() - egui::vec2(20.0, 20.0))
                .interactable(false)
                .show(ctx, |ui| {
                    ui.add(egui::Spinner::new().size(40.0));
                });
        }

        // Update connected user.
        match self.get_connected_user() {
            Ok(connected_user) => {
                if connected_user.is_some() {
                    main::ui::update(self, ui, frame);
                } else {
                    egui::Panel::top("wait_user_info")
                        .show(ui, |ui| ui.label(t!("wait_user_info")));
                }
            }
            Err(e) => log::error!("{e}"),
        }

        crate::utils::pointing_hand_on_clickable(ui.ctx());
    }
}

// Loads an SVG from bytes and converts it into an egui texture.
fn load_svg_texture(
    ctx: &egui::Context,
    name: &str,
    svg_bytes: &[u8],
) -> Result<egui::TextureHandle, Box<dyn Error>> {
    Ok(ctx.load_texture(name, render_svg(svg_bytes)?, egui::TextureOptions::LINEAR))
}

/// Renders the SVG `svg_bytes` at its own size.
fn render_svg(svg_bytes: &[u8]) -> Result<egui::ColorImage, Box<dyn Error>> {
    use resvg::tiny_skia;
    use usvg;

    let tree = usvg::Tree::from_data(
        svg_bytes,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )?;
    let size = tree.size().to_int_size();
    let mut pixmap =
        tiny_skia::Pixmap::new(size.width(), size.height()).ok_or("failed to create pixmap")?;

    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());

    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [size.width() as usize, size.height() as usize],
        pixmap.data(),
    ))
}
