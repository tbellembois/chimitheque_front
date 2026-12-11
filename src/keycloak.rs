use wasm_bindgen::JsValue;
use web_sys::window;

pub fn get_token() -> Option<String> {
    let window = window()?;
    let keycloak = window.get("keycloak")?;

    // Access the token property.
    let token: JsValue =
        js_sys::Reflect::get(&keycloak, &JsValue::from_str("token")).unwrap_or_default();

    token.as_string()
}

pub fn get_backend_base_url() -> String {
    let Some(window) = window() else {
        return "http://127.0.0.1:8083".to_string();
    };

    let value = js_sys::Reflect::get(&window, &JsValue::from_str("chimitheque_backend_base_url"))
        .unwrap_or_default();

    value
        .as_string()
        .unwrap_or_else(|| "http://127.0.0.1:8083".to_string())
}

pub fn get_backend_path() -> String {
    let Some(window) = window() else {
        return "/".to_string();
    };

    let value = js_sys::Reflect::get(&window, &JsValue::from_str("chimitheque_backend_path"))
        .unwrap_or_default();

    value.as_string().unwrap_or_else(|| "/".to_string())
}
