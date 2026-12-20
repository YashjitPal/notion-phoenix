//! Check the upstream repository for published builds. Never execute downloaded files.
use super::*;
use anyhow::{Context as _, Result, ensure};
use semver::Version;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    process::Command,
    time::Duration,
};

pub(super) const HIGHLIGHTS: [(&str, &str, &str); 3] = [
    (
        "sec-sort",
        "Fresh pages on open",
        "Check Notion when you return",
    ),
    (
        "panel",
        "Search from the tray",
        "Find pages with the window closed",
    ),
    (
        "page-export",
        "Image controls",
        "Hover to crop, resize or add a caption",
    ),
];
const REPO: &str = "YashjitPal/notion-phoenix";
const RELEASES: &str = "https://github.com/YashjitPal/notion-phoenix/releases";
const LIMIT: u64 = 200 * 1024 * 1024;
#[derive(Default)]
pub(super) struct Updates {
    busy: bool,
    message: String,
    latest: Option<Build>,
    preview: bool,
    restricted: bool,
}
#[derive(Clone, serde::Deserialize)]
struct Asset {
    name: String,
    id: u64,
    size: u64,
    digest: Option<String>,
}
#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    body: Option<String>,
    assets: Vec<Asset>,
}
#[derive(Clone)]
struct Build {
    version: Version,
    notes: String,
    asset: Option<Asset>,
    private: bool,
}

fn package() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "Notion-Phoenix-Windows-x64.zip",
        ("macos", "aarch64") => "Notion-Phoenix-macOS-arm64.dmg",
        ("macos", "x86_64") => "Notion-Phoenix-macOS-x64.dmg",
        ("linux", "x86_64") => "Notion-Phoenix-Linux-x64.tar.gz",
        _ => "",
    }
}
fn select(items: Vec<Release>, preview: bool, private: bool) -> Option<Build> {
    items
        .into_iter()
        .filter_map(|r| {
            let v = Version::parse(r.tag_name.strip_prefix('v').unwrap_or(&r.tag_name)).ok()?;
            if r.draft || (!preview && (r.prerelease || !v.pre.is_empty())) {
                return None;
            }
            let asset = r.assets.into_iter().find(|a| {
                !package().is_empty()
                    && a.name == package()
                    && a.size > 0
                    && a.size <= LIMIT
                    && a.digest
                        .as_deref()
                        .and_then(|d| d.strip_prefix("sha256:"))
                        .is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
            });
            Some(Build {
                version: v,
                notes: r.body.unwrap_or_default().chars().take(1200).collect(),
                asset,
                private,
            })
        })
        .max_by(|a, b| a.version.cmp_precedence(&b.version))
}
fn fetch(path: &str, private: bool, binary: bool) -> Result<Option<Vec<u8>>> {
    let accept = if binary {
        "application/octet-stream"
    } else {
        "application/vnd.github+json"
    };
    let limit = if binary { LIMIT } else { 8 * 1024 * 1024 };
    let mut data = Vec::new();
    if private {
        let mut cmd = Command::new("gh");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .env("GH_PROMPT_DISABLED", "1")
            .env_remove("GH_DEBUG")
            .args([
                "api",
                "--hostname",
                "github.com",
                "-H",
                &format!("Accept: {accept}"),
                &format!("repos/{REPO}/releases{path}"),
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .context("Install and sign in to GitHub CLI to access private releases.")?;
        let read = child
            .stdout
            .take()
            .unwrap()
            .take(limit + 1)
            .read_to_end(&mut data);
        let status = child.wait()?;
        read?;
        ensure!(
            status.success(),
            "GitHub CLI could not access the release. Check your sign-in and repository access."
        );
    } else {
        let client = reqwest::blocking::Client::builder()
            .user_agent(concat!("Notion-Phoenix/", env!("CARGO_PKG_VERSION")))
            .https_only(true)
            .timeout(Duration::from_secs(if binary { 180 } else { 20 }))
            .build()?;
        let response = client
            .get(format!(
                "https://api.github.com/repos/{REPO}/releases{path}"
            ))
            .header("Accept", accept)
            .send()
            .map_err(|_| anyhow::anyhow!("Could not reach GitHub. Check your connection."))?;
        if response.status().as_u16() == 404 {
            return Ok(None);
        }
        ensure!(
            response.status().is_success(),
            "GitHub returned {}. Try again later.",
            response.status()
        );
        response.take(limit + 1).read_to_end(&mut data)?;
    }
    ensure!(data.len() as u64 <= limit, "GitHub response too large.");
    Ok(Some(data))
}
enum Feed {
    Restricted,
    Published(Option<Build>),
}

fn lookup(private: bool, preview: bool) -> Result<Feed> {
    let Some(data) = fetch("?per_page=100", private, false)? else {
        return Ok(Feed::Restricted);
    };
    Ok(Feed::Published(select(
        serde_json::from_slice(&data)?,
        preview,
        private,
    )))
}

fn verified(data: &[u8], a: &Asset) -> bool {
    data.len() as u64 == a.size
        && a.digest.as_ref().is_some_and(|hash| {
            hash.eq_ignore_ascii_case(&format!("sha256:{:x}", Sha256::digest(data)))
        })
}
fn download(path: &std::path::Path, a: &Asset, private: bool) -> Result<()> {
    let data = fetch(&format!("/assets/{}", a.id), private, true)?
        .context("Release no longer accessible.")?;
    ensure!(
        verified(&data, a),
        "Package size or SHA-256 mismatch. Download discarded."
    );
    let mut f = std::fs::File::create_new(path).context("Choose a new file name.")?;
    if let Err(e) = f.write_all(&data).and_then(|_| f.sync_all()) {
        drop(f);
        let _ = std::fs::remove_file(path);
        return Err(e.into());
    }
    Ok(())
}

impl Nori {
    pub(super) fn update_available(&self) -> bool {
        self.settings.updates.latest.is_some()
    }
    pub(super) fn show_updates(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.open_settings(w, cx);
        self.go_settings(super::settings::UPDATES, None, w, cx)
    }
    pub(crate) fn start_updates(&mut self, cx: &mut Context<Self>) {
        if self.primary && self.workspace.preferences.check_updates {
            self.check_updates(false, cx)
        }
    }
    fn check_updates(&mut self, private: bool, cx: &mut Context<Self>) {
        let updates = &mut self.settings.updates;
        if updates.busy {
            return;
        }
        updates.busy = true;
        updates.message = "Checking GitHub…".into();
        let preview = updates.preview;
        let workspace = self.file.clone();
        cx.notify();
        cx.spawn(async move |weak, cx| {
            let result = cx.background_spawn(async move { lookup(private, preview) }).await;
            let _ = weak.update(cx, |s, cx| {
                if workspace != s.file { return; }
                let u = &mut s.settings.updates;
                u.busy = false;
                u.message = match result {
                    Err(e) => e.to_string(),
                    Ok(Feed::Restricted) => {
                        u.restricted = true;
                        "No public access to the repository. Check private releases with your signed-in GitHub CLI.".into()
                    }
                    Ok(Feed::Published(release)) => {
                        u.restricted = private;
                        u.latest = None;
                        let current = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
                        match release {
                            None => "No published releases in this channel.".into(),
                            Some(b) if b.version.cmp_precedence(&current).is_gt() => {
                                let mut message = format!("Version {} available", b.version);
                                if b.asset.is_none() { message.push_str(" · No verified package for this system."); }
                                u.latest = Some(b);
                                message
                            }
                            Some(_) => "You’re up to date.".into(),
                        }
                    }
                };
                cx.notify();
            });
        }).detach();
    }
    fn download_update(&mut self, cx: &mut Context<Self>) {
        let u = &mut self.settings.updates;
        if u.busy {
            return;
        }
        let Some(Build {
            asset: Some(asset),
            private,
            ..
        }) = u.latest.clone()
        else {
            return;
        };
        let dir = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_default();
        let picker = cx.prompt_for_new_path(&dir, Some(&asset.name));
        u.busy = true;
        let workspace = self.file.clone();
        cx.spawn(async move |weak, cx| {
            let selection = picker.await;
            let mut message = "Download cancelled.".to_owned();
            if let Ok(Ok(Some(path))) = selection {
                let _ = weak.update(cx, |s, cx| {
                    if workspace == s.file {
                        s.settings.updates.message = "Downloading and verifying…".into();
                        cx.notify()
                    }
                });
                let dest = path.clone();
                message = match cx
                    .background_spawn(async move { download(&dest, &asset, private) })
                    .await
                {
                    Ok(()) => {
                        let _ = cx.update(|cx| cx.reveal_path(&path));
                        "Verified SHA-256. Open the downloaded package to install.".into()
                    }
                    Err(e) => e.to_string(),
                };
            }
            let _ = weak.update(cx, |s, cx| {
                if workspace == s.file {
                    s.settings.updates.busy = false;
                    s.settings.updates.message = message;
                    cx.notify()
                }
            });
        })
        .detach();
    }
    pub(super) fn update_preferences(&self, cx: &mut Context<Self>) -> Div {
        let u = &self.settings.updates;
        let automatic = self.workspace.preferences.check_updates;
        let mut pane = column()
            .gap(px(14.))
            .flex_shrink_0()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(concat!("Notion Phoenix  ", env!("CARGO_PKG_VERSION"))),
            )
            .child(
                row()
                    .gap(px(10.))
                    .child(
                        button("check-release")
                            .bg(rgb(BLUE))
                            .text_color(rgb(0xffffff))
                            .child(if u.busy {
                                "Working…"
                            } else {
                                "Check for updates"
                            })
                            .on_click(cx.listener(|s, _, _, cx| s.check_updates(false, cx))),
                    )
                    .child(
                        button("releases")
                            .child("GitHub releases ↗")
                            .on_click(|_, _, cx| cx.open_url(RELEASES)),
                    ),
            )
            .when(!u.message.is_empty(), |el| {
                el.child(div().text_color(rgb(LABEL)).child(u.message.clone()))
            });
        if u.restricted {
            pane = pane.child(
                row().child(
                    button("check-private")
                        .border_1()
                        .border_color(rgba(SIDE_DIVIDER_COLOR))
                        .px(px(10.))
                        .child("Check using GitHub CLI")
                        .on_click(cx.listener(|s, _, _, cx| s.check_updates(true, cx))),
                ),
            );
        }
        if let Some(build) = &u.latest {
            if build.asset.is_some() {
                pane = pane.child(
                    row().child(
                        button("download-release")
                            .bg(rgb(BLUE))
                            .text_color(rgb(0xffffff))
                            .child(format!("Download {}", package()))
                            .on_click(cx.listener(|s, _, _, cx| s.download_update(cx))),
                    ),
                );
            }
            pane = pane.child(div().child(build.notes.clone()));
        }
        let toggle = |id: &'static str, enabled| {
            button(id)
                .border_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .px(px(10.))
                .child(if enabled { "On" } else { "Off" })
        };
        let startup = toggle("auto-check", automatic).on_click(cx.listener(|s, _, _, cx| {
            let prefs = &mut s.workspace.preferences;
            prefs.check_updates = !prefs.check_updates;
            s.save(cx);
            cx.notify();
        }));
        let preview = toggle("previews", u.preview).on_click(cx.listener(|s, _, _, cx| {
            let u = &mut s.settings.updates;
            if !u.busy {
                u.preview = !u.preview;
                u.latest = None;
                u.message.clear();
                cx.notify();
            }
        }));
        let notes = "New pages in connected workspaces queue for Notion. Pasted images show upload activity. Local pages now have a separate status.\n\nPhoenix keeps running in the system tray after you close the window. Open pages and pending edits take priority over background imports. Dialogs also dim the tab bar.\n\nEarlier in this series\nOpen nested pages in Phoenix, review pending changes under Notion sync, edit offline Markdown files and restore a workspace backup.";
        pane.child(
            row()
                .justify_between()
                .child("Check public releases on startup")
                .child(startup),
        )
        .child(
            row()
                .justify_between()
                .child("Include previews in this session")
                .child(preview),
        )
        .child(
            div()
                .mt(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("What’s new"),
        )
        .child(notes)
    }
}
#[cfg(test)]
mod tests {
    use super::{Asset, Digest, Sha256, download, fetch, package, select, verified};
    #[test]
    fn published_builds_only() {
        let list = || {
            serde_json::from_value(serde_json::json!([
 {"tag_name":"v5.0.0","draft":true,"prerelease":false,"assets":[]},
 {"tag_name":"v4.0.0","draft":false,"prerelease":true,"assets":[]},
 {"tag_name":"v3.0.0-beta","draft":false,"prerelease":false,"assets":[]},
 {"tag_name":"v2.0.1","draft":false,"prerelease":false,"assets":[{"id":1,"name":"wrong.zip","size":1},{"id":2,"name":package(),"size":1,"digest":"invalid"}]},
 {"tag_name":"v2.0.0","draft":false,"prerelease":false,"assets":[]}
 ])).unwrap()
        };
        let b = select(list(), false, false).unwrap();
        assert_eq!(b.version.to_string(), "2.0.1");
        assert!(b.asset.is_none());
        assert_eq!(
            select(list(), true, false).unwrap().version.to_string(),
            "4.0.0"
        );
    }
    #[test]
    fn reject_corrupt_assets() {
        let asset = Asset {
            name: package().into(),
            id: 12,
            size: 2,
            digest: Some(format!("sha256:{:x}", Sha256::digest(b"ok"))),
        };
        assert!(verified(b"ok", &asset));
        assert!(!verified(b"no", &asset));
        assert!(!verified(b"o", &asset));
    }
    #[test]
    #[ignore = "requires repository access via GitHub CLI"]
    fn authenticated_feed() {
        let data = fetch("?per_page=100", true, false).unwrap().unwrap();
        let b = select(serde_json::from_slice(&data).unwrap(), true, true).unwrap();
        let asset = b.asset.unwrap();
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        download(&dir, &asset, true).unwrap();
        let bytes = std::fs::read(&dir).unwrap();
        std::fs::remove_file(dir).unwrap();
        assert!(verified(&bytes, &asset));
    }
}
