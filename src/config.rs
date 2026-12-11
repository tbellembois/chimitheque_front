use crate::keycloak::get_backend_base_url;
use crate::keycloak::get_backend_path;
use std::sync::LazyLock;
use std::sync::OnceLock;

/// The backend base URL, read once from `window.chimitheque_base_url` at startup.
/// Falls back to `"http://127.0.0.1:8083"` if the JS global is not set.
pub static BACKEND_BASE_URL: LazyLock<String> = LazyLock::new(get_backend_base_url);

/// The backend path, read once from `window.chimitheque_backend_path` at startup.
/// Must end with a `/`. Falls back to `"/"` if the JS global is not set.
pub static BACKEND_PATH: LazyLock<String> = LazyLock::new(get_backend_path);

// Values taken from the egui theme at startup.
pub static HOVERED_BG_COLOR: OnceLock<egui::Color32> = OnceLock::new();
pub static SELECTED_BG_COLOR: OnceLock<egui::Color32> = OnceLock::new();
pub static NORMAL_BG_COLOR: OnceLock<egui::Color32> = OnceLock::new();
pub static FAINT_BG_COLOR: OnceLock<egui::Color32> = OnceLock::new();
pub static WEAK_TEXT_COLOR: OnceLock<egui::Color32> = OnceLock::new();

pub static NORMAL_STROKE: OnceLock<egui::Stroke> = OnceLock::new();
pub static HOVERED_STROKE: OnceLock<egui::Stroke> = OnceLock::new();
pub static SELECTED_STROKE: OnceLock<egui::Stroke> = OnceLock::new();

pub static SELECT2_BORDER_WHEN_SELECTED_STROKE: OnceLock<egui::Stroke> = OnceLock::new();
pub static INPUT_FILLED_STROKE: OnceLock<egui::Stroke> = OnceLock::new();

pub static APP_FONT_SIZE: OnceLock<f32> = OnceLock::new();

// Fixed user interface settings.
pub const INFO_COLOR: egui::Color32 = egui::Color32::from_rgb(60, 180, 95);
pub const ERROR_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 70, 70);

pub const APP_TOP_MARGIN: i8 = 20;
pub const APP_BOTTOM_MARGIN: i8 = 10;
pub const APP_SIDE_MARGIN: i8 = 50;

pub const HEADER_BOTTOM_MARGIN: i8 = 20;

pub const APP_CORNER_RADIUS: egui::CornerRadius = egui::CornerRadius::same(5);

pub const PRODUCT_LABEL_INNER_MARGIN: egui::Margin = egui::Margin::symmetric(20, 10);
pub const PRODUCT_LABEL_OUTER_MARGIN: egui::Margin = egui::Margin::symmetric(50, 5);
pub const PRODUCT_LABEL_PLUS_WIDTH: f32 = 50.0;
pub const PRODUCT_LABEL_ACTION_WIDTH: f32 = 50.0;

pub const STORAGE_LABEL_INNER_MARGIN: egui::Margin = egui::Margin::symmetric(20, 10);
pub const STORAGE_LABEL_OUTER_MARGIN: egui::Margin = egui::Margin::symmetric(50, 5);
pub const STORAGE_LABEL_PLUS_WIDTH: f32 = 50.0;
pub const STORAGE_LABEL_ACTION_WIDTH: f32 = 50.0;

pub const SEARCH_FORM_WIDTH: f32 = 925.0;
pub const SEARCH_FORM_INNER_MARGIN: egui::Margin = egui::Margin::symmetric(20, 20);
pub const SEARCH_FORM_WIDGET_HORIZONTAL_SPACING: f32 = 20.0;
pub const SEARCH_FORM_WIDGET_VERTICAL_SPACING: f32 = 20.0;

pub const CREATE_PRODUCT_FORM_DESIRED_WIDTH: f32 = 925.0;
pub const CREATE_PRODUCT_FORM_INNER_MARGIN: egui::Margin = egui::Margin::symmetric(20, 20);
pub const CREATE_PRODUCT_FORM_CORNER_RADIUS: f32 = 5.0;
pub const CREATE_PRODUCT_FORM_WIDGET_HORIZONTAL_SPACING: f32 = 20.0;
pub const CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING: f32 = 20.0;

pub const SELECT2_BORDER_WHEN_SELECTED_MARGIN: egui::Margin = egui::Margin::symmetric(5, 5);
pub const SELECT2_BORDER_WHEN_SELECTED_CORNER_RADIUS: f32 = 5.0;
