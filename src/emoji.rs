//! The Notion Twemoji atlas supplies coordinates and a fallback for invalid vectors.
use crate::reference::{EMOJI_FREQUENCY, EMOJI_HALF_LIFE_MS, MEDIA_PALETTE, PICK_COLS};
use gpui::{RenderImage, Styled, canvas};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

#[derive(Deserialize)]
pub struct EmojiData {
    pub groups: Vec<(String, Vec<String>)>,
    pub tags: HashMap<String, Vec<String>>,
    pub names: HashMap<String, String>,
    pub positions: HashMap<String, [u32; 2]>,
    pub variations: HashMap<String, Vec<String>>,
}
pub static DATA: LazyLock<EmojiData> = LazyLock::new(|| {
    serde_json::from_str(include_str!("emoji.json")).expect("generated emoji data")
});
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Preferences {
    pub tone: Option<usize>,
    pub color: Option<usize>,
    #[serde(default)]
    pub recent_icons: Vec<String>,
    #[serde(default)]
    usage: std::collections::BTreeMap<String, Usage>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Usage {
    frequency: u32,
    last_ms: u64,
}

impl Preferences {
    pub fn color(&self) -> Option<usize> {
        self.color.filter(|i| *i < MEDIA_PALETTE.len())
    }
    pub fn tone(&self) -> Option<usize> {
        self.tone
            .filter(|i| *i < crate::reference::MEDIA_HANDS.len())
    }
    pub fn record(&mut self, symbol: &str, recents: &mut Vec<String>) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        if let Some(icon) = symbol.strip_prefix("icon:") {
            let key = icon.split(':').next().unwrap_or_default();
            self.recent_icons.retain(|k| k != key);
            self.recent_icons.insert(0, key.to_owned());
            self.recent_icons.truncate(2 * PICK_COLS as usize);
        } else if DATA.positions.contains_key(symbol) {
            self.record_emoji(symbol, recents, now);
        }
    }
    fn record_emoji(&mut self, symbol: &str, recents: &mut Vec<String>, now: u64) {
        let base = if self.tone().is_some() {
            canonical(symbol)
        } else {
            symbol
        };
        // Preserve the order of pre-frequency workspaces on the first write.
        if self.usage.is_empty() {
            for (i, key) in recents.iter().enumerate() {
                self.usage.insert(
                    key.clone(),
                    Usage {
                        frequency: 1,
                        last_ms: now.saturating_sub(i as u64 + 1),
                    },
                );
            }
        }
        for use_ in self.usage.values_mut() {
            let age = now.saturating_sub(use_.last_ms) as f64 / EMOJI_HALF_LIFE_MS as f64;
            use_.frequency = (use_.frequency as f64 * 0.5_f64.powf(age)).round() as u32;
        }
        let usage = self.usage.entry(base.to_string()).or_insert(Usage {
            frequency: 0,
            last_ms: now,
        });
        usage.frequency = usage.frequency.saturating_add(1);
        usage.last_ms = now;
        let mut ranked = self.usage.keys().cloned().collect::<Vec<_>>();
        ranked.sort_by_key(|k| {
            let u = &self.usage[k];
            std::cmp::Reverse((u.frequency, u.last_ms))
        });
        for k in ranked.drain(100.min(ranked.len())..) {
            self.usage.remove(&k);
        }
        ranked.truncate(2 * PICK_COLS as usize);
        *recents = ranked;
    }
    fn bonus(&self, emoji: &str) -> i64 {
        self.usage
            .get(emoji)
            .map_or(0, |u| i64::from(u.frequency) * EMOJI_FREQUENCY)
    }
}

pub fn canonical(symbol: &str) -> &str {
    if DATA.names.contains_key(symbol) {
        return symbol;
    }
    DATA.variations
        .iter()
        .find_map(|(key, variants)| variants.iter().any(|s| s == symbol).then_some(key.as_str()))
        .unwrap_or(symbol)
}

pub fn variation(key: &str, tone: Option<usize>) -> &str {
    let Some(index) = tone else { return key };
    let base = canonical(key);
    let Some(items) = DATA.variations.get(base) else {
        return base;
    };
    if index == 0 || (items.len() != 5 && base != "🤝") {
        return base;
    }
    items.get(index - 1).map_or(base, |s| s.as_str())
}

fn normalize(input: &str) -> String {
    let lower = input.to_lowercase().replace('_', " ");
    let mut out = String::new();
    let mut iter = lower.chars().peekable();
    while let Some(c) = iter.next() {
        if c == '-' && iter.peek().is_some_and(char::is_ascii_lowercase) {
            out.push(' ')
        } else if !(c == '-'
            && iter.peek().is_none()
            && out.ends_with(|c: char| c.is_ascii_alphanumeric()))
        {
            out.push(c)
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct Filter {
    query: String,
    colon: String,
    words: Vec<String>,
    compact: bool,
}
impl Filter {
    fn new(text: &str) -> Self {
        let query = normalize(text);
        let compact = query.encode_utf16().count() >= 3 && !query.contains(' ');
        let words = query.split_whitespace().map(str::to_owned).collect();
        let colon = format!(":{query}");
        Self {
            query,
            colon,
            words,
            compact,
        }
    }

    fn rank(&self, key: &str, keywords: &[String]) -> Option<i64> {
        if let Some(i) = self.query.find(key) {
            return Some(100 - self.query[..i].encode_utf16().count() as i64);
        }
        let mut exact = None;
        let mut prefix = None;
        let mut contains = false;
        for (i, s) in keywords.iter().enumerate() {
            let without;
            let word = if self.compact && s.contains(' ') {
                without = s.replace(' ', "");
                without.as_str()
            } else {
                s.as_str()
            };
            if word == self.colon {
                return Some(100 - i as i64);
            }
            if word == self.query && exact.is_none() {
                exact = Some((10 - i as i64) * 10)
            }
            if prefix.is_none() && word.starts_with(&self.query) {
                prefix = Some(10 - i as i64);
            }
            contains |= word.contains(&self.query);
        }
        if let Some(r) = exact.or(prefix) {
            return Some(r);
        }
        if self.words.len() > 1
            && self.words.iter().all(|q| {
                keywords
                    .iter()
                    .any(|keyword| keyword.split(' ').any(|w| w.starts_with(q)))
            })
        {
            return Some(self.words.len() as i64);
        }
        contains.then_some(1)
    }
}

pub type Group = (&'static str, Vec<&'static str>);
pub fn filtered(input: &str, prefs: &Preferences, columns: usize) -> Vec<Group> {
    let filter = Filter::new(input);
    let mut sections = Vec::new();
    let mut count = 0;
    for (name, items) in &DATA.groups {
        let mut entries: Vec<_> = items
            .iter()
            .filter_map(|key| {
                let score = filter.rank(key, &DATA.tags[key])? + prefs.bonus(key);
                Some((score, key.as_str()))
            })
            .collect();
        if !entries.is_empty() {
            entries.sort_by_key(|item| std::cmp::Reverse(item.0));
            count += entries.len();
            sections.push((name.as_str(), entries));
        }
    }
    if count == 0 {
        return vec![];
    }
    if count > columns * PICK_COLS as usize / 2 {
        return sections
            .into_iter()
            .map(|(name, list)| (name, list.into_iter().map(|(_, key)| key).collect()))
            .collect();
    }
    let mut entries = sections
        .into_iter()
        .flat_map(|(_, l)| l)
        .collect::<Vec<_>>();
    entries.sort_by_key(|item| std::cmp::Reverse(item.0));
    vec![("", entries.into_iter().map(|(_, key)| key).collect())]
}
static ATLAS: LazyLock<image::RgbaImage> = LazyLock::new(|| {
    image::load_from_memory_with_format(include_bytes!("twemoji.webp"), image::ImageFormat::WebP)
        .expect("pinned Twemoji atlas")
        .into_rgba8()
});
static TILES: LazyLock<Mutex<HashMap<[u32; 2], Arc<RenderImage>>>> =
    LazyLock::new(Default::default);

fn position(symbol: &str) -> Option<[u32; 2]> {
    DATA.positions
        .get(symbol)
        .or_else(|| DATA.positions.get(&format!("{symbol}\u{fe0f}")))
        .copied()
}

fn vector_source([x, y]: [u32; 2]) -> Option<&'static [u8]> {
    let pack = include_bytes!("twemoji.svgpack");
    let i = (x * 64 + y) as usize * 8;
    let pointer = |at| u32::from_le_bytes(pack[at..at + 4].try_into().unwrap()) as usize;
    let offset = pointer(i);
    let length = pointer(i + 4);
    pack.get(offset..offset + length)
        .filter(|bytes| !bytes.is_empty())
}

type RasterCache = HashMap<([u32; 2], u32), Arc<RenderImage>>;
static VECTORS: LazyLock<Mutex<RasterCache>> = LazyLock::new(Default::default);
fn vector(xy: [u32; 2], pixels: u32, renderer: &gpui::SvgRenderer) -> Option<Arc<RenderImage>> {
    let mut cache = VECTORS.lock().ok()?;
    let key = (xy, pixels);
    if let Some(frame) = cache.get(&key) {
        return Some(frame.clone());
    }
    let svg = renderer.parse_svg(vector_source(xy)?).ok()?;
    let side = gpui::DevicePixels(pixels as i32);
    let image = renderer
        .render_parsed(&svg, gpui::SvgSize::ExactSize(gpui::size(side, side)))
        .ok()?;
    // Allow a full picker viewport to stay resident at high DPI.
    if cache.len() >= 512 {
        cache.clear();
    }
    cache.insert(key, image.clone());
    Some(image)
}

fn tile([x, y]: [u32; 2]) -> Option<Arc<RenderImage>> {
    let mut tiles = TILES.lock().ok()?;
    Some(
        tiles
            .entry([x, y])
            .or_insert_with(|| {
                let side = crate::reference::EMOJI_VECTOR_MIN as u32;
                let pixels = image::imageops::crop_imm(
                    &*ATLAS,
                    (side + 2) * x + 1,
                    (side + 2) * y + 1,
                    side,
                    side,
                )
                .to_image();
                crate::ui::effects::texture(pixels)
            })
            .clone(),
    )
}
fn raster(xy: [u32; 2], pixels: u32, renderer: &gpui::SvgRenderer) -> Option<Arc<RenderImage>> {
    // GPUI samples a texture even for tiny sidebar icons. Rasterizing vectors at
    // device resolution avoids filtering the 32px atlas down a second time.
    vector(xy, pixels, renderer).or_else(|| tile(xy))
}

/// Resolve after GPUI rounds the layout to physical pixels. Off-screen picker
/// rows should never populate the vector cache or allocate texture tiles.
pub fn glyph(symbol: &str) -> Option<impl gpui::IntoElement> {
    let xy = position(symbol)?;
    Some(
        canvas(
            |_, _, _| (),
            move |bounds, _, w, cx| {
                if !bounds.intersects(&w.content_mask().bounds) {
                    return;
                }
                let scale = w.scale_factor();
                let side =
                    (f32::from(bounds.size.width.min(bounds.size.height)) * scale).round() as u32;
                if side == 0 {
                    return;
                }
                if let Some(image) = raster(xy, side, &cx.svg_renderer()) {
                    let size = gpui::px(side as f32 / scale);
                    let snap = |v: gpui::Pixels| {
                        gpui::px(((f32::from(v) * scale) - side as f32 / 2.).round() / scale)
                    };
                    let center = bounds.center();
                    let square = gpui::Bounds::new(
                        gpui::point(snap(center.x), snap(center.y)),
                        gpui::size(size, size),
                    );
                    let _ = w.paint_image(square, square, Default::default(), image, 0, false);
                }
            },
        )
        .size_full(),
    )
}
pub fn random() -> String {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as usize;
    let group = &DATA.groups[[3, 5, 4][seed % 3]].1;
    group[seed / 3 % group.len()].clone()
}
pub fn local_path(value: &str) -> Option<std::path::PathBuf> {
    let path = value.strip_prefix("file:")?;
    #[cfg(not(target_os = "windows"))]
    if !std::path::Path::new(path).is_absolute() || path.starts_with("//") {
        return None;
    }
    #[cfg(target_os = "windows")]
    if path.as_bytes().get(1..3) != Some(b":\\") || !path.as_bytes()[0].is_ascii_alphabetic() {
        return None;
    }
    Some(path.into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn keyword_ranking_matches_desktop() {
        use super::*;
        let mut p = Preferences::default();
        let first = |q: &str, prefs: &Preferences| filtered(q, prefs, 12)[0].1[0];
        // "squared katakana sa" also contains nasa after whitespace removal.
        assert_eq!(filtered("nasa", &p, 12)[0].1, ["🛰️", "🚀", "🈂️"]);
        assert_eq!(first("waving_hand", &p), "👋");
        assert_eq!(first("WAVING-hand", &p), "👋");
        assert_eq!(first("wavinghand", &p), "👋");
        assert_eq!(first("👋", &p), "👋");
        assert_eq!(first("rocket", &p), "🚀");
        let mut recents = Vec::new();
        p.record_emoji("🧑‍🚀", &mut recents, 1);
        assert_eq!(first("rocket", &p), "🧑‍🚀");
        assert!(filtered("a", &p, 12).len() > 1);
        assert!(filtered("not_an_emoji_kwd_12345", &p, 12).is_empty());
    }
    #[test]
    fn recent_weight_decay_and_variant_preference() {
        use super::*;
        let mut p = Preferences {
            tone: Some(3),
            ..Default::default()
        };
        let mut recents = Vec::new();
        for i in 0..4 {
            p.record_emoji("👋🏽", &mut recents, i);
        }
        p.record_emoji("🍎", &mut recents, 4);
        assert_eq!(recents, ["👋", "🍎"]);
        p.record_emoji("🍎", &mut recents, 4 + EMOJI_HALF_LIFE_MS);
        assert_eq!(p.bonus("👋"), 200);
        assert_eq!(recents, ["🍎", "👋"]);
        assert_eq!(variation("👋", p.tone()), "👋🏽");
        assert_eq!(variation("🤝", Some(2)), "🤝🏼");
        assert_eq!(variation("🤝", Some(0)), "🤝");
        for (i, key) in DATA.groups[0].1.iter().take(110).enumerate() {
            p.record_emoji(key, &mut recents, EMOJI_HALF_LIFE_MS + 50 + i as u64);
        }
        assert!(p.usage.len() <= 100);
        assert_eq!(recents.len(), 24);
    }
    #[test]
    fn desktop_sizes_use_source_vectors() {
        let renderer = gpui::SvgRenderer::new(std::sync::Arc::new(()));
        for &xy in super::DATA.positions.values() {
            assert!(super::vector_source(xy).unwrap().starts_with(b"<svg"));
        }
        for symbol in ["🚀", "❤️", "👋🏽", "🇬🇧", "1️⃣"] {
            let icon = super::raster(super::position(symbol).unwrap(), 98, &renderer).unwrap();
            assert_eq!(icon.size(0).width, gpui::DevicePixels(98));
            assert_eq!(
                icon.id,
                super::raster(super::position(symbol).unwrap(), 98, &renderer)
                    .unwrap()
                    .id
            );
        }
    }

    #[test]
    fn picker_uses_physical_resolution() {
        let renderer = gpui::SvgRenderer::new(std::sync::Arc::new(()));
        let xy = super::position("🚀").unwrap();
        for pixels in [16, 20, 24, 30, 32, 36, 48, 78, 97, 98, 117, 156] {
            let image = super::raster(xy, pixels, &renderer).unwrap();
            let side = gpui::DevicePixels(pixels as i32);
            assert_eq!(image.size(0), gpui::size(side, side));
            assert_eq!(image.as_bytes(0).unwrap()[3], 0, "transparent corner");
        }
    }
    #[test]
    fn atlas_bounds_and_aliases() {
        let data = &*super::DATA;
        let (w, h) = super::ATLAS.dimensions();
        assert_eq!(data.groups.iter().map(|g| g.1.len()).sum::<usize>(), 1843);
        assert!(
            data.positions
                .values()
                .all(|[x, y]| x * 34 + 33 <= w && y * 34 + 33 <= h)
        );
        assert!(
            data.groups
                .iter()
                .flat_map(|g| &g.1)
                .all(|k| data.names.contains_key(k) && data.positions.contains_key(k))
        );
        assert_eq!(
            super::tile(super::position("👋").unwrap()).unwrap().id,
            super::tile(super::position("👋").unwrap()).unwrap().id
        );
    }
}
