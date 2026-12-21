//! Native OAuth login for the optional Notion connection.
//!
//! The desktop app receives the authorization code on a loopback address and
//! exchanges it directly with Notion. OAuth credentials are supplied by the
//! user and stored by GPUI in the operating system credential store.
use super::*;
use reqwest::{blocking::Client, redirect::Policy};
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

pub const REDIRECT_URI: &str = "http://localhost:43827/callback";
const CLIENT_TIMEOUT: Duration = Duration::from_secs(30);
const LOGIN_TIMEOUT: Duration = Duration::from_secs(180);
const TOKEN_REFRESH_INTERVAL: u64 = 30 * 60;

#[derive(Clone, Serialize, Deserialize)]
pub struct StoredToken {
    pub access_token: String,
    // Temporary OAuth response data. Never serialize a signed media URL.
    #[serde(skip)]
    icon: Option<String>,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    refresh_after: u64,
}

impl StoredToken {
    fn new(access_token: String, refresh_token: Option<String>) -> Self {
        Self {
            access_token,
            icon: None,
            refresh_token,
            refresh_after: unix_time().saturating_add(TOKEN_REFRESH_INTERVAL),
        }
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.first() == Some(&b'{') {
            return serde_json::from_slice(bytes).context("Saved Notion credentials are invalid.");
        }
        Ok(Self {
            access_token: String::from_utf8(bytes.to_vec())
                .context("Saved Notion credentials are invalid.")?,
            refresh_token: None,
            icon: None,
            refresh_after: 0,
        })
    }

    pub fn cache_icon(&self, file: &Path) -> Option<String> {
        let raw = self.icon.as_deref()?;
        if raw.starts_with("https://") {
            let v = serde_json::json!({"type":"external","external":{"url":raw}});
            return media::Store::new(file).page_icon(&v).map(|p| p.path);
        }
        (raw.chars().count() <= 16
            && raw.chars().any(|c| !c.is_ascii())
            && !raw.contains(['/', ':', '\\']))
        .then(|| raw.to_owned())
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        if self.refresh_token.is_none() {
            return Ok(self.access_token.as_bytes().to_vec());
        }
        serde_json::to_vec(self).context("Could not encode Notion credentials.")
    }

    fn refresh_due(&self) -> bool {
        self.refresh_token.is_some() && self.refresh_after <= unix_time()
    }

    pub fn refresh_if_due(
        &mut self,
        client_id: &str,
        client_secret: &str,
        expected_bot: &str,
    ) -> Result<bool> {
        let Some(refresh_token) = self.refresh_token.as_deref() else {
            return Ok(false);
        };
        if self.refresh_after > unix_time() {
            return Ok(false);
        }
        validate_client(client_id, client_secret)?;
        let response = oauth_client()?
            .post("https://api.notion.com/v1/oauth/token")
            .basic_auth(client_id.trim(), Some(client_secret))
            .header("Notion-Version", api::VERSION)
            .json(&serde_json::json!({
                "grant_type": "refresh_token",
                "refresh_token": refresh_token,
            }))
            .send()
            .map_err(|_| anyhow::anyhow!("Could not reach Notion to renew the connection."))?;
        ensure!(
            response.status().is_success(),
            "Notion could not renew this connection (HTTP {}). Sign in again if it was revoked.",
            response.status().as_u16()
        );
        let value: Value = serde_json::from_reader(response.take(65_536))
            .context("Notion returned an invalid token renewal response.")?;
        let bot = api::id(value["bot_id"].as_str().unwrap_or_default())?;
        ensure!(
            bot == expected_bot,
            "Notion returned a different connection while renewing. Sign in again."
        );
        let access_token = value["access_token"]
            .as_str()
            .context("Notion did not return a renewed access token.")?;
        ensure!(
            !access_token.is_empty() && access_token.bytes().all(|b| b.is_ascii_graphic()),
            "Notion returned an invalid renewed access token."
        );
        self.access_token = access_token.to_owned();
        self.icon = value["workspace_icon"].as_str().map(str::to_owned);
        if let Some(refresh_token) = value["refresh_token"].as_str() {
            ensure!(
                (16..=2048).contains(&refresh_token.len())
                    && refresh_token.bytes().all(|b| b.is_ascii_graphic()),
                "Notion returned an invalid renewed refresh token."
            );
            self.refresh_token = Some(refresh_token.to_owned());
        }
        self.refresh_after = unix_time().saturating_add(TOKEN_REFRESH_INTERVAL);
        Ok(true)
    }
}

#[cfg(test)]
pub fn prepare_token(
    bytes: &[u8],
    oauth_config: Option<&(String, String)>,
    expected_bot: &str,
) -> Result<(String, Option<Vec<u8>>)> {
    let mut token = StoredToken::from_bytes(bytes)?;
    let renewed = renew(&mut token, oauth_config, expected_bot)?;
    Ok((token.access_token, renewed))
}
pub fn renew(
    token: &mut StoredToken,
    oauth_config: Option<&(String, String)>,
    expected_bot: &str,
) -> Result<Option<Vec<u8>>> {
    if !token.refresh_due() {
        return Ok(None);
    }
    let (client_id, client_secret) = oauth_config.context(
        "This Notion login needs renewal. Restore the OAuth client credentials in Settings.",
    )?;
    token.refresh_if_due(client_id, client_secret, expected_bot)?;
    Ok(Some(token.to_bytes()?))
}

fn unix_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

pub struct Login {
    listeners: Vec<TcpListener>,
    client_id: String,
    client_secret: String,
    state: String,
    cancel: Arc<AtomicBool>,
    pub url: String,
}

pub fn validate_client(client_id: &str, client_secret: &str) -> Result<()> {
    let id = client_id.trim();
    ensure!(
        Uuid::parse_str(id).is_ok(),
        "Copy the OAuth client ID from the Notion connection settings."
    );
    ensure!(
        (1..=2048).contains(&client_secret.len())
            && client_secret.bytes().all(|b| b.is_ascii_graphic()),
        "Copy the OAuth client secret without spaces or line breaks."
    );
    Ok(())
}

impl Login {
    pub fn start(client_id: String, client_secret: String) -> Result<Self> {
        validate_client(&client_id, &client_secret)?;
        // Notion requires a hostname. Browsers may choose either loopback family.
        let port = url::Url::parse(REDIRECT_URI)?
            .port()
            .context("Missing login port.")?;
        let mut listeners = Vec::new();
        for ip in [
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            IpAddr::V6(Ipv6Addr::LOCALHOST),
        ] {
            match TcpListener::bind((ip, port)) {
                Ok(listener) => {
                    listener.set_nonblocking(true)?;
                    listeners.push(listener);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                    bail!(
                        "Notion Phoenix's local login port is in use. Close the other login and retry."
                    )
                }
                // IPv6 may be disabled on this device.
                Err(_) => continue,
            }
        }
        ensure!(
            !listeners.is_empty(),
            "Could not open Notion Phoenix's local login port."
        );
        let state = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let cancel = Arc::new(AtomicBool::new(false));
        let mut authorization = url::Url::parse("https://api.notion.com/v1/oauth/authorize")?;
        authorization
            .query_pairs_mut()
            .append_pair("owner", "user")
            .append_pair("client_id", client_id.trim())
            .append_pair("redirect_uri", REDIRECT_URI)
            .append_pair("response_type", "code")
            .append_pair("state", &state);
        Ok(Self {
            listeners,
            client_id: client_id.trim().to_owned(),
            client_secret,
            state,
            cancel,
            url: authorization.into(),
        })
    }

    pub fn cancel_handle(&self) -> Arc<AtomicBool> {
        self.cancel.clone()
    }

    pub fn finish(self) -> Result<(String, StoredToken)> {
        let limit = Instant::now() + LOGIN_TIMEOUT;
        while Instant::now() < limit {
            if self.cancel.load(Ordering::Acquire) {
                bail!("Notion sign-in was cancelled.");
            }
            let mut connection = None;
            for listener in &self.listeners {
                match listener.accept() {
                    Ok(v) => {
                        connection = Some(v);
                        break;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                    Err(_) => bail!("Local sign-in was interrupted. Try again."),
                }
            }
            let Some((mut stream, peer)) = connection else {
                std::thread::sleep(Duration::from_millis(120));
                continue;
            };
            if !peer.ip().is_loopback() {
                continue;
            }
            stream.set_read_timeout(Some(Duration::from_secs(2)))?;
            let mut first = String::new();
            let mut request = BufReader::new((&stream).take(8192));
            if request.read_line(&mut first).is_err() {
                continue;
            }
            let Some(target) = first
                .strip_prefix("GET ")
                .and_then(|line| line.split_once(' '))
                .map(|(path, _)| path)
            else {
                continue;
            };
            let Some(query) = target.strip_prefix("/callback?") else {
                continue;
            };
            let params: std::collections::HashMap<_, _> =
                url::form_urlencoded::parse(query.as_bytes())
                    .into_owned()
                    .collect();
            if !constant_time_eq(
                params.get("state").map(String::as_str).unwrap_or_default(),
                &self.state,
            ) {
                browser_reply(
                    &mut stream,
                    "Sign-in could not be verified. Return to Notion Phoenix and retry.",
                );
                continue;
            }
            if params.contains_key("error") {
                browser_reply(
                    &mut stream,
                    "Sign-in was cancelled. You can close this tab.",
                );
                bail!("Notion sign-in was cancelled.");
            }
            let Some(code) = params.get("code") else {
                browser_reply(
                    &mut stream,
                    "Notion did not return a sign-in code. Return to Notion Phoenix and retry.",
                );
                continue;
            };
            if code.is_empty() || code.len() > 2048 || !code.bytes().all(|b| b.is_ascii_graphic()) {
                browser_reply(
                    &mut stream,
                    "Notion returned an invalid sign-in code. Return to Notion Phoenix and retry.",
                );
                continue;
            }
            browser_reply(
                &mut stream,
                "Notion Phoenix received your sign-in. You can close this tab.",
            );
            let token = exchange_code(&self.client_id, &self.client_secret, code)?;
            return validate_stored(token);
        }
        bail!("Sign-in timed out. Try again in Settings.")
    }
}

fn constant_time_eq(left: &str, right: &str) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.bytes()
        .zip(right.bytes())
        .fold(0_u8, |diff, (a, b)| diff | (a ^ b))
        == 0
}

fn browser_reply(stream: &mut TcpStream, message: &str) {
    let body = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Notion Phoenix sign-in</title></head><body style=\"font:16px system-ui;max-width:36rem;margin:12vh auto;padding:0 1.5rem\"><h1>Notion Phoenix sign-in</h1><p>{message}</p></body></html>"
    );
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(response.as_bytes());
}

fn oauth_client() -> Result<Client> {
    Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(CLIENT_TIMEOUT)
        .build()
        .context("Could not initialize Notion sign-in.")
}

fn exchange_code(client_id: &str, client_secret: &str, code: &str) -> Result<StoredToken> {
    let response = oauth_client()?
        .post("https://api.notion.com/v1/oauth/token")
        .basic_auth(client_id, Some(client_secret))
        .header("Notion-Version", api::VERSION)
        .json(&serde_json::json!({
            "grant_type": "authorization_code",
            "code": code,
            "redirect_uri": REDIRECT_URI,
        }))
        .send()
        .map_err(|_| anyhow::anyhow!("Could not reach Notion to finish sign-in."))?;
    ensure!(
        response.status().is_success(),
        "Notion rejected the sign-in code or OAuth credentials (HTTP {}). Check the client ID, secret and redirect URI.",
        response.status().as_u16()
    );
    let value: Value = serde_json::from_reader(response.take(65_536))
        .context("Notion returned an invalid sign-in response.")?;
    let access_token = value["access_token"]
        .as_str()
        .context("Notion did not return an access token.")?;
    let refresh_token = value["refresh_token"]
        .as_str()
        .map(|token| {
            ensure!(
                (16..=2048).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_graphic()),
                "Notion returned an invalid refresh token."
            );
            Ok::<String, anyhow::Error>(token.to_owned())
        })
        .transpose()?;
    let mut token = StoredToken::new(access_token.to_owned(), refresh_token);
    token.icon = value["workspace_icon"].as_str().map(str::to_owned);
    Ok(token)
}

pub fn validate(token: String) -> Result<(String, StoredToken)> {
    validate_stored(StoredToken::new(token, None))
}

fn validate_stored(token: StoredToken) -> Result<(String, StoredToken)> {
    let user = api::Notion::connect(token.access_token.clone())?.get("users/me")?;
    ensure!(
        user["type"] == "bot",
        "This token does not identify a Notion connection."
    );
    let bot = api::id(user["id"].as_str().unwrap_or_default())?;
    Ok((bot, token))
}

/*
 * The helpers above are deliberately kept separate from Notion API sync. OAuth
 * tokens are renewed by the settings controller and saved before a sync uses
 * them, so rotating refresh tokens survive app shutdowns and failed page jobs.
 */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirect_matches_setup_guide() -> Result<()> {
        let uri = url::Url::parse(REDIRECT_URI)?;
        assert_eq!(uri.host_str(), Some("localhost"));
        assert_eq!(uri.path(), "/callback");
        assert!(include_str!("../../GUIDE.md").contains(REDIRECT_URI));
        Ok(())
    }

    #[test]
    #[ignore = "requires the desktop login port to be free"]
    fn localhost_callback_checks_state_and_handles_cancel() -> Result<()> {
        let login = Login::start(Uuid::new_v4().to_string(), "test-only".into())?;
        let url = url::Url::parse(&login.url)?;
        assert!(
            url.query_pairs()
                .any(|(k, v)| k == "redirect_uri" && v == REDIRECT_URI)
        );
        let state = login.state.clone();
        let cancel = login.cancel_handle();
        let addresses = login
            .listeners
            .iter()
            .map(TcpListener::local_addr)
            .collect::<std::io::Result<Vec<_>>>()?;
        let worker = std::thread::spawn(move || login.finish());
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .build()?;
        for addr in addresses {
            assert!(addr.ip().is_loopback());
            let reply = client
                .get(format!(
                    "http://{addr}/callback?state=wrong&error=access_denied"
                ))
                .send()?
                .text()?;
            assert!(reply.contains("could not be verified"));
        }
        let reply = client
            .get(REDIRECT_URI)
            .query(&[("state", state.as_str()), ("error", "access_denied")])
            .send()?
            .text()?;
        cancel.store(true, Ordering::Release);
        assert!(reply.contains("cancelled"));
        let error = worker.join().unwrap().err().context("Unexpected sign-in")?;
        assert_eq!(error.to_string(), "Notion sign-in was cancelled.");
        Ok(())
    }

    #[test]
    fn token_storage_and_offline_validation() -> Result<()> {
        let raw = b"ntn_example_for_local_tests";
        let (token, replacement) = prepare_token(raw, None, "bot")?;
        assert_eq!(token.as_bytes(), raw);
        assert!(replacement.is_none());
        let pair = StoredToken::new(token, Some("local-test-refresh".into()));
        let bytes = pair.to_bytes()?;
        assert_eq!(
            StoredToken::from_bytes(&bytes)?.refresh_token,
            pair.refresh_token
        );
        assert!(validate_client("invalid", "example").is_err());
        assert!(validate_client(&Uuid::new_v4().to_string(), "two words").is_err());
        Ok(())
    }
}
