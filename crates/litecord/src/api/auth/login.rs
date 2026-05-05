use serde::{Deserialize, Serialize};

use crate::api::*;

#[derive(Debug, Clone)]
pub struct AuthSuccess {
    pub token: String,
    pub user_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MfaMethod {
    Totp,
    Sms,
    Backup,
}

#[derive(Debug, Clone)]
pub enum AuthResult {
    Success(AuthSuccess),
    MfaRequired {
        ticket: String,
        login_instance_id: Option<String>,
        methods: Vec<MfaMethod>,
    },
    IpAuthRequired {
        login_instance_id: String,
    },
    RequiresAction {
        actions: Vec<String>,
    },
}

#[derive(Serialize)]
struct LoginRequest {
    login: String,
    password: String,
    undelete: bool,
}

#[derive(Deserialize)]
struct LoginResponse {
    user_id: Option<String>,
    token: Option<String>,
    //user_settings: Option<serde_json::Value>,
    required_actions: Option<Vec<String>>,
    ticket: Option<String>,
    login_instance_id: Option<String>,
    mfa: Option<bool>,
    totp: Option<bool>,
    sms: Option<bool>,
    backup: Option<bool>,
}

#[derive(Serialize)]
struct MfaRequest {
    code: String,
    ticket: String,
    login_instance_id: Option<String>,
    login_source: Option<String>,
    gift_code_sku_id: Option<String>,
}

#[derive(Deserialize)]
struct MfaResponse {
    token: Option<String>,
    user_id: Option<String>,
}

#[derive(Deserialize)]
struct FingerprintResponse {
    fingerprint: String,
}

#[derive(Deserialize)]
struct SmsSendResponse {
    phone: String,
}

const LAST_VERSION: &str = "1.0.9234";
const CHROME_VERSION: &str = "138.0.7204.251";
const ELECTRON_VERSION: &str = "37.6.0";
const APPLE_VERSION: &str = "537.36";

fn build_ua() -> String {
    format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/{APPLE_VERSION} \
         (KHTML, like Gecko) discord/{LAST_VERSION} Chrome/{CHROME_VERSION} \
         Electron/{ELECTRON_VERSION} Safari/{APPLE_VERSION}"
    )
}

pub fn build_anon_client() -> Result<reqwest::blocking::Client, ApiError> {
    use reqwest::blocking::ClientBuilder;
    use reqwest::cookie::Jar;
    use std::sync::Arc;

    ClientBuilder::new()
        .user_agent(build_ua())
        .cookie_provider(Arc::new(Jar::default()))
        .cookie_store(true)
        .build()
        .map_err(ApiError::Http)
}

fn discord_url(path: &str) -> String {
    format!("{}/v{}/{}", DISCORD_API, API_VERSION, path)
}

fn fetch_fingerprint(client: &reqwest::blocking::Client) -> Result<String, ApiError> {
    let resp = client.get(discord_url("experiments")).send()?;
    let status = resp.status();
    let text = resp.text()?;
    if !status.is_success() {
        return Err(ApiError::Discord {
            status: status.as_u16(),
            message: format!("Failed to fetch fingerprint: {text}"),
        });
    }
    let fp: FingerprintResponse = serde_json::from_str(&text).map_err(ApiError::Parse)?;
    Ok(fp.fingerprint)
}

fn post_json<B: Serialize, R: serde::de::DeserializeOwned>(
    client: &reqwest::blocking::Client,
    path: &str,
    body: &B,
    fingerprint: Option<&str>,
) -> Result<R, ApiError> {
    let mut req = client.post(discord_url(path)).json(body);
    if let Some(fp) = fingerprint {
        req = req.header("X-Fingerprint", fp);
    }
    let resp = req.send()?;
    let status = resp.status();
    let text = resp.text()?;
    if !status.is_success() {
        let message = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v["message"].as_str().map(str::to_owned))
            .unwrap_or_else(|| text.clone());
        return Err(ApiError::Discord {
            status: status.as_u16(),
            message,
        });
    }
    serde_json::from_str(&text).map_err(ApiError::Parse)
}

pub fn login(email: &str, password: &str) -> Result<(AuthResult, reqwest::blocking::Client, String), ApiError> {
    let client = build_anon_client()?;
    let fingerprint = fetch_fingerprint(&client)?;

    let response: LoginResponse = post_json(
        &client,
        "auth/login",
        &LoginRequest {
            login: email.to_string(),
            password: password.to_string(),
            undelete: false,
        },
        Some(&fingerprint),
    )?;

    let result = parse_login_response(response)?;
    Ok((result, client, fingerprint))
}

pub fn send_sms_code(client: &reqwest::blocking::Client, fingerprint: &str, ticket: &str) -> Result<String, ApiError> {
    #[derive(Serialize)]
    struct SmsSendRequest {
        ticket: String,
    }

    let url = discord_url("auth/mfa/sms/send");

    let body = SmsSendRequest {
        ticket: ticket.to_string(),
    };
    let body_json = serde_json::to_string(&body).unwrap_or_default();

    let mut req = client.post(&url).json(&body);
    if !fingerprint.is_empty() {
        req = req.header("X-Fingerprint", fingerprint);
    }

    let resp = req.send().map_err(ApiError::Http)?;
    let status = resp.status();

    let text = resp.text().map_err(ApiError::Http)?;

    if !status.is_success() {
        let message = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v["message"].as_str().map(str::to_owned))
            .unwrap_or_else(|| text.clone());
        return Err(ApiError::Discord {
            status: status.as_u16(),
            message,
        });
    }

    let parsed: SmsSendResponse = serde_json::from_str(&text).map_err(ApiError::Parse)?;
    Ok(parsed.phone)
}

pub fn send_mfa(
    client: &reqwest::blocking::Client,
    fingerprint: &str,
    ticket: &str,
    login_instance_id: Option<&str>,
    code: &str,
    mfa_type: &str,
) -> Result<AuthSuccess, ApiError> {
    let url = discord_url(&format!("auth/mfa/{mfa_type}"));

    let body = MfaRequest {
        code: code.to_string(),
        ticket: ticket.to_string(),
        login_instance_id: login_instance_id.map(str::to_string),
        login_source: None,
        gift_code_sku_id: None,
    };
    let body_json = serde_json::to_string(&body).unwrap_or_default();

    let mut req = client.post(&url).json(&body);
    if !fingerprint.is_empty() {
        req = req.header("X-Fingerprint", fingerprint);
    }

    let resp = req.send().map_err(ApiError::Http)?;
    let status = resp.status();
    let text = resp.text().map_err(ApiError::Http)?;

    if !status.is_success() {
        let message = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v["message"].as_str().map(str::to_owned))
            .unwrap_or_else(|| text.clone());
        return Err(ApiError::Discord {
            status: status.as_u16(),
            message,
        });
    }

    let response: MfaResponse = serde_json::from_str(&text).map_err(ApiError::Parse)?;
    parse_mfa_response(response)
}

fn parse_login_response(response: LoginResponse) -> Result<AuthResult, ApiError> {
    if response.mfa == Some(true) {
        if let Some(ticket) = response.ticket {
            let mut methods = Vec::new();
            if response.totp == Some(true) {
                methods.push(MfaMethod::Totp);
            }

            if response.sms == Some(true) {
                methods.push(MfaMethod::Sms);
            }

            if response.backup == Some(true) {
                methods.push(MfaMethod::Backup);
            }

            return Ok(AuthResult::MfaRequired {
                ticket,
                login_instance_id: response.login_instance_id,
                methods,
            });
        }
    }

    if let Some(login_instance_id) = response.login_instance_id {
        return Ok(AuthResult::IpAuthRequired { login_instance_id });
    }

    if let Some(actions) = response.required_actions {
        if !actions.is_empty() {
            return Ok(AuthResult::RequiresAction { actions });
        }
    }

    match (response.token, response.user_id) {
        (Some(token), Some(user_id)) => Ok(AuthResult::Success(AuthSuccess { token, user_id })),
        _ => Err(ApiError::Discord {
            status: 200,
            message: "Unexpected response: missing 'token' or 'user_id'.".to_owned(),
        }),
    }
}

fn parse_mfa_response(response: MfaResponse) -> Result<AuthSuccess, ApiError> {
    match response.token {
        Some(token) => Ok(AuthSuccess {
            token,
            user_id: response.user_id.unwrap_or_default(),
        }),
        None => Err(ApiError::Discord {
            status: 200,
            message: "MFA: missing token.".to_owned(),
        }),
    }
}
