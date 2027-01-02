use crate::keycloak::get_backend_url;
use std::sync::LazyLock;
use std::sync::OnceLock;

/// The URL of the backend, ending with a `/`, read once from the settings of
/// the page at startup.
pub static BACKEND_URL: LazyLock<String> = LazyLock::new(get_backend_url);

// Values taken from the egui theme at startup.
pub static SELECTED_STROKE: OnceLock<egui::Stroke> = OnceLock::new();

pub static SELECT2_BORDER_WHEN_SELECTED_STROKE: OnceLock<egui::Stroke> = OnceLock::new();
pub static INPUT_FILLED_STROKE: OnceLock<egui::Stroke> = OnceLock::new();

// Fixed user interface settings.
pub const ERROR_COLOR: egui::Color32 = egui::Color32::from_rgb(220, 70, 70);

pub const APP_TOP_MARGIN: i8 = 10;
pub const APP_SIDE_MARGIN: i8 = 50;

pub const HEADER_BOTTOM_MARGIN: i8 = 20;

pub const APP_CORNER_RADIUS: egui::CornerRadius = egui::CornerRadius::same(5);

pub const SEARCH_FORM_WIDTH: f32 = 1000.0;
pub const SEARCH_FORM_WIDGET_HORIZONTAL_SPACING: f32 = 20.0;
pub const SEARCH_FORM_WIDGET_VERTICAL_SPACING: f32 = 10.0;

pub const CREATE_PRODUCT_FORM_DESIRED_WIDTH: f32 = 925.0;
pub const CREATE_PRODUCT_FORM_WIDGET_HORIZONTAL_SPACING: f32 = 20.0;
pub const CREATE_PRODUCT_FORM_WIDGET_VERTICAL_SPACING: f32 = 20.0;

pub const SELECT2_BORDER_WHEN_SELECTED_MARGIN: egui::Margin = egui::Margin::symmetric(5, 5);
pub const SELECT2_BORDER_WHEN_SELECTED_CORNER_RADIUS: f32 = 5.0;
