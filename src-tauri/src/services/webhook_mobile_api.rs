use crate::persistence::{
    agent_repo, model_call_repo, model_repo, product_repo, repository_repo, settings_repo,
    workflow_repo,
};
use crate::services::planner_service::{
    analyze_repository_for_planner, clear_planner_pending, create_planner_session,
    submit_planner_turn, update_planner_session,
};
use crate::services::product_service::HIDE_EXAMPLE_PRODUCTS_KEY;
use crate::services::speech_service::{
    configured_transcription_mode, transcribe_audio_with_provider_mode, SpeechToTextRequest,
    SpeechToTextResponse,
};
use crate::services::webhook_bridge::ensure_mobile_api_authorized;
use crate::services::webhook_service::WebhookState;
use axum::body::Bytes;
use axum::extract::{Json, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use serde::Deserialize;

const TWILIO_EDIT_KEYS: [&str; 4] = [
    "twilio.account_sid",
    "twilio.whatsapp_from",
    "twilio.voice_from",
    "twilio.webhook_base_url",
];
const TWILIO_TOKEN_KEY: &str = "twilio.auth_token";
const TWILIO_ENV_KEYS: [&str; 5] = [
    "ARUVI_TWILIO_ACCOUNT_SID",
    "ARUVI_TWILIO_WHATSAPP_FROM",
    "ARUVI_TWILIO_VOICE_FROM",
    "ARUVI_WEBHOOK_BASE_URL",
    "ARUVI_TWILIO_AUTH_TOKEN",
];

// A process-local keyed revision detects changes without returning a reusable
// digest of the stored secret. A restart or a different process requires refresh.
fn twilio_token_revision(value: Option<&str>) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    static KEY: std::sync::OnceLock<uuid::Uuid> = std::sync::OnceLock::new();
    let mut mac = Hmac::<Sha256>::new_from_slice(KEY.get_or_init(uuid::Uuid::new_v4).as_bytes())
        .expect("HMAC accepts keys of any length");
    match value {
        Some(value) => {
            mac.update(&[1]);
            mac.update(value.as_bytes());
        }
        None => mac.update(&[0]),
    }
    format!("{:x}", mac.finalize().into_bytes())
}

fn twilio_edit_view(raw: [Option<String>; 4], token: Option<&str>) -> serde_json::Value {
    serde_json::json!({"raw":raw, "token_configured":token.is_some_and(|value| !value.trim().is_empty()),
        "token_revision":twilio_token_revision(token),
        "environment_overrides":TWILIO_ENV_KEYS.map(|key| std::env::var_os(key).is_some())})
}

fn safe_twilio_webhook(value: &str) -> bool {
    value.trim().is_empty()
        || reqwest::Url::parse(value.trim()).ok().is_some_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none()
        })
}

#[derive(Deserialize)]
pub(crate) struct TwilioSettingsUpdate {
    expected: [Option<String>; 4],
    token_revision: String,
    values: [String; 4],
    token_action: String,
    token: Option<String>,
}

pub(crate) async fn mobile_twilio_settings(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut raw = Vec::new();
    for key in TWILIO_EDIT_KEYS {
        match settings_repo::get_setting(&state.app_state.db, key).await {
            Ok(value) => raw.push(value),
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Twilio settings are unavailable",
                )
                    .into_response()
            }
        }
    }
    let token = match settings_repo::get_setting(&state.app_state.db, TWILIO_TOKEN_KEY).await {
        Ok(value) => value,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Twilio settings are unavailable",
            )
                .into_response()
        }
    };
    let raw: [Option<String>; 4] = raw.try_into().expect("four setting keys");
    if raw[3]
        .as_deref()
        .is_some_and(|value| !safe_twilio_webhook(value))
    {
        return (StatusCode::CONFLICT, "Stored webhook URL is invalid or contains credentials; correct it outside the browser before editing.").into_response();
    }
    Json(twilio_edit_view(raw, token.as_deref())).into_response()
}

pub(crate) async fn mobile_update_twilio_settings(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<TwilioSettingsUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let values = body.values.each_ref().map(|value| value.trim());
    if values
        .iter()
        .any(|value| value.len() > 1024 || value.chars().any(char::is_control))
        || !matches!(body.token_action.as_str(), "keep" | "replace" | "clear")
        || (body.token_action == "replace"
            && !body.token.as_deref().is_some_and(|value| {
                !value.trim().is_empty()
                    && value.len() <= 1024
                    && !value.chars().any(char::is_control)
            }))
        || (body.token_action != "replace" && body.token.is_some())
    {
        return (
            StatusCode::BAD_REQUEST,
            "Invalid Twilio settings or token action",
        )
            .into_response();
    }
    if !safe_twilio_webhook(values[3]) {
        return (StatusCode::BAD_REQUEST, "Invalid webhook base URL").into_response();
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Twilio settings are unavailable",
            )
                .into_response()
        }
    };
    for ((key, expected), value) in TWILIO_EDIT_KEYS.into_iter().zip(body.expected).zip(values) {
        let result = match expected {
            Some(expected) => sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(value)
            .bind(key)
            .bind(expected)
            .execute(&mut *tx)
            .await,
            None => {
                sqlx::query(
                    "INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING",
                )
                .bind(key)
                .bind(value)
                .execute(&mut *tx)
                .await
            }
        };
        match result {
            Ok(result) if result.rows_affected() == 1 => {}
            Ok(_) => {
                return (
                    StatusCode::CONFLICT,
                    "Twilio settings changed. Refresh before saving.",
                )
                    .into_response()
            }
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Twilio settings could not be saved",
                )
                    .into_response()
            }
        }
    }
    let previous: Option<String> =
        match sqlx::query_scalar("SELECT value FROM settings WHERE key=?")
            .bind(TWILIO_TOKEN_KEY)
            .fetch_optional(&mut *tx)
            .await
        {
            Ok(value) => value,
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Twilio settings could not be saved",
                )
                    .into_response()
            }
        };
    if twilio_token_revision(previous.as_deref()) != body.token_revision {
        return (
            StatusCode::CONFLICT,
            "Twilio settings changed. Refresh before saving.",
        )
            .into_response();
    }
    let next = match body.token_action.as_str() {
        "replace" => body.token,
        "clear" => Some(String::new()),
        _ => previous,
    };
    if body.token_action != "keep"
        && sqlx::query("INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value,updated_at=datetime('now')").bind(TWILIO_TOKEN_KEY).bind(next.as_deref().unwrap_or("")).execute(&mut *tx).await.is_err() {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Twilio settings could not be saved").into_response();
        }
    match tx.commit().await {
        Ok(()) => Json(twilio_edit_view(
            values.map(|value| Some(value.to_owned())),
            next.as_deref(),
        ))
        .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Twilio settings could not be saved",
        )
            .into_response(),
    }
}

const CONTACT_DEFAULT_KEYS: [&str; 2] =
    ["planner.contact_target", "planner.contact_opening_message"];

#[derive(Deserialize)]
pub(crate) struct ContactDefaultsUpdate {
    expected: [Option<String>; 2],
    target: String,
    opening_message: String,
}

pub(crate) async fn mobile_contact_defaults(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut raw = Vec::new();
    for key in CONTACT_DEFAULT_KEYS {
        match settings_repo::get_setting(&state.app_state.db, key).await {
            Ok(value) => raw.push(value),
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Contact defaults are unavailable",
                )
                    .into_response()
            }
        }
    }
    Json(serde_json::json!({"raw":raw})).into_response()
}

pub(crate) async fn mobile_update_contact_defaults(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ContactDefaultsUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let values = [body.target.trim(), body.opening_message.trim()];
    if values[0].len() > 256 || values[1].len() > 4096 {
        return (StatusCode::BAD_REQUEST, "Contact defaults are too long").into_response();
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Contact defaults are unavailable",
            )
                .into_response()
        }
    };
    for ((key, expected), value) in CONTACT_DEFAULT_KEYS
        .into_iter()
        .zip(body.expected)
        .zip(values)
    {
        let result = match expected {
            Some(expected) => sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(value)
            .bind(key)
            .bind(expected)
            .execute(&mut *tx)
            .await,
            None => {
                sqlx::query(
                    "INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING",
                )
                .bind(key)
                .bind(value)
                .execute(&mut *tx)
                .await
            }
        };
        match result {
            Ok(result) if result.rows_affected() == 1 => {}
            Ok(_) => {
                return (
                    StatusCode::CONFLICT,
                    "Contact defaults changed. Refresh before saving.",
                )
                    .into_response()
            }
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Contact defaults could not be saved",
                )
                    .into_response()
            }
        }
    }
    match tx.commit().await {
        Ok(()) => Json(serde_json::json!({"raw":values})).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Contact defaults could not be saved",
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
pub(crate) struct DirectContactBody {
    to: String,
    content: Option<String>,
}

pub(crate) async fn mobile_direct_contact(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(channel): Path<String>,
    Json(body): Json<DirectContactBody>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let to = body.to.trim();
    let content = body.content.as_deref().unwrap_or("").trim();
    if to.is_empty()
        || to.len() > 256
        || content.len() > 4096
        || !matches!(channel.as_str(), "whatsapp" | "voice")
        || (channel == "whatsapp" && content.is_empty())
    {
        return (
            StatusCode::BAD_REQUEST,
            "Invalid destination, message or channel",
        )
            .into_response();
    }
    if channel == "voice"
        && crate::services::channel_contact_policy::looks_like_whatsapp_destination(to)
    {
        return (
            StatusCode::BAD_REQUEST,
            "Voice calls need a phone number, not a WhatsApp-prefixed destination",
        )
            .into_response();
    }
    let result = if channel == "whatsapp" {
        let destination =
            crate::services::channel_contact_policy::normalize_whatsapp_destination(to);
        crate::services::channel_service::send_whatsapp_message(
            &state.app_state,
            destination,
            content.to_owned(),
        )
        .await
    } else {
        crate::services::channel_service::start_voice_call(
            &state.app_state,
            to.to_owned(),
            (!content.is_empty()).then(|| content.to_owned()),
        )
        .await
    };
    match result {
        Ok(()) => Json(serde_json::json!({"status":"submitted", "channel":channel, "reason":"Provider accepted the request; delivery is not confirmed. Planner policy was not applied."})).into_response(),
        Err(crate::error::AppError::Validation(message)) => (StatusCode::BAD_REQUEST, message).into_response(),
        Err(_) => (StatusCode::BAD_GATEWAY, "Contact request failed; delivery may have occurred. Check before retrying.").into_response(),
    }
}

#[derive(Deserialize)]
pub(crate) struct PlannerContactBody {
    to: String,
    content: String,
    preferred_channel: Option<String>,
    #[serde(default)]
    allow_after_hours: bool,
}

pub(crate) async fn mobile_route_planner_contact(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<PlannerContactBody>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let to = body.to.trim();
    let content = body.content.trim();
    if to.is_empty()
        || to.len() > 256
        || content.is_empty()
        || content.len() > 4096
        || body
            .preferred_channel
            .as_deref()
            .is_some_and(|channel| !matches!(channel, "voice" | "whatsapp"))
    {
        return (
            StatusCode::BAD_REQUEST,
            "Invalid destination, message or channel preference",
        )
            .into_response();
    }
    let request = crate::services::channel_service::PlannerContactRequest {
        to: to.to_owned(),
        content: content.to_owned(),
        preferred_channel: body.preferred_channel,
        allow_after_hours: Some(body.allow_after_hours),
    };
    match crate::services::channel_service::route_planner_contact(&state.app_state, request).await {
        Ok(result) => Json(result).into_response(),
        Err(crate::error::AppError::Validation(message)) => {
            (StatusCode::BAD_REQUEST, message).into_response()
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            "Contact request failed; delivery may have occurred. Check before retrying.",
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
pub(crate) struct DatabaseOverrideUpdate {
    path: serde_json::Value,
    expected: Option<crate::services::settings_database_service::DatabaseOverrideExpected>,
}

pub(crate) async fn mobile_bridge_status(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::webhook_service::resolve_mcp_bridge_status(&state.app_state).await {
        Ok(status) => Json(serde_json::json!({
            "configured_bind_host": status.bind_host,
            "configured_bind_port": status.bind_port,
            "host_source": status.host_source,
            "port_source": status.port_source,
            "mcp_token_configured": status.token_configured,
            "mcp_requests_allowed": status.requests_allowed,
            "mcp_auth_mode": status.auth_mode,
            "bind_changes_require_restart": status.bind_changes_require_restart,
        }))
        .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Bridge configuration unavailable",
        )
            .into_response(),
    }
}

const BRIDGE_BIND_KEYS: [&str; 2] = ["mobile.bind_host", "mobile.bind_port"];

#[derive(Deserialize)]
pub(crate) struct BridgeBindUpdate {
    expected: [Option<String>; 2],
    host: String,
    port: String,
}

fn valid_bridge_bind_host(host: &str) -> bool {
    if host.parse::<std::net::IpAddr>().is_ok() {
        return true;
    }
    !host.is_empty()
        && !host.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && host.len() <= 253
        && host.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

pub(crate) async fn mobile_bridge_bind(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut raw = Vec::new();
    for key in BRIDGE_BIND_KEYS {
        match settings_repo::get_setting(&state.app_state.db, key).await {
            Ok(value) => raw.push(value),
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Bridge settings are unavailable",
                )
                    .into_response()
            }
        }
    }
    Json(serde_json::json!({"raw": raw})).into_response()
}

pub(crate) async fn mobile_update_bridge_bind(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<BridgeBindUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let host = body.host.trim();
    let port = body.port.trim().parse::<u16>();
    if !valid_bridge_bind_host(host) || !matches!(port, Ok(1..=u16::MAX)) {
        return (
            StatusCode::BAD_REQUEST,
            "Enter a valid bind host and port from 1 to 65535",
        )
            .into_response();
    }
    let port = port.unwrap().to_string();
    let values = [host, port.as_str()];
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Bridge settings are unavailable",
            )
                .into_response()
        }
    };
    for ((key, expected), value) in BRIDGE_BIND_KEYS.into_iter().zip(body.expected).zip(values) {
        let result = match expected {
            Some(expected) => sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(value)
            .bind(key)
            .bind(expected)
            .execute(&mut *tx)
            .await,
            None => {
                sqlx::query(
                    "INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING",
                )
                .bind(key)
                .bind(value)
                .execute(&mut *tx)
                .await
            }
        };
        match result {
            Ok(result) if result.rows_affected() == 1 => {}
            Ok(_) => {
                return (
                    StatusCode::CONFLICT,
                    "Bridge settings changed. Reload before saving.",
                )
                    .into_response()
            }
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Bridge settings could not be saved",
                )
                    .into_response()
            }
        }
    }
    match tx.commit().await {
        Ok(()) => Json(serde_json::json!({"raw": values})).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Bridge settings could not be saved",
        )
            .into_response(),
    }
}

fn bridge_token_key(kind: &str) -> Option<(&'static str, &'static str)> {
    match kind {
        "mobile" => Some(("mobile.api_token", "ARUVI_MOBILE_API_TOKEN")),
        "mcp" => Some(("mcp.api_token", "ARUVI_MCP_API_TOKEN")),
        _ => None,
    }
}

// Keep token snapshots opaque and scoped to this process and token kind.
fn bridge_token_revision(kind: &str, value: Option<&str>) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    static KEY: std::sync::OnceLock<uuid::Uuid> = std::sync::OnceLock::new();
    let mut mac = Hmac::<Sha256>::new_from_slice(KEY.get_or_init(uuid::Uuid::new_v4).as_bytes())
        .expect("HMAC accepts keys of any length");
    mac.update(kind.as_bytes());
    match value {
        Some(value) => {
            mac.update(&[1]);
            mac.update(value.as_bytes());
        }
        None => mac.update(&[0]),
    }
    format!("{:x}", mac.finalize().into_bytes())
}

fn bridge_token_view(kind: &str, value: Option<&str>, env_key: &str) -> serde_json::Value {
    serde_json::json!({"revision":bridge_token_revision(kind, value),
        "saved_configured":value.is_some_and(|v| !v.trim().is_empty()),
        "environment_override":std::env::var(env_key).is_ok()})
}

#[derive(Deserialize)]
pub(crate) struct BridgeTokenUpdate {
    kind: String,
    expected_revision: String,
    action: String,
    token: Option<String>,
}

pub(crate) async fn mobile_bridge_tokens(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut result = serde_json::Map::new();
    for kind in ["mobile", "mcp"] {
        let (key, env) = bridge_token_key(kind).expect("known token kind");
        let value = match settings_repo::get_setting(&state.app_state.db, key).await {
            Ok(value) => value,
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Bridge token settings are unavailable",
                )
                    .into_response()
            }
        };
        result.insert(kind.into(), bridge_token_view(kind, value.as_deref(), env));
    }
    Json(result).into_response()
}

pub(crate) async fn mobile_update_bridge_token(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<BridgeTokenUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let Some((key, env)) = bridge_token_key(&body.kind) else {
        return (StatusCode::BAD_REQUEST, "Invalid bridge token kind").into_response();
    };
    let next = match (body.action.as_str(), body.token.as_deref()) {
        ("replace", Some(value))
            if !value.is_empty()
                && value.len() <= 1024
                && value.bytes().all(|b| (0x21..=0x7e).contains(&b)) =>
        {
            value
        }
        ("clear", None) => "",
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                "Invalid bridge token action or value",
            )
                .into_response()
        }
    };
    let previous = match settings_repo::get_setting(&state.app_state.db, key).await {
        Ok(value) => value,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Bridge token settings are unavailable",
            )
                .into_response()
        }
    };
    if bridge_token_revision(&body.kind, previous.as_deref()) != body.expected_revision {
        return (
            StatusCode::CONFLICT,
            "Bridge token changed. Reload before saving.",
        )
            .into_response();
    }
    let result = match previous {
        Some(previous) => {
            sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(next)
            .bind(key)
            .bind(previous)
            .execute(&state.app_state.db)
            .await
        }
        None => {
            sqlx::query("INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING")
                .bind(key)
                .bind(next)
                .execute(&state.app_state.db)
                .await
        }
    };
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(bridge_token_view(&body.kind, Some(next), env)).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Bridge token changed. Reload before saving.",
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Bridge token could not be saved",
        )
            .into_response(),
    }
}

pub(crate) async fn mobile_database_settings(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let db = &state.app_state;
    let result = async {
        Ok::<_, crate::error::AppError>(serde_json::json!({
            "active_path": crate::services::settings_database_service::get_active_database_path(db).await?,
            "override_path": crate::services::settings_database_service::get_database_path_override(db).await?,
            "environment_path_set": std::env::var_os("ARUVI_DB_PATH").is_some(),
            "health": crate::services::settings_database_service::get_database_health(db).await?,
        }))
    }.await;
    match result {
        Ok(value) => Json(value).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_update_database_override(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<DatabaseOverrideUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let path = match body.path {
        serde_json::Value::String(path) => Some(path),
        serde_json::Value::Null => None,
        _ => return (StatusCode::BAD_REQUEST, "Path must be a string or null").into_response(),
    };
    let result = crate::services::settings_database_service::update_database_path_override(
        &state.app_state,
        path,
        body.expected,
    )
    .await;
    match result {
        Ok(true) => Json(serde_json::json!({"ok": true})).into_response(),
        Ok(false) => (
            StatusCode::CONFLICT,
            "Database override changed; reload the saved value before retrying",
        )
            .into_response(),
        Err(error) => {
            let status = if matches!(error, crate::error::AppError::Validation(_)) {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (status, error.to_string()).into_response()
        }
    }
}

const SPEECH_PROVIDER_KEY: &str = "speech.transcription_provider_id";
const SPEECH_MODEL_KEY: &str = "speech.transcription_model_name";
const SPEECH_LOCALE_KEY: &str = "speech.locale";
const SPEECH_DEFAULT_KEYS: [&str; 3] = [SPEECH_PROVIDER_KEY, SPEECH_MODEL_KEY, SPEECH_LOCALE_KEY];

pub(crate) async fn mobile_speech_defaults(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut values = Vec::new();
    for key in SPEECH_DEFAULT_KEYS {
        match settings_repo::get_setting(&state.app_state.db, key).await {
            Ok(value) => values.push(value),
            Err(error) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
            }
        }
    }
    Json(serde_json::json!({"provider": values[0], "model": values[1], "locale": values[2]}))
        .into_response()
}

#[derive(Debug, Deserialize)]
pub(crate) struct SpeechDefaultsValues {
    provider: Option<String>,
    model: Option<String>,
    locale: Option<String>,
}
#[derive(Debug, Deserialize)]
pub(crate) struct SpeechDefaultsUpdate {
    expected: SpeechDefaultsValues,
    provider: String,
    model: String,
    locale: String,
}

pub(crate) async fn mobile_update_speech_defaults(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<SpeechDefaultsUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.provider.len() > 1024 || body.model.len() > 1024 || body.locale.len() > 128 {
        return (StatusCode::BAD_REQUEST, "Speech defaults are too long").into_response();
    }
    if !body.provider.trim().is_empty()
        && model_repo::get_provider(&state.app_state.db, body.provider.trim())
            .await
            .is_err()
    {
        return (
            StatusCode::BAD_REQUEST,
            "Selected transcription provider does not exist",
        )
            .into_response();
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    for (key, expected, value) in [
        (
            SPEECH_DEFAULT_KEYS[0],
            body.expected.provider,
            body.provider.trim(),
        ),
        (
            SPEECH_DEFAULT_KEYS[1],
            body.expected.model,
            body.model.trim(),
        ),
        (
            SPEECH_DEFAULT_KEYS[2],
            body.expected.locale,
            body.locale.trim(),
        ),
    ] {
        let result = match expected {
            Some(expected) => sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(value)
            .bind(key)
            .bind(expected)
            .execute(&mut *tx)
            .await,
            None => {
                sqlx::query(
                    "INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING",
                )
                .bind(key)
                .bind(value)
                .execute(&mut *tx)
                .await
            }
        };
        match result {
            Ok(result) if result.rows_affected() == 1 => {}
            Ok(_) => {
                return (
                    StatusCode::CONFLICT,
                    "Speech defaults changed. Refresh before saving.",
                )
                    .into_response()
            }
            Err(error) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
            }
        }
    }
    match tx.commit().await {
        Ok(()) => Json(serde_json::json!({"provider":body.provider.trim(),"model":body.model.trim(),"locale":body.locale.trim()})).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}
const PLANNER_DEFAULT_KEYS: [&str; 3] = [
    "planner.default_provider_id",
    "planner.default_model_name",
    "planner.channel_product_id",
];

const CHANNEL_POLICY_KEYS: [&str; 4] = [
    "planner.channel_preference",
    "planner.escalate_to_call_on_ambiguity",
    "planner.call_quiet_hours_start",
    "planner.call_quiet_hours_end",
];

#[derive(Deserialize)]
pub(crate) struct ChannelPolicyUpdate {
    expected: [Option<String>; 4],
    preference: String,
    escalate: bool,
    start: String,
    end: String,
}

pub(crate) async fn mobile_channel_policy(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut raw = Vec::new();
    for key in CHANNEL_POLICY_KEYS {
        match settings_repo::get_setting(&state.app_state.db, key).await {
            Ok(value) => raw.push(value),
            Err(error) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
            }
        }
    }
    Json(serde_json::json!({"raw":raw})).into_response()
}

pub(crate) async fn mobile_update_channel_policy(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ChannelPolicyUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let start = body.start.trim();
    let end = body.end.trim();
    let valid_time = |value: &str| {
        value.is_empty()
            || (value.len() == 5 && chrono::NaiveTime::parse_from_str(value, "%H:%M").is_ok())
    };
    if !matches!(body.preference.as_str(), "hybrid" | "whatsapp" | "voice")
        || !valid_time(start)
        || !valid_time(end)
        || start.is_empty() != end.is_empty()
    {
        return (
            StatusCode::BAD_REQUEST,
            "Choose a channel and enter both quiet hours in HH:MM format, or leave both empty.",
        )
            .into_response();
    }
    let values = [
        body.preference.as_str(),
        if body.escalate { "true" } else { "false" },
        start,
        end,
    ];
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    for ((key, expected), value) in CHANNEL_POLICY_KEYS
        .into_iter()
        .zip(body.expected)
        .zip(values)
    {
        let result = match expected {
            Some(expected) => sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(value)
            .bind(key)
            .bind(expected)
            .execute(&mut *tx)
            .await,
            None => {
                sqlx::query(
                    "INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING",
                )
                .bind(key)
                .bind(value)
                .execute(&mut *tx)
                .await
            }
        };
        match result {
            Ok(result) if result.rows_affected() == 1 => {}
            Ok(_) => {
                return (
                    StatusCode::CONFLICT,
                    "Channel policy changed. Refresh before saving.",
                )
                    .into_response()
            }
            Err(error) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
            }
        }
    }
    match tx.commit().await {
        Ok(()) => Json(serde_json::json!({"raw":values})).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_planner_defaults(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut values = Vec::new();
    for key in PLANNER_DEFAULT_KEYS {
        match settings_repo::get_setting(&state.app_state.db, key).await {
            Ok(value) => values.push(value),
            Err(error) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
            }
        }
    }
    Json(serde_json::json!({"provider": values[0], "model": values[1], "product": values[2]}))
        .into_response()
}

#[derive(Debug, Deserialize)]
pub(crate) struct PlannerDefaultsValues {
    provider: Option<String>,
    model: Option<String>,
    product: Option<String>,
}
#[derive(Debug, Deserialize)]
pub(crate) struct PlannerDefaultsUpdate {
    expected: PlannerDefaultsValues,
    provider: String,
    model: String,
    product: Option<String>,
}

pub(crate) async fn mobile_update_planner_defaults(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<PlannerDefaultsUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.provider.len() > 1024
        || body.model.len() > 1024
        || body.product.as_ref().is_some_and(|v| v.len() > 1024)
    {
        return (StatusCode::BAD_REQUEST, "Planner defaults are too long").into_response();
    }
    if let Some(product) = body
        .product
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if product_repo::get_product(&state.app_state.db, product)
            .await
            .is_err()
        {
            return (
                StatusCode::BAD_REQUEST,
                "Selected channel product does not exist",
            )
                .into_response();
        }
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let mut updates = vec![
        (
            PLANNER_DEFAULT_KEYS[0],
            body.expected.provider,
            body.provider.trim(),
        ),
        (
            PLANNER_DEFAULT_KEYS[1],
            body.expected.model,
            body.model.trim(),
        ),
    ];
    if let Some(product) = body.product.as_deref() {
        updates.push((
            PLANNER_DEFAULT_KEYS[2],
            body.expected.product.clone(),
            product.trim(),
        ));
    }
    for (key, expected, value) in updates {
        let result = match expected {
            Some(expected) => sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(value)
            .bind(key)
            .bind(expected)
            .execute(&mut *tx)
            .await,
            None => {
                sqlx::query(
                    "INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING",
                )
                .bind(key)
                .bind(value)
                .execute(&mut *tx)
                .await
            }
        };
        match result {
            Ok(result) if result.rows_affected() == 1 => {}
            Ok(_) => {
                return (
                    StatusCode::CONFLICT,
                    "Planner defaults changed. Refresh before saving.",
                )
                    .into_response()
            }
            Err(error) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
            }
        }
    }
    match tx.commit().await {
        Ok(()) => {
            let product = match body.product {
                Some(product) => Some(product.trim().to_owned()),
                None => body.expected.product,
            };
            Json(serde_json::json!({"provider":body.provider.trim(),"model":body.model.trim(),"product":product})).into_response()
        }
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_catalog_settings(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match settings_repo::get_setting(&state.app_state.db, HIDE_EXAMPLE_PRODUCTS_KEY).await {
        Ok(raw) => Json(serde_json::json!({"enabled":settings_repo::parse_bool_setting(raw.as_deref(), true),"raw":raw})).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct CatalogSettingsUpdate {
    expected_raw: Option<String>,
    enabled: bool,
}

pub(crate) async fn mobile_update_catalog_settings(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<CatalogSettingsUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let value = if body.enabled { "true" } else { "false" };
    let result = if let Some(expected) = body.expected_raw {
        sqlx::query(
            "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
        )
        .bind(value)
        .bind(HIDE_EXAMPLE_PRODUCTS_KEY)
        .bind(expected)
        .execute(&state.app_state.db)
        .await
    } else {
        sqlx::query("INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING")
            .bind(HIDE_EXAMPLE_PRODUCTS_KEY)
            .bind(value)
            .execute(&state.app_state.db)
            .await
    };
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"raw":value,"enabled":body.enabled})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Catalog setting changed. Refresh before saving.",
        )
            .into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_seed_example_products(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::product_service::initialize_example_catalog(&state.app_state.db).await {
        Ok(()) => Json(serde_json::json!({"ok":true})).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

const WORKFLOW_AUTOMATION_KEYS: [&str; 3] = [
    "workflow.auto_start_after_work_item_approval",
    "workflow.auto_approve_plan",
    "workflow.auto_approve_test_review",
];

pub(crate) async fn mobile_workflow_automation(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut entries = Vec::new();
    for key in WORKFLOW_AUTOMATION_KEYS {
        let raw = match settings_repo::get_setting(&state.app_state.db, key).await {
            Ok(value) => value,
            Err(error) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
            }
        };
        let enabled = settings_repo::parse_bool_setting(raw.as_deref(), true);
        entries.push(serde_json::json!({"key":key,"raw":raw,"enabled":enabled}));
    }
    Json(entries).into_response()
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileWorkflowAutomationUpdate {
    key: String,
    expected_raw: Option<String>,
    enabled: bool,
}

pub(crate) async fn mobile_update_workflow_automation(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileWorkflowAutomationUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if !WORKFLOW_AUTOMATION_KEYS.contains(&body.key.as_str()) {
        return (StatusCode::BAD_REQUEST, "Unsupported workflow setting").into_response();
    }
    let value = if body.enabled { "true" } else { "false" };
    let result = if let Some(expected) = body.expected_raw {
        sqlx::query(
            "UPDATE settings SET value=?, updated_at=datetime('now') WHERE key=? AND value=?",
        )
        .bind(value)
        .bind(&body.key)
        .bind(expected)
        .execute(&state.app_state.db)
        .await
    } else {
        sqlx::query("INSERT INTO settings (key,value) VALUES (?,?) ON CONFLICT(key) DO NOTHING")
            .bind(&body.key)
            .bind(value)
            .execute(&state.app_state.db)
            .await
    };
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"key":body.key,"raw":value,"enabled":body.enabled}))
                .into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Workflow setting changed. Refresh before saving.",
        )
            .into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_ci_read(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(kind): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let method = match kind.as_str() {
        "status" => "health",
        "targets" => "targets",
        "runs" => "runs",
        _ => return (StatusCode::NOT_FOUND, "Unknown CI view").into_response(),
    };
    match tokio::task::spawn_blocking(move || {
        crate::services::ci_transport::request(serde_json::json!({"method": method}))
    })
    .await
    {
        Ok(Ok(value)) => Json(value).into_response(),
        Ok(Err(error)) => (StatusCode::SERVICE_UNAVAILABLE, error).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "CI request failed").into_response(),
    }
}

#[derive(Deserialize)]
pub(crate) struct CiLogQuery {
    stage: String,
    offset: Option<u64>,
}

async fn ci_request(payload: serde_json::Value) -> axum::response::Response {
    match tokio::task::spawn_blocking(move || crate::services::ci_transport::request(payload)).await
    {
        Ok(Ok(value)) => Json(value).into_response(),
        Ok(Err(error)) => (StatusCode::SERVICE_UNAVAILABLE, error).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "CI request failed").into_response(),
    }
}

pub(crate) async fn mobile_ci_run(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if id <= 0 {
        return (StatusCode::BAD_REQUEST, "Invalid run ID").into_response();
    }
    ci_request(serde_json::json!({"method":"run","id":id})).await
}

pub(crate) async fn mobile_ci_log(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Query(query): Query<CiLogQuery>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if id <= 0 || query.stage.trim().is_empty() || query.stage.len() > 256 {
        return (StatusCode::BAD_REQUEST, "Invalid run ID or stage").into_response();
    }
    ci_request(serde_json::json!({"method":"logs","id":id,"stage":query.stage,"offset":query.offset.unwrap_or(0)})).await
}

pub(crate) async fn mobile_ci_run_action(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path((id, action)): Path<(i64, String)>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if id <= 0 {
        return (StatusCode::BAD_REQUEST, "Invalid run ID").into_response();
    }
    let payload = match action.as_str() {
        "cancel" => serde_json::json!({"method":"cancel","id":id}),
        "retry" => {
            serde_json::json!({"method":"retry","id":id,"key":format!("studio-retry-{id}-{}", uuid::Uuid::new_v4())})
        }
        _ => return (StatusCode::NOT_FOUND, "Unknown CI action").into_response(),
    };
    ci_request(payload).await
}

#[derive(Deserialize)]
pub(crate) struct CiFeedbackRequest {
    verdict: String,
    #[serde(default)]
    notes: String,
}

pub(crate) async fn mobile_ci_feedback_list(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if id <= 0 {
        return (StatusCode::BAD_REQUEST, "Invalid run ID").into_response();
    }
    match crate::services::ci_feedback::list_feedback(&state.app_state, id).await {
        Ok(value) => Json(value).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error).into_response(),
    }
}

pub(crate) async fn mobile_ci_feedback_create(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(body): Json<CiFeedbackRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::ci_feedback::record_verified_feedback(
        &state.app_state,
        id,
        body.verdict,
        body.notes,
    )
    .await
    {
        Ok(value) => Json(value).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error).into_response(),
    }
}

pub(crate) async fn mobile_ci_bindings(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::ci_targets::list_target_bindings(&state.app_state).await {
        Ok(value) => Json(value).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error).into_response(),
    }
}

pub(crate) async fn mobile_ci_revisions(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path((id, kind)): Path<(String, String)>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let action = match kind.as_str() {
        "branches" => "list_branches",
        "commits" => "list_commits",
        _ => return (StatusCode::NOT_FOUND, "Unknown revision type").into_response(),
    };
    match crate::mcp::dispatch_tool(
        &state.app_state,
        "aruvi_ci",
        serde_json::json!({"action":action,"arguments":{"repository_id":id}}),
    )
    .await
    {
        Ok(value) => Json(value["result"].clone()).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_ci_artifact_readiness(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if id <= 0 {
        return (StatusCode::BAD_REQUEST, "Invalid artifact ID").into_response();
    }
    ci_request(serde_json::json!({"method":"promotion_readiness","id":id})).await
}

#[derive(Deserialize)]
pub(crate) struct CiArtifactQuery {
    offset: Option<u64>,
}

pub(crate) async fn mobile_ci_artifact_data(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path((id, action)): Path<(i64, String)>,
    Query(query): Query<CiArtifactQuery>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if id <= 0 {
        return (StatusCode::BAD_REQUEST, "Invalid artifact ID").into_response();
    }
    let payload = match action.as_str() {
        "metadata" => serde_json::json!({"method":"artifact","id":id}),
        "chunk" => {
            serde_json::json!({"method":"artifact_chunk","id":id,"offset":query.offset.unwrap_or(0)})
        }
        "fast-chunk" => {
            serde_json::json!({"method":"artifact_chunk_base64","id":id,"offset":query.offset.unwrap_or(0)})
        }
        _ => return (StatusCode::NOT_FOUND, "Unknown artifact action").into_response(),
    };
    ci_request(payload).await
}

pub(crate) async fn mobile_ci_binding_action(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(action): Path<String>,
    Json(arguments): Json<serde_json::Value>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let action = match action.as_str() {
        "save" => "save_binding",
        "delete" => "delete_binding",
        "queue" => "queue_build",
        _ => return (StatusCode::NOT_FOUND, "Unknown CI action").into_response(),
    };
    match crate::mcp::dispatch_tool(
        &state.app_state,
        "aruvi_ci",
        serde_json::json!({"action":action,"arguments":arguments}),
    )
    .await
    {
        Ok(value) => Json(value["result"].clone()).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobilePlannerSessionRequest {
    provider_id: Option<String>,
    model_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobilePlannerDraftRequest {
    node_id: String,
    name: Option<String>,
    child_type: Option<String>,
    summary: Option<String>,
}

pub(crate) async fn mobile_edit_planner_draft(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path((session_id, action)): Path<(String, String)>,
    Json(body): Json<MobilePlannerDraftRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let (action, arguments) = match action.as_str() {
        "rename" => (
            "rename_planner_draft_node",
            serde_json::json!({"session_id":session_id,"node_id":body.node_id,"name":body.name}),
        ),
        "add" => (
            "add_planner_draft_child",
            serde_json::json!({"session_id":session_id,"parent_node_id":body.node_id,"name":body.name,"child_type":body.child_type,"summary":body.summary}),
        ),
        "delete" => (
            "delete_planner_draft_node",
            serde_json::json!({"session_id":session_id,"node_id":body.node_id}),
        ),
        _ => return (StatusCode::NOT_FOUND, "Unknown draft action").into_response(),
    };
    match crate::mcp::dispatch_tool(
        &state.app_state,
        "aruvi_planner",
        serde_json::json!({"action":action,"arguments":arguments}),
    )
    .await
    {
        Ok(value) => Json(value["result"].clone()).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct ModelCallListQuery {
    limit: Option<i64>,
    source_kind: Option<String>,
    before_created_at: Option<String>,
    before_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileCreateProductRequest {
    name: String,
    #[serde(default)]
    description: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileCreateProviderRequest {
    name: String,
    base_url: String,
    api_key: Option<String>,
    protocol: Option<String>,
    completion_profile: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileCreateModelRequest {
    provider_id: String,
    name: String,
    context_window: Option<i64>,
    capability_tags: Option<Vec<String>>,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileRegisterLocalModelRequest {
    provider_name: String,
    model_name: String,
    model_path: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileInstallLocalModelRequest {
    preset: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileRegisterRepositoryRequest {
    name: String,
    local_path: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileCreateWorkspaceRequest {
    product_id: String,
    product_area_id: Option<String>,
    work_item_id: Option<String>,
    expected: Option<crate::services::work_item_service::WorkspaceCreationBaseline>,
    parent_path: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileAttachRepositoryRequest {
    product_id: String,
    product_area_id: Option<String>,
    repository_id: String,
    #[serde(default)]
    is_default: bool,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileAgentBindingRequest {
    agent_id: String,
    model_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileAgentGroupBindingRequest {
    model_id: String,
    group: String,
    expected_agent_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileWorkflowTestConfig {
    #[serde(default)]
    argv: Vec<String>,
    product_id: Option<String>,
    mode: Option<String>,
    expected: Option<WorkflowTestSnapshot>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct WorkflowTestSnapshot {
    mode: String,
    argv: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileWorkflowTestQuery {
    product_id: Option<String>,
}

pub(crate) async fn mobile_get_workflow_test_config(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Query(query): Query<MobileWorkflowTestQuery>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let db = &state.app_state.db;
    if let Some(id) = query.product_id {
        if let Err(error) = product_repo::get_product(db, &id).await {
            return (StatusCode::BAD_REQUEST, error.to_string()).into_response();
        }
        return match crate::services::workflow_test_runner::resolve_command(db, &id).await {
            Ok((mode, argv)) => Json(serde_json::json!({"mode":mode,"argv":argv})).into_response(),
            Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        };
    }
    match settings_repo::get_setting(db, crate::services::workflow_test_runner::TEST_COMMAND_KEY)
        .await
    {
        Ok(Some(value)) if !value.trim().is_empty() => {
            match crate::services::workflow_test_runner::parse_command(&value) {
                Ok(argv) => Json(serde_json::json!({"argv":argv})).into_response(),
                Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
            }
        }
        Ok(_) => Json(serde_json::json!({"argv":[]})).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_set_workflow_test_config(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileWorkflowTestConfig>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let db = &state.app_state.db;
    if let Some(id) = body.product_id.as_deref() {
        if let Err(error) = product_repo::get_product(db, id).await {
            return (StatusCode::BAD_REQUEST, error.to_string()).into_response();
        }
        let expected = body
            .expected
            .as_ref()
            .map(|snapshot| (snapshot.mode.as_str(), snapshot.argv.as_slice()));
        return match crate::services::workflow_test_runner::set_product_command(
            db,
            id,
            body.mode.as_deref().unwrap_or(""),
            &body.argv,
            expected,
        )
        .await
        {
            Ok(Some((mode, argv))) => {
                Json(serde_json::json!({"mode":mode,"argv":argv})).into_response()
            }
            Ok(None) => (
                StatusCode::CONFLICT,
                "Test command changed; refresh the product settings and try again",
            )
                .into_response(),
            Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        };
    }
    let value = if body.argv.is_empty() {
        String::new()
    } else {
        let value = serde_json::to_string(&body.argv).unwrap_or_default();
        if let Err(error) = crate::services::workflow_test_runner::parse_command(&value) {
            return (StatusCode::BAD_REQUEST, error.to_string()).into_response();
        }
        value
    };
    match settings_repo::set_setting(
        db,
        crate::services::workflow_test_runner::TEST_COMMAND_KEY,
        &value,
    )
    .await
    {
        Ok(()) => Json(serde_json::json!({"argv": body.argv})).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

async fn agent_action(
    state: &WebhookState,
    action: &str,
    arguments: serde_json::Value,
) -> axum::response::Response {
    match crate::mcp::dispatch_tool(
        &state.app_state,
        "aruvi_agents",
        serde_json::json!({"action": action, "arguments": arguments}),
    )
    .await
    {
        Ok(result) => Json(result["result"].clone()).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_list_agents(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    agent_action(&state, "list_agent_definitions", serde_json::json!({})).await
}

pub(crate) async fn mobile_list_agent_bindings(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    agent_action(&state, "list_agent_model_bindings", serde_json::json!({})).await
}

pub(crate) async fn mobile_inspect_agent_model(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(agent_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    agent_action(
        &state,
        "inspect_agent_model",
        serde_json::json!({"agent_id": agent_id}),
    )
    .await
}

pub(crate) async fn mobile_set_agent_binding(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileAgentBindingRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.agent_id.trim().is_empty() || body.model_id.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "Agent and model are required").into_response();
    }
    agent_action(
        &state,
        "set_primary_agent_model_binding",
        serde_json::json!({"agent_id": body.agent_id.trim(), "model_id": body.model_id.trim()}),
    )
    .await
}

pub(crate) async fn mobile_set_agent_group_binding(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileAgentGroupBindingRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.model_id.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "Model is required").into_response();
    }
    agent_action(&state, "set_agent_group_model_binding", serde_json::json!({
        "model_id": body.model_id.trim(), "group": body.group, "expected_agent_ids": body.expected_agent_ids
    })).await
}

#[derive(Debug, Deserialize, serde::Serialize, PartialEq)]
pub(crate) struct AgentFields {
    name: String,
    role: String,
    description: String,
    prompt_template_ref: String,
    allowed_tools: Vec<String>,
    skill_tags: Vec<String>,
    boundaries: serde_json::Value,
    enabled: bool,
    employment_status: String,
}

impl AgentFields {
    fn validate(&self) -> Result<(), &'static str> {
        if self.name.trim().is_empty() || self.role.trim().is_empty() {
            return Err("Agent name and role are required");
        }
        if !matches!(
            self.employment_status.as_str(),
            "active" | "inactive" | "terminated"
        ) {
            return Err("Invalid employment status");
        }
        if !self.boundaries.is_object()
            || serde_json::from_value::<
                crate::services::agent_execution_limits::AgentExecutionBoundaries,
            >(self.boundaries.clone())
            .is_err()
        {
            return Err("Boundaries must be a JSON object with valid execution settings");
        }
        Ok(())
    }
    fn matches(&self, agent: &crate::domain::agent::AgentDefinition) -> bool {
        self.name == agent.name
            && self.role == agent.role
            && self.description == agent.description
            && self.prompt_template_ref == agent.prompt_template_ref
            && self.allowed_tools == agent.allowed_tools
            && self.skill_tags == agent.skill_tags
            && self.boundaries == agent.boundaries
            && self.enabled == agent.enabled
            && self.employment_status == agent.employment_status
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct AgentEditRequest {
    id: String,
    expected: AgentFields,
    fields: AgentFields,
}
#[derive(Debug, Deserialize)]
pub(crate) struct AgentDeleteRequest {
    id: String,
    expected: AgentFields,
}

pub(crate) async fn mobile_create_agent(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(mut body): Json<AgentFields>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if let Err(error) = body.validate() {
        return (StatusCode::BAD_REQUEST, error).into_response();
    }
    body.name = body.name.trim().to_string();
    body.role = body.role.trim().to_string();
    agent_action(
        &state,
        "create_agent_definition",
        serde_json::to_value(body).expect("agent fields serialize"),
    )
    .await
}

async fn lock_and_read_agent(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    id: &str,
) -> Result<Option<crate::domain::agent::AgentDefinition>, sqlx::Error> {
    let result = sqlx::query("UPDATE agent_definitions SET id=id WHERE id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    if result.rows_affected() == 0 {
        return Ok(None);
    }
    sqlx::query("SELECT id,name,role,description,prompt_template_ref,allowed_tools,skill_tags,boundaries,enabled,employment_status,created_at,updated_at FROM agent_definitions WHERE id=?")
        .bind(id).map(crate::persistence::agent_definition_repo::row_to_agent_definition).fetch_optional(&mut **tx).await
}

pub(crate) async fn mobile_update_agent(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<AgentEditRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if let Err(error) = body.fields.validate() {
        return (StatusCode::BAD_REQUEST, error).into_response();
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let current = match lock_and_read_agent(&mut tx, &body.id).await {
        Ok(current) => current,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    if !current
        .as_ref()
        .is_some_and(|agent| body.expected.matches(agent))
    {
        return (
            StatusCode::CONFLICT,
            "Agent changed or was removed. Refresh before saving.",
        )
            .into_response();
    }
    let tools = serde_json::to_string(&body.fields.allowed_tools).expect("tools serialize");
    let tags = serde_json::to_string(&body.fields.skill_tags).expect("tags serialize");
    let boundaries = serde_json::to_string(&body.fields.boundaries).expect("boundaries serialize");
    let result = sqlx::query("UPDATE agent_definitions SET name=?,role=?,description=?,prompt_template_ref=?,allowed_tools=?,skill_tags=?,boundaries=?,enabled=?,employment_status=?,updated_at=datetime('now') WHERE id=?")
        .bind(body.fields.name.trim()).bind(body.fields.role.trim()).bind(&body.fields.description).bind(&body.fields.prompt_template_ref)
        .bind(tools).bind(tags).bind(boundaries).bind(body.fields.enabled).bind(&body.fields.employment_status).bind(&body.id).execute(&mut *tx).await;
    if let Err(error) = result {
        return (StatusCode::BAD_REQUEST, error.to_string()).into_response();
    }
    if let Err(error) = tx.commit().await {
        return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
    }
    match crate::persistence::agent_repo::get_agent_definition(&state.app_state.db, &body.id).await
    {
        Ok(agent) => Json(agent).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_delete_agent(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<AgentDeleteRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let current = match lock_and_read_agent(&mut tx, &body.id).await {
        Ok(current) => current,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    if !current
        .as_ref()
        .is_some_and(|agent| body.expected.matches(agent))
    {
        return (
            StatusCode::CONFLICT,
            "Agent changed or was removed. Refresh before deleting.",
        )
            .into_response();
    }
    if let Err(error) = sqlx::query("DELETE FROM agent_definitions WHERE id=?")
        .bind(&body.id)
        .execute(&mut *tx)
        .await
    {
        if error
            .as_database_error()
            .is_some_and(|error| error.is_foreign_key_violation())
        {
            return (StatusCode::CONFLICT, "Agent has execution history and cannot be deleted. Disable it or mark it inactive instead.").into_response();
        }
        return (StatusCode::BAD_REQUEST, error.to_string()).into_response();
    }
    match tx.commit().await {
        Ok(()) => Json(serde_json::json!({"deleted":true})).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct TeamFields {
    name: String,
    department: String,
    description: String,
    enabled: bool,
    max_concurrent_workflows: i32,
}

impl TeamFields {
    fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name.len() <= 200
            && self.department.len() <= 200
            && self.description.len() <= 10000
            && self.max_concurrent_workflows >= 1
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct TeamEditRequest {
    id: String,
    expected: TeamFields,
    fields: TeamFields,
}
#[derive(Debug, Deserialize)]
pub(crate) struct TeamDeleteRequest {
    id: String,
    expected: TeamFields,
}
#[derive(Debug, Deserialize)]
pub(crate) struct TeamMemberRequest {
    team_id: String,
    agent_id: String,
    title: String,
    is_lead: bool,
}
#[derive(Debug, Deserialize)]
pub(crate) struct TeamMemberDeleteRequest {
    id: String,
    team_id: String,
    agent_id: String,
}

pub(crate) async fn mobile_list_teams(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    agent_action(&state, "list_agent_teams", serde_json::json!({})).await
}

pub(crate) async fn mobile_create_team(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<TeamFields>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if !body.valid() {
        return (
            StatusCode::BAD_REQUEST,
            "Team name and a positive capacity are required",
        )
            .into_response();
    }
    agent_action(&state, "create_agent_team", serde_json::json!({"name": body.name.trim(), "department":body.department, "description":body.description, "enabled":body.enabled, "max_concurrent_workflows":body.max_concurrent_workflows})).await
}

pub(crate) async fn mobile_update_team(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<TeamEditRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if !body.fields.valid() {
        return (
            StatusCode::BAD_REQUEST,
            "Team name and a positive capacity are required",
        )
            .into_response();
    }
    let result = sqlx::query("UPDATE agent_teams SET name=?,department=?,description=?,enabled=?,max_concurrent_workflows=?,updated_at=datetime('now') WHERE id=? AND name=? AND department=? AND description=? AND enabled=? AND max_concurrent_workflows=?")
        .bind(body.fields.name.trim()).bind(&body.fields.department).bind(&body.fields.description).bind(body.fields.enabled).bind(body.fields.max_concurrent_workflows)
        .bind(&body.id).bind(&body.expected.name).bind(&body.expected.department).bind(&body.expected.description).bind(body.expected.enabled).bind(body.expected.max_concurrent_workflows)
        .execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            match crate::persistence::agent_repo::get_agent_team(&state.app_state.db, &body.id)
                .await
            {
                Ok(team) => Json(team).into_response(),
                Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
            }
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Team changed or was removed. Refresh before saving.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_delete_team(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<TeamDeleteRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let result = sqlx::query("DELETE FROM agent_teams WHERE id=? AND name=? AND department=? AND description=? AND enabled=? AND max_concurrent_workflows=?")
        .bind(&body.id).bind(&body.expected.name).bind(&body.expected.department).bind(&body.expected.description).bind(body.expected.enabled).bind(body.expected.max_concurrent_workflows)
        .execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"deleted":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Team changed or was removed. Refresh before deleting.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_list_team_members(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    agent_action(&state, "list_team_memberships", serde_json::json!({})).await
}

pub(crate) async fn mobile_add_team_member(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<TeamMemberRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.team_id.trim().is_empty() || body.agent_id.trim().is_empty() || body.title.len() > 200 {
        return (
            StatusCode::BAD_REQUEST,
            "Team, agent and a valid title are required",
        )
            .into_response();
    }
    agent_action(&state, "add_team_member", serde_json::json!({"team_id":body.team_id,"agent_id":body.agent_id,"title":body.title,"is_lead":body.is_lead})).await
}

pub(crate) async fn mobile_remove_team_member(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<TeamMemberDeleteRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match sqlx::query("DELETE FROM agent_team_memberships WHERE id=? AND team_id=? AND agent_id=?")
        .bind(&body.id)
        .bind(&body.team_id)
        .bind(&body.agent_id)
        .execute(&state.app_state.db)
        .await
    {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"deleted":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Membership changed or was removed. Refresh the roster.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, serde::Serialize, sqlx::FromRow)]
struct TeamAssignmentView {
    id: String,
    team_id: String,
    scope_type: String,
    scope_id: String,
    created_at: String,
    scope_name: Option<String>,
    product_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct TeamAssignmentRequest {
    team_id: String,
    product_id: String,
    scope_type: String,
    scope_id: String,
}
#[derive(Debug, Deserialize)]
pub(crate) struct TeamAssignmentDeleteRequest {
    id: String,
    team_id: String,
    scope_type: String,
    scope_id: String,
}

pub(crate) async fn mobile_list_team_assignments(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let result = sqlx::query_as::<_, TeamAssignmentView>(
        "SELECT ta.id,ta.team_id,ta.scope_type,ta.scope_id,ta.created_at, COALESCE(p.name,pa.name,c.name) AS scope_name, COALESCE(p.name,ap.name,cp.name) AS product_name FROM team_assignments ta LEFT JOIN products p ON ta.scope_type='product' AND p.id=ta.scope_id LEFT JOIN product_areas pa ON ta.scope_type='product_area' AND pa.id=ta.scope_id LEFT JOIN products ap ON ap.id=pa.product_id LEFT JOIN capabilities c ON ta.scope_type='capability' AND c.id=ta.scope_id LEFT JOIN product_areas ca ON ca.id=c.product_area_id LEFT JOIN products cp ON cp.id=ca.product_id ORDER BY ta.created_at,ta.rowid"
    ).fetch_all(&state.app_state.db).await;
    match result {
        Ok(assignments) => Json(assignments).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_add_team_assignment(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<TeamAssignmentRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let scope_check = match body.scope_type.as_str() {
        "product" => "SELECT 1 FROM products WHERE id=? AND id=?",
        "product_area" => "SELECT 1 FROM product_areas WHERE id=? AND product_id=?",
        "capability" => "SELECT 1 FROM capabilities c JOIN product_areas a ON a.id=c.product_area_id WHERE c.id=? AND a.product_id=?",
        _ => return (StatusCode::BAD_REQUEST, "Unsupported assignment scope").into_response(),
    };
    // The existence test and insert are a single statement, so a concurrent hierarchy deletion
    // cannot leave an assignment pointing at an already removed scope.
    let sql = format!("INSERT INTO team_assignments (id,team_id,scope_type,scope_id) SELECT ?,?,?,? WHERE EXISTS ({scope_check}) AND EXISTS (SELECT 1 FROM agent_teams WHERE id=?)");
    let id = uuid::Uuid::new_v4().to_string();
    match sqlx::query(&sql)
        .bind(&id)
        .bind(&body.team_id)
        .bind(&body.scope_type)
        .bind(&body.scope_id)
        .bind(&body.scope_id)
        .bind(&body.product_id)
        .bind(&body.team_id)
        .execute(&state.app_state.db)
        .await
    {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"id":id})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Team or scope changed or was removed. Refresh and select it again.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_remove_team_assignment(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<TeamAssignmentDeleteRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match sqlx::query(
        "DELETE FROM team_assignments WHERE id=? AND team_id=? AND scope_type=? AND scope_id=?",
    )
    .bind(&body.id)
    .bind(&body.team_id)
    .bind(&body.scope_type)
    .bind(&body.scope_id)
    .execute(&state.app_state.db)
    .await
    {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"deleted":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Assignment changed or was removed. Refresh before removing it.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct SkillFields {
    name: String,
    category: String,
    description: String,
    instructions: String,
    enabled: bool,
}
#[derive(Debug, Deserialize)]
pub(crate) struct SkillEditRequest {
    id: String,
    expected: SkillFields,
    fields: SkillFields,
}
#[derive(Debug, Deserialize)]
pub(crate) struct SkillDeleteRequest {
    id: String,
    expected: SkillFields,
}
#[derive(Debug, Deserialize)]
pub(crate) struct SkillLinkRequest {
    skill_id: String,
    target_type: String,
    target_id: String,
    proficiency: Option<String>,
}
#[derive(Debug, Deserialize)]
pub(crate) struct SkillUnlinkRequest {
    id: String,
    skill_id: String,
    target_type: String,
    target_id: String,
}

pub(crate) async fn mobile_list_skills(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    agent_action(&state, "list_skills", serde_json::json!({})).await
}

pub(crate) async fn mobile_create_skill(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<SkillFields>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.name.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "Skill name is required").into_response();
    }
    agent_action(&state, "create_skill", serde_json::json!({"name":body.name.trim(),"category":body.category,"description":body.description,"instructions":body.instructions,"enabled":body.enabled})).await
}

pub(crate) async fn mobile_update_skill(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<SkillEditRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.fields.name.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "Skill name is required").into_response();
    }
    let result = sqlx::query("UPDATE skills SET name=?,category=?,description=?,instructions=?,enabled=?,updated_at=datetime('now') WHERE id=? AND name=? AND category=? AND description=? AND instructions=? AND enabled=?")
        .bind(body.fields.name.trim()).bind(&body.fields.category).bind(&body.fields.description).bind(&body.fields.instructions).bind(body.fields.enabled)
        .bind(&body.id).bind(&body.expected.name).bind(&body.expected.category).bind(&body.expected.description).bind(&body.expected.instructions).bind(body.expected.enabled)
        .execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            match crate::persistence::agent_skill_repo::get_skill(&state.app_state.db, &body.id)
                .await
            {
                Ok(skill) => Json(skill).into_response(),
                Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
            }
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Skill changed or was removed. Refresh before saving.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_delete_skill(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<SkillDeleteRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let result = sqlx::query("DELETE FROM skills WHERE id=? AND name=? AND category=? AND description=? AND instructions=? AND enabled=?")
        .bind(&body.id).bind(&body.expected.name).bind(&body.expected.category).bind(&body.expected.description).bind(&body.expected.instructions).bind(body.expected.enabled)
        .execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"deleted":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Skill changed or was removed. Refresh before deleting.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_list_skill_links(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let (agents, teams) = tokio::join!(
        crate::persistence::agent_repo::list_agent_skill_links(&state.app_state.db),
        crate::persistence::agent_repo::list_team_skill_links(&state.app_state.db)
    );
    match (agents, teams) {
        (Ok(agents), Ok(teams)) => {
            Json(serde_json::json!({"agents":agents,"teams":teams})).into_response()
        }
        _ => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Unable to load skill links",
        )
            .into_response(),
    }
}

pub(crate) async fn mobile_add_skill_link(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<SkillLinkRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let id = uuid::Uuid::new_v4().to_string();
    let result = match body.target_type.as_str() {
        "agent" => {
            let proficiency = body.proficiency.as_deref().unwrap_or("working");
            if !matches!(proficiency, "learning" | "working" | "expert") {
                return (StatusCode::BAD_REQUEST, "Invalid proficiency").into_response();
            }
            sqlx::query(
                "INSERT INTO agent_skill_links (id,agent_id,skill_id,proficiency) VALUES (?,?,?,?)",
            )
            .bind(&id)
            .bind(&body.target_id)
            .bind(&body.skill_id)
            .bind(proficiency)
            .execute(&state.app_state.db)
            .await
        }
        "team" => {
            sqlx::query("INSERT INTO team_skill_links (id,team_id,skill_id) VALUES (?,?,?)")
                .bind(&id)
                .bind(&body.target_id)
                .bind(&body.skill_id)
                .execute(&state.app_state.db)
                .await
        }
        _ => return (StatusCode::BAD_REQUEST, "Invalid link target type").into_response(),
    };
    match result {
        Ok(_) => Json(serde_json::json!({"id":id})).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_remove_skill_link(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<SkillUnlinkRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let sql = match body.target_type.as_str() {
        "agent" => "DELETE FROM agent_skill_links WHERE id=? AND skill_id=? AND agent_id=?",
        "team" => "DELETE FROM team_skill_links WHERE id=? AND skill_id=? AND team_id=?",
        _ => return (StatusCode::BAD_REQUEST, "Invalid link target type").into_response(),
    };
    match sqlx::query(sql)
        .bind(&body.id)
        .bind(&body.skill_id)
        .bind(&body.target_id)
        .execute(&state.app_state.db)
        .await
    {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"deleted":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Skill link changed or was removed. Refresh before removing it.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct RoutingFields {
    primary_roles: Vec<String>,
    fallback_roles: Vec<String>,
    coordinator_required: bool,
}
#[derive(Debug, Deserialize)]
pub(crate) struct RoutingSnapshot {
    id: String,
    primary_roles: Vec<String>,
    fallback_roles: Vec<String>,
    coordinator_required: bool,
}
#[derive(Debug, Deserialize)]
pub(crate) struct RoutingSaveRequest {
    stage_name: String,
    expected: Option<RoutingSnapshot>,
    fields: RoutingFields,
}
#[derive(Debug, Deserialize)]
pub(crate) struct RoutingDeleteRequest {
    stage_name: String,
    expected: RoutingSnapshot,
}

fn supported_routing_stage(stage: &str) -> bool {
    matches!(
        stage,
        "requirement_analysis"
            | "planning"
            | "coding"
            | "unit_test_generation"
            | "integration_test_generation"
            | "ui_test_planning"
            | "qa_validation"
            | "security_review"
            | "performance_review"
            | "push_preparation"
            | "git_push"
    )
}

impl RoutingSnapshot {
    fn matches(&self, policy: &crate::domain::agent::WorkflowStagePolicy) -> bool {
        self.id == policy.id
            && self.primary_roles == policy.primary_roles
            && self.fallback_roles == policy.fallback_roles
            && self.coordinator_required == policy.coordinator_required
    }
}

async fn lock_and_read_policy(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    stage: &str,
) -> Result<Option<crate::domain::agent::WorkflowStagePolicy>, sqlx::Error> {
    sqlx::query("UPDATE workflow_stage_policies SET stage_name=stage_name WHERE stage_name=?")
        .bind(stage)
        .execute(&mut **tx)
        .await?;
    sqlx::query("SELECT id,stage_name,primary_roles,fallback_roles,coordinator_required,created_at,updated_at FROM workflow_stage_policies WHERE stage_name=?")
        .bind(stage).try_map(crate::persistence::agent_repo::row_to_workflow_stage_policy).fetch_optional(&mut **tx).await
}

pub(crate) async fn mobile_list_routing_policies(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    agent_action(
        &state,
        "list_workflow_stage_policies",
        serde_json::json!({}),
    )
    .await
}

pub(crate) async fn mobile_save_routing_policy(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<RoutingSaveRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if !supported_routing_stage(&body.stage_name) {
        return (StatusCode::BAD_REQUEST, "Unsupported workflow stage").into_response();
    }
    if body
        .fields
        .primary_roles
        .iter()
        .chain(body.fields.fallback_roles.iter())
        .any(|role| role.trim().is_empty())
    {
        return (StatusCode::BAD_REQUEST, "Role names cannot be blank").into_response();
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let current = match lock_and_read_policy(&mut tx, &body.stage_name).await {
        Ok(current) => current,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let matches = match (&body.expected, &current) {
        (None, None) => true,
        (Some(expected), Some(current)) => expected.matches(current),
        _ => false,
    };
    if !matches {
        return (
            StatusCode::CONFLICT,
            "Routing policy changed. Refresh before saving.",
        )
            .into_response();
    }
    let primary: Vec<&str> = body
        .fields
        .primary_roles
        .iter()
        .map(|role| role.trim())
        .collect();
    let fallback: Vec<&str> = body
        .fields
        .fallback_roles
        .iter()
        .map(|role| role.trim())
        .collect();
    let primary = serde_json::to_string(&primary).expect("roles serialize");
    let fallback = serde_json::to_string(&fallback).expect("roles serialize");
    let result = match current {
        Some(policy) => sqlx::query("UPDATE workflow_stage_policies SET primary_roles=?,fallback_roles=?,coordinator_required=?,updated_at=datetime('now') WHERE id=?")
            .bind(primary).bind(fallback).bind(body.fields.coordinator_required).bind(policy.id).execute(&mut *tx).await,
        None => sqlx::query("INSERT INTO workflow_stage_policies (id,stage_name,primary_roles,fallback_roles,coordinator_required) VALUES (?,?,?,?,?)")
            .bind(uuid::Uuid::new_v4().to_string()).bind(&body.stage_name).bind(primary).bind(fallback).bind(body.fields.coordinator_required).execute(&mut *tx).await,
    };
    if let Err(error) = result {
        return (StatusCode::BAD_REQUEST, error.to_string()).into_response();
    }
    if let Err(error) = tx.commit().await {
        return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
    }
    match crate::persistence::agent_repo::get_workflow_stage_policy(
        &state.app_state.db,
        &body.stage_name,
    )
    .await
    {
        Ok(Some(policy)) => Json(policy).into_response(),
        _ => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Unable to load saved policy",
        )
            .into_response(),
    }
}

pub(crate) async fn mobile_delete_routing_policy(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<RoutingDeleteRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if !supported_routing_stage(&body.stage_name) {
        return (StatusCode::BAD_REQUEST, "Unsupported workflow stage").into_response();
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let current = match lock_and_read_policy(&mut tx, &body.stage_name).await {
        Ok(current) => current,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    if !current
        .as_ref()
        .is_some_and(|policy| body.expected.matches(policy))
    {
        return (
            StatusCode::CONFLICT,
            "Routing policy changed. Refresh before resetting.",
        )
            .into_response();
    }
    if let Err(error) = sqlx::query("DELETE FROM workflow_stage_policies WHERE stage_name=?")
        .bind(&body.stage_name)
        .execute(&mut *tx)
        .await
    {
        return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
    }
    match tx.commit().await {
        Ok(()) => Json(serde_json::json!({"deleted":true})).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileRepositoryInspectRequest {
    action: String,
    repository_id: String,
    relative_path: Option<String>,
    patch: Option<String>,
    base_sha256: Option<String>,
    expected_exists: Option<bool>,
    patches: Option<Vec<crate::services::repo_file_service::ReviewedRepositoryPatch>>,
    open_paths: Option<Vec<String>>,
    expected_root: Option<String>,
}

pub(crate) async fn mobile_inspect_repository(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileRepositoryInspectRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    // Bind reviewed writes to the workspace selected by the browser. Holding a
    // SQLite write lock prevents cooperating processes from changing that path
    // between the comparison and the filesystem write.
    if body.action == "apply_reviewed_repository_patch" && body.expected_root.is_some() {
        let mut tx = match state.app_state.db.begin_with("BEGIN IMMEDIATE").await {
            Ok(tx) => tx,
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Unable to lock workspace",
                )
                    .into_response()
            }
        };
        let root: Option<String> =
            match sqlx::query_scalar("SELECT local_path FROM repositories WHERE id=?")
                .bind(&body.repository_id)
                .fetch_optional(&mut *tx)
                .await
            {
                Ok(root) => root,
                Err(_) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Unable to read workspace",
                    )
                        .into_response()
                }
            };
        if root.as_deref() != body.expected_root.as_deref() {
            return (
                StatusCode::CONFLICT,
                "Workspace path changed. Reopen the workspace before applying changes.",
            )
                .into_response();
        }
        let (Some(root), Some(path), Some(patch), Some(sha), Some(exists)) = (
            root,
            body.relative_path.as_deref(),
            body.patch.as_deref(),
            body.base_sha256.as_deref(),
            body.expected_exists,
        ) else {
            return (
                StatusCode::BAD_REQUEST,
                "Reviewed patch fields are required",
            )
                .into_response();
        };
        let result = crate::services::repo_service::apply_reviewed_repository_patch(
            &root, path, patch, sha, exists,
        );
        return match result {
            Ok(sha) => match tx.commit().await {
                Ok(()) => Json(serde_json::json!({"sha256":sha})).into_response(),
                Err(_) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Unable to release workspace lock",
                )
                    .into_response(),
            },
            Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        };
    }
    if let Some(expected) = body.expected_root.as_deref() {
        match repository_repo::get_repository(&state.app_state.db, &body.repository_id).await {
            Ok(repository) if repository.local_path == expected => {}
            Ok(_) => {
                return (
                    StatusCode::CONFLICT,
                    "Workspace path changed. Reopen the workspace.",
                )
                    .into_response()
            }
            Err(_) => return (StatusCode::NOT_FOUND, "Workspace not found").into_response(),
        }
    }
    if body.action == "matching_repository_files" {
        let repository =
            match repository_repo::get_repository(&state.app_state.db, &body.repository_id).await {
                Ok(repository) => repository,
                Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
            };
        let Some(path) = body.relative_path.as_deref() else {
            return (StatusCode::BAD_REQUEST, "Relative path is required").into_response();
        };
        let paths = body.open_paths.unwrap_or_default();
        return match crate::services::repo_file_service::matching_repository_files(
            &repository.local_path,
            path,
            &repository.local_path,
            &paths,
        ) {
            Ok(matches) => Json(matches).into_response(),
            Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        };
    }
    if !matches!(
        body.action.as_str(),
        "list_repository_tree"
            | "read_repository_file"
            | "read_repository_binary"
            | "get_git_status"
            | "get_git_diff"
            | "preview_repository_patch"
            | "apply_reviewed_repository_patch"
            | "apply_reviewed_repository_patches"
    ) {
        return (
            StatusCode::BAD_REQUEST,
            "Unsupported repository inspection action",
        )
            .into_response();
    }
    let is_read = body.action == "read_repository_file";
    let arguments = serde_json::json!({"repository_id":body.repository_id, "relative_path":body.relative_path, "patch":body.patch, "patches":body.patches, "base_sha256":body.base_sha256, "expected_exists":body.expected_exists, "expected_root":body.expected_root, "max_depth":8});
    match crate::mcp::dispatch_tool(
        &state.app_state,
        "aruvi_repositories",
        serde_json::json!({"action":body.action,"arguments":arguments}),
    )
    .await
    {
        Ok(value) => {
            let mut result = value["result"].clone();
            if is_read {
                use sha2::{Digest, Sha256};
                let hash = result
                    .get("content")
                    .and_then(serde_json::Value::as_str)
                    .map(|content| format!("{:x}", Sha256::digest(content.as_bytes())));
                if let (Some(hash), Some(fields)) = (hash, result.as_object_mut()) {
                    fields.insert("sha256".into(), hash.into());
                }
            }
            Json(result).into_response()
        }
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileRepositorySaveRequest {
    repository_id: String,
    relative_path: String,
    expected_content: String,
    content: String,
    expected_root: Option<String>,
}

pub(crate) async fn mobile_save_repository_file(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileRepositorySaveRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.expected_content.len() > 2 * 1024 * 1024 || body.content.len() > 2 * 1024 * 1024 {
        return (
            StatusCode::BAD_REQUEST,
            "File content exceeds the 2 MiB limit",
        )
            .into_response();
    }
    static SAVE_LOCK: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
    let _guard = SAVE_LOCK
        .get_or_init(|| tokio::sync::Mutex::new(()))
        .lock()
        .await;
    let mut tx = match state.app_state.db.begin_with("BEGIN IMMEDIATE").await {
        Ok(tx) => tx,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Unable to lock workspace",
            )
                .into_response()
        }
    };
    let root: Option<String> =
        match sqlx::query_scalar("SELECT local_path FROM repositories WHERE id=?")
            .bind(&body.repository_id)
            .fetch_optional(&mut *tx)
            .await
        {
            Ok(root) => root,
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Unable to read workspace",
                )
                    .into_response()
            }
        };
    let Some(root) = root else {
        return (StatusCode::NOT_FOUND, "Workspace not found").into_response();
    };
    if body
        .expected_root
        .as_deref()
        .is_some_and(|expected| expected != root)
    {
        return (
            StatusCode::CONFLICT,
            "Workspace path changed. Reopen the workspace before saving.",
        )
            .into_response();
    }
    let current =
        match crate::services::repo_service::read_repository_file(&root, &body.relative_path) {
            Ok(content) => content,
            Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        };
    if current != body.expected_content {
        return (
            StatusCode::CONFLICT,
            "File changed since it was opened. Copy or discard your edits, then reopen the file.",
        )
            .into_response();
    }
    match crate::services::repo_service::write_repository_file(
        &root,
        &body.relative_path,
        &body.content,
    ) {
        Ok(()) => {
            use sha2::{Digest, Sha256};
            match tx.commit().await {
            Ok(()) => Json(serde_json::json!({"ok":true,"sha256":format!("{:x}", Sha256::digest(body.content.as_bytes()))})).into_response(),
            Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Unable to release workspace lock").into_response(),
        }
        }
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_list_repositories(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match repository_repo::list_repositories(&state.app_state.db).await {
        Ok(repositories) => Json(repositories).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_register_repository(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileRegisterRepositoryRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let path = std::path::Path::new(body.local_path.trim());
    if body.name.trim().is_empty() || !path.is_absolute() {
        return (
            StatusCode::BAD_REQUEST,
            "A name and absolute path to an accessible Git repository are required",
        )
            .into_response();
    }
    let branch = match git2::Repository::open(path) {
        Ok(repository) if !repository.is_bare() => repository
            .head()
            .ok()
            .filter(|head| head.is_branch())
            .and_then(|head| head.shorthand().ok().map(str::to_owned))
            .unwrap_or_else(|| "main".into()),
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                "A name and absolute path to an accessible Git working repository are required",
            )
                .into_response()
        }
    };
    match crate::services::workspace_registry::register_repository_for_state(
        &state.app_state,
        body.name.trim().to_string(),
        body.local_path.trim().to_string(),
        String::new(),
        branch,
    )
    .await
    {
        Ok(repository) => (StatusCode::CREATED, Json(repository)).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileWorkspaceFields {
    name: String,
    local_path: String,
    remote_url: String,
    default_branch: String,
}
#[derive(Debug, Deserialize)]
pub(crate) struct MobileWorkspaceEdit {
    expected: crate::domain::repository::Repository,
    fields: MobileWorkspaceFields,
}

pub(crate) async fn mobile_update_repository(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<MobileWorkspaceEdit>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let fields = body.fields;
    if fields.local_path.trim() != body.expected.local_path {
        let path = std::path::Path::new(fields.local_path.trim());
        if !path.is_absolute()
            || !matches!(git2::Repository::open(path), Ok(repository) if !repository.is_bare())
        {
            return (
                StatusCode::BAD_REQUEST,
                "A changed path must be an accessible Git working repository on the server",
            )
                .into_response();
        }
    }
    match crate::services::workspace_registry::update_repository_for_state(
        &state.app_state,
        id,
        fields.name,
        fields.local_path,
        fields.remote_url,
        fields.default_branch,
        Some(body.expected),
    )
    .await
    {
        Ok(Some(repository)) => Json(repository).into_response(),
        Ok(None) => (
            StatusCode::CONFLICT,
            "Workspace changed or was removed. Refresh before saving.",
        )
            .into_response(),
        Err(crate::error::AppError::Validation(message)) => {
            (StatusCode::BAD_REQUEST, message).into_response()
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Unable to update workspace",
        )
            .into_response(),
    }
}

pub(crate) async fn mobile_create_workspace(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileCreateWorkspaceRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let parent = body.parent_path.trim();
    if !std::path::Path::new(parent).is_absolute() {
        return (
            StatusCode::BAD_REQUEST,
            "An absolute parent directory on the server is required",
        )
            .into_response();
    }
    if body.work_item_id.is_some() != body.expected.is_some() {
        return (
            StatusCode::BAD_REQUEST,
            "Work item and its expected workspace snapshot are required together",
        )
            .into_response();
    }
    if let Some(expected) = body.expected.as_ref() {
        if expected.product_id.as_deref() != Some(body.product_id.as_str())
            || expected.product_area_id != body.product_area_id
        {
            return (
                StatusCode::BAD_REQUEST,
                "Requested scope must match the work item snapshot",
            )
                .into_response();
        }
    }
    match crate::services::workspace_provision::create_local_workspace_for_scope(
        &state.app_state,
        Some(body.product_id),
        body.product_area_id,
        body.work_item_id,
        Some(parent.to_string()),
        body.expected,
    )
    .await
    {
        Ok(workspace) => (StatusCode::CREATED, Json(workspace)).into_response(),
        Err(crate::error::AppError::Validation(message))
            if message.contains("changed;") || message.contains("active workflow") =>
        {
            (StatusCode::CONFLICT, message).into_response()
        }
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_list_repository_attachments(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match repository_repo::list_all_repository_attachments(&state.app_state.db).await {
        Ok(attachments) => Json(attachments).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_list_product_areas(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if let Err(error) = product_repo::get_product(&state.app_state.db, &product_id).await {
        return (StatusCode::BAD_REQUEST, error.to_string()).into_response();
    }
    match product_repo::list_product_areas(&state.app_state.db, &product_id).await {
        Ok(areas) => Json(areas).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

async fn mobile_repository_scope<'a>(
    db: &sqlx::SqlitePool,
    body: &'a MobileAttachRepositoryRequest,
) -> Result<(&'static str, &'a str), crate::error::AppError> {
    product_repo::get_product(db, &body.product_id).await?;
    if let Some(area_id) = body.product_area_id.as_deref() {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM product_areas WHERE id=? AND product_id=?)",
        )
        .bind(area_id)
        .bind(&body.product_id)
        .fetch_one(db)
        .await?;
        if !exists {
            return Err(crate::error::AppError::Validation(
                "Product area does not belong to this product".into(),
            ));
        }
        Ok(("product_area", area_id))
    } else {
        Ok(("product", &body.product_id))
    }
}

pub(crate) async fn mobile_attach_repository(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileAttachRepositoryRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let db = &state.app_state.db;
    let (scope_type, scope_id) = match mobile_repository_scope(db, &body).await {
        Ok(scope) => scope,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    if repository_repo::get_repository(db, &body.repository_id)
        .await
        .is_err()
    {
        return (StatusCode::BAD_REQUEST, "Repository not found").into_response();
    }
    match repository_repo::attach_repository(
        db,
        &uuid::Uuid::new_v4().to_string(),
        scope_type,
        scope_id,
        &body.repository_id,
        body.is_default,
    )
    .await
    {
        Ok(()) => Json(serde_json::json!({"ok": true})).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_set_default_repository(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileAttachRepositoryRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let db = &state.app_state.db;
    let (scope_type, scope_id) = match mobile_repository_scope(db, &body).await {
        Ok(scope) => scope,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    match repository_repo::set_default_repository(db, scope_type, scope_id, &body.repository_id)
        .await
    {
        Ok(()) => Json(serde_json::json!({"ok":true})).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_detach_repository(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileAttachRepositoryRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let db = &state.app_state.db;
    let (scope_type, scope_id) = match mobile_repository_scope(db, &body).await {
        Ok(scope) => scope,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    match repository_repo::detach_repository(db, scope_type, scope_id, &body.repository_id).await {
        Ok(()) => Json(serde_json::json!({"ok":true})).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct PortfolioActionRequest {
    action: String,
    #[serde(default)]
    arguments: serde_json::Value,
}

pub(crate) async fn mobile_portfolio_action(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<PortfolioActionRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if !matches!(
        body.action.as_str(),
        "list_strategy_nodes"
            | "create_strategy_node"
            | "update_strategy_node"
            | "delete_strategy_node"
            | "list_product_strategy_links"
            | "link_product_to_strategy"
            | "unlink_product_from_strategy"
            | "list_product_dependencies"
            | "create_product_dependency"
            | "delete_product_dependency"
    ) {
        return (StatusCode::BAD_REQUEST, "Unsupported portfolio action").into_response();
    }
    if body.action == "update_strategy_node"
        && !body
            .arguments
            .get("expected")
            .is_some_and(serde_json::Value::is_object)
    {
        return (
            StatusCode::BAD_REQUEST,
            "Expected strategy snapshot is required",
        )
            .into_response();
    }
    if body.action == "delete_strategy_node"
        && !(body
            .arguments
            .get("expected_nodes")
            .is_some_and(serde_json::Value::is_array)
            && body
                .arguments
                .get("expected_links")
                .is_some_and(serde_json::Value::is_array))
    {
        return (
            StatusCode::BAD_REQUEST,
            "Expected strategy subtree and links are required",
        )
            .into_response();
    }
    if matches!(
        body.action.as_str(),
        "link_product_to_strategy" | "unlink_product_from_strategy"
    ) && !body
        .arguments
        .get("expected_links")
        .is_some_and(serde_json::Value::is_array)
    {
        return (
            StatusCode::BAD_REQUEST,
            "Expected product strategy links are required",
        )
            .into_response();
    }
    match crate::mcp::dispatch_tool(
        &state.app_state,
        "aruvi_catalog",
        serde_json::json!({"action":body.action,"arguments":body.arguments}),
    )
    .await
    {
        Ok(result) => Json(result["result"].clone()).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

async fn model_action(
    state: &WebhookState,
    action: &str,
    arguments: serde_json::Value,
) -> axum::response::Response {
    match crate::mcp::dispatch_tool(
        &state.app_state,
        "aruvi_models",
        serde_json::json!({"action": action, "arguments": arguments}),
    )
    .await
    {
        Ok(result) => {
            let mut value = result["result"].clone();
            if action == "create_provider" {
                if let Some(fields) = value.as_object_mut() {
                    fields.remove("auth_secret_ref");
                }
            } else if matches!(
                action,
                "register_local_runtime_model" | "install_managed_local_model"
            ) {
                if let Some(provider) = value
                    .get_mut("provider")
                    .and_then(serde_json::Value::as_object_mut)
                {
                    provider.remove("auth_secret_ref");
                }
            }
            Json(value).into_response()
        }
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct ProviderEditFields {
    name: String,
    base_url: String,
    enabled: bool,
    protocol: Option<String>,
    completion_profile: Option<String>,
}
#[derive(Debug, Deserialize)]
pub(crate) struct ProviderEditRequest {
    id: String,
    expected: ProviderEditFields,
    fields: ProviderEditFields,
}
#[derive(Debug, Deserialize)]
pub(crate) struct ModelEditFields {
    name: String,
    provider_id: String,
    context_window: Option<i64>,
    notes: String,
    enabled: bool,
    capability_tags: Option<Vec<String>>,
}
#[derive(Debug, Deserialize)]
pub(crate) struct ModelEditRequest {
    id: String,
    expected: ModelEditFields,
    fields: ModelEditFields,
}
#[derive(Debug, Deserialize)]
pub(crate) struct ModelDeleteRequest {
    id: String,
    expected_name: String,
}

pub(crate) async fn mobile_update_provider(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ProviderEditRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let f = &body.fields;
    let e = &body.expected;
    if f.name.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "A provider name is required").into_response();
    }
    let provider_type: String =
        match sqlx::query_scalar("SELECT provider_type FROM model_providers WHERE id=?")
            .bind(&body.id)
            .fetch_optional(&state.app_state.db)
            .await
        {
            Ok(Some(value)) => value,
            Ok(None) => {
                return (
                    StatusCode::CONFLICT,
                    "Provider changed or was removed. Refresh and review your edits.",
                )
                    .into_response()
            }
            Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        };
    let base_url = if provider_type == "local_runtime" {
        if f.base_url == e.base_url {
            e.base_url.clone()
        } else {
            match crate::services::speech_service::resolve_local_runtime_model_path(&f.base_url) {
                Ok(path) => path.display().to_string(),
                Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
            }
        }
    } else {
        let url = reqwest::Url::parse(f.base_url.trim());
        if provider_type != "openai_compatible"
            || !url.as_ref().is_ok_and(|u| {
                matches!(u.scheme(), "http" | "https")
                    && u.host_str().is_some()
                    && u.username().is_empty()
                    && u.password().is_none()
                    && u.query().is_none()
                    && u.fragment().is_none()
            })
        {
            return (
                StatusCode::BAD_REQUEST,
                "A valid HTTP(S) base URL is required",
            )
                .into_response();
        }
        f.base_url.trim().to_string()
    };
    if f.protocol
        .as_deref()
        .is_some_and(|p| !matches!(p, "openai_compatible" | "anthropic"))
    {
        return (StatusCode::BAD_REQUEST, "Unsupported provider protocol").into_response();
    }
    if f.completion_profile
        .as_deref()
        .is_some_and(|p| !matches!(p, "standard" | "openai_reasoning"))
    {
        return (
            StatusCode::BAD_REQUEST,
            "Unsupported provider completion profile",
        )
            .into_response();
    }
    let result = sqlx::query("UPDATE model_providers SET name=?,base_url=?,enabled=?,protocol=COALESCE(?,protocol),completion_profile=COALESCE(?,completion_profile),updated_at=datetime('now') WHERE id=? AND provider_type=? AND name=? AND base_url=? AND enabled=? AND protocol=COALESCE(?,protocol) AND completion_profile=COALESCE(?,completion_profile) AND (provider_type='openai_compatible' OR COALESCE(?,protocol)='openai_compatible') AND (COALESCE(?,completion_profile)='standard' OR (provider_type='openai_compatible' AND COALESCE(?,protocol)='openai_compatible'))")
        .bind(f.name.trim()).bind(base_url).bind(f.enabled).bind(&f.protocol).bind(&f.completion_profile).bind(&body.id).bind(provider_type).bind(&e.name).bind(&e.base_url).bind(e.enabled).bind(&e.protocol).bind(&e.completion_profile).bind(&f.protocol).bind(&f.completion_profile).bind(&f.protocol).execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"ok":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Provider changed or was removed. Refresh and review your edits.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct ProviderCredentialRequest {
    id: String,
    expected: ProviderEditFields,
    api_key: String,
    credential_revision: Option<String>,
}

pub(crate) async fn mobile_rotate_provider_credential(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ProviderCredentialRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.api_key.trim().is_empty() || body.api_key.trim().len() > 16 * 1024 {
        return (
            StatusCode::BAD_REQUEST,
            "API key must contain 1 to 16384 bytes",
        )
            .into_response();
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    let locked = sqlx::query("UPDATE model_providers SET name=name WHERE id=? AND name=? AND base_url=? AND enabled=? AND protocol=COALESCE(?,protocol) AND completion_profile=COALESCE(?,completion_profile) AND credential_revision=COALESCE(?,credential_revision)")
        .bind(&body.id).bind(&body.expected.name).bind(&body.expected.base_url).bind(body.expected.enabled).bind(&body.expected.protocol).bind(&body.expected.completion_profile).bind(&body.credential_revision).execute(&mut *tx).await;
    match locked {
        Ok(result) if result.rows_affected() == 1 => {}
        Ok(_) => {
            return (
                StatusCode::CONFLICT,
                "Provider changed or was removed. Refresh before rotating its key.",
            )
                .into_response()
        }
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
    let reference = match crate::secrets::store_rotated_provider_secret(&body.id, &body.api_key) {
        Ok(reference) => reference,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Unable to store the provider key",
            )
                .into_response()
        }
    };
    if let Err(error) = sqlx::query(
        "UPDATE model_providers SET auth_secret_ref=?,updated_at=datetime('now') WHERE id=?",
    )
    .bind(reference)
    .bind(&body.id)
    .execute(&mut *tx)
    .await
    {
        return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
    }
    match tx.commit().await {
        Ok(()) => Json(serde_json::json!({"ok":true})).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct ProviderCleanupRequest {
    id: String,
    expected: ProviderEditFields,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ProviderClearCredentialRequest {
    id: String,
    expected: ProviderEditFields,
    credential_revision: String,
}

pub(crate) async fn mobile_clear_provider_credential(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ProviderClearCredentialRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let result = sqlx::query("UPDATE model_providers SET auth_secret_ref=?,updated_at=datetime('now') WHERE id=? AND name=? AND base_url=? AND enabled=? AND protocol=COALESCE(?,protocol) AND credential_revision=? AND auth_secret_ref IS NOT ?")
        .bind(crate::secrets::NO_PROVIDER_CREDENTIAL).bind(&body.id).bind(&body.expected.name).bind(&body.expected.base_url).bind(body.expected.enabled).bind(&body.expected.protocol).bind(&body.credential_revision).bind(crate::secrets::NO_PROVIDER_CREDENTIAL).execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"ok":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Provider or credential changed or was removed. Refresh before detaching the key.",
        )
            .into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Unable to detach provider key",
        )
            .into_response(),
    }
}

pub(crate) async fn mobile_cleanup_provider_credentials(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ProviderCleanupRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let mut tx = match state.app_state.db.begin().await {
        Ok(tx) => tx,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    let locked = sqlx::query("UPDATE model_providers SET name=name WHERE id=? AND name=? AND base_url=? AND enabled=? AND protocol=COALESCE(?,protocol)")
        .bind(&body.id).bind(&body.expected.name).bind(&body.expected.base_url).bind(body.expected.enabled).bind(&body.expected.protocol).execute(&mut *tx).await;
    match locked {
        Ok(result) if result.rows_affected() == 1 => {}
        Ok(_) => {
            return (
                StatusCode::CONFLICT,
                "Provider changed or was removed. Refresh before cleanup.",
            )
                .into_response()
        }
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
    let refs: Vec<String> = match sqlx::query_scalar(
        "SELECT auth_secret_ref FROM model_providers WHERE auth_secret_ref IS NOT NULL",
    )
    .fetch_all(&mut *tx)
    .await
    {
        Ok(refs) => refs,
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let protected = refs
        .into_iter()
        .map(|value| value.strip_prefix("ref:").unwrap_or(&value).to_owned())
        .collect();
    let removed =
        match crate::secrets::cleanup_unreferenced_rotated_fallback_keys(&body.id, &protected) {
            Ok(count) => count,
            Err(_) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Unable to clean stored provider keys",
                )
                    .into_response()
            }
        };
    match tx.commit().await {
        Ok(()) => Json(serde_json::json!({"removed":removed})).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_update_model(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ModelEditRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let f = &body.fields;
    let e = &body.expected;
    if f.name.trim().is_empty()
        || f.provider_id.trim().is_empty()
        || f.context_window.is_some_and(|v| v <= 0)
    {
        return (
            StatusCode::BAD_REQUEST,
            "A name, provider and positive context window are required",
        )
            .into_response();
    }
    let expected_tags = e
        .capability_tags
        .as_ref()
        .map(|tags| serde_json::to_string(tags).expect("string arrays serialize"));
    let next_tags = f
        .capability_tags
        .as_ref()
        .map(|tags| serde_json::to_string(tags).expect("string arrays serialize"));
    let result = sqlx::query("UPDATE model_definitions SET name=?,provider_id=?,context_window=?,notes=?,enabled=?,capability_tags=COALESCE(?,capability_tags),updated_at=datetime('now') WHERE id=? AND name=? AND provider_id=? AND context_window IS ? AND notes=? AND enabled=? AND (? IS NULL OR (json_valid(capability_tags) AND json(capability_tags)=json(?)))")
        .bind(f.name.trim()).bind(&f.provider_id).bind(f.context_window).bind(&f.notes).bind(f.enabled)
        .bind(next_tags).bind(&body.id).bind(&e.name).bind(&e.provider_id).bind(e.context_window).bind(&e.notes).bind(e.enabled).bind(&expected_tags).bind(&expected_tags).execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"ok":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Model changed or was removed. Refresh and review your edits.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_delete_provider(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ModelDeleteRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let result = sqlx::query("DELETE FROM model_providers WHERE id=? AND name=? AND NOT EXISTS(SELECT 1 FROM model_definitions WHERE provider_id=?)")
        .bind(&body.id).bind(&body.expected_name).bind(&body.id).execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"ok":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Provider changed, was removed, or still has models. Remove its models first.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_delete_model(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<ModelDeleteRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let result = sqlx::query("DELETE FROM model_definitions WHERE id=? AND name=?")
        .bind(&body.id)
        .bind(&body.expected_name)
        .execute(&state.app_state.db)
        .await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"ok":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Model changed or was removed. Refresh before deleting.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_list_providers(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    #[derive(serde::Serialize, sqlx::FromRow)]
    struct ProviderView {
        id: String,
        name: String,
        provider_type: String,
        protocol: String,
        completion_profile: String,
        base_url: String,
        enabled: bool,
        created_at: String,
        updated_at: String,
        credential_revision: String,
        credentials_disabled: bool,
    }
    let result = sqlx::query_as::<_, ProviderView>("SELECT id,name,provider_type,protocol,completion_profile,base_url,enabled,created_at,updated_at,credential_revision,auth_secret_ref IS ? AS credentials_disabled FROM model_providers ORDER BY name").bind(crate::secrets::NO_PROVIDER_CREDENTIAL).fetch_all(&state.app_state.db).await;
    match result {
        Ok(providers) => Json(providers).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Unable to load providers",
        )
            .into_response(),
    }
}

pub(crate) async fn mobile_create_provider(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileCreateProviderRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let name = body.name.trim();
    let url = reqwest::Url::parse(body.base_url.trim());
    if name.is_empty()
        || !url.as_ref().is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some()
                && url.username().is_empty()
                && url.password().is_none()
        })
    {
        return (
            StatusCode::BAD_REQUEST,
            "A name and valid HTTP(S) base URL are required",
        )
            .into_response();
    }
    model_action(&state, "create_provider", serde_json::json!({"name": name, "provider_type": "openai_compatible", "base_url": body.base_url.trim(), "auth_secret_ref": body.api_key, "protocol": body.protocol.unwrap_or_else(|| "openai_compatible".into()), "completion_profile": body.completion_profile.unwrap_or_else(|| "standard".into())})).await
}

pub(crate) async fn mobile_list_models(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    model_action(&state, "list_model_definitions", serde_json::json!({})).await
}

pub(crate) async fn mobile_register_local_model(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileRegisterLocalModelRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.provider_name.trim().is_empty()
        || body.model_name.trim().is_empty()
        || body.model_path.trim().is_empty()
    {
        return (
            StatusCode::BAD_REQUEST,
            "Provider name, model name and server model path are required",
        )
            .into_response();
    }
    model_action(&state, "register_local_runtime_model", serde_json::json!({"provider_name":body.provider_name.trim(), "model_name":body.model_name.trim(), "model_path":body.model_path.trim(), "capability_tags":["speech_to_text", "transcription", "audio", "local_runtime"]})).await
}

pub(crate) async fn mobile_install_local_model(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileInstallLocalModelRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let (provider, model, filename, sha256) = match body.preset.as_str() {
        "whisper-tiny-en" => (
            "Whisper.cpp Tiny.en (Local)",
            "whisper-tiny.en",
            "ggml-tiny.en.bin",
            "921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f",
        ),
        "whisper-base-en" => (
            "Whisper.cpp Base.en (Local)",
            "whisper-base.en",
            "ggml-base.en.bin",
            "a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002",
        ),
        "whisper-small-en" => (
            "Whisper.cpp Small.en (Local)",
            "whisper-small.en",
            "ggml-small.en.bin",
            "c6138d6d58ecc8322097e0f987c32f1be8bb0a18532a3f88f734d1bbf9c41e5d",
        ),
        _ => return (StatusCode::BAD_REQUEST, "Unknown local model preset").into_response(),
    };
    model_action(&state, "install_managed_local_model", serde_json::json!({
        "provider_name": provider, "model_name": model, "file_name": filename,
        "download_url": format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/{filename}?download=true"), "expected_sha256": sha256,
        "capability_tags": ["speech_to_text", "transcription", "audio", "local_runtime"]
    })).await
}

pub(crate) async fn mobile_create_model(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileCreateModelRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.name.trim().is_empty()
        || body.provider_id.trim().is_empty()
        || body.context_window.is_some_and(|v| v <= 0)
    {
        return (
            StatusCode::BAD_REQUEST,
            "Provider and model name are required",
        )
            .into_response();
    }
    model_action(&state, "create_model_definition", serde_json::json!({"name": body.name.trim(), "provider_id": body.provider_id.trim(), "context_window": body.context_window, "capability_tags": body.capability_tags, "notes": body.notes})).await
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileDiscoverModelsRequest {
    id: String,
    cursor: Option<String>,
}

pub(crate) async fn mobile_discover_provider_models(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileDiscoverModelsRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    model_action(
        &state,
        "discover_provider_models",
        serde_json::json!({"id": body.id, "cursor": body.cursor}),
    )
    .await
}

pub(crate) async fn mobile_provider_transport_capabilities(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    model_action(
        &state,
        "get_provider_transport_capabilities",
        serde_json::json!({"id": id}),
    )
    .await
}

#[derive(Deserialize)]
pub(crate) struct ProviderStreamUsageUpdate {
    expected_raw: Option<String>,
    enabled: bool,
}

#[derive(Deserialize)]
pub(crate) struct ProviderTranscriptionModeUpdate {
    expected_raw: Option<String>,
    mode: String,
}

pub(crate) async fn mobile_provider_transcription_mode(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match model_repo::get_provider(&state.app_state.db, &id).await {
        Ok(provider)
            if provider.provider_type.as_str() == "openai_compatible"
                && provider.protocol == "openai_compatible" => {}
        Ok(_) => {
            return (
                StatusCode::BAD_REQUEST,
                "Transcription language mode requires an OpenAI-compatible provider",
            )
                .into_response()
        }
        Err(_) => return (StatusCode::NOT_FOUND, "Provider not found").into_response(),
    };
    let key = crate::services::speech_service::transcription_language_mode_key(&id);
    match settings_repo::get_setting(&state.app_state.db, &key).await {
        Ok(raw)
            if crate::services::speech_service::parse_transcription_language_mode(
                raw.as_deref(),
            )
            .is_ok() =>
        {
            Json(serde_json::json!({"mode":raw.as_deref().unwrap_or("auto"), "raw":raw}))
                .into_response()
        }
        Ok(_) => (
            StatusCode::BAD_REQUEST,
            "Invalid transcription language mode",
        )
            .into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_update_provider_transcription_mode(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<ProviderTranscriptionModeUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match model_repo::get_provider(&state.app_state.db, &id).await {
        Ok(provider)
            if provider.provider_type.as_str() == "openai_compatible"
                && provider.protocol == "openai_compatible" => {}
        Ok(_) => {
            return (
                StatusCode::BAD_REQUEST,
                "Transcription language mode requires an OpenAI-compatible provider",
            )
                .into_response()
        }
        Err(_) => return (StatusCode::NOT_FOUND, "Provider not found").into_response(),
    };
    if crate::services::speech_service::parse_transcription_language_mode(Some(&body.mode)).is_err()
    {
        return (
            StatusCode::BAD_REQUEST,
            "Invalid transcription language mode",
        )
            .into_response();
    }
    let key = crate::services::speech_service::transcription_language_mode_key(&id);
    let result = match body.expected_raw {
        Some(expected) => {
            sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(&body.mode)
            .bind(&key)
            .bind(expected)
            .execute(&state.app_state.db)
            .await
        }
        None => {
            sqlx::query("INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING")
                .bind(&key)
                .bind(&body.mode)
                .execute(&state.app_state.db)
                .await
        }
    };
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"mode":body.mode,"raw":body.mode})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Transcription language mode changed. Refresh before saving.",
        )
            .into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_provider_stream_usage(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let provider = match model_repo::get_provider(&state.app_state.db, &id).await {
        Ok(provider)
            if provider.provider_type.as_str() == "openai_compatible"
                && provider.protocol == "openai_compatible" =>
        {
            provider
        }
        Ok(_) => {
            return (
                StatusCode::BAD_REQUEST,
                "Stream usage requires an OpenAI-compatible provider",
            )
                .into_response()
        }
        Err(_) => return (StatusCode::NOT_FOUND, "Provider not found").into_response(),
    };
    let key = crate::services::model_service::stream_usage_setting_key(&provider.id);
    match settings_repo::get_setting(&state.app_state.db, &key).await {
        Ok(raw)
            if raw
                .as_deref()
                .is_none_or(|value| value == "true" || value == "false") =>
        {
            Json(serde_json::json!({"enabled": raw.as_deref() == Some("true"), "raw": raw}))
                .into_response()
        }
        Ok(_) => (
            StatusCode::BAD_REQUEST,
            "Invalid provider stream usage setting",
        )
            .into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_update_provider_stream_usage(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<ProviderStreamUsageUpdate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let provider = match model_repo::get_provider(&state.app_state.db, &id).await {
        Ok(provider)
            if provider.provider_type.as_str() == "openai_compatible"
                && provider.protocol == "openai_compatible" =>
        {
            provider
        }
        Ok(_) => {
            return (
                StatusCode::BAD_REQUEST,
                "Stream usage requires an OpenAI-compatible provider",
            )
                .into_response()
        }
        Err(_) => return (StatusCode::NOT_FOUND, "Provider not found").into_response(),
    };
    let key = crate::services::model_service::stream_usage_setting_key(&provider.id);
    let value = if body.enabled { "true" } else { "false" };
    let result = match body.expected_raw {
        Some(expected) => {
            sqlx::query(
                "UPDATE settings SET value=?,updated_at=datetime('now') WHERE key=? AND value=?",
            )
            .bind(value)
            .bind(&key)
            .bind(expected)
            .execute(&state.app_state.db)
            .await
        }
        None => {
            sqlx::query("INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO NOTHING")
                .bind(&key)
                .bind(value)
                .execute(&state.app_state.db)
                .await
        }
    };
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"enabled":body.enabled,"raw":value})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Stream usage setting changed. Refresh before saving.",
        )
            .into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_test_provider(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    model_action(
        &state,
        "test_provider_connectivity",
        serde_json::json!({"id": id}),
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobilePlannerUpdateRequest {
    provider_id: Option<String>,
    model_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobilePlannerTurnRequest {
    user_input: String,
    #[serde(alias = "expectedProposalId")]
    expected_proposal_id: Option<String>,
    selected_draft_node_id: Option<String>,
    #[serde(alias = "productId")]
    product_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobilePlannerCatalogNodeRequest {
    product_id: String,
    node_type: String,
    node_id: String,
}

pub(crate) async fn mobile_stage_planner_catalog_node(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(body): Json<MobilePlannerCatalogNodeRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::planner_catalog_binding::stage_catalog_node(
        state.app_state.planner_service.clone(),
        &state.app_state.db,
        session_id,
        body.product_id,
        body.node_type,
        body.node_id,
    )
    .await
    {
        Ok(response) => Json(response).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MobilePlannerConfirmRequest {
    #[serde(alias = "productId")]
    product_id: Option<String>,
    #[serde(alias = "confirmationKind")]
    confirmation_kind: Option<String>,
    #[serde(alias = "expectedProposalId")]
    expected_proposal_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileSpeechTranscriptionRequest {
    provider_id: Option<String>,
    model_name: Option<String>,
    audio_bytes_base64: String,
    mime_type: String,
    locale: Option<String>,
}

pub(crate) async fn mobile_healthcheck(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    Json(serde_json::json!({
        "status": "ok",
        "service": "aruvi-mobile-api",
    }))
    .into_response()
}

pub(crate) async fn mobile_list_model_calls(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Query(query): Query<ModelCallListQuery>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match model_call_repo::list_model_calls_filtered(
        &state.app_state.db,
        query.limit.unwrap_or(100),
        query.source_kind.as_deref(),
        query.before_created_at.as_deref(),
        query.before_id.as_deref(),
    )
    .await
    {
        Ok(calls) => Json(calls).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_workflow_model_calls(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(workflow_run_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match model_call_repo::list_model_calls_for_workflow(&state.app_state.db, &workflow_run_id)
        .await
    {
        Ok(calls) => Json(calls).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_workflow_agent_runs(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(workflow_run_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match agent_repo::list_agent_runs_for_workflow(&state.app_state.db, &workflow_run_id).await {
        Ok(runs) => Json(runs).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_workflow_history(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(workflow_run_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match workflow_repo::get_workflow_history(&state.app_state.db, &workflow_run_id).await {
        Ok(history) => Json(history).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_model_call_snapshot(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path((id, kind)): Path<(String, String)>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::model_call_snapshots::read_snapshot_for_state(
        &state.app_state,
        &id,
        &kind,
        Some(1024 * 1024),
    )
    .await
    {
        Ok(content) => Json(serde_json::json!({"content":content})).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_get_model_call(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(call_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match model_call_repo::get_model_call(&state.app_state.db, &call_id).await {
        Ok(call) => Json(call).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_list_products(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match visible_catalog_products(&state.app_state.db).await {
        Ok(products) => Json(products).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

async fn visible_catalog_products(
    db: &sqlx::SqlitePool,
) -> Result<Vec<crate::domain::product::Product>, crate::error::AppError> {
    let hide_examples = settings_repo::get_bool_setting(db, HIDE_EXAMPLE_PRODUCTS_KEY, true).await?;
    let mut products = product_repo::list_products(db).await?;
    if hide_examples {
        products.retain(|product| !product.is_example_product());
    }
    Ok(products)
}

pub(crate) async fn mobile_catalog_work_summary(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let db = &state.app_state.db;
    let products = match visible_catalog_products(db).await {
        Ok(products) => products,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    let visible_ids: std::collections::HashSet<_> =
        products.into_iter().map(|product| product.id).collect();
    match crate::persistence::work_item_repo::summarize_work_items_by_product(db).await {
        Ok(mut rows) => {
            rows.retain(|row| visible_ids.contains(&row.product_id));
            Json(rows).into_response()
        }
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Deserialize)]
pub(crate) struct MobileProductBookExport {
    format: String,
    trim_preset: Option<String>,
    locale: Option<String>,
}

pub(crate) async fn mobile_export_product_book(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(request): Json<MobileProductBookExport>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    use crate::services::product_book_artifact::{
        build_product_book_artifact_with_locale, parse_trim, ProductBookArtifactFormat,
    };
    let result = async {
        let format = ProductBookArtifactFormat::parse(&request.format)?;
        let trim = parse_trim(request.trim_preset.as_deref().unwrap_or("trade-6x9"))?;
        build_product_book_artifact_with_locale(
            &state.app_state.db,
            &product_id,
            format,
            trim,
            request.locale,
        )
        .await
    }
    .await;
    match result {
        Ok(artifact) => (
            [
                (
                    axum::http::header::CONTENT_TYPE,
                    artifact.content_type.to_string(),
                ),
                (
                    axum::http::header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{}\"", artifact.filename),
                ),
                (axum::http::header::CACHE_CONTROL, "no-store".to_string()),
                (
                    axum::http::header::X_CONTENT_TYPE_OPTIONS,
                    "nosniff".to_string(),
                ),
            ],
            artifact.bytes,
        )
            .into_response(),
        Err(error) => {
            let status = match &error {
                crate::error::AppError::Validation(_) => StatusCode::BAD_REQUEST,
                crate::error::AppError::NotFound(_) => StatusCode::NOT_FOUND,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, error.to_string()).into_response()
        }
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileBulkImportRequest {
    content: String,
    format: String,
    product_id: Option<String>,
}

pub(crate) async fn mobile_submit_bulk_import(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileBulkImportRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::bulk_import_service::submit_inline_bulk_import(
        state.app_state,
        body.content,
        body.format,
        body.product_id,
    )
    .await
    {
        Ok(job) => (StatusCode::ACCEPTED, Json(job)).into_response(),
        Err(crate::error::AppError::Validation(message)) => {
            (StatusCode::BAD_REQUEST, message).into_response()
        }
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Unable to submit import").into_response(),
    }
}

pub(crate) async fn mobile_bulk_import_jobs(
    State(state): State<WebhookState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::bulk_import_service::list_bulk_import_jobs(&state.app_state.db, Some(20))
        .await
    {
        Ok(jobs) => Json(jobs).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Unable to list imports").into_response(),
    }
}

pub(crate) async fn mobile_bulk_import_status(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(job_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::bulk_import_service::get_bulk_import_status(&state.app_state.db, &job_id)
        .await
    {
        Ok(job) => Json(job).into_response(),
        Err(crate::error::AppError::NotFound(_)) => {
            (StatusCode::NOT_FOUND, "Import not found").into_response()
        }
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Unable to load import").into_response(),
    }
}

pub(crate) async fn mobile_create_product(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileCreateProductRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let name = body.name.trim();
    if name.is_empty() {
        return (StatusCode::BAD_REQUEST, "Product name is required").into_response();
    }
    let payload = serde_json::json!({"action": "create_product", "arguments": {
        "name": name, "description": body.description.trim()
    }});
    match crate::mcp::dispatch_tool(&state.app_state, "aruvi_catalog", payload).await {
        Ok(result) => (StatusCode::CREATED, Json(result["result"].clone())).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileProductEdit {
    expected: crate::domain::product::Product,
    fields: crate::domain::product::Product,
}

pub(crate) async fn mobile_update_product(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileProductEdit>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match product_repo::update_product_checked(
        &state.app_state.db,
        &product_id,
        &body.expected,
        &body.fields,
    )
    .await
    {
        Ok(Some(product)) => Json(product).into_response(),
        Ok(None) => (
            StatusCode::CONFLICT,
            "Product changed or was removed. Refresh and review your edits.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileProductArchive {
    expected: crate::domain::product::Product,
}

pub(crate) async fn mobile_archive_product(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileProductArchive>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match product_repo::archive_product_checked(&state.app_state.db, &product_id, &body.expected)
        .await
    {
        Ok(Some(product)) => Json(product).into_response(),
        Ok(None) => (
            StatusCode::CONFLICT,
            "Product changed, was archived, or was removed. Refresh and review it.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileCreateHierarchyNode {
    name: String,
    description: Option<String>,
    purpose: Option<String>,
    acceptance_criteria: Option<String>,
    technical_notes: Option<String>,
    product_area_id: Option<String>,
    parent_capability_id: Option<String>,
}

pub(crate) async fn mobile_create_hierarchy_node(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileCreateHierarchyNode>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.name.trim().is_empty() || body.name.len() > 200 {
        return (
            StatusCode::BAD_REQUEST,
            "Name must contain 1 to 200 characters",
        )
            .into_response();
    }
    if body.product_area_id.is_some() && body.purpose.is_some() {
        return (
            StatusCode::BAD_REQUEST,
            "Purpose applies only to product areas",
        )
            .into_response();
    }
    if body.product_area_id.is_none()
        && (body.acceptance_criteria.is_some() || body.technical_notes.is_some())
    {
        return (
            StatusCode::BAD_REQUEST,
            "Acceptance criteria and technical notes apply only to capabilities and features",
        )
            .into_response();
    }
    if body.product_area_id.is_none() && body.parent_capability_id.is_some() {
        return (
            StatusCode::BAD_REQUEST,
            "Product area is required for a child",
        )
            .into_response();
    }
    let result: Result<serde_json::Value, crate::error::AppError> = async {
        use crate::error::AppError;
        use crate::persistence::{product_area_repo, product_capability_repo, product_core_repo};
        // Reserve the writer before validating scope, and retain it through the
        // insert and sort-order allocation. Other SQLite writers cannot move or
        // delete the validated area or parent in the middle of this operation.
        let mut tx = state.app_state.db.begin_with("BEGIN IMMEDIATE").await?;
        product_core_repo::get_product_in_conn(&mut tx, &product_id).await?;
        let id = uuid::Uuid::new_v4().to_string();
        let description = body.description.as_deref().unwrap_or_default();
        let created = if let Some(area_id) = &body.product_area_id {
            let exists: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM product_areas WHERE id=? AND product_id=?)",
            )
            .bind(area_id)
            .bind(&product_id)
            .fetch_one(&mut *tx)
            .await?;
            if !exists {
                return Err(AppError::Validation(
                    "Product area does not belong to this product".into(),
                ));
            }
            let capability = product_capability_repo::create_capability_in_conn(
                &mut tx,
                product_capability_repo::CreateCapabilityInput {
                    id: &id,
                    product_area_id: area_id,
                    parent_capability_id: body.parent_capability_id.as_deref(),
                    name: body.name.trim(),
                    description,
                    acceptance_criteria: body.acceptance_criteria.as_deref().unwrap_or_default(),
                    priority: "medium",
                    risk: "medium",
                    technical_notes: body.technical_notes.as_deref().unwrap_or_default(),
                    node_kind: None,
                    explanation: "",
                    examples: "",
                    implementation_notes: "",
                    test_guidance: "",
                },
            )
            .await?;
            serde_json::to_value(capability)?
        } else {
            let area = product_area_repo::create_product_area_in_conn(
                &mut tx,
                product_area_repo::CreateProductAreaInput {
                    id: &id,
                    product_id: &product_id,
                    name: body.name.trim(),
                    description,
                    purpose: body.purpose.as_deref().unwrap_or_default(),
                    node_kind: None,
                    explanation: "",
                    examples: "",
                    implementation_notes: "",
                    test_guidance: "",
                },
            )
            .await?;
            serde_json::to_value(area)?
        };
        tx.commit().await?;
        Ok(created)
    }
    .await;
    match result {
        Ok(result) => (StatusCode::CREATED, Json(result)).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileUpdateHierarchyNode {
    node_type: String,
    id: String,
    expected_name: String,
    expected_description: String,
    name: String,
    description: String,
    expected_purpose: Option<String>,
    purpose: Option<String>,
    expected_acceptance_criteria: Option<String>,
    acceptance_criteria: Option<String>,
    expected_technical_notes: Option<String>,
    technical_notes: Option<String>,
    expected_explanation: Option<String>,
    explanation: Option<String>,
    expected_examples: Option<String>,
    examples: Option<String>,
    expected_implementation_notes: Option<String>,
    implementation_notes: Option<String>,
    expected_test_guidance: Option<String>,
    test_guidance: Option<String>,
}

pub(crate) async fn mobile_update_hierarchy_node(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileUpdateHierarchyNode>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.name.trim().is_empty() || body.name.len() > 200 {
        return (
            StatusCode::BAD_REQUEST,
            "Name must contain 1 to 200 characters",
        )
            .into_response();
    }
    if body.expected_purpose.is_some() != body.purpose.is_some() {
        return (StatusCode::BAD_REQUEST, "Expected purpose is required").into_response();
    }
    if body.expected_acceptance_criteria.is_some() != body.acceptance_criteria.is_some()
        || body.expected_technical_notes.is_some() != body.technical_notes.is_some()
    {
        return (
            StatusCode::BAD_REQUEST,
            "Expected values are required for capability details",
        )
            .into_response();
    }
    for (expected, value) in [
        (&body.expected_explanation, &body.explanation),
        (&body.expected_examples, &body.examples),
        (
            &body.expected_implementation_notes,
            &body.implementation_notes,
        ),
        (&body.expected_test_guidance, &body.test_guidance),
    ] {
        if expected.is_some() != value.is_some() {
            return (
                StatusCode::BAD_REQUEST,
                "Expected values are required for chapter details",
            )
                .into_response();
        }
    }
    let fields = [
        ("explanation", &body.explanation, &body.expected_explanation),
        ("examples", &body.examples, &body.expected_examples),
        (
            "implementation_notes",
            &body.implementation_notes,
            &body.expected_implementation_notes,
        ),
        (
            "test_guidance",
            &body.test_guidance,
            &body.expected_test_guidance,
        ),
    ];
    let result = match body.node_type.as_str() {
        "product_area" | "capability"
            if (body.node_type == "product_area"
                && body.acceptance_criteria.is_none()
                && body.technical_notes.is_none())
                || (body.node_type == "capability" && body.purpose.is_none()) =>
        {
            let area = body.node_type == "product_area";
            let mut query = sqlx::QueryBuilder::<sqlx::Sqlite>::new(if area {
                "UPDATE product_areas SET name="
            } else {
                "UPDATE capabilities SET name="
            });
            query
                .push_bind(body.name.trim())
                .push(", description=")
                .push_bind(&body.description);
            let specific = if area {
                vec![("purpose", &body.purpose, &body.expected_purpose)]
            } else {
                vec![
                    (
                        "acceptance_criteria",
                        &body.acceptance_criteria,
                        &body.expected_acceptance_criteria,
                    ),
                    (
                        "technical_notes",
                        &body.technical_notes,
                        &body.expected_technical_notes,
                    ),
                ]
            };
            for (column, value, _) in specific.iter().chain(fields.iter()) {
                if let Some(value) = value {
                    query.push(", ").push(*column).push("=").push_bind(value);
                }
            }
            query
                .push(", updated_at=datetime('now') WHERE id=")
                .push_bind(&body.id);
            query
                .push(if area {
                    " AND product_id="
                } else {
                    " AND product_area_id IN (SELECT id FROM product_areas WHERE product_id="
                })
                .push_bind(&product_id);
            if !area {
                query.push(")");
            }
            query
                .push(" AND name=")
                .push_bind(&body.expected_name)
                .push(" AND description=")
                .push_bind(&body.expected_description);
            for (column, _, expected) in specific.iter().chain(fields.iter()) {
                if let Some(expected) = expected {
                    query
                        .push(" AND ")
                        .push(*column)
                        .push("=")
                        .push_bind(expected);
                }
            }
            query.build().execute(&state.app_state.db).await
        }
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                "Unsupported hierarchy node type or details",
            )
                .into_response()
        }
    };
    match result {
        Ok(result) if result.rows_affected() == 1 => Json(serde_json::json!({"ok":true})).into_response(),
        Ok(_) => (StatusCode::CONFLICT, "Node changed, was removed, or belongs to another product. Refresh and review your edits.").into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileReorderHierarchy {
    area_id: Option<String>,
    parent_id: Option<String>,
    expected_order: Vec<String>,
    ordered_ids: Vec<String>,
}

pub(crate) async fn mobile_reorder_hierarchy(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileReorderHierarchy>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::persistence::product_tree_repo::reorder_hierarchy_checked(
        &state.app_state.db,
        &product_id,
        body.area_id.as_deref(),
        body.parent_id.as_deref(),
        &body.expected_order,
        &body.ordered_ids,
    )
    .await
    {
        Ok(true) => Json(serde_json::json!({"ok":true})).into_response(),
        Ok(false) => (
            StatusCode::CONFLICT,
            "Hierarchy changed or belongs to another product. Refresh before reordering.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileMoveHierarchyAdjacent {
    area_id: Option<String>,
    parent_id: Option<String>,
    item_id: String,
    neighbor_id: String,
    direction: String,
}

pub(crate) async fn mobile_move_hierarchy_adjacent(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileMoveHierarchyAdjacent>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    use crate::persistence::product_tree_repo::{
        move_hierarchy_adjacent_checked, AdjacentHierarchyMove,
    };
    match move_hierarchy_adjacent_checked(
        &state.app_state.db,
        AdjacentHierarchyMove {
            product_id: &product_id,
            area_id: body.area_id.as_deref(),
            parent_id: body.parent_id.as_deref(),
            item_id: &body.item_id,
            neighbor_id: &body.neighbor_id,
            direction: &body.direction,
        },
    )
    .await
    {
        Ok(true) => Json(serde_json::json!({"ok":true})).into_response(),
        Ok(false) => (
            StatusCode::CONFLICT,
            "Hierarchy changed or belongs to another product. Refresh before reordering.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileDeleteHierarchyNode {
    node_type: String,
    id: String,
    expected_name: String,
}

pub(crate) async fn mobile_delete_hierarchy_node(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileDeleteHierarchyNode>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::persistence::hierarchy_delete_repo::delete_hierarchy_node(
        &state.app_state.db,
        &body.node_type,
        &body.id,
        Some((&product_id, &body.expected_name)),
    )
    .await
    {
        Ok(true) => Json(serde_json::json!({"ok":true})).into_response(),
        Ok(false) => (
            StatusCode::CONFLICT,
            "Node changed, was removed, or belongs to another product. Refresh before deleting.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileResetProductPlan {
    expected_name: String,
    delete_delivery: bool,
}

pub(crate) async fn mobile_reset_product_plan(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileResetProductPlan>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match product_repo::reset_product_plan_checked(
        &state.app_state.db,
        &product_id,
        body.delete_delivery,
        Some(&body.expected_name),
    )
    .await
    {
        Ok(result) => Json(result).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileReferenceQuery {
    scope_type: String,
    scope_id: String,
    offset: Option<i64>,
}

pub(crate) async fn mobile_list_scoped_references(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Query(query): Query<MobileReferenceQuery>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let offset = query.offset.unwrap_or(0);
    if !(0..=100_000).contains(&offset)
        || !matches!(
            query.scope_type.as_str(),
            "product" | "product_area" | "capability" | "feature"
        )
    {
        return (StatusCode::BAD_REQUEST, "Invalid reference scope or offset").into_response();
    }
    let belongs = match query.scope_type.as_str() {
        "product" => sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM products WHERE id=? AND id=?)").bind(&query.scope_id).bind(&product_id).fetch_one(&state.app_state.db).await,
        "product_area" => sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM product_areas WHERE id=? AND product_id=?)").bind(&query.scope_id).bind(&product_id).fetch_one(&state.app_state.db).await,
        _ => sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM capabilities c JOIN product_areas a ON a.id=c.product_area_id WHERE c.id=? AND a.product_id=? AND c.node_kind=?)").bind(&query.scope_id).bind(&product_id).bind(&query.scope_type).fetch_one(&state.app_state.db).await,
    };
    if !matches!(belongs, Ok(true)) {
        return (
            StatusCode::NOT_FOUND,
            "Reference scope not found for this product",
        )
            .into_response();
    }
    let result = sqlx::query_as::<_, crate::domain::product::ProductReference>("SELECT id,scope_type,scope_id,title,reference_kind,uri,content,created_at,updated_at FROM \"references\" r WHERE scope_type=? AND scope_id=? AND ((scope_type='product' AND scope_id=? AND EXISTS(SELECT 1 FROM products p WHERE p.id=r.scope_id)) OR (scope_type='product_area' AND EXISTS(SELECT 1 FROM product_areas a WHERE a.id=r.scope_id AND a.product_id=?)) OR (scope_type IN ('capability','feature') AND EXISTS(SELECT 1 FROM capabilities c JOIN product_areas a ON a.id=c.product_area_id WHERE c.id=r.scope_id AND a.product_id=? AND c.node_kind=r.scope_type))) ORDER BY updated_at DESC,id DESC LIMIT 51 OFFSET ?")
        .bind(&query.scope_type).bind(&query.scope_id).bind(&product_id).bind(&product_id).bind(&product_id).bind(offset).fetch_all(&state.app_state.db).await;
    match result {
        Ok(mut items) => {
            let has_more = items.len() > 50;
            items.truncate(50);
            Json(serde_json::json!({"items":items,"has_more":has_more})).into_response()
        }
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileReferenceCreate {
    scope_type: String,
    scope_id: String,
    title: String,
    reference_kind: String,
    uri: String,
    content: String,
}

pub(crate) async fn mobile_create_scoped_reference(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileReferenceCreate>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    if body.title.trim().is_empty()
        || body.title.len() > 200
        || body.uri.len() > 4096
        || body.content.len() > 65536
        || !matches!(
            body.scope_type.as_str(),
            "product" | "product_area" | "capability" | "feature"
        )
        || !matches!(
            body.reference_kind.as_str(),
            "note"
                | "external_doc"
                | "architecture"
                | "customer_evidence"
                | "regulatory"
                | "design_packet"
                | "standard"
                | "other"
        )
    {
        return (StatusCode::BAD_REQUEST, "Invalid reference fields").into_response();
    }
    let id = uuid::Uuid::new_v4().to_string();
    let result = sqlx::query_as::<_, crate::domain::product::ProductReference>("INSERT INTO \"references\" (id,scope_type,scope_id,title,reference_kind,uri,content) SELECT ?,?,?,?,?,?,? WHERE (?='product' AND ?=? AND EXISTS(SELECT 1 FROM products WHERE id=?)) OR (?='product_area' AND EXISTS(SELECT 1 FROM product_areas WHERE id=? AND product_id=?)) OR (? IN ('capability','feature') AND EXISTS(SELECT 1 FROM capabilities c JOIN product_areas a ON a.id=c.product_area_id WHERE c.id=? AND a.product_id=? AND c.node_kind=?)) RETURNING id,scope_type,scope_id,title,reference_kind,uri,content,created_at,updated_at")
        .bind(&id).bind(&body.scope_type).bind(&body.scope_id).bind(body.title.trim()).bind(&body.reference_kind).bind(&body.uri).bind(&body.content)
        .bind(&body.scope_type).bind(&body.scope_id).bind(&product_id).bind(&product_id)
        .bind(&body.scope_type).bind(&body.scope_id).bind(&product_id)
        .bind(&body.scope_type).bind(&body.scope_id).bind(&product_id).bind(&body.scope_type)
        .fetch_optional(&state.app_state.db).await;
    match result {
        Ok(Some(reference)) => (StatusCode::CREATED, Json(reference)).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            "Reference scope not found for this product",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileReferenceDelete {
    expected: crate::domain::product::ProductReference,
}

pub(crate) async fn mobile_delete_scoped_reference(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
    Json(body): Json<MobileReferenceDelete>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let r = &body.expected;
    let result = sqlx::query("DELETE FROM \"references\" AS r WHERE id=? AND scope_type=? AND scope_id=? AND title=? AND reference_kind=? AND uri=? AND content=? AND created_at=? AND updated_at=? AND ((scope_type='product' AND scope_id=? AND EXISTS(SELECT 1 FROM products p WHERE p.id=r.scope_id)) OR (scope_type='product_area' AND EXISTS(SELECT 1 FROM product_areas a WHERE a.id=r.scope_id AND a.product_id=?)) OR (scope_type IN ('capability','feature') AND EXISTS(SELECT 1 FROM capabilities c JOIN product_areas a ON a.id=c.product_area_id WHERE c.id=r.scope_id AND a.product_id=? AND c.node_kind=r.scope_type)))")
        .bind(&r.id).bind(&r.scope_type).bind(&r.scope_id).bind(&r.title).bind(&r.reference_kind).bind(&r.uri).bind(&r.content).bind(&r.created_at).bind(&r.updated_at).bind(&product_id).bind(&product_id).bind(&product_id).execute(&state.app_state.db).await;
    match result {
        Ok(result) if result.rows_affected() == 1 => {
            Json(serde_json::json!({"ok":true})).into_response()
        }
        Ok(_) => (
            StatusCode::CONFLICT,
            "Reference changed, was removed, or is outside this product. Refresh before deleting.",
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_get_product_tree(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match product_repo::get_product_tree(&state.app_state.db, &product_id).await {
        Ok(tree) => Json(tree).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_get_product_tree_summary(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(product_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match product_repo::summarize_product_tree(&state.app_state.db, &product_id).await {
        Ok(summary) => Json(summary).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_create_planner_session(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobilePlannerSessionRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match create_planner_session(
        state.app_state.planner_service.clone(),
        &state.app_state.db,
        body.provider_id,
        body.model_name,
    )
    .await
    {
        Ok(info) => Json(info).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_update_planner_session(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(body): Json<MobilePlannerUpdateRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match update_planner_session(
        state.app_state.planner_service.clone(),
        &state.app_state.db,
        session_id,
        body.provider_id,
        body.model_name,
    )
    .await
    {
        Ok(info) => Json(info).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Deserialize)]
pub(crate) struct MobilePlannerRepositoryRequest {
    repository_id: String,
    selected_draft_node_id: Option<String>,
    product_id: Option<String>,
}

pub(crate) async fn mobile_analyze_planner_repository(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(body): Json<MobilePlannerRepositoryRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match analyze_repository_for_planner(
        state.app_state.planner_service.clone(),
        &state.app_state.db,
        &state.app_state.artifact_base_path,
        session_id,
        body.repository_id,
        body.selected_draft_node_id,
        body.product_id,
    )
    .await
    {
        Ok(response) => Json(response).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_export_planner_proposal_packet(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<crate::services::planner_packet_snapshot::ProposalPacketInput>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::planner_packet_snapshot::render_proposal_packet(
        &state.app_state.db,
        body,
    )
    .await
    {
        Ok(packet) => Json(packet).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_export_planner_review_packet(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::planner_review_packet::build_planner_review_packet(
        state.app_state.planner_service.clone(),
        &state.app_state.db,
        session_id,
    )
    .await
    {
        Ok(packet) => Json(packet).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_validate_planner_draft(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::planner_validation::validate_planner_draft(
        state.app_state.planner_service.clone(),
        &state.app_state.db,
        session_id,
    )
    .await
    {
        Ok(summary) => Json(summary).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Deserialize)]
pub(crate) struct PlannerSuggestionsRequest {
    node: Option<crate::services::planner_suggestions::SuggestionNode>,
}

#[derive(Deserialize)]
pub(crate) struct PlannerMatchActionsRequest {
    node: Option<crate::services::planner_suggestions::SuggestionNode>,
    actions: Vec<serde_json::Value>,
}

pub(crate) async fn mobile_planner_match_actions(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<PlannerMatchActionsRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    Json(crate::services::planner_suggestions::relevant_actions(
        &body.actions,
        body.node.as_ref(),
    ))
    .into_response()
}

pub(crate) async fn mobile_planner_suggestions(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<PlannerSuggestionsRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    Json(crate::services::planner_suggestions::suggested_prompts(
        body.node.as_ref(),
    ))
    .into_response()
}

pub(crate) async fn mobile_submit_planner_turn(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(body): Json<MobilePlannerTurnRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match submit_planner_turn(
        state.app_state.planner_service.clone(),
        &state.app_state,
        session_id,
        body.user_input,
        body.selected_draft_node_id,
        body.product_id,
    )
    .await
    {
        Ok(response) => Json(response).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_submit_planner_voice_turn(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(body): Json<MobilePlannerTurnRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match crate::services::planner_voice_turn::submit_planner_voice_turn_guarded(
        state.app_state.planner_service.clone(),
        &state.app_state,
        session_id,
        body.user_input,
        body.selected_draft_node_id,
        body.product_id,
        body.expected_proposal_id,
    )
    .await
    {
        Ok(response) => Json(response).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_confirm_planner_turn(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    body: Bytes,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let (product_id, confirmation_kind, expected_proposal_id) = if body.is_empty() {
        (None, None, None)
    } else {
        match serde_json::from_slice::<MobilePlannerConfirmRequest>(&body) {
            Ok(body) => (
                body.product_id,
                body.confirmation_kind,
                body.expected_proposal_id,
            ),
            Err(_) => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "Invalid planner confirmation request",
                )
                    .into_response()
            }
        }
    };
    let confirmation = match crate::services::planner_text_turn::planner_confirmation_input(
        confirmation_kind.as_deref(),
    ) {
        Ok(value) => value,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    match crate::services::planner_text_turn::confirm_planner_turn(
        state.app_state.planner_service.clone(),
        &state.app_state,
        session_id,
        confirmation,
        product_id,
        expected_proposal_id,
    )
    .await
    {
        Ok(response) => Json(response).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_clear_planner_turn(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    match clear_planner_pending(
        state.app_state.planner_service.clone(),
        &state.app_state.db,
        session_id,
    )
    .await
    {
        Ok(info) => Json(info).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

pub(crate) async fn mobile_transcribe_audio(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileSpeechTranscriptionRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }

    let (default_provider_id, default_model_name, default_locale) =
        match crate::services::speech_service::resolve_transcription_defaults(&state.app_state.db)
            .await
        {
            Ok(values) => values,
            Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        };
    let default_model_name = crate::services::speech_service::compatible_speech_model_default(
        body.provider_id.as_deref(),
        default_provider_id.as_deref(),
        default_model_name,
    );
    let provider_id = body
        .provider_id
        .filter(|value| !value.trim().is_empty())
        .or(default_provider_id.filter(|value| !value.trim().is_empty()));
    let Some(provider_id) = provider_id else {
        return (
            StatusCode::BAD_REQUEST,
            "A speech transcription provider is required.",
        )
            .into_response();
    };
    let model_name = body
        .model_name
        .filter(|value| !value.trim().is_empty())
        .or(default_model_name);
    let model_name = match model_name {
        Some(model_name) => model_name,
        None => match crate::services::speech_service::default_transcription_model(
            &state.app_state.db,
            &provider_id,
        )
        .await
        {
            Ok(model_name) => model_name,
            Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        },
    };
    let request = SpeechToTextRequest {
        audio_bytes_base64: body.audio_bytes_base64,
        mime_type: body.mime_type,
        locale: body
            .locale
            .filter(|value| !value.trim().is_empty())
            .or(default_locale.filter(|value| !value.trim().is_empty())),
    };
    let provider = match model_repo::get_provider(&state.app_state.db, &provider_id).await {
        Ok(provider) => provider,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    let mode =
        match configured_transcription_mode(&state.app_state.db, &provider, &model_name).await {
            Ok(mode) => mode,
            Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
        };
    match transcribe_audio_with_provider_mode(&provider, &model_name, request, mode).await {
        Ok(response) => Json::<SpeechToTextResponse>(response).into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct MobileSpeechGenerationRequest {
    provider_id: String,
    model: String,
    text: String,
    voice: Option<String>,
    speed: Option<f32>,
}

pub(crate) async fn mobile_generate_speech(
    State(state): State<WebhookState>,
    headers: HeaderMap,
    Json(body): Json<MobileSpeechGenerationRequest>,
) -> impl IntoResponse {
    if let Err(response) = ensure_mobile_api_authorized(&state.app_state, &headers).await {
        return response;
    }
    let provider = match model_repo::get_provider(&state.app_state.db, &body.provider_id).await {
        Ok(provider) => provider,
        Err(error) => return (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    };
    match crate::services::speech_service::synthesize_remote_speech(
        &provider, body.model, body.text, body.voice, body.speed,
    )
    .await
    {
        Ok(audio) => (
            [
                (axum::http::header::CONTENT_TYPE, "audio/wav"),
                (axum::http::header::CACHE_CONTROL, "no-store"),
            ],
            audio,
        )
            .into_response(),
        Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
    }
}
