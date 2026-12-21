use super::*;
use crate::spaces::Catalog;
use crate::{
    notion::{self, Mode, login},
    workspace::now,
};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

const OAUTH_CREDENTIAL_KEY: &str = "https://nori.local/notion-oauth";

pub(crate) struct SyncPanel {
    pub connected: bool,
    pub(super) checking: bool,
    pub(super) creating: Option<usize>,
    pub(super) offline_retry: bool,
    pub(crate) local_edits: Option<usize>,
    pub(super) uploading: Option<usize>,
    pub(super) refreshing: Option<usize>,
    pub(super) retry_at: u64,
    failures: u32,
    checked_icon: bool,
    yield_to_import: bool,
    pub(super) shared_drafts: HashMap<usize, (Entity<TextInput>, Option<String>)>,
    pub(super) comment_status: Option<(usize, String)>,
    pub(super) watching_comments: Option<(usize, u64)>,
    pub(super) db_search: HashMap<String, Entity<TextInput>>,
    pub(super) layouts: HashMap<String, bool>,
    pub(super) view_ids: HashMap<String, String>,
    pub(super) months: HashMap<String, jiff::civil::Date>,
    pub(super) sort: HashMap<String, bool>,
    pub(super) limits: HashMap<String, usize>,
    pub(crate) busy: bool,
    pub(super) adding: bool,
    pub(super) filter: Entity<TextInput>,
    pub(super) issues_only: bool,
    pub(super) expanded_link: Option<usize>,
    pub(super) show_manual: bool,
    pending_open: Option<(usize, String)>,
    pub(crate) pending_space: Option<usize>,
    pub(crate) pulling: bool,
    next_scan: u64,
    skipped: usize,
    first_error: Option<String>,
    seen: std::collections::HashSet<String>,
    sources: Vec<notion::database::Source>,
    pub(super) batch: std::collections::VecDeque<notion::Found>,
    pub(crate) message: String,
    pub(super) retry: HashMap<usize, u64>,
    pub(crate) pending_edits: watch::PendingEdits,
    pub(super) paused: HashMap<usize, String>,
    pub(crate) connect: ScrollHandle,
    pub(crate) add: ScrollHandle,
    oauth_client_id: Entity<TextInput>,
    oauth_client_secret: Entity<TextInput>,
    show_oauth: bool,
    oauth_config: Option<(String, String)>,
    cancel_login: Option<Arc<AtomicBool>>,
}

impl SyncPanel {
    pub(crate) fn new(cx: &mut Context<Nori>) -> Self {
        let oauth_client_id =
            cx.new(|cx| TextInput::new(String::new(), "OAuth client ID", true, cx));
        let oauth_client_secret = cx.new(|cx| {
            let mut input = TextInput::new(String::new(), "OAuth client secret", true, cx);
            input.masked = true;
            input
        });
        let filter =
            cx.new(|cx| TextInput::new(String::new(), "Find a linked page or database…", true, cx));
        cx.subscribe(&filter, |_, _, _: &Edit, cx| cx.notify())
            .detach();
        Self {
            filter,
            issues_only: false,
            expanded_link: None,
            show_manual: false,
            connected: false,
            checking: false,
            creating: None,
            offline_retry: false,
            local_edits: None,
            uploading: None,
            refreshing: None,
            retry_at: 0,
            failures: 0,
            checked_icon: false,
            yield_to_import: false,
            shared_drafts: Default::default(),
            comment_status: None,
            watching_comments: None,
            db_search: Default::default(),
            layouts: Default::default(),
            view_ids: Default::default(),
            months: Default::default(),
            sort: Default::default(),
            limits: Default::default(),
            busy: false,
            adding: false,
            pending_open: None,
            pending_space: None,
            pulling: false,
            next_scan: 0,
            skipped: 0,
            first_error: None,
            seen: Default::default(),
            sources: Vec::new(),
            batch: Default::default(),
            message: String::new(),
            retry: Default::default(),
            pending_edits: Default::default(),
            paused: Default::default(),
            connect: Default::default(),
            add: Default::default(),
            oauth_client_id,
            oauth_client_secret,
            show_oauth: false,
            oauth_config: None,
            cancel_login: None,
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    QueuePage,
    Parent(Option<usize>),
    Portal,
    ToggleOAuth,
    CopyRedirect,
    SignIn,
    SaveOAuth,
    ForgetOAuth,
    CancelLogin,
    Paste,
    Forget,
    Link,
    Database,
    Source(usize),
    HideSources,
    Import,
    Pause,
    Open(usize),
    Pull(usize),
    Send(usize),
    Auto(usize),
    Recover(usize),
    Unlink(usize),
}

pub(crate) mod watch;

pub(crate) fn retry_delay(failures: u32) -> u64 {
    (2u64 << failures.saturating_sub(1).min(4)).min(30)
}

#[cfg(test)]
pub(crate) fn next_auto(
    ws: &Workspace,
    active: usize,
    clock: u64,
    retry: &HashMap<usize, u64>,
) -> Option<(bool, u64, usize)> {
    let mut watch = watch::Watch::default();
    watch.show(1u64.into(), Some(active), true);
    watch.due(ws, clock, retry, watch::PendingEdits::default().get(ws))
}

pub(crate) fn plan_downloads(
    ws: &Workspace,
    mut pages: Vec<notion::Found>,
    clock: u64,
) -> std::collections::VecDeque<notion::Found> {
    let linked: HashMap<_, _> = ws
        .notion
        .iter()
        .map(|(id, l)| (l.remote.as_str(), (*id, l)))
        .collect();
    for (&id, link) in &ws.notion {
        if !link.automatic || !ws.live(id) || ws.pages[id].locked {
            continue;
        }
        if link.synced == 0 || clock.saturating_sub(link.synced) >= 3600 {
            pages.push(notion::Found {
                id: link.remote.clone(),
                database: link.database.is_some(),
                revision: String::new(),
            });
        }
        for child in &link.children {
            if !linked.contains_key(child.as_str()) {
                pages.push(notion::Found {
                    id: child.clone(),
                    database: false,
                    revision: String::new(),
                });
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    pages
        .into_iter()
        .filter(|item| {
            if ws.excluded.contains(&item.id) || !seen.insert(item.id.clone()) {
                return false;
            }
            let Some(&(id, link)) = linked.get(item.id.as_str()) else {
                return true;
            };
            if !link.automatic || !ws.live(id) || ws.pages[id].locked || link.dirty(&ws.pages[id]) {
                return false;
            }
            let age = clock.saturating_sub(link.synced);
            if item.database {
                age >= 300 || link.database.as_ref().is_some_and(|d| d.view_revision < 5)
            } else {
                link.missing > 0
                    || link.revision.is_empty()
                    || (!item.revision.is_empty() && link.revision != item.revision)
                    || age >= 3600
            }
        })
        .collect()
}

impl Nori {
    fn credential_key(&self, cx: &App) -> String {
        cx.try_global::<Catalog>().map_or_else(
            || crate::spaces::key(&self.file),
            |c| c.credential(c.active),
        )
    }
    pub(crate) fn start_sync(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.observe_pages(w, cx);
        if !self.primary || cfg!(test) {
            return;
        }
        let catalog = cx.global::<Catalog>();
        let expected = catalog.current().bot.clone();
        self.sync.checking = expected.is_some();
        let migrate = catalog.active == 0 && !catalog.entries.iter().any(|s| s.legacy_key);
        let stored =
            (migrate || expected.is_some()).then(|| cx.read_credentials(&self.credential_key(cx)));
        let oauth = cx.read_credentials(OAUTH_CREDENTIAL_KEY);
        cx.spawn_in(w, async move |weak, cx| {
            let saved = match stored {
                Some(task) => task.await.ok().flatten().map(|(bot, _)| bot),
                None => None,
            };
            let connected = expected.is_some() && saved == expected;
            let oauth_config = oauth.await.ok().flatten().and_then(|(username, bytes)| {
                serde_json::from_slice::<(String, String)>(&bytes)
                    .ok()
                    .or_else(|| {
                        String::from_utf8(bytes)
                            .ok()
                            .map(|secret| (username, secret))
                    })
            });
            let _ = cx.update(|w, cx| {
                weak.update(cx, |s, cx| {
                    s.sync.checking = false;
                    if migrate
                        && let Some(bot) = saved
                        && !s.sync.busy
                    {
                        match s.register_space(Some(bot), true, cx) {
                            Ok(i) => s.open_space(i, w, cx),
                            Err(e) => s.sync_message(
                                format!("Could not open your Notion workspace. {e}"),
                                cx,
                            ),
                        }
                        return;
                    }
                    if !s.sync.busy {
                        s.sync.connected = connected;
                    }
                    if connected
                        && let Some(bot) = expected.as_deref()
                        && s.workspace.configure_auto_sync(bot)
                    {
                        s.save(cx);
                    }
                    s.sync.oauth_config = oauth_config.clone();
                    if let Some((client_id, _)) = &oauth_config {
                        s.sync
                            .oauth_client_id
                            .update(cx, |input, cx| input.set(client_id.clone(), w, cx));
                    }
                    if connected && !s.workspace.pause_imports {
                        s.background_sync(w, cx);
                    }
                    cx.notify();
                })
            });
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(400))
                    .await;
                if cx
                    .update(|w, cx| weak.update(cx, |s, cx| s.background_sync(w, cx)))
                    .and_then(|result| result)
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }
    fn background_sync(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(writer) = cx.try_global::<crate::persistence::Writer>() {
            let error = writer.error();
            if (error.is_some()
                || self
                    .error
                    .as_ref()
                    .is_some_and(|s| s.starts_with("Could not save changes.")))
                && error != self.error
            {
                self.error = error;
                cx.notify();
            }
        }
        // A dismissed file picker or export error must not suspend the entire sync loop.
        if !self.sync.connected
            || self.sync.busy
            || self
                .error
                .as_deref()
                .is_some_and(|e| e.starts_with("Could not save changes."))
        {
            return;
        }
        let clock = now();
        if self.sync.adding && self.popup == Some(Popup::Settings) {
            return;
        }
        let id = self.id();
        if self.sync.retry_at > clock || notion::cooldown().is_some() {
            return;
        }
        let watch = self.watch(cx);
        let foreground = watch.foreground();
        if let Some(target) = watch.take(&self.workspace, clock, &self.sync.retry) {
            let remote = self.workspace.notion[&target].remote.clone();
            self.sync.batch.retain(|item| item.id != remote);
            self.sync.yield_to_import = true;
            self.run_sync(remote, Mode::Recheck, w, cx);
            return;
        }
        let due = watch.due(
            &self.workspace,
            clock,
            &self.sync.retry,
            self.sync.pending_edits.get(&self.workspace),
        );
        if let Some((false, _, target)) = due {
            let link = &self.workspace.notion[&target];
            let mode = if link.recover_from_notion {
                Mode::Recover
            } else {
                Mode::Auto
            };
            self.run_sync(link.remote.clone(), mode, w, cx);
            return;
        }
        if let Some(bot) = cx.global::<Catalog>().current().bot.as_deref()
            && let Some(target) = self.workspace.ready_page(bot, clock, &self.sync.retry)
        {
            self.start_creation(target, w, cx);
            return;
        }
        if self.popup != Some(Popup::ThreadList) {
            self.sync.watching_comments = None;
        } else if let Some((page, at)) = self.sync.watching_comments
            && page == id
            && clock >= at
        {
            self.refresh_shared_comments(w, cx);
            return;
        }
        let scan_due = !self.workspace.pause_imports && clock >= self.sync.next_scan;
        let pending = !self.sync.batch.is_empty() || scan_due;
        // Alternate visible reads and bulk imports. Writes always go first.
        if let Some((true, _, target)) = due
            && (!pending || !self.sync.yield_to_import)
        {
            let link = &self.workspace.notion[&target];
            self.sync.batch.retain(|item| item.id != link.remote);
            self.sync.yield_to_import = true;
            self.run_sync(link.remote.clone(), Mode::Auto, w, cx);
            return;
        }
        self.sync.yield_to_import = false;
        if !self.sync.batch.is_empty() {
            self.next_import(w, cx);
        } else if scan_due {
            self.import_shared(w, cx);
            self.sync.next_scan = clock + if foreground { 30 } else { 90 };
        }
    }
    fn start_creation(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        let pending = self.workspace.pending_pages[&id].clone();
        let request = pending.clone();
        let title = self.workspace.pages[id].title.clone();
        let file = self.file.clone();
        self.sync.creating = Some(id);
        self.with_notion(
            w,
            cx,
            move |token, bot| request.create(token, bot, &file, &title),
            move |s, result, _, cx| {
                s.sync.creating = None;
                match result.and_then(|link| s.workspace.bind_created(id, &pending, link)) {
                    Ok(()) => {
                        s.sync.paused.remove(&id);
                        s.sync.retry.remove(&id);
                        if let Some(parent) = pending.parent.as_ref() {
                            s.sync.batch.retain(|item| &item.id != parent);
                            if !s.workspace.pause_imports
                                && let Some(i) = s.workspace.local_target(parent)
                                && let Some(link) = s.workspace.notion.get(&i)
                                && link.automatic
                                && !link.dirty(&s.workspace.pages[i])
                            {
                                s.sync.batch.push_front(notion::Found {
                                    id: parent.clone(),
                                    database: false,
                                    revision: String::new(),
                                });
                            }
                        }
                        s.sync.message = "Page created. Syncing content…".into();
                        s.save(cx);
                    }
                    Err(e) => {
                        let msg = format!("{e:#}");
                        let retry = if msg.contains("Could not reach")
                            || msg.contains("HTTP 429")
                            || msg.contains("Notion is busy")
                        {
                            now() + 5
                        } else {
                            u64::MAX
                        };
                        s.sync.retry.insert(id, retry);
                        s.sync.paused.insert(id, msg.clone());
                        s.sync_message(msg, cx);
                    }
                }
            },
        );
    }
    fn sync_message(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.sync.busy = false;
        self.sync.message = message.into();
        cx.notify();
    }
    // Serialize account use across imports, edits and comments. Save a rotated
    // token pair before starting the actual work, even when that work fails.
    pub(super) fn with_notion<T: Send + 'static>(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce(String, String) -> anyhow::Result<T> + Send + 'static,
        finish: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Window, &mut Context<Self>) + 'static,
    ) {
        if !self.primary || self.sync.busy {
            return;
        }
        self.sync.busy = true;
        let key = self.credential_key(cx);
        let credentials = cx.read_credentials(&key);
        let expected_bot = cx.global::<Catalog>().current().bot.clone();
        let config = self.sync.oauth_config.clone();
        let file = self.file.clone();
        let need_icon = !self.sync.checked_icon && self.workspace.preferences.icon.is_empty();
        self.sync.checked_icon = true;
        cx.notify();
        cx.spawn_in(w, async move |weak, cx| {
            let result = async {
                let (bot, bytes) = credentials
                    .await
                    .ok()
                    .flatten()
                    .ok_or_else(|| anyhow::anyhow!("Connect to Notion first."))?;
                anyhow::ensure!(
                    expected_bot.as_ref() == Some(&bot),
                    "This login belongs to a different workspace."
                );
                let expected = bot.clone();
                let (token, renewed, profile) = cx
                    .background_spawn(async move {
                        let mut token = login::StoredToken::from_bytes(&bytes)?;
                        let renewed = login::renew(&mut token, config.as_ref(), &expected)?;
                        Ok::<_, anyhow::Error>((token.access_token.clone(), renewed, token))
                    })
                    .await?;
                if let Some(bytes) = renewed {
                    cx.update(|_, cx| cx.write_credentials(&key, &bot, &bytes))?
                        .await
                        .map_err(|_| {
                            anyhow::anyhow!(
                                "Could not save the renewed Notion login. Sign in again."
                            )
                        })?;
                }
                let icon = if need_icon {
                    cx.background_spawn(async move { profile.cache_icon(&file) })
                        .await
                } else {
                    None
                };
                if let Some(icon) = icon {
                    weak.update(cx, |s, cx| {
                        if s.workspace.preferences.icon.is_empty()
                            && s.file == cx.global::<Catalog>().file(cx.global::<Catalog>().active)
                        {
                            s.workspace.preferences.icon = icon;
                            s.save(cx);
                        }
                    })?;
                }
                cx.background_spawn(async move { work(token, bot) }).await
            }
            .await;
            let _ = cx.update(|w, cx| {
                weak.update(cx, |s, cx| {
                    s.sync.busy = false;
                    s.sync.offline_retry = result.as_ref().err().is_some_and(|e| {
                        let msg = format!("{e:#}");
                        msg.contains("Could not reach")
                            || msg.contains("Interrupted Notion response")
                            || msg.contains("Could not send the image")
                    });
                    if s.sync.offline_retry {
                        s.sync.failures = s.sync.failures.saturating_add(1);
                        s.sync.retry_at = now() + retry_delay(s.sync.failures);
                        s.sync.next_scan = s.sync.retry_at;
                    } else {
                        s.sync.retry_at = 0;
                        s.sync.failures = 0;
                    }
                    finish(s, result, w, cx);
                    if let Some(i) = s.sync.pending_space.take() {
                        s.open_space(i, w, cx);
                    } else if let Some((from, remote)) = s.sync.pending_open.take()
                        && s.id() == from
                        && s.popup.is_none()
                    {
                        s.open_database_row(remote, w, cx);
                    }
                    cx.notify();
                })
            });
        })
        .detach();
    }
    pub(super) fn draft_shared(
        &mut self,
        reply: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.id();
        let entry = self.sync.shared_drafts.entry(id).or_insert_with(|| {
            let input = cx.new(|cx| {
                let mut q = TextInput::new(String::new(), "Write a shared comment…", false, cx);
                q.composer = true;
                q
            });
            (input, None)
        });
        entry.1 = reply;
        entry
            .0
            .update(cx, |q, cx| q.focus_at(q.content.len(), w, cx));
        cx.notify();
    }
    pub(super) fn post_shared(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.id();
        if self.sync.busy
            || !self.primary
            || !self.sync.connected
            || self.popup != Some(Popup::ThreadList)
        {
            return;
        }
        let Some((editor, reply)) = self.sync.shared_drafts.get(&id).cloned() else {
            return;
        };
        let body = editor.read(cx).content.to_string();
        if body.trim().is_empty() {
            return;
        }
        let Some(target) = self
            .workspace
            .notion
            .get(&id)
            .and_then(|l| l.comment_target(None).ok())
        else {
            return;
        };
        let post = target.clone();
        let text = body.clone();
        let thread = reply.clone();
        self.sync.watching_comments = None;
        self.sync.comment_status = Some((id, "Posting to Notion…".into()));
        self.with_notion(
            w,
            cx,
            move |token, bot| post.post(token, bot, thread, text),
            move |s, result, _, cx| {
                let Some(link) = s
                    .workspace
                    .notion
                    .get_mut(&id)
                    .filter(|l| l.includes(&target))
                else {
                    return;
                };
                match result {
                    Ok(comment) => {
                        let comments = link.comments.entry(target.id).or_default();
                        if !comments.iter().any(|x| x.id == comment.id) {
                            comments.push(comment);
                        }
                        if s.sync.shared_drafts.get(&id).is_some_and(|(q, r)| {
                            q == &editor && *r == reply && q.read(cx).content.as_ref() == body
                        }) {
                            s.sync.shared_drafts.remove(&id);
                        }
                        s.sync.comment_status = Some((id, "Posted to Notion".into()));
                        s.sync.watching_comments = Some((id, now() + 3));
                        s.save(cx);
                    }
                    Err(e) => s.sync.comment_status = Some((id, e.to_string())),
                }
                cx.notify();
            },
        );
    }
    pub(super) fn refresh_shared_comments(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.id();
        if !self.primary || !self.sync.connected || self.popup != Some(Popup::ThreadList) {
            return;
        }
        if self.sync.busy {
            self.sync.watching_comments = Some((id, 0));
            self.sync.comment_status = Some((id, "Waiting for sync…".into()));
            cx.notify();
            return;
        }
        self.sync.watching_comments = None;
        let Some(target) = self
            .workspace
            .notion
            .get(&id)
            .and_then(|l| l.comment_target(None).ok())
        else {
            return;
        };
        self.sync.comment_status = Some((id, "Checking for comments…".into()));
        let query = target.clone();
        self.with_notion(
            w,
            cx,
            move |token, bot| query.read(token, bot),
            move |s, result, _, cx| {
                let Some(link) = s
                    .workspace
                    .notion
                    .get_mut(&id)
                    .filter(|l| l.includes(&target))
                else {
                    return;
                };
                match result {
                    Ok(data) => {
                        let message = if data.is_empty() {
                            "No open page comments".into()
                        } else {
                            format!("{} shared comments", data.len())
                        };
                        if link.comments.get(&target.id) != Some(&data) {
                            link.comments.insert(target.id, data);
                            s.save(cx);
                        }
                        s.sync.comment_status = Some((id, message));
                        if s.popup == Some(Popup::ThreadList) && s.id() == id {
                            s.sync.watching_comments = Some((id, now() + 10));
                        }
                    }
                    Err(e) => s.sync.comment_status = Some((id, e.to_string())),
                }
                cx.notify();
            },
        );
    }
    fn import_shared(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.sync.busy || !self.sync.connected || self.offline(cx) {
            return;
        }
        let manual = self.workspace.pause_imports;
        self.sync.message = "Finding pages shared with your connection…".into();
        self.sync.next_scan = now() + 60;
        self.sync.pulling = true;
        self.sync.skipped = 0;
        self.sync.first_error = None;
        self.sync.seen.clear();
        let interrupt = (!manual).then(|| self.watch(cx).reading(None));
        let parents = self.workspace.unresolved_databases();
        let need_name = self
            .workspace
            .preferences
            .name
            .starts_with("Notion workspace ");
        self.with_notion(
            w,
            cx,
            move |token, _| notion::discover(token, parents, need_name, interrupt),
            move |s, pages, _, cx| {
                s.sync.pulling = false;
                s.watch(cx).finished();
                if pages
                    .as_ref()
                    .is_err_and(|e| format!("{e:#}").contains("Refresh superseded."))
                {
                    s.sync.next_scan = now() + 2;
                    s.sync_message("Checking the open page first.", cx);
                    return;
                }
                if !manual && s.workspace.pause_imports {
                    return;
                }
                let (name, pages) = match pages {
                    Ok(v) => v,
                    Err(e) => return s.sync_message(e.to_string(), cx),
                };
                if let Some(name) = name.filter(|name| !name.trim().is_empty())
                    && s.workspace
                        .preferences
                        .name
                        .starts_with("Notion workspace ")
                    && !(s.popup == Some(Popup::Settings) && s.settings.page == 1)
                {
                    s.workspace.preferences.name = name;
                    s.save(cx);
                }
                s.sync.batch = plan_downloads(&s.workspace, pages, now());
                s.sync.seen = s.sync.batch.iter().map(|p| p.id.clone()).collect();
                let n = s.sync.batch.len();
                let message = if n > 0 {
                    format!("Queued {n} shared items. You can keep working.")
                } else if s.workspace.notion.is_empty() {
                    "No shared pages found yet. Check page access in Notion.".into()
                } else {
                    "Shared pages are up to date.".into()
                };
                s.sync_message(message, cx);
            },
        );
    }
    fn choose_database(&mut self, remote: String, w: &mut Window, cx: &mut Context<Self>) {
        self.sync.sources.clear();
        self.sync.message = "Loading data sources…".into();
        self.with_notion(
            w,
            cx,
            move |token, _| notion::database::sources(token, remote),
            |s, result, _, cx| match result {
                Ok(sources) => {
                    s.sync.sources = sources;
                    s.sync_message("Choose a data source to link as a table.", cx);
                }
                Err(e) => s.sync_message(e.to_string(), cx),
            },
        );
    }
    fn next_import(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.sync.pending_space.is_some() {
            return;
        }
        while let Some(item) = self.sync.batch.pop_front() {
            if self.workspace.excluded.contains(&item.id) {
                continue;
            }
            if let Some((&id, link)) = self
                .workspace
                .notion
                .iter()
                .find(|(_, link)| link.remote == item.id)
                && (!link.automatic || self.sync.retry.get(&id).is_some_and(|&at| at > now()))
            {
                continue;
            }
            let job = if item.database {
                self.workspace.database_job(item.id)
            } else {
                self.workspace.notion_job(item.id, Mode::Pull)
            };
            if let Ok(job) = job {
                self.sync.pulling = true;
                self.start_job(Ok(job), false, w, cx);
                return;
            }
        }
    }
    fn run_sync(&mut self, remote: String, mode: Mode, w: &mut Window, cx: &mut Context<Self>) {
        if self.sync.busy {
            return;
        }
        let job = self.workspace.notion_job(remote, mode);
        self.start_job(job, false, w, cx);
    }

    fn start_job(
        &mut self,
        job: anyhow::Result<notion::Job>,
        open: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.sync.busy {
            return;
        }
        let job = match job {
            Ok(job) => job,
            Err(e) => {
                self.sync.batch.clear();
                return self.sync_message(e.to_string(), cx);
            }
        };
        let background = self.sync.pulling;
        let deferred = notion::Found {
            id: job.remote.clone(),
            database: job.database,
            revision: String::new(),
        };
        let prior = job.id;
        let mode = job.mode;
        self.sync.refreshing = prior.filter(|_| mode == Mode::Recheck);
        self.sync.uploading = prior.filter(|&id| {
            matches!(mode, Mode::Auto | Mode::Send)
                && self.workspace.notion[&id].dirty(&self.workspace.pages[id])
        });
        let uploads: notion::Uploads = self
            .sync
            .uploading
            .into_iter()
            .flat_map(|id| &self.workspace.pages[id].blocks)
            .filter(|b| b.image.as_ref().is_some_and(|p| p.pasted()))
            .map(|b| (b.key, Default::default()))
            .collect();
        self.watch(cx).uploads = uploads.clone();
        let interrupt = if background
            || (matches!(mode, Mode::Recheck | Mode::Auto) && self.sync.uploading.is_none())
        {
            Some(self.watch(cx).reading(prior))
        } else {
            None
        };
        let file = self.file.clone();
        if background {
            self.sync.message = format!(
                "Downloading shared content · {} remaining",
                self.sync.batch.len() + 1
            );
        } else if !matches!(mode, Mode::Auto | Mode::Recheck) {
            self.sync.message = "Syncing with Notion…".into();
        }
        self.with_notion(
            w,
            cx,
            move |token, bot| job.run(token, bot, &file, uploads, interrupt),
            move |s, result, w, cx| {
                s.sync.pulling = false;
                s.watch(cx).uploads.clear();
                let publishing = s.sync.uploading.take().is_some();
                s.sync.refreshing = None;
                s.watch(cx).finished();
                let sent = result.as_ref().map_or(0, |u| u.sent);
                let page_count = s.workspace.pages.len();
                let before = prior.and_then(|id| s.workspace.pages.get(id).cloned());
                match result.and_then(|update| s.workspace.apply_notion(update)) {
                    Ok(id) => {
                        let link = &s.workspace.notion[&id];
                        let split = prior.is_some() && link.saved_draft == Some(page_count)
                            && s.workspace.pages.len() > page_count;
                        if split && mode == Mode::Auto {
                            s.toasts.post("Both copies added blocks. Your edits are in a local draft. Open Notion sync to review.");
                        }
                        s.workspace.excluded.remove(&link.remote);
                        if !s.workspace.pause_imports || (background && !s.sync.batch.is_empty()) {
                            for remote in &link.children {
                                if !s.workspace.excluded.contains(remote)
                                    && s.sync.seen.insert(remote.clone())
                                    && !s.workspace.notion.values().any(|l| &l.remote == remote)
                                {
                                    s.sync.batch.push_back(notion::Found {
                                        id: remote.clone(),
                                        database: false,
                                        revision: String::new(),
                                    });
                                }
                            }
                        }
                        s.sync.retry.remove(&id);
                        s.sync.paused.remove(&id);
                        let changed = before.as_ref() != Some(&s.workspace.pages[id]);
                        if changed {
                            s.editor_state.history.remove(&id);
                            if id == s.id() {
                                s.editor_state.replay = true;
                                s.rebuild(w, cx);
                            }
                        }
                        if changed
                            || split
                            || publishing
                            || sent > 0
                            || !matches!(mode, Mode::Auto | Mode::Recheck)
                            || s.workspace.notion[&id].database.is_some()
                            || s.sync.local_edits == Some(id)
                        {
                            s.save(cx);
                        }
                        let message = if s.error.is_some() {
                            "Could not save sync changes to disk.".into()
                        } else if split {
                            "Local draft saved. The connected page now syncs with Notion.".into()
                        } else if sent > 0 {
                            format!(
                                "Sent {sent} {} to Notion.",
                                if sent == 1 { "change" } else { "changes" }
                            )
                        } else if changed && let Some(index) = &s.workspace.notion[&id].database {
                            format!("Downloaded {} database rows.", index.count())
                        } else if changed {
                            "Downloaded the Notion page.".into()
                        } else {
                            "Up to date.".into()
                        };
                        if background {
                            if s.sync.batch.is_empty() {
                                s.sync_message(
                                    format!(
                                        "{} linked items. Background download complete.",
                                        s.workspace.notion.len()
                                    ),
                                    cx,
                                );
                            } else {
                                s.sync_message(
                                    format!(
                                        "Downloaded {} · {} remaining",
                                        s.workspace.pages[id].name(),
                                        s.sync.batch.len()
                                    ),
                                    cx,
                                );
                            }
                        } else if !matches!(mode, Mode::Auto | Mode::Recheck) || changed || sent > 0
                        {
                            if s.popup != Some(Popup::Settings)
                                && !matches!(mode, Mode::Auto | Mode::Recheck)
                            {
                                s.toasts.post(message.clone());
                            }
                            s.sync_message(message, cx);
                        }
                        if background
                            && prior.is_none()
                            && s.workspace.notion.len() == 1
                            && s.id() == 0
                            && s.workspace.pages.len() == 2
                            && s.page().title.is_empty()
                            && s.page().blocks.len() == 1
                            && s.page().blocks[0].text.is_empty()
                            && s.page().edited.is_none()
                            && s.popup.is_none()
                            && s.library_view().is_none()
                            && s.focus.is_focused(w)
                        {
                            s.open(id, false, w, cx);
                        }
                        if open && s.error.is_none() {
                            s.open(id, true, w, cx);
                        }
                    }
                    Err(e) => {
                        let message = format!("{e:#}");
                        if message.contains("Refresh superseded.") {
                            if background && !s.workspace.pause_imports {
                                s.sync.batch.push_back(deferred);
                            }
                            return;
                        }
                        if background
                            && (s.sync.offline_retry || notion::cooldown().is_some())
                            && !s.workspace.pause_imports
                        {
                            s.sync.batch.push_front(deferred);
                            return;
                        }
                        if background {
                            s.sync.skipped += 1;
                            s.sync.first_error.get_or_insert(message.clone());
                            s.sync_message(
                                format!("Skipped an item · {} remaining", s.sync.batch.len()),
                                cx,
                            );
                            return;
                        }
                        if let Some(id) = prior {
                            let transient = message.contains("changed during download")
                                || message.contains("Local edits arrived")
                                || message.contains("Could not reach")
                                || s.sync.offline_retry
                                || message.contains("HTTP 5")
                                || message.contains("HTTP 429")
                                || message.contains("Notion is busy");
                            s.sync
                                .retry
                                .insert(id, now() + if transient { 3 } else { 120 });
                            if transient && mode == Mode::Recheck {
                                s.watch(cx).request(id);
                            }
                            if !transient
                                && matches!(mode, Mode::Auto | Mode::Recheck)
                                && !s.sync.paused.contains_key(&id)
                            {
                                s.toasts.post("Sync paused. Check Settings → Notion sync.");
                            }
                            if !transient {
                                s.sync.paused.insert(id, message.clone());
                            }
                        }
                        if s.popup != Some(Popup::Settings)
                            && !matches!(mode, Mode::Auto | Mode::Recheck)
                        {
                            s.toasts.post(message.clone());
                        }
                        s.sync_message(message, cx);
                    }
                }
            },
        );
    }
    pub(super) fn open_database_row(
        &mut self,
        remote: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((&id, _)) = self
            .workspace
            .notion
            .iter()
            .find(|(_, l)| l.remote == remote)
        {
            if self.workspace.live(id) {
                self.open(id, true, w, cx);
            } else {
                self.toasts
                    .post("Restore the linked page from Trash first.");
            }
            return;
        }
        if !self.primary || !self.sync.connected || self.workspace.excluded.contains(&remote) {
            self.toasts
                .post("Link this page in Settings → Notion sync in the main window.");
            cx.notify();
            return;
        }
        if self.sync.busy {
            self.sync.pending_open = Some((self.id(), remote));
            self.toasts.post("Opening page after the current sync…");
            cx.notify();
            return;
        }
        self.sync.batch.retain(|item| item.id != remote);
        self.start_job(self.workspace.notion_job(remote, Mode::Pull), true, w, cx);
    }
    fn sync_action(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(action, Action::Pause) {
            self.workspace.pause_imports = !self.workspace.pause_imports;
            self.sync.batch.clear();
            self.sync.next_scan = 0;
            if !self.workspace.pause_imports {
                self.follow_page(w, cx);
            }
            self.sync.message = if self.workspace.pause_imports {
                "Background downloads paused."
            } else {
                "Checking shared pages…"
            }
            .into();
            self.save(cx);
            return;
        }
        if matches!(action, Action::CancelLogin) {
            if let Some(cancel) = self.sync.cancel_login.take() {
                cancel.store(true, Ordering::Release);
                self.sync.message = "Cancelling Notion sign-in…".into();
                cx.notify();
            }
            return;
        }
        if (self.sync.busy
            && !matches!(
                action,
                Action::Pause | Action::CancelLogin | Action::Open(_)
            ))
            || !self.primary
        {
            return;
        }
        let text = |cx: &App| {
            crate::clipboard::read(cx)
                .and_then(|c| c.text())
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        match action {
            Action::QueuePage => {
                let id = self.id();
                if self.workspace.notion.contains_key(&id) || !self.sync.connected {
                    return;
                }
                self.sync.retry.remove(&id);
                self.sync.paused.remove(&id);
                if let Some(bot) = cx.global::<Catalog>().current().bot.clone() {
                    self.workspace.retry_creation(id, bot);
                    self.sync.message = "Queued for Notion.".into();
                }
                self.save(cx);
            }
            Action::Parent(parent) => {
                self.workspace.new_page_parent = parent
                    .and_then(|id| self.workspace.notion.get(&id))
                    .filter(|l| l.database.is_none())
                    .map(|l| l.remote.clone());
                self.sync.message = "New destination saved for future pages.".into();
                self.save(cx);
            }
            Action::Portal => cx.open_url("https://app.notion.com/developers/connections"),
            Action::ToggleOAuth => {
                self.sync.show_oauth = !self.sync.show_oauth;
                if !self.sync.show_oauth {
                    self.sync
                        .oauth_client_secret
                        .update(cx, |input, cx| input.set(String::new(), w, cx));
                    self.focus.focus(w, cx);
                }
                self.sync_message("", cx);
            }
            Action::CopyRedirect => {
                crate::clipboard::write(
                    cx,
                    ClipboardItem::new_string(login::REDIRECT_URI.to_owned()),
                );
                self.sync_message("Copied the local OAuth redirect URI.", cx);
            }
            Action::Pause | Action::CancelLogin => return,
            Action::Import => self.import_shared(w, cx),
            Action::Database => match notion::page_id(&text(cx)) {
                Ok(remote) => self.choose_database(remote, w, cx),
                Err(_) => self.sync_message("Copy a Notion database link or ID.", cx),
            },
            Action::Source(i) => {
                if let Some(source) = self.sync.sources.get(i) {
                    let job = self.workspace.database_job(source.id.clone());
                    self.start_job(job, true, w, cx);
                }
            }
            Action::HideSources => {
                self.sync.sources.clear();
                self.sync_message("", cx);
            }
            Action::SaveOAuth => {
                let client_id = self.sync.oauth_client_id.read(cx).content.trim().to_owned();
                let client_secret = self.sync.oauth_client_secret.read(cx).content.to_string();
                if let Err(e) = login::validate_client(&client_id, &client_secret) {
                    return self.sync_message(e.to_string(), cx);
                }
                let encoded = match serde_json::to_vec(&(client_id.clone(), client_secret.clone()))
                {
                    Ok(encoded) => encoded,
                    Err(_) => {
                        return self.sync_message("Could not encode OAuth credentials.", cx);
                    }
                };
                self.sync
                    .oauth_client_secret
                    .update(cx, |input, cx| input.set(String::new(), w, cx));
                self.sync.busy = true;
                self.sync.message = "Saving OAuth credentials in the OS credential store…".into();
                let saved = cx.write_credentials(OAUTH_CREDENTIAL_KEY, "nori", &encoded);
                cx.spawn(async move |weak, cx| {
                    let result = saved.await.map(|_| (client_id, client_secret));
                    let _ = weak.update(cx, |s, cx| match result {
                        Ok(config) => {
                            s.sync.oauth_config = Some(config);
                            s.sync.show_oauth = false;
                            s.sync_message("OAuth app saved. Sign in when you're ready.", cx)
                        }
                        Err(_) => s.sync_message(
                            "Could not save OAuth credentials in the OS credential store.",
                            cx,
                        ),
                    });
                })
                .detach();
            }
            Action::ForgetOAuth => {
                self.sync.busy = true;
                self.sync
                    .oauth_client_id
                    .update(cx, |input, cx| input.set(String::new(), w, cx));
                let deleted = cx.delete_credentials(OAUTH_CREDENTIAL_KEY);
                cx.spawn(async move |weak, cx| {
                    let result = deleted.await;
                    let _ = weak.update(cx, |s, cx| match result {
                        Ok(()) => {
                            s.sync.oauth_config = None;
                            s.sync_message("Saved OAuth app credentials removed.", cx)
                        }
                        Err(_) => s.sync_message(
                            "Could not remove OAuth credentials from the OS credential store.",
                            cx,
                        ),
                    });
                })
                .detach();
            }
            Action::SignIn | Action::Paste => {
                let task = if matches!(action, Action::SignIn) {
                    let Some((client_id, client_secret)) = self.sync.oauth_config.clone() else {
                        return self.sync_message("Set up your Notion OAuth connection first.", cx);
                    };
                    let login = match login::Login::start(client_id, client_secret) {
                        Ok(login) => login,
                        Err(e) => return self.sync_message(e.to_string(), cx),
                    };
                    self.sync.cancel_login = Some(login.cancel_handle());
                    cx.open_url(&login.url);
                    self.sync.message = "Finish signing in through Notion in your browser…".into();
                    cx.background_spawn(async move { login.finish() })
                } else {
                    let token = text(cx);
                    if !["ntn_", "secret_", "npat_"]
                        .iter()
                        .any(|prefix| token.starts_with(prefix))
                    {
                        return self.sync_message(
                            "Copy a Notion API token first. Page links work after connecting.",
                            cx,
                        );
                    }
                    self.sync.message = "Verifying connection…".into();
                    cx.background_spawn(async move { login::validate(token) })
                };
                self.sync.busy = true;
                cx.spawn_in(w, async move |weak, cx| {
                    let result = async {
                        let (bot, token) = task.await?;
                        let bytes = token.to_bytes()?;
                        let (i, key, file) = weak.update(cx, |s, cx| -> anyhow::Result<_> {
                            let i = s.register_space(Some(bot.clone()), false, cx)?;
                            Ok((
                                i,
                                cx.global::<Catalog>().credential(i),
                                cx.global::<Catalog>().file(i),
                            ))
                        })??;
                        cx.update(|_, cx| cx.write_credentials(&key, &bot, &bytes))?
                            .await
                            .map_err(|_| {
                                anyhow::anyhow!(
                                    "Could not save the connection in the OS credential store."
                                )
                            })?;
                        let icon = cx
                            .background_spawn(async move { token.cache_icon(&file) })
                            .await;
                        Ok::<_, anyhow::Error>((i, icon))
                    }
                    .await;
                    let _ = cx.update(|w, cx| {
                        weak.update(cx, |s, cx| {
                            s.sync.cancel_login = None;
                            s.sync.busy = false;
                            match result {
                                Ok((i, icon)) => {
                                    s.sync.adding = false;
                                    s.sync.show_oauth = false;
                                    if i == cx.global::<Catalog>().active {
                                        if s.workspace.preferences.icon.is_empty()
                                            && let Some(icon) = icon
                                        {
                                            s.workspace.preferences.icon = icon;
                                            s.save(cx);
                                        }
                                        if let Some(bot) =
                                            cx.global::<Catalog>().current().bot.clone()
                                            && s.workspace.configure_auto_sync(&bot)
                                        {
                                            s.save(cx);
                                        }
                                        s.sync.connected = true;
                                        s.sync_message("Connected to Notion.".to_string(), cx);
                                        if !s.workspace.pause_imports {
                                            s.sync.next_scan = 0;
                                            s.follow_page(w, cx);
                                        }
                                    } else {
                                        s.open_space(i, w, cx);
                                        if cx.global::<Catalog>().active == i
                                            && let Some(icon) = icon
                                            && let Some(root) = w.root::<Nori>().flatten()
                                        {
                                            root.update(cx, |next, cx| {
                                                if next.workspace.preferences.icon.is_empty() {
                                                    next.workspace.preferences.icon = icon;
                                                    next.save(cx);
                                                }
                                            });
                                        }
                                    }
                                }
                                Err(e) => s.sync_message(e.to_string(), cx),
                            }
                        })
                    });
                })
                .detach();
            }
            Action::Forget => {
                self.sync.busy = true;
                let delete = cx.delete_credentials(&self.credential_key(cx));
                cx.spawn(async move |weak, cx| {
                    let result = delete.await;
                    let _ = weak.update(cx, |s, cx| {
                        if result.is_err() {
                            return s.sync_message("Could not remove saved login.", cx);
                        }
                        s.sync.connected = false;
                        s.sync.sources.clear();
                        s.sync.batch.clear();
                        // No work runs while disconnected. Retain explicit per-page pauses.
                        for link in s.workspace.notion.values_mut() {
                            if link.automatic {
                                link.auto_configured = false;
                                link.automatic = false;
                            }
                        }
                        s.save(cx);
                        s.sync_message("Disconnected. Local pages are still available.", cx);
                    });
                })
                .detach();
            }
            Action::Link => match notion::page_id(&text(cx)) {
                Ok(remote) => {
                    self.start_job(self.workspace.notion_job(remote, Mode::Pull), true, w, cx)
                }
                Err(e) => self.sync_message(e.to_string(), cx),
            },
            Action::Open(id) => self.open(id, true, w, cx),
            Action::Pull(id) | Action::Send(id) => {
                if let Some(link) = self.workspace.notion.get(&id) {
                    self.run_sync(
                        link.remote.clone(),
                        if matches!(action, Action::Send(_)) {
                            Mode::Send
                        } else {
                            Mode::Pull
                        },
                        w,
                        cx,
                    );
                }
            }
            Action::Recover(id) => {
                if let Some(l) = self.workspace.notion.get(&id) {
                    self.run_sync(l.remote.clone(), Mode::Recover, w, cx);
                }
            }
            Action::Auto(id) => {
                if let Some(link) = self.workspace.notion.get_mut(&id) {
                    link.auto_configured = true;
                    link.automatic = !link.automatic;
                    link.recover_from_notion = false;
                    self.sync.retry.remove(&id);
                    self.sync.paused.remove(&id);
                    self.sync.message = if link.automatic {
                        "Auto sync sends supported edits and checks for remote changes.".into()
                    } else {
                        "Auto sync off.".into()
                    };
                    if link.automatic {
                        if self.id() == id {
                            self.follow_page(w, cx);
                        } else {
                            self.watch(cx).request(id);
                        }
                    }
                    self.save(cx);
                }
            }
            Action::Unlink(id) => {
                if let Some(link) = self.workspace.notion.remove(&id) {
                    self.sync.batch.retain(|p| p.id != link.remote);
                    self.workspace.excluded.insert(link.remote);
                }
                self.sync.retry.remove(&id);
                self.sync.paused.remove(&id);
                self.save(cx);
                self.sync_message("Unlinked. Your local copy was kept.", cx);
            }
        }
        cx.notify();
    }
    pub(super) fn sync_preferences(&self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut section = column().flex_shrink_0().gap(px(12.));
        let note = |msg: String| {
            div()
                .text_size(px(PREF_DESC_SIZE))
                .line_height(px(PREF_DESC_LINE))
                .text_color(rgb(LABEL))
                .child(msg)
        };
        if !self.primary {
            return section.child(note(
                "Manage connections from the main Notion Phoenix window.".into(),
            ));
        }
        let control = |id: usize, name: &'static str, action: Action| {
            button((name, id))
                .flex_shrink_0()
                .border_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .text_size(px(13.))
                .when(
                    self.sync.busy
                        && !matches!(
                            action,
                            Action::Pause | Action::CancelLogin | Action::Open(_)
                        ),
                    |b| b.opacity(0.55),
                )
                .on_click(cx.listener(move |s, _, w, cx| s.sync_action(action, w, cx)))
                .child(name)
        };
        let mut bar = row().flex_wrap().gap(px(PREF_PAD));
        if self.sync.connected && !self.sync.adding {
            let links = &self.workspace.notion;
            let dbs = links.values().filter(|l| l.database.is_some()).count();
            let enabled = links.values().filter(|l| l.automatic).count();
            let status = if self.workspace.pause_imports {
                "Downloads paused"
            } else if self.sync.busy {
                "Syncing…"
            } else {
                "Connected"
            };
            section = section.child(
                row()
                    .gap(px(12.))
                    .rounded(px(10.))
                    .bg(rgb(SIDE))
                    .p(px(14.))
                    .child(super::footer::workspace_image(
                        &self.workspace.preferences,
                        38.,
                        true,
                    ))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(3.))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(self.workspace.preferences.name.clone()),
                            )
                            .child(note(format!(
                                "{} pages  ·  {dbs} databases  ·  {enabled} on auto sync",
                                links.len() - dbs
                            ))),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(if self.workspace.pause_imports {
                                LABEL
                            } else {
                                BLUE
                            }))
                            .child(status),
                    ),
            );
            bar = bar
                .child(
                    control(0, "Find shared pages", Action::Import)
                        .bg(rgb(SETUP_BLUE))
                        .text_color(rgb(SETUP_INK)),
                )
                .child(
                    control(0, "Link page from clipboard", Action::Link)
                        .track_scroll(&self.sync.add),
                )
                .child(control(0, "Link database", Action::Database))
                .child(control(
                    0,
                    if self.workspace.pause_imports {
                        "Resume downloads"
                    } else {
                        "Pause downloads"
                    },
                    Action::Pause,
                ));
            section = section.child(note(
                "Pages refresh when opened and when you return. While active, pages check about every 2 seconds and databases every 10–12 seconds. Edits send after a short pause. Pausing downloads keeps uploads on.".into(),
            ));
            let parent = self
                .workspace
                .new_page_parent
                .as_ref()
                .and_then(|key| self.workspace.local_target(key))
                .map(|id| self.workspace.pages[id].name())
                .unwrap_or("Private in Notion");
            section = section.child(
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .child(format!("New pages · {parent}")),
                    )
                    .when(self.workspace.new_page_parent.is_some(), |el| {
                        el.child(control(0, "Use Private", Action::Parent(None)))
                    }),
            );
            let id = self.id();
            if !links.contains_key(&id) && self.workspace.live(id) {
                let queued = self.workspace.pending_pages.contains_key(&id);
                let mut actions = row().flex_wrap().gap(px(8.)).child("Current page");
                if queued && !self.sync.paused.contains_key(&id) {
                    actions =
                        actions.child(if self.workspace.pending_pages[&id].waiting_for.is_some() {
                            "Waiting for parent"
                        } else {
                            "Queued for Notion"
                        });
                }
                if !queued || self.sync.paused.contains_key(&id) {
                    actions = actions.child(control(
                        id,
                        if queued {
                            "Retry creation"
                        } else {
                            "Send to Notion"
                        },
                        Action::QueuePage,
                    ));
                }
                section = section.child(actions);
                if let Some(msg) = self.sync.paused.get(&id) {
                    section = section.child(note(msg.clone()));
                }
            }
            section=section.child(note("For internal connections, expand a linked page below and choose Use as parent. Pages created there inherit its sharing permissions.".into()));
            if let Some(err) = &self.sync.first_error {
                section =
                    section.child(note(format!("{} items skipped. {err}", self.sync.skipped)));
            }
            let missing: usize = self.workspace.notion.values().map(|l| l.missing).sum();
            if missing > 0 {
                let noun = if missing == 1 { "image" } else { "images" };
                section = section.child(note(format!(
                    "{missing} {noun} unavailable. Phoenix retries missing images during background checks."
                )));
            }
        } else {
            section = section.child(note(
                "Sign in to open a separate Notion workspace. New links sync automatically. Read content imports shared pages. Add Update content to sync edits and Insert content to add new blocks in Notion.".into()
            ));
            if self.sync.cancel_login.is_some() {
                bar = bar.child(control(0, "Cancel sign-in", Action::CancelLogin));
            } else if self.sync.show_oauth {
                section = section
                    .child(note("Use your own Notion OAuth connection. Register this redirect URI and enter the client ID and secret once. Then sign in through your browser.".into()))
                    .child(div().text_size(px(13.)).child(login::REDIRECT_URI))
                    .child(row().flex_wrap().gap(px(PREF_PAD))
                        .child(control(0, "Open Notion portal", Action::Portal))
                        .child(control(0, "Copy redirect URI", Action::CopyRedirect)));
                bar = bar
                    .child(
                        control(0, "Save OAuth credentials", Action::SaveOAuth)
                            .bg(rgb(SETUP_BLUE))
                            .text_color(rgb(SETUP_INK)),
                    )
                    .child(control(0, "Back to tokens", Action::ToggleOAuth));
                let id_focus = self
                    .sync
                    .oauth_client_id
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(w);
                section = section
                    .child(note("OAuth client ID".into()))
                    .child(
                        row()
                            .id("notion-oauth-client-id")
                            .h(px(36.))
                            .w_full()
                            .px(px(PREF_PAD))
                            .border_1()
                            .border_color(if id_focus {
                                rgb(SETUP_BLUE)
                            } else {
                                rgba(SIDE_DIVIDER_COLOR)
                            })
                            .rounded(px(PREF_TAB_R))
                            .cursor(CursorStyle::IBeam)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(self.sync.oauth_client_id.clone()),
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|s, _, w, cx| {
                                    s.sync
                                        .oauth_client_id
                                        .read(cx)
                                        .focus_handle(cx)
                                        .focus(w, cx)
                                }),
                            ),
                    )
                    .child(note("OAuth client secret".into()));
                let secret_focus = self
                    .sync
                    .oauth_client_secret
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(w);
                section = section.child(
                    row()
                        .id("notion-oauth-client-secret")
                        .h(px(36.))
                        .w_full()
                        .px(px(PREF_PAD))
                        .border_1()
                        .border_color(if secret_focus {
                            rgb(SETUP_BLUE)
                        } else {
                            rgba(SIDE_DIVIDER_COLOR)
                        })
                        .rounded(px(PREF_TAB_R))
                        .cursor(CursorStyle::IBeam)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(self.sync.oauth_client_secret.clone()),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|s, _, w, cx| {
                                s.sync
                                    .oauth_client_secret
                                    .read(cx)
                                    .focus_handle(cx)
                                    .focus(w, cx)
                            }),
                        ),
                );
            } else {
                if self.sync.oauth_config.is_some() {
                    section = section.child(
                        row()
                            .flex_wrap()
                            .gap(px(PREF_PAD))
                            .child(
                                control(0, "Sign in with Notion", Action::SignIn)
                                    .bg(rgb(SETUP_BLUE))
                                    .text_color(rgb(SETUP_INK)),
                            )
                            .child(control(0, "Forget OAuth app", Action::ForgetOAuth)),
                    );
                }
                if self.sync.oauth_config.is_some() {
                    section = section.child(
                        row().child(
                            button("manual-sync")
                                .text_color(rgb(BLUE))
                                .child(if self.sync.show_manual {
                                    "Hide token setup"
                                } else {
                                    "Use a connection token"
                                })
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.sync.show_manual = !s.sync.show_manual;
                                    cx.notify();
                                })),
                        ),
                    );
                    if !self.sync.show_manual {
                        return section.when(!self.sync.message.is_empty(), |e| {
                            e.child(note(self.sync.message.clone()))
                        });
                    }
                }
                section = section.child(
                    column()
                        .gap(px(8.))
                        .rounded(px(10.))
                        .p(px(14.))
                        .bg(rgb(SIDE))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child("Connect with a token"),
                        )
                        .child(note(
                            "1. Create an internal connection in the Notion portal.".into(),
                        ))
                        .child(note(
                            "2. On each top-level page, choose ••• → Add connections.".into(),
                        ))
                        .child(note(
                            "3. Copy your token from Configuration, then paste it below.".into(),
                        )),
                );
                bar = bar
                    .child(control(0, "Open Notion portal", Action::Portal))
                    .child(
                        control(0, "Paste connection token", Action::Paste)
                            .bg(rgb(SETUP_BLUE))
                            .text_color(rgb(SETUP_INK))
                            .track_scroll(&self.sync.connect),
                    )
                    .when(self.sync.oauth_config.is_none(), |b| {
                        b.child(control(0, "Set up OAuth", Action::ToggleOAuth))
                    });
            }
        }
        section = section
            .child(bar)
            .when(!self.sync.message.is_empty(), |el| {
                el.child(note(self.sync.message.clone()))
            });
        if (!self.sync.connected || self.sync.adding) && self.sync.cancel_login.is_none() {
            section = section.child(note(
                "Saved in your system credential store. Clear your clipboard after pasting.".into(),
            ));
        }
        if self.sync.adding
            || self.offline(cx)
            || (!self.sync.connected && self.workspace.notion.is_empty())
        {
            return section;
        }
        if !self.sync.batch.is_empty() {
            section = section.child(note(format!("{} more pages queued", self.sync.batch.len())));
        }
        if !self.sync.sources.is_empty() && self.sync.connected {
            for (i, source) in self.sync.sources.iter().enumerate() {
                let existing = self
                    .workspace
                    .notion
                    .iter()
                    .find(|(_, l)| l.remote == source.id);
                section = section.child(
                    row()
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(source.name.clone()),
                        )
                        .child(if let Some((&id, _)) = existing {
                            control(i, "View table", Action::Open(id))
                        } else {
                            control(i, "Link table", Action::Source(i))
                        }),
                );
            }
            section = section.child(row().child(control(0, "Done", Action::HideSources)));
        }
        let q = self.sync.filter.read(cx).content.trim().to_lowercase();
        let mut links = Vec::new();
        let mut issues = 0;
        for (&id, link) in &self.workspace.notion {
            if !self.workspace.live(id) {
                continue;
            }
            let p = &self.workspace.pages[id];
            let problem = self.sync.paused.contains_key(&id)
                || link
                    .saved_draft
                    .is_some_and(|draft| self.workspace.live(draft))
                || link.missing > 0
                || (!link.automatic && link.dirty(p));
            issues += usize::from(problem);
            if (problem || !self.sync.issues_only) && p.name().to_lowercase().contains(&q) {
                links.push((id, link, problem));
            }
        }
        links.sort_by_cached_key(|&(id, _, problem)| {
            (
                id != self.id(),
                !problem,
                self.workspace.pages[id].name().to_lowercase(),
            )
        });
        section = section.child(
            row()
                .mt(px(12.))
                .gap(px(6.))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .flex_1()
                        .child("Linked pages"),
                )
                .child(
                    button("sync-all")
                        .when(!self.sync.issues_only, |e| e.bg(rgb(HOVER)))
                        .child("All")
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.sync.issues_only = false;
                            cx.notify();
                        })),
                )
                .child(
                    button("sync-attention")
                        .when(self.sync.issues_only, |e| e.bg(rgb(HOVER)))
                        .child(format!("Needs attention  {issues}"))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.sync.issues_only = true;
                            cx.notify();
                        })),
                ),
        );
        section = section.child(
            row()
                .border_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .rounded(px(7.))
                .h(px(34.))
                .px(px(10.))
                .gap(px(9.))
                .child(icon("search", 15.))
                .child(div().flex_1().min_w_0().child(self.sync.filter.clone())),
        );
        if links.is_empty() {
            section = section.child(note(if self.sync.issues_only && issues == 0 {
                "No sync issues.".into()
            } else {
                "No matching pages.".into()
            }));
        }
        let current = self.id();
        for (id, link, problem) in links {
            let p = &self.workspace.pages[id];
            let expanded = self.sync.expanded_link == Some(id);
            let status = if self.sync.paused.contains_key(&id) {
                "Check sync"
            } else if link.missing > 0 {
                "Missing media"
            } else if p.locked {
                "Locked"
            } else if !link.automatic {
                if problem { "Unsent edits" } else { "Paused" }
            } else if self.sync.uploading == Some(id) {
                "Sending…"
            } else if self.sync.refreshing == Some(id) {
                "Refreshing…"
            } else if self.sync.offline_retry
                || self.sync.retry.contains_key(&id)
                || notion::cooldown().is_some()
            {
                "Retrying…"
            } else if link.dirty(p) {
                "Pending"
            } else if link
                .saved_draft
                .is_some_and(|draft| self.workspace.live(draft))
            {
                "Draft saved"
            } else if !self.sync.connected {
                "Offline"
            } else {
                "Synced"
            };
            let line = button(("sync-detail", id))
                .h(px(38.))
                .gap(px(8.))
                .w_full()
                .child(page_icon(p.display_icon()))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(p.name().to_owned()),
                )
                .when(id == current, |e| e.child(note("Current".into())))
                .when_some(link.database.as_ref(), |e, d| {
                    e.child(note(format!("{} rows", d.count())))
                })
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(if problem { DIALOG_RED } else { LABEL }))
                        .child(status),
                )
                .child(icon(if expanded { "tree-caret" } else { "more" }, 14.))
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.sync.expanded_link = (!expanded).then_some(id);
                    cx.notify();
                }));
            let mut item = column()
                .flex_shrink_0()
                .border_b_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .child(line);
            if expanded {
                let mut actions =
                    row()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(control(id, "Open", Action::Open(id)));
                if let Some(draft) = link.saved_draft.filter(|&d| self.workspace.live(d)) {
                    item = item.child(note("Your earlier edits are in a separate local draft. The linked page follows Notion.".into()));
                    actions = actions.child(control(id, "Open local draft", Action::Open(draft)));
                }
                if self.sync.connected {
                    if link.database.is_none() && !p.locked {
                        actions =
                            actions.child(control(id, "Use as parent", Action::Parent(Some(id))));
                    }
                    actions = actions.child(control(
                        id,
                        if link.automatic {
                            "Pause auto sync"
                        } else {
                            "Enable auto sync"
                        },
                        Action::Auto(id),
                    ));
                    if link.dirty(p) {
                        actions = actions
                            .child(control(id, "Sync edits now", Action::Send(id)))
                            .child(control(id, "Keep draft & refresh", Action::Recover(id)));
                        item=item.child(note("Keep draft & refresh saves your edits as a separate local page before downloading the Notion version.".into()));
                    } else {
                        actions = actions.child(control(id, "Refresh", Action::Pull(id)));
                    }
                }
                let elapsed = now().saturating_sub(link.synced);
                let checked = match elapsed {
                    _ if link.synced == 0 => "Waiting for first check".to_string(),
                    0..=4 => "Last checked just now".to_string(),
                    5..=59 => format!("Last checked {elapsed}s ago"),
                    60..=3599 => format!("Last checked {}m ago", elapsed / 60),
                    _ => format!("Last checked {}h ago", elapsed / 3600),
                };
                item = item
                    .child(note(checked))
                    .when_some(self.sync.paused.get(&id), |e, msg| {
                        e.child(note(msg.clone()))
                    })
                    .child(
                        actions
                            .py(px(8.))
                            .child(control(id, "Unlink", Action::Unlink(id))),
                    );
            }
            section = section.child(item);
        }
        if self.sync.connected {
            section = section.child(row().pt(px(10.)).child(control(
                0,
                "Disconnect",
                Action::Forget,
            )));
        }
        section
    }
}
