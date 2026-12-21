//! Media requests never use the authenticated Notion client. Store only local
//! files and hashes, since signed URLs expire and may grant temporary access.
use super::*;
use std::{
    fs,
    io::{Cursor, Read},
    net::{IpAddr, ToSocketAddrs},
    path::PathBuf,
    time::Duration,
};
use url::Url;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    pub path: String,
    pub width: u32,
    pub height: u32,
}

pub(super) fn icon(api: &mut impl Api, value: &Value) -> String {
    symbol(value, |v| api.page_icon(v))
}

pub(super) fn callout_icon(api: &mut impl Api, value: &Value) -> String {
    // Callout image paths participate in the shared block fingerprint.
    symbol(value, |v| api.picture(v))
}

fn symbol(value: &Value, picture: impl FnOnce(&Value) -> Option<Picture>) -> String {
    let native = |name: &str, color: &str| {
        let key = name.replace([' ', '_'], "-").to_lowercase();
        format!("icon:{key}:{}", color.replace('_', "").to_lowercase())
    };
    if value["type"] == "icon"
        && let Some(name) = value["icon"]["name"].as_str()
    {
        return native(name, value["icon"]["color"].as_str().unwrap_or("gray"));
    }
    if let Some(raw) = value["external"]["url"].as_str()
        && let Ok(url) = Url::parse(raw)
        && matches!(
            url.host_str(),
            Some("www.notion.so" | "notion.so" | "www.notion.com" | "notion.com")
        )
        && let Some(key) = url
            .path()
            .strip_prefix("/icons/")
            .and_then(|s| s.strip_suffix(".svg"))
        && let Some((name, tint)) = key.rsplit_once('_')
    {
        return native(name, tint);
    }
    if value["type"] == "emoji" {
        return blocks::emoji(value);
    }
    picture(value).map(|p| p.path).unwrap_or_default()
}

pub fn paste(file: &Path, bytes: &[u8]) -> Result<Picture> {
    ensure!(bytes.len() <= 96 * 1024 * 1024, "Image too large");
    let dir = file.with_extension("media");
    let path = dir.join(format!("paste-{}.png", uuid::Uuid::new_v4()));
    save(&path, bytes, Purpose::Inline)
}

impl Picture {
    pub(crate) fn pasted(&self) -> bool {
        let Some(path) = crate::emoji::local_path(&self.path) else {
            return false;
        };
        path.file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("paste-"))
            .and_then(|n| n.strip_suffix(".png"))
            .is_some_and(|s| uuid::Uuid::parse_str(s).is_ok())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Purpose {
    Inline,
    Cover,
    Icon,
}

pub(super) struct Store {
    dir: PathBuf,
    remaining: u64,
    pub missing: usize,
}
impl Store {
    pub fn new(file: &Path) -> Self {
        Self {
            dir: file.with_extension("media"),
            remaining: 128 * 1024 * 1024,
            missing: 0,
        }
    }
    pub fn upload_bytes(&self, picture: &Picture) -> Result<Vec<u8>> {
        let path = crate::emoji::local_path(&picture.path).context("Missing image")?;
        ensure!(
            picture.pasted()
                && path.parent() == Some(&self.dir)
                && !fs::symlink_metadata(&path)?.is_symlink(),
            "Only pasted images in this workspace can be sent."
        );
        let mut bytes = Vec::new();
        fs::File::open(path)?
            .take(20_000_001)
            .read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() <= 20_000_000 && image::guess_format(&bytes)? == image::ImageFormat::Png,
            "Expected a PNG up to 20 MB."
        );
        Ok(bytes)
    }
    pub fn picture(&mut self, value: &Value) -> Option<Picture> {
        self.get(value, Purpose::Inline)
    }
    pub fn cover(&mut self, value: &Value) -> Option<Picture> {
        self.get(value, Purpose::Cover)
    }
    pub fn page_icon(&mut self, value: &Value) -> Option<Picture> {
        self.get(value, Purpose::Icon)
    }
    fn get(&mut self, value: &Value, purpose: Purpose) -> Option<Picture> {
        let kind = value["type"].as_str()?;
        if !matches!(kind, "file" | "external" | "custom_emoji") {
            return None;
        }
        let result = value[kind]["url"]
            .as_str()
            .and_then(|s| self.load(s, kind, purpose).ok());
        if result.is_none() {
            self.missing += 1;
        }
        result
    }
    fn load(&mut self, raw: &str, kind: &str, purpose: Purpose) -> Result<Picture> {
        let url = Url::parse(raw)?;
        let mut identity = url.clone();
        if kind == "file" {
            identity.set_query(None);
        }
        let legacy = self.dir.join(format!("{}.png", hash(identity.as_str())));
        // Legacy PNGs contain only frame zero. Re-fetch once, including for
        // extensionless CDN URLs, but keep the old icon as an offline fallback.
        let path = match purpose {
            Purpose::Inline => legacy.clone(),
            Purpose::Icon | Purpose::Cover => {
                let namespace = if purpose == Purpose::Icon {
                    "icon-v2"
                } else {
                    "cover-v2"
                };
                self.dir
                    .join(format!("{}.png", hash((namespace, identity.as_str()))))
            }
        };
        let cached = |p: &Path| -> Option<Picture> {
            let (width, height) = image::image_dimensions(p).ok()?;
            Some(Picture {
                path: format!("file:{}", p.display()),
                width,
                height,
            })
        };
        if purpose != Purpose::Inline
            && let Some(pic) = cached(&path.with_extension("gif"))
        {
            return Ok(pic);
        }
        if let Some(pic) = cached(&path) {
            return Ok(pic);
        }
        match self.fetch(url, &path, purpose) {
            Err(_)
                if purpose != Purpose::Inline
                    && let Some(prior) = cached(&legacy) =>
            {
                self.missing += 1;
                Ok(prior)
            }
            other => other,
        }
    }
    fn fetch(&mut self, url: Url, path: &Path, purpose: Purpose) -> Result<Picture> {
        ensure!(self.remaining > 0, "Media budget exhausted");
        let response = public_response(url, 12)?;
        let limit = self.remaining.min(20 * 1024 * 1024);
        ensure!(
            response.content_length().unwrap_or(0) <= limit,
            "Media too large"
        );
        let mut bytes = Vec::new();
        response.take(limit + 1).read_to_end(&mut bytes)?;
        self.remaining = self.remaining.saturating_sub(bytes.len() as u64);
        ensure!(bytes.len() as u64 <= limit, "Media too large");
        save(path, &bytes, purpose)
    }
}

// Both page images and explicit file downloads use a separate unauthenticated
// client. Revalidate the destination and pin public addresses on every hop.
fn public_response(mut url: Url, seconds: u64) -> Result<reqwest::blocking::Response> {
    for _ in 0..4 {
        ensure!(
            url.scheme() == "https"
                && url.port_or_known_default() == Some(443)
                && url.username().is_empty()
                && url.password().is_none(),
            "Unsupported media URL"
        );
        let host = url.domain().context("Expected media hostname")?;
        let addresses: Vec<_> = (host, 443)
            .to_socket_addrs()?
            .filter(|s| public(s.ip()))
            .collect();
        ensure!(!addresses.is_empty(), "No public media address");
        let response = reqwest::blocking::Client::builder()
            .https_only(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(host, &addresses)
            .timeout(Duration::from_secs(seconds))
            .build()?
            .get(url.clone())
            .send()?;
        if response.status().is_redirection() {
            url = url.join(
                response
                    .headers()
                    .get("location")
                    .context("Missing media location")?
                    .to_str()?,
            )?;
            continue;
        }
        ensure!(response.status().is_success(), "Media unavailable");
        return Ok(response);
    }
    bail!("Too many redirects")
}

pub(crate) fn attachment_source(
    token: String,
    bot: String,
    expected: String,
    remote: String,
    kind: String,
) -> Result<String> {
    ensure!(bot == expected, "Workspace changed");
    let id = api::id(&remote)?;
    let value = api::Notion::connect(token)?.get(&format!("blocks/{id}"))?;
    ensure!(
        value["type"] == kind
            && matches!(kind.as_str(), "pdf" | "file" | "audio" | "video" | "image"),
        "Attachment changed"
    );
    let data = &value[&kind];
    let source = match data["type"].as_str() {
        Some("file") => &data["file"]["url"],
        Some("external") => &data["external"]["url"],
        _ => bail!("No downloadable file"),
    };
    Ok(source.as_str().context("Missing attachment")?.to_owned())
}

pub(crate) fn download_attachment(source: &str, path: &Path) -> Result<()> {
    let response = public_response(Url::parse(source)?, 120)?;
    let size = response.content_length();
    save_attachment(response, size, path, 512 * 1024 * 1024)
}

fn save_attachment(reader: impl Read, size: Option<u64>, path: &Path, limit: u64) -> Result<()> {
    ensure!(size.unwrap_or(0) <= limit, "File too large");
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().context("Choose a destination")?)?;
    let received = std::io::copy(&mut reader.take(limit + 1), &mut temp)?;
    ensure!(
        received <= limit && size.is_none_or(|n| n == received),
        "Incomplete file"
    );
    temp.persist_noclobber(path)?;
    Ok(())
}

// Decode every frame under a shared budget before GPUI can load an animation.
// Re-encoding strips metadata, including any URLs embedded in the source.
fn animation(bytes: &[u8], format: image::ImageFormat, pixels: u64, icon: bool) -> Option<Vec<u8>> {
    use image::{
        AnimationDecoder, ImageFormat,
        codecs::gif::{GifDecoder, GifEncoder, Repeat},
    };
    let cursor = Cursor::new(bytes);
    let frames = match format {
        ImageFormat::Gif => GifDecoder::new(cursor).ok()?.into_frames(),
        ImageFormat::WebP if icon => {
            let decoder = image::codecs::webp::WebPDecoder::new(cursor).ok()?;
            if !decoder.has_animation() {
                return None;
            }
            decoder.into_frames()
        }
        ImageFormat::Png if icon => {
            let decoder = image::codecs::png::PngDecoder::new(cursor).ok()?;
            if !decoder.is_apng().ok()? {
                return None;
            }
            decoder.apng().ok()?.into_frames()
        }
        _ => return None,
    };
    let mut out = Vec::new();
    let mut count = 0u64;
    {
        let mut encoder = GifEncoder::new_with_speed(&mut out, 10);
        encoder.set_repeat(Repeat::Infinite).ok()?;
        for frame in frames {
            count += 1;
            if count > 240
                || (!icon && count * pixels * 4 > 96 * 1024 * 1024)
                || (icon && count * pixels * 4 > 512 * 1024 * 1024)
            {
                return None;
            }
            let mut frame = frame.ok()?;
            if icon {
                // Small icons can appear many times in the sidebar. Keep decoded
                // frame storage bounded even for full-resolution source GIFs.
                let delay = frame.delay();
                let (ms, den) = delay.numer_denom_ms();
                let delay = if ms / den < 10 {
                    image::Delay::from_numer_denom_ms(100, 1)
                } else {
                    delay
                };
                let mut buf = frame.into_buffer();
                if buf.width().max(buf.height()) > 160 {
                    buf = image::DynamicImage::ImageRgba8(buf)
                        .thumbnail(160, 160)
                        .into_rgba8();
                }
                frame = image::Frame::from_parts(buf, 0, 0, delay);
            }
            encoder.encode_frame(frame).ok()?;
        }
    }
    (count > 1).then_some(out)
}

fn save(path: &Path, bytes: &[u8], purpose: Purpose) -> Result<Picture> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(10000);
    limits.max_image_height = Some(10000);
    limits.max_alloc = Some(128 * 1024 * 1024);
    let format = reader.format();
    reader.limits(limits);
    let decoder = reader.into_decoder()?;
    use image::ImageDecoder;
    ensure!(
        decoder.total_bytes() <= 96 * 1024 * 1024,
        "Media dimensions too large"
    );
    let image = image::DynamicImage::from_decoder(decoder)?;
    let cap = if purpose == Purpose::Cover {
        4096
    } else {
        2560
    };
    let animation = if purpose != Purpose::Inline && image.width().max(image.height()) <= cap {
        format.and_then(|fmt| {
            animation(
                bytes,
                fmt,
                u64::from(image.width()) * u64::from(image.height()),
                purpose == Purpose::Icon,
            )
        })
    } else {
        None
    };
    let path = if animation.is_some() {
        path.with_extension("gif")
    } else {
        path.to_owned()
    };
    let image = if image.width().max(image.height()) > cap {
        image.resize(cap, cap, image::imageops::FilterType::Lanczos3)
    } else {
        image
    };
    fs::create_dir_all(path.parent().context("Missing media directory")?)?;
    let tmp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    if let Some(bytes) = animation {
        fs::write(&tmp, bytes)?;
    } else {
        image.save_with_format(&tmp, image::ImageFormat::Png)?;
    }
    fs::rename(tmp, &path)?;
    let (width, height) = image::image_dimensions(&path)?;
    Ok(Picture {
        path: format!("file:{}", path.display()),
        width,
        height,
    })
}

fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            !a.is_private()
                && !a.is_loopback()
                && !a.is_link_local()
                && !a.is_documentation()
                && !matches!(
                    a.octets(),
                    [0, _, _, _]
                        | [100, 64..=127, _, _]
                        | [192, 0, 0, _]
                        | [198, 18..=19, _, _]
                        | [224..=255, _, _, _]
                )
        }
        IpAddr::V6(a) => {
            matches!(a.segments()[0], 0x2000..=0x3fff)
                && !matches!(a.segments(), [0x2001, 0 | 0xdb8, ..] | [0x2002, ..])
        }
    }
}

#[cfg(test)]
pub(crate) fn sample_icon(file: &Path) -> Result<Picture> {
    let mut gif = Vec::new();
    image::codecs::gif::GifEncoder::new(&mut gif).encode_frames(
        [[240, 0, 0, 255], [0, 0, 240, 255]].map(|color| {
            image::Frame::from_parts(
                image::RgbaImage::from_pixel(200, 200, image::Rgba(color)),
                0,
                0,
                image::Delay::from_numer_denom_ms(180, 1),
            )
        }),
    )?;
    let mut store = Store::new(file);
    let url = "https://example.com/animated";
    let path = store.dir.join(format!("{}.png", hash(("icon-v2", url))));
    save(&path, &gif, Purpose::Icon)?;
    store.page_icon(&serde_json::json!({"type":"file","file":{"url":"https://example.com/animated?signature=rotated"}})).context("Missing cached icon")
}

#[cfg(test)]
mod tests {
    #[test]
    fn animated_page_icon_survives_cache_refresh() -> Result<()> {
        use image::AnimationDecoder;
        let tmp = tempfile::tempdir()?;
        let file = tmp.path().join("notes.json");
        let mut store = Store::new(&file);
        let legacy = store
            .dir
            .join(format!("{}.png", hash("https://example.com/animated")));
        let still = save(
            &legacy,
            include_bytes!("../../assets/phoenix.png"),
            Purpose::Inline,
        )?;
        let pic = sample_icon(&file)?;
        assert_eq!((pic.width, pic.height), (160, 160));
        assert!(pic.path.ends_with(".gif") && !pic.path.contains("signature"));
        let frames = image::codecs::gif::GifDecoder::new(Cursor::new(fs::read(
            crate::emoji::local_path(&pic.path).unwrap(),
        )?))?
        .into_frames()
        .collect_frames()?;
        assert_eq!(frames.len(), 2);
        assert_ne!(frames[0].buffer(), frames[1].buffer());
        let (n, d) = frames[0].delay().numer_denom_ms();
        assert_eq!(n / d, 180);
        assert_eq!(
            store
                .load("https://example.com/animated", "file", Purpose::Inline)?
                .path,
            still.path
        );
        let fallback = store
            .dir
            .join(format!("{}.png", hash("http://127.0.0.1/legacy")));
        let prior = save(
            &fallback,
            include_bytes!("../../assets/phoenix.png"),
            Purpose::Inline,
        )?;
        assert_eq!(
            store
                .load("http://127.0.0.1/legacy", "file", Purpose::Icon)?
                .path,
            prior.path
        );
        assert_eq!(store.missing, 1);
        Ok(())
    }

    use super::*;
    #[test]
    fn attachment_download_is_bounded_and_never_overwrites() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.pdf");
        let data = &b"test"[..];
        assert!(save_attachment(data, None, &path, 3).is_err());
        assert!(save_attachment(data, Some(7), &path, 8).is_err());
        assert!(!path.exists());
        save_attachment(data, Some(4), &path, 4)?;
        assert!(save_attachment(&b"new"[..], None, &path, 4).is_err());
        assert_eq!(fs::read(path)?, data);
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        Ok(())
    }

    #[test]
    fn bounded_animated_covers_keep_frames() -> Result<()> {
        let mut gif = Vec::new();
        image::codecs::gif::GifEncoder::new(&mut gif).encode_frames([30, 90].map(|v| {
            image::Frame::new(image::RgbaImage::from_pixel(
                4,
                4,
                image::Rgba([v, 0, 0, 255]),
            ))
        }))?;
        let out = animation(&gif, image::ImageFormat::Gif, 16, false).unwrap();
        use image::AnimationDecoder;
        assert_eq!(
            image::codecs::gif::GifDecoder::new(Cursor::new(out))?
                .into_frames()
                .collect_frames()?
                .len(),
            2
        );
        assert!(animation(&gif, image::ImageFormat::Gif, 16 * 1024 * 1024, false).is_none());
        Ok(())
    }

    #[test]
    fn media_is_cached_and_not_requested_from_private_hosts() -> Result<()> {
        for ip in [
            "127.0.0.1",
            "10.4.7.5",
            "169.254.1.2",
            "::1",
            "::ffff:127.0.0.1",
            "fe80::2",
            "fd00::1",
        ] {
            assert!(!public(ip.parse()?));
        }
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let mut store = Store::new(&dir.join("workspace.json"));
        let file = store
            .dir
            .join(format!("{}.png", hash("https://example.com/a.png")));
        let pic = save(
            &file,
            include_bytes!("../../assets/phoenix.png"),
            Purpose::Inline,
        )?;
        assert!(pic.width > 0 && pic.height > 0);
        assert!(save(&file, b"not an image", Purpose::Inline).is_err());
        let loaded = store.load(
            "https://example.com/a.png?signature=rotated",
            "file",
            Purpose::Inline,
        )?;
        assert_eq!(loaded.path, pic.path);
        assert!(
            store
                .load("http://127.0.0.1/image.png", "external", Purpose::Inline)
                .is_err()
        );
        std::fs::remove_file(file)?;
        std::fs::remove_dir(store.dir)?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }
}
