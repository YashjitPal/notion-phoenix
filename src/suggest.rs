use crate::{
    Nori,
    discussion::{Post, Thread},
    rich_text::{Inline, Marks},
    table::Coord,
    workspace,
};
use gpui::{Context, Window};

fn mark(style: &mut Inline, id: u64, insert: bool) {
    if let Some((old, _)) = style.suggestion.replace((id, insert)) {
        style.threads.retain(|t| *t != old);
    }
    if !style.threads.contains(&id) {
        style.threads.push(id);
    }
}

// Keep both sides of a replacement in the same rich-text run sequence. History,
// block moves and save/load then preserve the original formatting on either side.
fn reviewed(text: &str, marks: &Marks, decision: Option<(u64, bool)>) -> (String, Marks) {
    let mut out = String::new();
    let mut result = Marks::default();
    marks.visit(0..text.len(), |range, mut style| {
        if let Some((id, insert)) = style.suggestion
            && decision.is_none_or(|(target, _)| id == target)
        {
            if insert != decision.is_some_and(|(_, accept)| accept) {
                return;
            }
            style.suggestion = None;
            style.threads.retain(|t| *t != id);
        }
        result.append(out.len(), Marks::uniform(range.len(), style));
        out.push_str(&text[range]);
    });
    (out, result)
}

pub(crate) fn context(block: &crate::Block, id: u64) -> [String; 2] {
    let mut parts = [String::new(), String::new()];
    let mut collect = |text: &str, marks: &Marks| {
        marks.visit(0..text.len(), |range, style| {
            if let Some((target, added)) = style.suggestion
                && id == target
            {
                parts[usize::from(added)]
                    .push_str(style.equation.as_deref().unwrap_or(&text[range]));
            }
        })
    };
    collect(&block.text, &block.marks);
    if let Some(table) = &block.table {
        for cell in table.rows.iter().flatten() {
            collect(&cell.text, &cell.marks);
        }
    }
    parts
}

fn resolve(text: &mut String, marks: &mut Marks, id: u64, accept: bool) {
    if marks.threads().any(|t| t == id) {
        (*text, *marks) = reviewed(text, marks, Some((id, accept)));
    }
}

impl Nori {
    pub(crate) fn toggle_suggest(&mut self, cx: &mut Context<Self>) {
        if self.page().locked {
            return;
        }
        self.editor_state.suggesting = !self.editor_state.suggesting;
        self.editor_state.bar.hide();
        cx.notify();
    }

    pub(crate) fn propose(
        &mut self,
        i: usize,
        at: Option<Coord>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked {
            return;
        }
        let block = &self.page().blocks[i - 1];
        let (input, old, marks) = if let Some(at) = at {
            let cell = &self.table(i - 1).rows[at.row][at.col];
            (
                self.tables.field(at).unwrap().clone(),
                &cell.text,
                &cell.marks,
            )
        } else {
            (self.fields[i].clone(), &block.text, &block.marks)
        };
        let field = input.read(cx);
        let range = field.previous_selection.clone();
        let start = range.start;
        let Some(deleted) = old.get(range.clone()) else {
            return;
        };
        let Some(end) = field.content.len().checked_sub(old.len() - range.end) else {
            return;
        };
        if start > end
            || !field.content.starts_with(&old[..start])
            || !field.content.ends_with(&old[range.end..])
            || field.content.as_ref() == old
        {
            return;
        }
        let left = start
            .checked_sub(1)
            .and_then(|pos| marks.style_at(pos).suggestion);
        let right = marks.style_at(range.end).suggestion;
        let existing = marks
            .style_at(start)
            .suggestion
            .or(left)
            .or(right)
            .map(|(id, _)| id)
            .filter(|id| {
                self.workspace
                    .threads
                    .get(id)
                    .is_some_and(|t| t.open() && t.posts[0].suggestion)
            });
        let Some(id) = existing.or_else(|| {
            self.workspace
                .threads
                .keys()
                .next_back()
                .copied()
                .unwrap_or_default()
                .checked_add(1)
        }) else {
            return;
        };
        // Backspacing an unaccepted insertion cancels it. Only text which
        // existed before the proposal is retained as a tracked deletion.
        let (removed, mut before) = reviewed(deleted, &marks.slice(range), None);
        before.apply(0..removed.len(), |s| mark(s, id, false));
        input.update(cx, |f, cx| {
            if start < end {
                f.marks.apply(start..end, |s| mark(s, id, true));
            }
            if !removed.is_empty() {
                f.keep_deletion(start, &removed, before, w, cx);
            }
            cx.notify();
        });
        if existing.is_none() {
            self.workspace.threads.insert(
                id,
                Thread {
                    home: self.id(),
                    posts: vec![Post {
                        body: crate::reference::FORMAT_SUGGEST_ON.into(),
                        created: workspace::now(),
                        edited: false,
                        reaction: false,
                        suggestion: true,
                    }],
                    resolved: false,
                },
            );
            self.refresh_threads(cx);
        }
    }

    pub(crate) fn review_suggestion(
        &mut self,
        id: u64,
        accept: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page().locked
            || !self
                .workspace
                .threads
                .get(&id)
                .is_some_and(|t| t.open() && t.posts[0].suggestion)
        {
            return;
        }
        self.discard_thread(w, cx);
        for block in &mut self.page_mut().blocks {
            resolve(&mut block.text, &mut block.marks, id, accept);
            if let Some(table) = &mut block.table {
                for cell in table.rows.iter_mut().flatten() {
                    resolve(&mut cell.text, &mut cell.marks, id, accept);
                }
            }
        }
        self.page_mut().mark_edited();
        self.editor_state.typed = false;
        self.rebuild(w, cx);
        self.save(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn review_preserves_other_annotations_and_original_unicode() {
        let text = "💚red蓝!";
        let mut marks = Marks::default();
        marks.apply(4..7, |s| {
            s.bold = true;
            s.threads.push(9);
            mark(s, 10, false);
        });
        marks.apply(7..10, |s| mark(s, 10, true));
        marks.apply(10..11, |s| mark(s, 11, true));
        let (old, before) = reviewed(text, &marks, Some((10, false)));
        assert_eq!(old, "💚red!");
        assert!(before.style_at(4).bold);
        assert_eq!(before.style_at(4).threads, [9]);
        let (new, after) = reviewed(text, &marks, Some((10, true)));
        assert_eq!(new, "💚蓝!");
        assert_eq!(after.style_at(7).suggestion, Some((11, true)));
        assert!(after.valid_for(&new));
        assert_eq!(reviewed(text, &marks, None).0, "💚red");
    }
}
