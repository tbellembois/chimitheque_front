use crate::elog;
use wasm_bindgen::{JsCast, JsValue};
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

/// Whether the page has a `keycloak` object, the keycloak-js adapter that
/// logged the user in: the development page, whose backend runs without
/// authentication, has none.
pub fn has_keycloak() -> bool {
    window().is_some_and(|window| window.get("keycloak").is_some())
}

/// Ends the Keycloak session of the connected user with the `logout` method
/// of the `keycloak` object of the page, the keycloak-js adapter: it sends
/// the browser to the Keycloak logout endpoint, which then sends it back to
/// the application, which asks for a new login.
pub fn logout() {
    let Some(keycloak) = window().and_then(|window| window.get("keycloak")) else {
        elog!(error, "can not log out: no keycloak object in the page");
        return;
    };

    let result = js_sys::Reflect::get(&keycloak, &JsValue::from_str("logout"))
        .and_then(JsCast::dyn_into::<js_sys::Function>)
        .and_then(|logout| logout.call0(&keycloak));
    if let Err(e) = result {
        elog!(error, "can not log out: {:?}", e);
    }
}
