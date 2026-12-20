//! Window events enqueue work. Only the primary window owns the network worker.
use super::*;
use std::collections::{HashSet, VecDeque};

// Hashing an entire workspace every 400 ms stalls the UI on long pages.
// Compare against the last shared state on save or a second window's edit.
// Jobs still verify the actual content and baseline before sending anything.
#[derive(Default)]
pub(crate) struct PendingEdits(Option<HashSet<usize>>);

impl PendingEdits {
    pub(crate) fn track(&mut self, previous: &Workspace, next: &Workspace) {
        let Some(pending) = &mut self.0 else { return };
        pending.retain(|id| next.notion.contains_key(id));
        for (&id, link) in &next.notion {
            let Some(page) = next.pages.get(id) else {
                continue;
            };
            if previous
                .notion
                .get(&id)
                .is_some_and(|old| old.same_baseline(link))
                && previous.pages.get(id) == Some(page)
            {
                continue;
            }
            if link.dirty(page) {
                pending.insert(id);
            } else {
                pending.remove(&id);
            }
        }
    }

    pub(crate) fn get(&mut self, ws: &Workspace) -> &HashSet<usize> {
        self.0.get_or_insert_with(|| {
            ws.notion
                .iter()
                .filter_map(|(&id, link)| link.dirty(ws.pages.get(id)?).then_some(id))
                .collect()
        })
    }
}

#[derive(Default)]
pub(crate) struct Watch {
    pub(crate) uploads: crate::notion::Uploads,
    windows: HashMap<EntityId, (usize, bool)>,
    // Most recently opened first. Don't lose the last open while a job is busy.
    fresh: VecDeque<usize>,
    reading: Option<(Option<usize>, Arc<AtomicBool>)>,
}

impl Watch {
    pub(crate) fn show(&mut self, window: EntityId, page: Option<usize>, focused: bool) {
        self.set_page(window, page, focused, true);
    }
    fn set_page(&mut self, window: EntityId, page: Option<usize>, focused: bool, refresh: bool) {
        self.windows.remove(&window);
        if let Some(id) = page {
            self.windows.insert(window, (id, focused));
            if refresh {
                self.request(id);
            }
        }
        self.fresh
            .retain(|id| self.windows.values().any(|(page, _)| page == id));
    }

    pub(crate) fn reading(&mut self, id: Option<usize>) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        self.reading = Some((id, flag.clone()));
        flag
    }
    pub(crate) fn finished(&mut self) {
        self.reading = None;
    }

    pub(crate) fn request(&mut self, id: usize) {
        if let Some((target, flag)) = &self.reading
            && *target != Some(id)
        {
            flag.store(true, Ordering::Relaxed);
        }
        self.fresh.retain(|p| *p != id);
        self.fresh.push_front(id);
    }

    pub(crate) fn blur(&mut self, window: EntityId) {
        if let Some((_, active)) = self.windows.get_mut(&window) {
            *active = false;
        }
    }

    pub(crate) fn foreground(&self) -> bool {
        self.windows.values().any(|(_, active)| *active)
    }

    pub(crate) fn take(
        &mut self,
        ws: &Workspace,
        clock: u64,
        retry: &HashMap<usize, u64>,
    ) -> Option<usize> {
        if ws.pause_imports {
            return None;
        }
        self.fresh
            .retain(|id| ws.live(*id) && ws.notion.get(id).is_some_and(|l| l.automatic));
        let at = self.fresh.iter().position(|&id| {
            !ws.pages[id].locked
                && retry.get(&id).is_none_or(|&until| clock >= until)
                && !ws.notion[&id].dirty(&ws.pages[id])
        })?;
        self.fresh.remove(at)
    }

    // Background windows get a slower cadence. A focus event always bypasses it.
    fn interval(&self, ws: &Workspace, id: usize, link: &notion::Link) -> Option<u64> {
        self.windows
            .values()
            .filter_map(|&(page, active)| {
                if page == id {
                    return Some(match (link.database.is_some(), active) {
                        (false, true) => 2,
                        (false, false) => 15,
                        (true, true) => 10,
                        (true, false) => 60,
                    });
                }
                let db = link.database.as_ref()?;
                ws.pages
                    .get(page)?
                    .blocks
                    .iter()
                    .any(|b| {
                        matches!(&b.presentation,Some(notion::Presentation::Card{kind,remote,..})
                    if kind=="child_database" && db.contains_database(remote))
                    })
                    .then_some(if active { 12 } else { 60 })
            })
            .min()
    }

    pub(crate) fn due(
        &self,
        ws: &Workspace,
        clock: u64,
        retry: &HashMap<usize, u64>,
        pending: &HashSet<usize>,
    ) -> Option<(bool, u64, usize)> {
        ws.notion
            .iter()
            .filter_map(|(&id, l)| {
                if (!l.automatic && !l.recover_from_notion)
                    || !ws.live(id)
                    || ws.pages[id].locked
                    || retry.get(&id).is_some_and(|&at| at > clock)
                {
                    return None;
                }
                let page = &ws.pages[id];
                if page.edited.is_some_and(|at| clock.saturating_sub(at) < 2) {
                    return None;
                }
                let dirty = pending.contains(&id);
                let poll = !ws.pause_imports
                    && l.automatic
                    && self
                        .interval(ws, id, l)
                        .is_some_and(|period| clock.saturating_sub(l.synced) >= period);
                (dirty || poll).then_some((!dirty, l.synced, id))
            })
            .min()
    }
}

#[derive(Default)]
struct Watchlists(HashMap<EntityId, Watch>);
impl Global for Watchlists {}

impl Nori {
    pub(crate) fn watch<'a>(&self, cx: &'a mut App) -> &'a mut Watch {
        cx.default_global::<Watchlists>()
            .0
            .entry(self.shared.entity_id())
            .or_default()
    }

    pub(crate) fn follow_page(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.follow_cached_page(false, w, cx)
    }

    pub(crate) fn follow_cached_page(
        &mut self,
        restored: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current =
            (self.library_view().is_none() && self.trash_preview().is_none()).then_some(self.id());
        let refresh = self.workspace.notion.get(&self.id()).is_some_and(|link| {
            link.automatic
                && (!restored
                    || crate::workspace::now().saturating_sub(link.synced)
                        >= if link.database.is_some() { 10 } else { 2 })
        }) && !self.workspace.pause_imports
            && !self.page().locked;
        let window = cx.entity_id();
        self.watch(cx)
            .set_page(window, current, w.is_window_active(), refresh);
        if self.primary && self.sync.connected && !self.sync.busy && current.is_some() {
            self.background_sync(w, cx);
        }
    }

    pub(super) fn observe_pages(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let window = cx.entity_id();
        let workspace = self.shared.entity_id();
        cx.observe_window_activation(w, move |s, w, cx| {
            if w.is_window_active() {
                s.follow_page(w, cx);
            } else {
                s.watch(cx).blur(window);
            }
        })
        .detach();
        cx.on_release(move |_, cx| {
            let all = &mut cx.default_global::<Watchlists>().0;
            if let Some(watch) = all.get_mut(&workspace) {
                watch.show(window, None, false);
                if watch.windows.is_empty() {
                    all.remove(&workspace);
                }
            }
        })
        .detach();
        self.follow_page(w, cx);
    }
}
