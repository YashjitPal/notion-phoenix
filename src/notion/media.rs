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
    api.picture(value).map(|p| p.path).unwrap_or_default()
}

pub fn paste(file: &Path, bytes: &[u8]) -> Result<Picture> {
    ensure!(bytes.len() <= 96 * 1024 * 1024, "Image too large");
    let dir = file.with_extension("media");
    let path = dir.join(format!("paste-{}.png", uuid::Uuid::new_v4()));
    save(&path, bytes, false)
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
        self.get(value, false)
    }
    pub fn cover(&mut self, value: &Value) -> Option<Picture> {
        self.get(value, true)
    }
    fn get(&mut self, value: &Value, cover: bool) -> Option<Picture> {
        let kind = value["type"].as_str()?;
        if !matches!(kind, "file" | "external" | "custom_emoji") {
            return None;
        }
        let result = value[kind]["url"]
            .as_str()
            .and_then(|s| self.load(s, kind, cover).ok());
        if result.is_none() {
            self.missing += 1;
        }
        result
    }
    fn load(&mut self, raw: &str, kind: &str, cover: bool) -> Result<Picture> {
        let url = Url::parse(raw)?;
        let mut identity = url.clone();
        if kind == "file" {
            identity.set_query(None);
        }
        let legacy = self.dir.join(format!("{}.png", hash(identity.as_str())));
        let path = if cover {
            self.dir
                .join(format!("{}.png", hash(("cover-v2", identity.as_str()))))
        } else {
            legacy.clone()
        };
        let cached = |p: &Path| -> Option<Picture> {
            let (width, height) = image::image_dimensions(p).ok()?;
            Some(Picture {
                path: format!("file:{}", p.display()),
                width,
                height,
            })
        };
        if cover && let Some(pic) = cached(&path.with_extension("gif")) {
            return Ok(pic);
        }
        if let Some(pic) = cached(&path) {
            return Ok(pic);
        }
        match self.fetch(url, &path, cover) {
            Err(_) if cover && let Some(prior) = cached(&legacy) => {
                self.missing += 1;
                Ok(prior)
            }
            other => other,
        }
    }
    fn fetch(&mut self, mut url: Url, path: &Path, cover: bool) -> Result<Picture> {
        for _ in 0..4 {
            ensure!(
                self.remaining > 0
                    && url.scheme() == "https"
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
                .timeout(Duration::from_secs(12))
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
            let limit = self.remaining.min(20 * 1024 * 1024);
            ensure!(
                response.content_length().unwrap_or(0) <= limit,
                "Media too large"
            );
            let mut bytes = Vec::new();
            response.take(limit + 1).read_to_end(&mut bytes)?;
            self.remaining = self.remaining.saturating_sub(bytes.len() as u64);
            ensure!(bytes.len() as u64 <= limit, "Media too large");
            return save(path, &bytes, cover);
        }
        bail!("Too many redirects")
    }
}

// Decode every frame under a shared budget before GPUI can load an animation.
// Re-encoding strips metadata, including any URLs embedded in the source.
fn animated_cover(bytes: &[u8], pixels: u64) -> Option<Vec<u8>> {
    use image::{
        AnimationDecoder,
        codecs::gif::{GifDecoder, GifEncoder, Repeat},
    };
    let decoder = GifDecoder::new(Cursor::new(bytes)).ok()?;
    let mut out = Vec::new();
    let mut count = 0;
    {
        let mut encoder = GifEncoder::new_with_speed(&mut out, 10);
        encoder.set_repeat(Repeat::Infinite).ok()?;
        for frame in decoder.into_frames() {
            count += 1;
            if count > 240 || count * pixels * 4 > 96 * 1024 * 1024 {
                return None;
            }
            encoder.encode_frame(frame.ok()?).ok()?;
        }
    }
    (count > 1).then_some(out)
}

fn save(path: &Path, bytes: &[u8], cover: bool) -> Result<Picture> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(10000);
    limits.max_image_height = Some(10000);
    limits.max_alloc = Some(128 * 1024 * 1024);
    let gif = cover && reader.format() == Some(image::ImageFormat::Gif);
    reader.limits(limits);
    let decoder = reader.into_decoder()?;
    use image::ImageDecoder;
    ensure!(
        decoder.total_bytes() <= 96 * 1024 * 1024,
        "Media dimensions too large"
    );
    let image = image::DynamicImage::from_decoder(decoder)?;
    let cap = if cover { 4096 } else { 2560 };
    let animation = if gif && image.width().max(image.height()) <= cap {
        animated_cover(bytes, u64::from(image.width()) * u64::from(image.height()))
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
    Ok(Picture {
        path: format!("file:{}", path.display()),
        width: image.width(),
        height: image.height(),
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
mod tests {
    use super::*;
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
        let out = animated_cover(&gif, 16).unwrap();
        use image::AnimationDecoder;
        assert_eq!(
            image::codecs::gif::GifDecoder::new(Cursor::new(out))?
                .into_frames()
                .collect_frames()?
                .len(),
            2
        );
        assert!(animated_cover(&gif, 16 * 1024 * 1024).is_none());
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
        let pic = save(&file, include_bytes!("../../assets/phoenix.png"), false)?;
        assert!(pic.width > 0 && pic.height > 0);
        assert!(save(&file, b"not an image", false).is_err());
        let loaded = store.load("https://example.com/a.png?signature=rotated", "file", false)?;
        assert_eq!(loaded.path, pic.path);
        assert!(
            store
                .load("http://127.0.0.1/image.png", "external", false)
                .is_err()
        );
        std::fs::remove_file(file)?;
        std::fs::remove_dir(store.dir)?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }
}
