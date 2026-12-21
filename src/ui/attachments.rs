//! Six-dot menu actions for images and imported attachment cards.
use super::*;
use crate::notion::{Presentation, media};

const IMAGE: &[&str] = &[
    "View original",
    "Copy image",
    "Download",
    "Align",
    "Caption",
    "Crop",
];
pub(super) fn has_glyph(name: &str) -> bool {
    IMAGE.contains(&name)
        || matches!(
            name,
            "Open in Notion" | "Copy source URL" | "Reset image" | "Replace"
        )
}

pub(super) fn options(block: &Block, linked: bool) -> Vec<&'static str> {
    let mut items = Vec::new();
    if block.image.is_some() {
        items.extend_from_slice(IMAGE);
        if !linked {
            items.push("Replace");
        }
        if block.image_layout.is_some() {
            items.push("Reset image");
        }
    } else {
        let source = block.card_href();
        if source.is_some() {
            items.extend(["View original", "Copy source URL"]);
        }
        if linked {
            items.push("Open in Notion");
        }
        if matches!(
            block.media_kind(),
            Some("audio" | "video" | "pdf" | "file" | "image")
        ) && source
            .as_ref()
            .map_or(linked, |url| url.starts_with("https://"))
        {
            items.push("Download");
        }
    }
    // Existing remote attachments cannot be deleted or moved by our sync engine.
    if linked {
        items.push(BLOCK_LINK);
    } else {
        items.extend(BLOCK_MANAGE);
    }
    items.push(THREAD_COMMENT);
    items
}

impl Nori {
    pub(super) fn attachment_action(
        &mut self,
        i: usize,
        name: &'static str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let b = &self.page().blocks[i];
        let key = b.key;
        let link = self.workspace.notion.get(&self.id());
        let block_url = link.and_then(|l| l.block_url(key));
        if !has_glyph(name) && !(name == BLOCK_LINK && block_url.is_some()) {
            return false;
        }
        if !options(b, link.is_some()).contains(&name) {
            return true;
        }
        let image = b.image.is_some();
        let source = b.card_href();
        let hosted = match (&b.presentation, link) {
            (Some(Presentation::Card { kind, remote, .. }), Some(l)) => {
                Some((l.bot.clone(), remote.clone(), kind.clone()))
            }
            _ => None,
        };
        self.popup = None;
        self.focus.focus(w, cx);
        cx.notify();
        if image {
            self.picture_action(
                key,
                if name == "View original" {
                    "Expand"
                } else {
                    name
                },
                self.menu_anchor,
                w,
                cx,
            );
            return true;
        }
        match name {
            "Copy source URL" | BLOCK_LINK => {
                if let Some(url) = if name == BLOCK_LINK {
                    block_url
                } else {
                    source
                } {
                    crate::clipboard::write(cx, ClipboardItem::new_string(url));
                    self.toasts.post("Link copied");
                }
            }
            "View original" | "Open in Notion" => {
                if let Some(url) = if name == "Open in Notion" {
                    block_url
                } else {
                    source
                } {
                    self.follow_link(&url, w, cx);
                } else {
                    self.toasts.post("This attachment has no Notion link");
                }
            }
            "Download" => {
                if let Some(url) = source {
                    self.save_attachment(url, w, cx);
                } else if let Some((expected, remote, kind)) = hosted {
                    if self.sync.busy || !self.primary || !self.sync.connected {
                        self.toasts
                            .post("Download from the connected main window after sync finishes");
                        return true;
                    }
                    // Resolve expiring URLs on demand. Never persist a signed URL
                    // or pass Notion credentials to the file host.
                    self.with_notion(
                        w,
                        cx,
                        move |token, bot| {
                            media::attachment_source(token, bot, expected, remote, kind)
                        },
                        |s, result, w, cx| {
                            match result {
                                Ok(url) => s.save_attachment(url, w, cx),
                                Err(_) => {
                                    s.toasts
                                        .post("Could not retrieve the attachment from Notion");
                                }
                            }
                            cx.notify();
                        },
                    );
                }
            }
            _ => {}
        }
        true
    }

    fn save_attachment(&mut self, url: String, w: &mut Window, cx: &mut Context<Self>) {
        let filename = url::Url::parse(&url).ok().and_then(|u| {
            let name = u.path_segments()?.next_back()?;
            (!name.is_empty()
                && name.len() < 150
                && !name.starts_with('.')
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)))
            .then(|| name.to_owned())
        });
        let picker = cx.prompt_for_new_path(
            &std::env::home_dir().unwrap_or_default(),
            Some(filename.as_deref().unwrap_or("attachment")),
        );
        cx.spawn_in(w, async move |this, cx| {
            let Ok(Ok(Some(dest))) = picker.await else {
                return;
            };
            let _ = this.update(cx, |s, cx| {
                s.toasts.post("Downloading attachment…");
                cx.notify();
            });
            let saved = cx
                .background_spawn(async move { media::download_attachment(&url, &dest).is_ok() })
                .await;
            let _ = this.update(cx, |s, cx| {
                s.toasts.post(if saved {
                    "Attachment downloaded"
                } else {
                    "Download failed. Check the connection, file name and 512 MiB limit."
                });
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::options;
    use crate::{
        Block,
        notion::{Presentation, media::Picture},
        reference::*,
    };

    #[test]
    fn media_actions_match_the_source() {
        let mut block = Block {
            image: Some(Picture {
                path: String::new(),
                width: 1,
                height: 1,
            }),
            ..Default::default()
        };
        let items = options(&block, false);
        for required in [
            "View original",
            "Copy image",
            "Align",
            "Caption",
            "Crop",
            "Download",
            "Replace",
            BLOCK_LINK,
            TABLE_DUP,
            THREAD_COMMENT,
        ] {
            assert!(items.contains(&required));
        }
        assert!(!items.contains(&TABLE_COLOR) && !items.contains(&BLOCK_TURN));
        assert!(!options(&block, true).contains(&"Replace"));
        block.image = None;
        for kind in [
            "video",
            "pdf",
            "audio",
            "file",
            "image",
            "embed",
            "link_preview",
            "bookmark",
            "child_page",
        ] {
            block.presentation = Some(Presentation::Card {
                kind: kind.into(),
                remote: String::new(),
                label: String::new(),
                symbol: String::new(),
            });
            if kind == "child_page" {
                assert!(block.media_kind().is_none());
                continue;
            }
            assert_eq!(block.media_kind(), Some(kind));
            let items = options(&block, true);
            assert!(
                !items.contains(&TABLE_COLOR)
                    && !items.contains(&BLOCK_TURN)
                    && !items.contains(&"Copy image")
            );
            assert!(!items.contains(&"Copy source URL") && !items.contains(&"View original"));
            assert!(items.contains(&"Open in Notion"));
            assert_eq!(
                items.contains(&"Download"),
                matches!(kind, "audio" | "video" | "file" | "pdf" | "image")
            );
            assert!(!options(&block, false).contains(&"Download"));
            block.text = "example".into();
            block.marks.apply(0..7, |style| {
                style.link = Some("https://example.com/clip".into())
            });
            let items = options(&block, false);
            assert!(items.contains(&"View original") && items.contains(&"Copy source URL"));
            assert_eq!(
                items.contains(&"Download"),
                matches!(kind, "audio" | "video" | "file" | "pdf" | "image")
            );
            block.marks = Default::default();
        }
    }
}
