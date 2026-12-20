use super::*;
use crate::reference::*;
use std::ops::Range;

#[derive(Debug, Clone)]
pub struct Hit {
    index: usize,
    cell: Option<table::Coord>,
    range: Range<usize>,
}
impl Hit {
    fn field<'a>(
        &self,
        fields: &'a [Entity<TextInput>],
        tables: &'a table::Tables,
    ) -> &'a Entity<TextInput> {
        self.cell
            .and_then(|c| tables.field(c))
            .unwrap_or(&fields[self.index])
    }
}
#[derive(Default)]
pub struct Find {
    pub open: bool,
    pub layer: ui::PopupLayer<()>,
    pub panel: ScrollHandle,
    pub toggle: ScrollHandle,
    pub all: ScrollHandle,
    pub pending: Option<Task<()>>,
    pub replace: bool,
    pub animation: Tween,
    pub hits: Vec<Hit>,
    pub current: usize,
}

// Some lowercase mappings change byte length. Record the original boundaries
// instead of indexing the original text with offsets into its folded copy.
fn matches(value: &str, query: &str) -> Vec<Range<usize>> {
    if query.is_empty() {
        return vec![];
    }
    let mut folded = String::new();
    let mut offsets = Vec::with_capacity(value.len() + 1);
    for (i, ch) in value.char_indices() {
        folded.extend(ch.to_lowercase());
        offsets.resize(folded.len(), i);
    }
    offsets.push(value.len());
    let q = query.to_lowercase();
    let mut last = 0;
    folded
        .match_indices(&q)
        .filter_map(|(i, m)| {
            let start = offsets[i];
            let end = offsets[i + m.len() - 1];
            if start < last {
                return None;
            }
            last = end + value[end..].chars().next()?.len_utf8();
            Some(start..last)
        })
        .collect()
}

impl Nori {
    pub(crate) fn open_find(&mut self, replace: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.editor_state.find.open {
            if replace {
                self.toggle_replace(w, cx);
            } else {
                self.find_query
                    .update(cx, |f, cx| f.select(0..f.content.len(), w, cx));
            }
            return;
        }
        self.editor_state.bar.hide();
        self.popup = None;
        let selected = self
            .focused_cell(w, cx)
            .and_then(|at| self.tables.field(at))
            .or_else(|| self.focused_field(w, cx).map(|i| &self.fields[i]))
            .and_then(|field| {
                let input = field.read(cx);
                (!input.selected_range.is_empty())
                    .then(|| input.content[input.selected_range.clone()].to_owned())
            });
        let f = &mut self.editor_state.find;
        f.replace = replace && !self.workspace.pages[self.tabs[self.active].id].locked;
        f.animation.animate(0., FIND_MS, w, cx);
        f.open = true;
        self.find_query.update(cx, |q, cx| {
            if let Some(text) = selected {
                q.set(text, w, cx)
            }
            q.select(0..q.content.len(), w, cx)
        });
        self.find_matches(cx);
    }
    pub(crate) fn toggle_replace(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.flush_find(cx);
        let find = &mut self.editor_state.find;
        if !find.replace
            && (find.hits.is_empty() || self.workspace.pages[self.tabs[self.active].id].locked)
        {
            return;
        }
        find.replace = !find.replace;
        let field = if find.replace {
            &self.replace_query
        } else {
            &self.find_query
        };
        field.update(cx, |f, cx| f.select(0..f.content.len(), w, cx));
        cx.notify()
    }
    pub(crate) fn schedule_find(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.editor_state.find.open {
            return;
        }
        if self.find_query.read(cx).content.is_empty() {
            self.find_matches(cx);
            return;
        }
        let timer = cx
            .background_executor()
            .timer(std::time::Duration::from_millis(FIND_DEBOUNCE as u64));
        self.editor_state.find.pending = Some(cx.spawn_in(w, async move |weak, cx| {
            timer.await;
            let _ = weak.update(cx, |s, cx| {
                if s.editor_state.find.open {
                    s.find_matches(cx);
                    cx.notify();
                }
            });
        }));
    }
    pub(crate) fn flush_find(&mut self, cx: &mut Context<Self>) {
        if self.editor_state.find.pending.is_some() {
            self.find_matches(cx);
        }
    }
    pub(crate) fn escape_find(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.flush_find(cx);
        let f = &self.editor_state.find;
        let target = f.hits.get(f.current).cloned();
        self.close_find(w, cx);
        if let Some(hit) = target
            && !self.page().locked
        {
            hit.field(&self.fields, &self.tables)
                .update(cx, |f, cx| f.select(hit.range.clone(), w, cx));
        }
    }
    pub(crate) fn close_find(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let layer = std::mem::take(&mut self.editor_state.find.layer);
        self.editor_state.find = Find {
            layer,
            ..Default::default()
        };
        for field in self.fields.iter().chain(
            self.tables
                .grids
                .values()
                .flat_map(|g| g.fields.iter().flatten()),
        ) {
            field.update(cx, |q, cx| {
                q.find.clear();
                q.current_find = None;
                cx.notify()
            })
        }
        self.focus.focus(w, cx);
        cx.notify()
    }
    pub(crate) fn find_matches(&mut self, cx: &mut Context<Self>) {
        let query = self.find_query.read(cx).content.clone();
        let f = &mut self.editor_state.find;
        f.pending = None;
        f.hits.clear();
        let mut scan = |index, cell, field: &Entity<TextInput>| {
            field.update(cx, |q, cx| {
                q.find = matches(&q.content, &query);
                q.current_find = None;
                f.hits.extend(q.find.iter().map(|r| Hit {
                    index,
                    cell,
                    range: r.clone(),
                }));
                cx.notify()
            });
        };
        for (index, field) in self.fields.iter().enumerate() {
            if index > 0
                && let Some(grid) = self.tables.grids.get(&(index - 1))
            {
                for (row, cells) in grid.fields.iter().enumerate() {
                    for (col, input) in cells.iter().enumerate() {
                        scan(
                            index,
                            Some(table::Coord {
                                block: index - 1,
                                row,
                                col,
                            }),
                            input,
                        );
                    }
                }
            } else {
                scan(index, None, field)
            }
        }
        f.current = 0;
        self.next_match(0, cx)
    }
    pub(crate) fn next_match(&mut self, step: isize, cx: &mut Context<Self>) {
        self.flush_find(cx);
        let f = &mut self.editor_state.find;
        if f.hits.is_empty() {
            return;
        }
        if let Some(hit) = f.hits.get(f.current) {
            hit.field(&self.fields, &self.tables).update(cx, |q, cx| {
                q.current_find = None;
                cx.notify()
            });
        }
        f.current = (f.current as isize + step).rem_euclid(f.hits.len() as isize) as usize;
        let hit = &f.hits[f.current];
        hit.field(&self.fields, &self.tables).update(cx, |q, cx| {
            q.current_find = Some(hit.range.clone());
            cx.notify()
        });
        self.scroll.scroll_to_item(hit.index + 1);
        if let Some(at) = hit.cell {
            self.reveal_cell(at, cx)
        }
        cx.notify()
    }
    pub(crate) fn replace_matches(&mut self, all: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.flush_find(cx);
        let f = &self.editor_state.find;
        let find = self.find_query.read(cx).content.clone();
        let replacement = self.replace_query.read(cx).content.clone();
        if self.page().locked || !f.open || !f.replace || find.is_empty() || replacement == find {
            return;
        }
        if f.hits.is_empty() {
            if all {
                self.toasts.post(FIND_NONE);
                cx.notify();
            }
            return;
        }
        let next = f.current;
        let list = if all {
            f.hits.clone()
        } else {
            vec![f.hits[next].clone()]
        };
        let count = list.len();
        let prior = self.latest_change();
        if count > 1 {
            self.close_find(w, cx);
        }
        self.editor_state.previous = list.first().map(|hit| (hit.index, hit.range.clone()));
        let page = self.page_mut();
        for Hit {
            index: i,
            cell,
            range: r,
        } in list.into_iter().rev()
        {
            if i == 0 {
                page.title.replace_range(r, &replacement)
            } else {
                let b = &mut page.blocks[i - 1];
                let (marks, text) = if let Some(at) = cell {
                    let cell = &mut b.table.as_mut().unwrap().rows[at.row][at.col];
                    (&mut cell.marks, &mut cell.text)
                } else {
                    (&mut b.marks, &mut b.text)
                };
                let inserted = rich_text::Marks::uniform(
                    replacement.len(),
                    marks.style_at(r.start).for_typing(),
                );
                marks.replace(r.clone(), replacement.len(), inserted);
                text.replace_range(r, &replacement);
            }
        }
        page.mark_edited();
        self.rebuild(w, cx);
        self.save(cx);
        if self.editor_state.find.open && !all {
            self.next_match(next as isize, cx);
        }
        if let Some(id) = self.latest_change().filter(|id| Some(*id) != prior) {
            self.toasts.replaced(count, id, find, replacement);
        }
        cx.notify();
    }
    pub(crate) fn latest_change(&self) -> Option<u64> {
        self.editor_state
            .history
            .get(&self.id())
            .and_then(|h| h.latest_id())
    }
}

#[cfg(test)]
mod tests {
    use super::matches;
    #[test]
    fn original_match_offsets() {
        assert!(matches("İstanbul 🧭 İST", "ist").is_empty());
        assert_eq!(matches("İstanbul 🧭 İST", "i"), [0..2, 15..17]);
        assert_eq!(matches("aAaA", "aa"), [0..2, 2..4]);
        assert!(matches("abc", "").is_empty())
    }
}
