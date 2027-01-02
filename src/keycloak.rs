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

/// The URL of the backend used when the page does not give one, e.g. for the
/// native application.
const DEFAULT_BACKEND_URL: &str = "http://127.0.0.1:8083/";

/// The URL of the backend, ending with a `/`: `backend_url` of the settings
/// of the page, `window.chimitheque_config`, set by `config.js`. Either a path
/// of the same origin, e.g. `/api/` behind the reverse proxy, or a full URL,
/// e.g. `http://127.0.0.1:8083/` on the development server.
pub fn get_backend_url() -> String {
    let backend_url = window()
        .and_then(|window| window.get("chimitheque_config"))
        .and_then(|config| js_sys::Reflect::get(&config, &JsValue::from_str("backend_url")).ok())
        .and_then(|backend_url| backend_url.as_string())
        .unwrap_or_else(|| DEFAULT_BACKEND_URL.to_string());

    if backend_url.ends_with('/') {
        backend_url
    } else {
        format!("{backend_url}/")
    }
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
