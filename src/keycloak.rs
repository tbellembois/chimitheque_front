use crate::elog;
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

/// The base URL of the Keycloak server, e.g. `https://keycloak.example.org`,
/// from the `chimitheque_keycloak_base_url` variable of the page. `None` out
/// of a browser, or when the variable is not set or empty, as on the
/// development page whose backend runs without authentication.
pub fn get_keycloak_base_url() -> Option<String> {
    let window = window()?;

    js_sys::Reflect::get(&window, &JsValue::from_str("chimitheque_keycloak_base_url"))
        .ok()?
        .as_string()
        .filter(|url| !url.is_empty())
}

pub fn get_backend_path() -> String {
    let Some(window) = window() else {
        return "/".to_string();
    };

    let value = js_sys::Reflect::get(&window, &JsValue::from_str("chimitheque_backend_path"))
        .unwrap_or_default();

    value.as_string().unwrap_or_else(|| "/".to_string())
}

/// The Keycloak realm of Chimithèque.
const KEYCLOAK_REALM: &str = "chimitheque";

/// Ends the Keycloak session of the connected user, by opening the logout
/// endpoint of the Keycloak server at `keycloak_base_url` in the page: the
/// browser holds the session cookie that this endpoint removes. Keycloak then
/// sends the browser back to the application, which asks for a new login.
///
/// The redirection must be allowed by Keycloak, which needs the id token or
/// the client id of the `keycloak` object of the page: without both,
/// Keycloak shows its own logout confirmation page instead.
pub fn logout(keycloak_base_url: &str) {
    let Some(window) = window() else {
        return;
    };

    let mut url = format!(
        "{}/realms/{KEYCLOAK_REALM}/protocol/openid-connect/logout",
        keycloak_base_url.trim_end_matches('/')
    );

    let keycloak = window.get("keycloak");
    let keycloak_value = |name: &str| {
        keycloak.as_ref().and_then(|keycloak| {
            js_sys::Reflect::get(keycloak, &JsValue::from_str(name))
                .ok()?
                .as_string()
        })
    };
    let id_token = keycloak_value("idToken");
    let client_id = keycloak_value("clientId");

    if (id_token.is_some() || client_id.is_some())
        && let Ok(page) = window.location().href()
    {
        let mut parameters = vec![("post_logout_redirect_uri", page)];
        if let Some(id_token) = id_token {
            parameters.push(("id_token_hint", id_token));
        }
        if let Some(client_id) = client_id {
            parameters.push(("client_id", client_id));
        }
        let query: Vec<String> = parameters
            .into_iter()
            .map(|(name, value)| format!("{name}={}", js_sys::encode_uri_component(&value)))
            .collect();
        url = format!("{url}?{}", query.join("&"));
    }

    if let Err(e) = window.location().set_href(&url) {
        elog!(error, "can not open the Keycloak logout page: {:?}", e);
    }
}
