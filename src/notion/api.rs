use anyhow::{Result, bail, ensure};
use reqwest::{blocking::Client, redirect::Policy};
use serde_json::Value;
use std::{
    io::Read,
    thread::sleep,
    time::{Duration, Instant},
};

pub(super) const VERSION: &str = "2026-12-01";
const MAX_RESPONSE: u64 = 16 * 1024 * 1024;

pub(super) trait Api {
    fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value>;
    fn upload(&mut self, _key: super::BlockId, _picture: &super::media::Picture) -> Result<String> {
        bail!("Image uploads unavailable")
    }
    fn picture(&mut self, _value: &Value) -> Option<super::media::Picture> {
        None
    }
    fn page_icon(&mut self, value: &Value) -> Option<super::media::Picture> {
        self.picture(value)
    }
    fn cover(&mut self, value: &Value) -> Option<super::media::Picture> {
        self.picture(value)
    }
    fn missing(&self) -> usize {
        0
    }
    fn get(&mut self, path: &str) -> Result<Value> {
        self.request(path, None)
    }
}

pub(super) struct Notion {
    client: Client,
    token: String,
    pub uploads: super::Uploads,
    pub interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    remaining: u64,
    pub media: Option<super::media::Store>,
}

impl Notion {
    pub(super) fn check_interrupt(&self) -> Result<()> {
        ensure!(
            !self
                .interrupt
                .as_ref()
                .is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed)),
            "Refresh superseded."
        );
        Ok(())
    }
    pub(super) fn connect(token: String) -> Result<Self> {
        ensure!(
            token.len() >= 20 && token.len() <= 2048 && token.bytes().all(|c| c.is_ascii_graphic()),
            "Copy only the Notion token."
        );
        let client = Client::builder()
            .https_only(true)
            .redirect(Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| anyhow::anyhow!("Could not initialize HTTPS."))?;
        Ok(Self {
            client,
            token,
            uploads: Default::default(),
            interrupt: None,
            media: None,
            remaining: 64 * 1024 * 1024,
        })
    }
}

// Notion uses POST for queries as well as for creating comments. Keep the
// method decision in one place so a new endpoint can't default to a write.
fn method(path: &str, body: Option<&Value>) -> Result<reqwest::Method> {
    use reqwest::Method;
    match (path, body) {
        (_, None) => Ok(Method::GET),
        ("search" | "comments" | "file_uploads" | "pages", Some(_)) => Ok(Method::POST),
        (p, Some(_)) if p.starts_with("views/") && p.ends_with("/queries") => Ok(Method::POST),
        (p, Some(_))
            if p.starts_with("data_sources/")
                && p.split('?').next().is_some_and(|p| p.ends_with("/query")) =>
        {
            Ok(Method::POST)
        }
        (p, Some(_)) if p.starts_with("blocks/") || p.starts_with("pages/") => Ok(Method::PATCH),
        _ => bail!("Unknown Notion endpoint."),
    }
}

pub(super) fn validate_size(value: &Value) -> Result<()> {
    ensure!(
        serde_json::to_vec(value)?.len() <= 500_000,
        "This edit exceeds Notion’s 500 KB request limit. Split it into smaller edits."
    );
    Ok(())
}

// A server cooldown must survive the individual request and the next job.
// Never hold the mutex while waiting or park the UI thread.
static RESUME: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

pub(crate) fn cooldown() -> Option<Duration> {
    RESUME
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .and_then(|at| at.checked_duration_since(Instant::now()))
}

fn wait_seconds(status: u16, header: Option<&str>, blocked: bool) -> Option<u64> {
    if !matches!(status, 429 | 529) || blocked {
        return None;
    }
    Some(header.and_then(|v| v.parse().ok()).unwrap_or(3u64).max(1))
}

fn check_limit(response: reqwest::blocking::Response) -> Result<reqwest::blocking::Response> {
    let status = response.status().as_u16();
    if !matches!(status, 429 | 529) {
        return Ok(response);
    }
    let header = response
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let data: serde_json::Value = serde_json::from_reader(response.take(65536)).unwrap_or_default();
    let details = &data["additional_data"];
    let blocked = details["rate_limit_reason"] == "public_api_request_blocked";
    let Some(seconds) = wait_seconds(
        status,
        header
            .as_deref()
            .or_else(|| details["retry_after"].as_str()),
        blocked,
    ) else {
        bail!("Notion rejected this request. Check the connection’s access.");
    };
    let until = Instant::now()
        .checked_add(Duration::from_secs(seconds))
        .ok_or_else(|| anyhow::anyhow!("Invalid Notion retry time."))?;
    let mut resume = RESUME.lock().unwrap_or_else(|e| e.into_inner());
    *resume = Some(resume.map_or(until, |prev| prev.max(until)));
    bail!("Notion is busy (HTTP {status}). Retrying after {seconds} seconds.")
}

fn reserve_request(path: &str) -> Result<()> {
    use std::{
        collections::VecDeque,
        sync::{LazyLock, Mutex},
    };
    static REQUESTS: LazyLock<Mutex<(VecDeque<Instant>, Option<Instant>)>> =
        LazyLock::new(Default::default);
    let query = path.starts_with("data_sources/")
        && path
            .split('?')
            .next()
            .is_some_and(|s| s.ends_with("/query"));
    loop {
        ensure!(cooldown().is_none(), "Notion is busy. Waiting to retry.");
        let mut history = REQUESTS.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        while history
            .0
            .front()
            .is_some_and(|t| now.duration_since(*t) >= Duration::from_secs(60))
        {
            history.0.pop_front();
        }
        let mut until = now;
        if history.0.len() >= 175 {
            until = until.max(history.0[0] + Duration::from_secs(60));
        }
        // Allow short bursts, but avoid spending the minute's budget in one scan.
        if history.0.len() >= 14 {
            until = until.max(history.0[history.0.len() - 14] + Duration::from_secs(5));
        }
        if query && let Some(last) = history.1 {
            until = until.max(last + Duration::from_millis(350));
        }
        if until <= now {
            history.0.push_back(now);
            if query {
                history.1 = Some(now);
            }
            return Ok(());
        }
        drop(history);
        sleep(until.saturating_duration_since(Instant::now()));
    }
}

impl Api for Notion {
    fn upload(&mut self, key: super::BlockId, picture: &super::media::Picture) -> Result<String> {
        use reqwest::blocking::multipart::{Form, Part};
        let data = self
            .media
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No media directory"))?
            .upload_bytes(picture)?;
        let info = self.request("file_uploads", Some(&serde_json::json!({"mode":"single_part","filename":"image.png","content_type":"image/png"})))?;
        let id = id(info["id"].as_str().unwrap_or_default())?;
        let upload_id = uuid::Uuid::parse_str(&id)?.hyphenated().to_string();
        let path = format!("file_uploads/{upload_id}/send");
        let len = data.len() as u64;
        let part = Part::reader_with_length(
            UploadReader {
                bytes: std::io::Cursor::new(data),
                progress: self.uploads.get(&key).cloned(),
            },
            len,
        )
        .file_name("image.png")
        .mime_str("image/png")?;
        reserve_request(&path)?;
        let response = self
            .client
            .post(format!("https://api.notion.com/v1/{path}"))
            .header("Notion-Version", VERSION)
            .bearer_auth(&self.token)
            .multipart(Form::new().part("file", part))
            .send()
            .map_err(|_| anyhow::anyhow!("Could not send the image to Notion."))?;
        let response = check_limit(response)?;
        ensure!(
            response.status().is_success(),
            "Notion declined the image ({}). Check your plan’s file size limit and permissions.",
            response.status()
        );
        let saved: Value = serde_json::from_reader(response.take(1024 * 1024))?;
        ensure!(
            saved["status"] == "uploaded"
                && self::id(saved["id"].as_str().unwrap_or_default())? == id,
            "Image upload incomplete."
        );
        Ok(upload_id)
    }
    fn picture(&mut self, value: &Value) -> Option<super::media::Picture> {
        if self.check_interrupt().is_err() {
            self.media.as_mut()?.missing += 1;
            return None;
        }
        self.media.as_mut()?.picture(value)
    }
    fn page_icon(&mut self, value: &Value) -> Option<super::media::Picture> {
        if self.check_interrupt().is_err() {
            self.media.as_mut()?.missing += 1;
            return None;
        }
        self.media.as_mut()?.page_icon(value)
    }
    fn cover(&mut self, value: &Value) -> Option<super::media::Picture> {
        if self.check_interrupt().is_err() {
            self.media.as_mut()?.missing += 1;
            return None;
        }
        self.media.as_mut()?.cover(value)
    }
    fn missing(&self) -> usize {
        self.media.as_ref().map_or(0, |m| m.missing)
    }
    fn request(&mut self, path: &str, body: Option<&Value>) -> Result<Value> {
        let url = format!("https://api.notion.com/v1/{path}");
        let verb = method(path, body)?;
        if let Some(value) = body {
            validate_size(value)?;
        }
        {
            // Share a rolling budget across jobs. Allow short bursts for
            // metadata / check / write, while pacing data-source queries.
            self.check_interrupt()?;
            reserve_request(path)?;
            self.check_interrupt()?;
            let request = self.client.request(verb.clone(), &url);
            let r = match body {
                None => request,
                Some(v) => request.json(v),
            }
            .header("Notion-Version", VERSION)
            .bearer_auth(&self.token)
            .send()
            .map_err(|error| {
                if path == "pages" && !error.is_connect() {
                    anyhow::anyhow!(
                        "Notion did not confirm page creation. Check Notion before trying again."
                    )
                } else {
                    anyhow::anyhow!("Could not reach Notion. Check your network and retry.")
                }
            })?;
            let r = check_limit(r)?;
            match r.status().as_u16() {
                200 | 201 => {
                    let mut bytes = Vec::new();
                    let limit = self.remaining.min(MAX_RESPONSE);
                    r.take(limit + 1)
                        .read_to_end(&mut bytes)
                        .map_err(|_| anyhow::anyhow!("Interrupted Notion response."))?;
                    ensure!(
                        bytes.len() as u64 <= limit,
                        "Page is too large to sync safely."
                    );
                    self.remaining -= bytes.len() as u64;
                    serde_json::from_slice(&bytes)
                        .map_err(|_| anyhow::anyhow!("Invalid Notion response."))
                }
                400 if path == "pages" => bail!(
                    "Notion rejected the page destination. Choose a shared parent in Notion sync."
                ),
                403 if path == "pages" => {
                    bail!("Check Insert content permission and access to the selected parent page.")
                }
                401 => bail!("Notion rejected the token. Reconnect in Settings."),
                403 if path.starts_with("comments") => {
                    bail!("Enable read or insert comments for this Notion connection.")
                }
                403 if path.ends_with("/children") && body.is_some() => {
                    bail!("Enable insert content for this Notion connection.")
                }
                403 if verb == reqwest::Method::PATCH => {
                    bail!("Notion denied this edit. Check Update content and page access.")
                }
                403 => bail!("Notion denied access. Check Read content and page access."),
                404 => {
                    bail!("Notion item unavailable. Check the link and the connection’s access.")
                }
                409 => bail!("Notion reported an edit conflict. Check the page before retrying."),
                status => bail!("Notion request failed (HTTP {status})."),
            }
        }
    }
}

pub(super) fn id(s: &str) -> Result<String> {
    let id = s.replace('-', "");
    ensure!(
        id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid Notion ID."
    );
    Ok(id.to_ascii_lowercase())
}

pub fn page_id(input: &str) -> Result<String> {
    let input = input.trim();
    if let Ok(value) = id(input) {
        return Ok(value);
    }
    let invalid = || anyhow::anyhow!("Copy a Notion page link or page ID.");
    let url = url::Url::parse(input).map_err(|_| invalid())?;
    let host = url.host_str().ok_or_else(invalid)?;
    ensure!(
        url.scheme() == "https"
            && ["notion.so", "notion.site", "notion.com"]
                .iter()
                .any(|d| host == *d || host.ends_with(&format!(".{d}"))),
        "Copy a Notion page link or page ID."
    );
    // A database preview can identify the page in ?p= rather than the path.
    if let Some((_, value)) = url.query_pairs().find(|(k, _)| k == "p") {
        return id(&value);
    }
    let part = url
        .path()
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .ok_or_else(invalid)?;
    id(part).or_else(|_| {
        let suffix = part.rsplit('-').next().unwrap_or_default();
        if suffix.len() == 32 {
            id(suffix)
        } else {
            let suffix = part
                .get(part.len().saturating_sub(36)..)
                .ok_or_else(invalid)?;
            ensure!(
                uuid::Uuid::parse_str(suffix).is_ok(),
                "Copy a Notion page link or page ID."
            );
            id(suffix)
        }
    })
}

#[cfg(test)]
#[test]
fn selects_official_http_methods() {
    use reqwest::Method;
    let body = Some(&Value::Null);
    for path in [
        "search",
        "pages",
        "data_sources/abc/query",
        "data_sources/abc/query?filter_properties=Name",
        "comments",
    ] {
        assert_eq!(method(path, body).unwrap(), Method::POST);
    }
    for path in ["blocks/abc/children", "blocks/abc", "pages/abc"] {
        assert_eq!(method(path, body).unwrap(), Method::PATCH);
    }
    assert_eq!(method("comments?block_id=abc", None).unwrap(), Method::GET);
    assert!(method("unrecognized", body).is_err());
}

#[test]
fn server_delay_is_never_shortened() {
    assert_eq!(wait_seconds(429, Some("91"), false), Some(91));
    assert_eq!(wait_seconds(529, Some("15"), false), Some(15));
    assert_eq!(wait_seconds(429, None, false), Some(3));
    assert_eq!(wait_seconds(429, Some("4"), true), None);
    assert_eq!(wait_seconds(403, None, false), None);
}

struct UploadReader {
    bytes: std::io::Cursor<Vec<u8>>,
    progress: Option<std::sync::Arc<std::sync::atomic::AtomicU8>>,
}
impl std::io::Read for UploadReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.bytes.read(buf)?;
        if let Some(progress) = &self.progress {
            let length = self.bytes.get_ref().len().max(1) as u64;
            progress.store(
                (self.bytes.position() * 100 / length) as u8,
                std::sync::atomic::Ordering::Relaxed,
            );
        }
        Ok(n)
    }
}
#[test]
fn image_bytes_report_partial_and_complete_progress() {
    use std::sync::atomic::Ordering::Relaxed;
    let mut reader = UploadReader {
        bytes: std::io::Cursor::new(vec![8; 20]),
        progress: Some(Default::default()),
    };
    reader.read_exact(&mut [0; 5]).unwrap();
    assert_eq!(reader.progress.as_ref().unwrap().load(Relaxed), 25);
    reader.read_exact(&mut [0; 15]).unwrap();
    assert_eq!(reader.progress.unwrap().load(Relaxed), 100);
}
