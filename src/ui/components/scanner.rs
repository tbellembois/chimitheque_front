//! The dialog that scans the QR code of a storage with the camera: the QR
//! code holds the storage id.

use egui_phosphor::regular as icons;
use elegance::Modal;
use rust_i18n::t;

use crate::camera::{Camera, CameraError, Frame};

/// One frame of this many is decoded: enough to read a code at once, without
/// decoding every frame.
const DECODE_EVERY_FRAMES: u64 = 4;

/// The width, in points, of the camera preview.
const PREVIEW_WIDTH: f32 = 480.0;

/// What the scanner dialog gives back, each frame.
pub enum ScanResponse {
    /// The dialog is still open.
    Open,
    /// The dialog was closed without a storage.
    Closed,
    /// The QR code of the storage of this id was read: the dialog is closed.
    Scanned(u64),
}

/// The camera, its preview, and the codes read from it, while the dialog is
/// open.
pub struct StorageScanner {
    camera: Camera,
    preview: Option<egui::TextureHandle>,
    frames: u64,
    /// A code was read, but it is not a storage QR code.
    unknown_code: bool,
}

impl StorageScanner {
    /// Opens the dialog, and asks the browser for the camera.
    #[must_use]
    pub fn start() -> Self {
        StorageScanner {
            camera: Camera::start(),
            preview: None,
            frames: 0,
            unknown_code: false,
        }
    }

    /// Shows the dialog: the preview of the camera, or why there is none,
    /// and reads the QR codes in its frames.
    pub fn show(&mut self, ctx: &egui::Context) -> ScanResponse {
        let mut scanned = None;

        if let Some(frame) = self.camera.frame() {
            self.frames += 1;
            if self.frames.is_multiple_of(DECODE_EVERY_FRAMES)
                && let Some(code) = decode_qr_code(&frame)
            {
                scanned = storage_id(&code);
                self.unknown_code = scanned.is_none();
            }

            let image =
                egui::ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
            match &mut self.preview {
                Some(preview) => preview.set(image, egui::TextureOptions::LINEAR),
                None => {
                    self.preview = Some(ctx.load_texture(
                        "storage_scanner_preview",
                        image,
                        egui::TextureOptions::LINEAR,
                    ));
                }
            }
        }
        if let Some(storage_id) = scanned {
            return ScanResponse::Scanned(storage_id);
        }

        let error = self.camera.error();
        // The camera starts or plays: the next frame is to be read.
        if error.is_none() {
            ctx.request_repaint();
        }

        let mut open = true;
        Modal::new("storage_scanner", &mut open)
            .heading(t!("scanner_title"))
            .header_icon(icons::QR_CODE)
            .max_width(PREVIEW_WIDTH + 40.0)
            .show(ctx, |ui| {
                if let Some(error) = &error {
                    ui.label(camera_error_message(error));
                    ui.label(t!("scanner_type_barecode"));
                    return;
                }

                match &self.preview {
                    Some(preview) => {
                        let size = preview.resolution_vec2();
                        ui.add(
                            egui::Image::new(preview)
                                .fit_to_exact_size(egui::vec2(
                                    PREVIEW_WIDTH,
                                    PREVIEW_WIDTH * size.y / size.x.max(1.0),
                                ))
                                .corner_radius(6.0),
                        );
                        ui.label(t!("scanner_hint"));
                        if self.unknown_code {
                            ui.label(t!("scanner_unknown_code"));
                        }
                    }
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(t!("scanner_waiting_camera"));
                        });
                    }
                }
            });

        if open {
            ScanResponse::Open
        } else {
            ScanResponse::Closed
        }
    }
}

/// The text of the first QR code found in `frame`, if any.
fn decode_qr_code(frame: &Frame) -> Option<String> {
    // Luma, from the RGBA pixels.
    let grey: Vec<u8> = frame
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|[red, green, blue, _]| {
            let luma =
                (299 * u32::from(*red) + 587 * u32::from(*green) + 114 * u32::from(*blue)) / 1000;
            u8::try_from(luma).unwrap_or(u8::MAX)
        })
        .collect();
    if grey.len() != frame.width * frame.height {
        return None;
    }

    let mut image =
        rqrr::PreparedImage::prepare_from_greyscale(frame.width, frame.height, |x, y| {
            grey[y * frame.width + x]
        });
    image
        .detect_grids()
        .into_iter()
        .find_map(|grid| grid.decode().ok().map(|(_, content)| content))
}

/// The storage id held by the QR code `code`: the backend makes the QR code
/// of a storage from its id alone.
fn storage_id(code: &str) -> Option<u64> {
    code.trim().parse().ok().filter(|id| *id > 0)
}

/// The localized message of the camera `error`.
fn camera_error_message(error: &CameraError) -> String {
    match error {
        CameraError::NotAllowed => t!("scanner_camera_not_allowed").to_string(),
        CameraError::NotFound => t!("scanner_camera_not_found").to_string(),
        CameraError::Unavailable => t!("scanner_camera_unavailable").to_string(),
        CameraError::Other(message) => t!("scanner_camera_error", error = message).to_string(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::{decode_qr_code, storage_id};
    use crate::camera::Frame;

    /// A frame showing the QR code of `text`, as the backend draws it: dark
    /// modules on a light background, with a margin, each module `zoom`
    /// pixels wide.
    fn qr_code_frame(text: &str, zoom: usize) -> Frame {
        let code = qrcode::QrCode::new(text.as_bytes()).unwrap();
        let modules = code.width();
        let colors = code.to_colors();
        let margin = 4;
        let size = (modules + 2 * margin) * zoom;

        let mut rgba = Vec::with_capacity(size * size * 4);
        for y in 0..size {
            for x in 0..size {
                let (module_x, module_y) = (x / zoom, y / zoom);
                let dark = (margin..margin + modules).contains(&module_x)
                    && (margin..margin + modules).contains(&module_y)
                    && colors[(module_y - margin) * modules + module_x - margin]
                        == qrcode::Color::Dark;
                let value = if dark { 20 } else { 235 };
                rgba.extend([value, value, value, 255]);
            }
        }
        Frame {
            width: size,
            height: size,
            rgba,
        }
    }

    #[test]
    fn test_decode_qr_code() {
        let code = decode_qr_code(&qr_code_frame("1234", 8));
        assert_eq!(code.as_deref(), Some("1234"));
        assert_eq!(code.as_deref().and_then(storage_id), Some(1234));

        // A frame without a QR code.
        let blank = Frame {
            width: 64,
            height: 64,
            rgba: vec![255; 64 * 64 * 4],
        };
        assert_eq!(decode_qr_code(&blank), None);
    }

    #[test]
    fn test_storage_id() {
        assert_eq!(storage_id("42"), Some(42));
        assert_eq!(storage_id(" 7\n"), Some(7));
        for code in ["", "0", "-3", "abc", "https://example.org", "4.2"] {
            assert_eq!(storage_id(code), None, "{code:?}");
        }
    }
}
