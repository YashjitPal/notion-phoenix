//! Tab navigation owns the live editor. Duplicate tabs for one page share
//! its body and undo stack. A restored view must match the latest workspace.
use super::*;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::Arc,
};

#[derive(Default)]
pub(super) struct Views {
    pub current: Option<usize>,
    recent: VecDeque<View>,
    offsets: HashMap<usize, Point<Pixels>>,
}

pub(super) struct View {
    id: usize,
    snapshot: Page,
    pub fields: Vec<Entity<TextInput>>,
    pub tables: table::Tables,
    scroll: ScrollHandle,
}

impl Nori {
    fn open_ids(&self) -> HashSet<usize> {
        self.tabs
            .iter()
            .chain(self.groups.iter().flat_map(|g| &g.tabs))
            .map(|t| t.id)
            .collect()
    }

    pub(super) fn restore_open_tabs(&mut self, cx: &mut Context<Self>) {
        if !self.primary {
            return;
        }
        let id = self.id();
        let others = self
            .open_ids()
            .into_iter()
            .filter(|i| *i != id)
            .collect::<Vec<_>>();
        if others.is_empty() {
            return;
        }
        // Startup reads a validated workspace from disk. Share the compact
        // copies immediately so the original vectors are not kept alive.
        for &i in &others {
            if let Some(p) = self.workspace.pages.get_mut(i) {
                let _ = p.blocks.evict();
            }
        }
        self.shared.update(cx, |shared, _| {
            for i in others {
                if let Some(p) = shared.pages.get_mut(i) {
                    p.blocks = self.workspace.pages[i].blocks.clone();
                }
            }
        });
    }

    pub(super) fn switch_view(&mut self, cx: &mut Context<Self>) -> (Option<View>, bool) {
        let id = self.id();
        let restored = self.page().blocks.cold();
        let old = self.views.current.take();
        let cached = self
            .views
            .recent
            .iter()
            .position(|v| v.id == id)
            .and_then(|i| self.views.recent.remove(i))
            .filter(|v| &v.snapshot == self.page());
        let scroll = cached
            .as_ref()
            .map(|v| v.scroll.clone())
            .unwrap_or_else(|| {
                let handle = ScrollHandle::new();
                if let Some(offset) = self.views.offsets.get(&id) {
                    handle.set_offset(*offset);
                }
                handle
            });
        let old_scroll = std::mem::replace(&mut self.scroll, scroll);
        if let Some(prev) = old.filter(|i| *i != id) {
            self.media.update(cx, |media, cx| media.leave(cx));
            self.views.offsets.insert(prev, old_scroll.offset());
            // The shared snapshot is the last page actually displayed.
            // A reparent, rename or merge just before activation may have
            // changed the working copy without rebuilding its input fields.
            if let Some(snapshot) = self.shared.read(cx).pages.get(prev) {
                self.views.recent.push_front(View {
                    id: prev,
                    snapshot: snapshot.clone(),
                    scroll: old_scroll,
                    fields: std::mem::take(&mut self.fields),
                    tables: std::mem::take(&mut self.tables),
                });
            }
        }
        (cached, restored)
    }

    pub(super) fn prune_views(&mut self, cx: &mut Context<Self>) {
        if self.views.recent.is_empty() && self.views.offsets.is_empty() {
            return;
        }
        let active = self.id();
        let open = self.open_ids();
        let mut evict = Vec::new();
        let mut keep = 0;
        self.views.recent.retain(|v| {
            if v.id == active {
                return false;
            }
            if open.contains(&v.id)
                && keep < 2
                && self.workspace.pages.get(v.id) == Some(&v.snapshot)
            {
                keep += 1;
                true
            } else {
                evict.push(v.id);
                false
            }
        });
        self.views.offsets.retain(|id, _| open.contains(id));
        if evict.is_empty() {
            return;
        }
        // Only drop a body already covered by an acknowledged save. If an
        // external edit just changed it, let the normal save commit it first.
        if let Some(writer) = cx.try_global::<persistence::Writer>() {
            if !writer.flush() {
                return;
            }
        } else if self.error.is_some() {
            return;
        }
        let previous = self.shared.read(cx);
        for id in evict {
            if let Some(p) = self.workspace.pages.get_mut(id)
                && previous.pages.get(id) == Some(p)
            {
                let _ = p.blocks.evict();
            }
        }
    }
}

// Window-local so evicting a texture never invalidates another window's copy.
#[derive(Default)]
pub(super) struct Media(VecDeque<(Resource, ImageCacheItem)>);
const IMAGE_LIMIT: usize = 128;
impl Media {
    pub fn new(cx: &mut App) -> Entity<Self> {
        let entity = cx.new(|_| Self::default());
        cx.observe_release(&entity, |media, cx| {
            for (_, item) in media.0.drain(..) {
                Self::release(item, cx);
            }
        })
        .detach();
        entity
    }
    fn release(item: ImageCacheItem, cx: &mut App) {
        if let Some(Ok(image)) = item.get() {
            cx.drop_image(image, None);
        }
    }
    fn leave(&mut self, cx: &mut App) {
        // Keep small static icons. Drop covers, animations and pending loads
        // as soon as their editor leaves the screen.
        self.0.retain(|(_, item)| {
            let Some(Ok(image)) = item.get() else {
                return false;
            };
            let s = image.size(0);
            if image.frame_count() > 1 || s.width.0 > 192 || s.height.0 > 192 {
                cx.drop_image(image, None);
                return false;
            }
            true
        });
    }
}
impl ImageCache for Media {
    fn load(
        &mut self,
        resource: &Resource,
        w: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        let entry = if let Some(i) = self.0.iter().position(|(key, _)| key == resource) {
            self.0.remove(i).unwrap()
        } else {
            if self.0.len() == IMAGE_LIMIT {
                let (_, item) = self.0.pop_front().unwrap();
                Self::release(item, cx);
            }
            (resource.clone(), ImageCacheItem::new(resource, cx))
        };
        let result = entry.1.use_image(w);
        self.0.push_back(entry);
        result
    }
}
