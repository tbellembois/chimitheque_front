use crate::elog;
use std::error::Error;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use egui::{Color32, ColorImage, TextureHandle, TextureOptions};
use image::ImageFormat;

pub fn base64_to_egui_texture(
    ctx: &egui::Context,
    base64_str: &str,
    image_name: &str,
) -> Result<TextureHandle, Box<dyn Error>> {
    // 1. Decode base64 string to bytes
    let data = STANDARD.decode(base64_str)?;

    // 2. Load image from memory (specify format, e.g., PNG)
    let img = image::load_from_memory_with_format(&data, ImageFormat::Png)?;

    // 3. Convert to RGBA format and get raw bytes
    let rgba = img.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];

    // 4. Create ColorImage from raw RGBA bytes
    let color_image = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());

    // 5. Load texture into egui context
    Ok(ctx.load_texture(image_name, color_image, TextureOptions::default()))
}

#[must_use]
pub fn html_color_to_egui(hex: &str) -> Option<Color32> {
    // Ensure the string starts with '#'
    let hex = hex.trim_start_matches('#');

    // Parse the hex string into RGB values
    // hex::decode returns a Vec<u8>, we expect 3 bytes for RGB
    let bytes = hex::decode(hex).ok()?;

    if bytes.len() == 3 {
        Some(Color32::from_rgb(bytes[0], bytes[1], bytes[2]))
    } else {
        None // Handle invalid length (e.g., RGBA or short hex)
    }
}

#[must_use]
pub fn first_char(icon: &str) -> char {
    icon.chars().next().unwrap_or_default()
}

/// The color of the hints of `ui`, e.g. the counts after a name: its weak
/// text color.
#[must_use]
pub fn hint_color(ui: &egui::Ui) -> Color32 {
    ui.visuals().weak_text_color.unwrap_or_else(|| {
        ui.visuals()
            .text_color()
            .gamma_multiply(ui.visuals().weak_text_alpha)
    })
}

/// Reloads the page of the application, as the reload button of the browser
/// does. Does nothing out of a browser.
pub fn reload_page() {
    if let Some(window) = web_sys::window()
        && let Err(e) = window.location().reload()
    {
        elog!(error, "can not reload the page: {:?}", e);
    }
}

/// Shows the hand cursor over the widget a click would act on, like a button,
/// a tab, a checkbox or a link, when no widget chose another cursor, as the
/// text cursor of a text input. To be called at the end of each frame.
///
/// The widgets of `egui_elegance` do not set a cursor. A widget sensing drags
/// too, like a selectable text, keeps the default cursor, as does a clickable
/// container of other clickable widgets, like the backdrop and the card of a
/// modal. The `Ui` that `egui_elegance` wraps each of its buttons in, of the
/// same size and not clickable, does not make the button a container.
pub fn pointing_hand_on_clickable(ctx: &egui::Context) {
    if ctx.output(|output| output.cursor_icon) != egui::CursorIcon::Default {
        return;
    }

    let clickable = ctx.viewport(|viewport| {
        let Some(hit) = viewport.hits.click else {
            return false;
        };
        if !hit.enabled || !hit.sense.senses_click() || hit.sense.senses_drag() {
            return false;
        }

        // The hit is in global coordinates: compare the widgets in those of
        // their layer, as they were laid out in the last frame.
        let widgets = &viewport.prev_pass.widgets;
        let Some(rect) = widgets.get(hit.id).map(|widget| widget.rect) else {
            return false;
        };
        !widgets.get_layer(hit.layer_id).any(|widget| {
            widget.id != hit.id
                && widget.enabled
                && widget.sense.senses_click()
                && widget.rect != rect
                && rect.contains_rect(widget.rect)
        })
    });

    if clickable {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}
