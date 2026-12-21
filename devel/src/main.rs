//! Runs the Chimithèque frontend in the canvas of the development web page.
//!
//! Only builds for `wasm32-unknown-unknown`, see `run_devel.sh`.

use chimitheque_front::ui::app::App;
use eframe::wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlCanvasElement;

/// Id of the canvas element in `index.html`.
const CANVAS_ID: &str = "chimitheque_canvas";

fn main() {
    // Set default locale.
    rust_i18n::set_locale("fr-FR");

    // The promise is not awaited: the browser logs its error in the console.
    let _ = wasm_bindgen_futures::future_to_promise(async {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(CANVAS_ID))
            .ok_or_else(|| JsValue::from_str("canvas not found"))?
            .dyn_into::<HtmlCanvasElement>()?;

        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    // This gives us image support.
                    egui_extras::install_image_loaders(&cc.egui_ctx);

                    Ok(Box::new(App::new(cc)))
                }),
            )
            .await?;

        Ok(JsValue::UNDEFINED)
    });
}
