//! The labels of the storages, to stick on them: a page of A4 label sheets
//! of 3 × 7 labels of 63.5 × 38.1 mm, each with the QR code of the storage,
//! its product name, cut after 3 lines, barcode and store location. The page is printed from a
//! frame that is not shown, with the print dialog of the browser, which can
//! also save it as a PDF.

use base64::{Engine, engine::general_purpose::STANDARD};
use chimitheque_types::storage::Storage;
use rust_i18n::t;

use crate::elog;

/// The most labels printed at once: the storages and their QR codes are all
/// sent by the backend, and printed on a single page.
pub const MAX_PRINTED_LABELS: u64 = 1000;

/// The id of the frame the labels are printed from.
const LABELS_FRAME_ID: &str = "chimitheque_storage_labels";

/// The style of the label page: the labels of a 3 × 7 A4 sheet, without
/// their dashed outline once printed.
const LABELS_STYLE: &str = "
@page { size: A4; margin: 13mm 7mm; }
body { margin: 0; font-family: sans-serif; color: #000; }
.labels {
  display: grid;
  grid-template-columns: repeat(3, 63.5mm);
  grid-auto-rows: 38.1mm;
  column-gap: 2.5mm;
}
.label {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  gap: 2mm;
  padding: 2mm;
  overflow: hidden;
  break-inside: avoid;
  outline: 0.2mm dashed #bbb;
}
.label img {
  flex: none;
  width: 30mm;
  height: 30mm;
  image-rendering: pixelated;
}
.text { min-width: 0; font-size: 8pt; line-height: 1.25; overflow-wrap: anywhere; hyphens: auto; }
.name {
  font-weight: bold;
  font-size: 9pt;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 3;
  line-clamp: 3;
  overflow: hidden;
}
@media print { .label { outline: none; } }
";

/// Prints the labels of `storages`: the print dialog of the browser opens
/// once the page is loaded.
pub fn print_storage_labels(storages: &[Storage]) {
    let html = storage_labels_html(storages);

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Some(body) = document.body() else {
        return;
    };

    // The frame of the last labels.
    if let Some(frame) = document.get_element_by_id(LABELS_FRAME_ID) {
        frame.remove();
    }

    let Ok(frame) = document.create_element("iframe") else {
        elog!(error, "can not print the labels: no frame");
        return;
    };
    // Not hidden with `display: none`: browsers do not print such a frame.
    let attributes = [
        ("id", LABELS_FRAME_ID),
        (
            "style",
            "position: fixed; right: 0; bottom: 0; width: 0; height: 0; border: 0;",
        ),
        ("srcdoc", html.as_str()),
    ];
    for (name, value) in attributes {
        if let Err(e) = frame.set_attribute(name, value) {
            elog!(error, "can not print the labels: {:?}", e);
            return;
        }
    }
    if let Err(e) = body.append_child(&frame) {
        elog!(error, "can not print the labels: {:?}", e);
    }
}

/// The page of the labels of `storages`, which opens the print dialog once
/// loaded. A storage without QR code has a label without it.
fn storage_labels_html(storages: &[Storage]) -> String {
    let labels: String = storages.iter().map(storage_label_html).collect();

    format!(
        "<!DOCTYPE html>\
         <html lang=\"{lang}\">\
         <head><meta charset=\"utf-8\"><title>{title}</title><style>{LABELS_STYLE}</style></head>\
         <body><div class=\"labels\">{labels}</div>\
         <script>window.addEventListener(\"load\", () => {{ window.focus(); window.print(); }});</script>\
         </body></html>",
        lang = escape(&rust_i18n::locale()),
        title = escape(&t!("storage_labels_title")),
    )
}

/// The label of `storage`.
fn storage_label_html(storage: &Storage) -> String {
    let qrcode = storage
        .storage_qrcode
        .as_ref()
        .filter(|qrcode| !qrcode.is_empty())
        .map(|qrcode| {
            format!(
                "<img alt=\"\" src=\"data:image/png;base64,{}\">",
                STANDARD.encode(qrcode)
            )
        })
        .unwrap_or_default();

    let store_location = storage
        .store_location
        .store_location_full_path
        .as_deref()
        .unwrap_or(&storage.store_location.store_location_name);

    let mut lines = vec![format!(
        "<div class=\"name\">{}</div>",
        escape(&storage.product.name.name_label)
    )];
    if let Some(barecode) = storage
        .storage_barecode
        .as_deref()
        .filter(|barecode| !barecode.is_empty())
    {
        lines.push(format!("<div>{}</div>", escape(barecode)));
    }
    lines.push(format!("<div>{}</div>", escape(store_location)));

    format!(
        "<div class=\"label\">{qrcode}<div class=\"text\">{}</div></div>",
        lines.concat()
    )
}

/// `text`, escaped to be written in HTML.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::{escape, storage_labels_html};
    use chimitheque_types::storage::Storage;

    #[test]
    fn test_escape() {
        assert_eq!(
            escape("<b>\"Na\" & 'Cl'</b>"),
            "&lt;b&gt;&quot;Na&quot; &amp; &#39;Cl&#39;&lt;/b&gt;"
        );
    }

    #[test]
    fn test_storage_labels_html() {
        let mut storage = Storage::default();
        storage.product.name.name_label = "acide <chlorhydrique>".to_string();
        storage.storage_barecode = Some("B1.2".to_string());
        storage.store_location.store_location_name = "armoire".to_string();
        storage.store_location.store_location_full_path = Some("labo/armoire".to_string());
        storage.storage_qrcode = Some(vec![1, 2, 3]);
        let mut no_qrcode = storage.clone();
        no_qrcode.storage_qrcode = None;
        no_qrcode.storage_barecode = None;
        no_qrcode.store_location.store_location_full_path = None;

        let html = storage_labels_html(&[storage, no_qrcode]);

        assert_eq!(html.matches("<div class=\"label\">").count(), 2);
        assert_eq!(html.matches("<img").count(), 1);
        assert!(html.contains("src=\"data:image/png;base64,AQID\""));
        assert!(html.contains("acide &lt;chlorhydrique&gt;"));
        assert_eq!(html.matches("<div>B1.2</div>").count(), 1);
        assert!(html.contains("<div>labo/armoire</div>"));
        assert!(html.contains("<div>armoire</div>"));
        assert!(html.contains("window.print()"));
    }
}
