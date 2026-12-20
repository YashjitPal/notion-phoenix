//! Preserve flat editor indices while nesting the visual rows in native flex columns.
use super::*;
use crate::notion::Presentation;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Rows(Vec<Stateful<Div>>);
impl Rows {
    pub fn child(mut self, element: Stateful<Div>) -> Self {
        self.0.push(element);
        self
    }
}

struct Group {
    tracks: Vec<(usize, f32)>,
    gap: f32,
    stacked: bool,
}

pub(super) struct Plan {
    pub base: Vec<u16>,
    pub widths: Vec<f32>,
    groups: HashMap<usize, Group>,
}

impl Plan {
    pub fn new(page: &Page, hidden: &[bool], width: f32) -> Self {
        let mut plan = Self {
            base: vec![0; page.blocks.len()],
            widths: vec![width; page.blocks.len()],
            groups: HashMap::new(),
        };
        let widths = &mut plan.widths;
        for (i, b) in page.blocks.iter().enumerate() {
            if hidden[i] || !b.structural() {
                continue;
            }
            let end = page.tree_end(i);
            if matches!(b.presentation, Some(Presentation::Synced)) {
                for base in &mut plan.base[i + 1..end] {
                    *base += 1;
                }
                continue;
            }
            if !matches!(b.presentation, Some(Presentation::Group)) {
                continue;
            }
            let mut start = i + 1;
            let mut tracks = vec![];
            while start < end {
                let c = &page.blocks[start];
                let Some(Presentation::Column(ratio)) = c.presentation else {
                    break;
                };
                if !c.structural() || c.level != b.level + 1 {
                    break;
                }
                let stop = page.tree_end(start);
                tracks.push((stop, ratio.unwrap_or(0.)));
                start = stop;
            }
            if start != end || tracks.is_empty() {
                continue;
            }
            let count = tracks.len() as f32;
            let total: f32 = tracks.iter().map(|t| t.1).sum();
            if !(0.98..=1.02).contains(&total) || tracks.iter().any(|t| t.1 <= 0.) {
                for (_, r) in &mut tracks {
                    *r = 1. / count;
                }
            }
            let gap = if widths[i] >= 850. { 66. } else { 48. };
            let usable = widths[i] - gap * (count - 1.);
            let stacked = tracks.iter().any(|t| usable * t.1 < 145.);
            start = i + 1;
            for &(stop, r) in &tracks {
                for j in start + 1..stop {
                    plan.base[j] += 2;
                    widths[j] = if stacked { widths[i] } else { usable * r };
                }
                start = stop;
            }
            plan.groups.insert(
                i,
                Group {
                    tracks,
                    gap,
                    stacked,
                },
            );
        }
        plan
    }

    pub fn grouped(&self) -> bool {
        !self.groups.is_empty()
    }

    pub fn arrange(self, rows: Rows, scroll: &ScrollHandle) -> Vec<AnyElement> {
        debug_assert_eq!(rows.0.len(), self.base.len());
        if self.groups.is_empty() {
            return rows
                .0
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect();
        }
        let mut iter = rows.0.into_iter().enumerate().peekable();
        self.take(&mut iter, self.base.len(), scroll)
    }

    fn take(
        &self,
        iter: &mut std::iter::Peekable<impl Iterator<Item = (usize, Stateful<Div>)>>,
        end: usize,
        scroll: &ScrollHandle,
    ) -> Vec<AnyElement> {
        let mut result = vec![];
        while iter.peek().is_some_and(|(i, _)| *i < end) {
            let (i, el) = iter.next().unwrap();
            let Some(group) = self.groups.get(&i) else {
                result.push(el.scroll_item(scroll, i + 2).into_any_element());
                continue;
            };
            let mut wrap = div()
                .id(("columns", i))
                .scroll_item(scroll, i + 2)
                .flex()
                .min_w_0()
                .flex_shrink_0()
                .items_start()
                .mt(px(14.))
                .mb(px(6.))
                .when(group.stacked, |e| e.flex_col().gap(px(14.)))
                .when(!group.stacked, |e| e.gap(px(group.gap)));
            for &(stop, ratio) in &group.tracks {
                let (col, _) = iter.next().unwrap();
                let track = column()
                    .id(("column", col))
                    .scroll_item(scroll, col + 2)
                    .min_w_0()
                    .when(group.stacked, |e| e.w_full().flex_shrink_0())
                    .when(!group.stacked, |e| {
                        e.flex_1().flex_grow(ratio * group.tracks.len() as f32)
                    })
                    .children(self.take(iter, stop, scroll));
                wrap = wrap.child(track);
            }
            result.push(wrap.into_any_element());
        }
        result
    }
}

pub(super) fn card(
    ws: &Workspace,
    id: usize,
    i: usize,
    b: &Block,
    cx: &mut Context<Nori>,
) -> Option<Stateful<Div>> {
    if b.kind != Kind::Text {
        return None;
    }
    let Presentation::Card {
        kind,
        remote,
        label,
        symbol,
    } = b.presentation.as_ref()?
    else {
        return None;
    };
    let page = ws.notion.get(&id);
    let href = b
        .marks
        .link_at(0)
        .map(|(_, link)| link)
        .filter(|s| crate::editor::valid_link(s));
    let subpage = matches!(
        kind.as_str(),
        "child_page" | "link_to_page" | "child_database"
    );
    // A child block's own ID is the page ID. A link_to_page block
    // has a different ID from its destination.
    let dest = match kind.as_str() {
        "child_page" | "child_database" => Some(remote.clone()),
        "link_to_page" => href.as_deref().and_then(|s| crate::notion::page_id(s).ok()),
        _ => None,
    };
    let child = kind == "child_page";
    let target = dest.as_ref().and_then(|key| ws.local_target(key));
    let fallback = page.map(|l| format!("https://www.notion.so/{}#{remote}", l.remote));
    let url = href.or(fallback);
    let is_button = kind == "button";
    let title = if child {
        ws.visible_text(b).into_owned()
    } else if !label.is_empty() {
        label.clone()
    } else if let Some(target) = target {
        ws.pages[target].name().to_string()
    } else if b.text.starts_with('[') || b.text == *kind || b.text.is_empty() {
        match kind.as_str() {
            "unsupported" => "Open in Notion".into(),
            "button" => "Button in Notion".into(),
            _ => {
                let mut s = kind.replace('_', " ");
                if let Some(first) = s.get_mut(..1) {
                    first.make_ascii_uppercase();
                }
                s
            }
        }
    } else {
        b.text.clone()
    };
    let icon = if !symbol.is_empty() {
        symbol.as_str()
    } else if let Some(j) = target {
        ws.pages[j].display_icon()
    } else {
        match kind.as_str() {
            "child_database" => "icon:database:gray",
            "button" => "icon:button:gray",
            "video" => "icon:playback-play-button:gray",
            "audio" => "icon:music:gray",
            "file" | "pdf" => "icon:document:gray",
            "child_page" | "link_to_page" => "",
            _ => "icon:link:gray",
        }
    };
    Some(
        button(("imported", i))
            .min_w_0()
            .max_w_full()
            .h(px(31.))
            .when(subpage, |e| {
                e.flex_1().px_0().font_weight(FontWeight::MEDIUM)
            })
            .when(!subpage, |e| {
                e.border_1()
                    .border_color(crate::theme::border())
                    .px(px(9.))
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
            })
            .when(!subpage && !is_button, |e| e.flex_1().h(px(42.)))
            .child(if icon == "✦" {
                div()
                    .w(px(20.))
                    .text_center()
                    .text_size(px(20.))
                    .text_color(rgb(0x548de5))
                    .child("✦")
            } else {
                page_icon(icon)
            })
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(subpage, |el| {
                        el.border_b_1().border_color(crate::theme::border())
                    })
                    .child(title),
            )
            .when(!subpage && !is_button, |e| {
                e.child(div().flex_1()).child(icons::icon("new-tab", 14.))
            })
            .when(is_button, |e| {
                e.tip(
                    "Open the original button in Notion",
                    None,
                    TipPlacement::Below,
                    TIP_DELAY,
                )
            })
            .on_click(cx.listener(move |s, e: &ClickEvent, w, cx| {
                cx.stop_propagation();
                if let Some(j) = target.filter(|j| s.workspace.live(*j)) {
                    s.open(j, e.modifiers().control, w, cx);
                } else if child && let Some(id) = dest.as_ref() {
                    s.open_database_row(id.clone(), w, cx);
                } else if let Some(url) = &url {
                    s.follow_link(url, w, cx);
                } else {
                    s.toasts
                        .post("This block needs its original Notion connection.");
                    cx.notify();
                }
            })),
    )
}

#[cfg(test)]
mod tests {
    use super::{Block, Page, Plan, Presentation};
    #[test]
    fn ratio_and_stacking_keep_logical_rows() {
        let mut p = Page {
            blocks: vec![Block {
                presentation: Some(Presentation::Group),
                ..Default::default()
            }]
            .into(),
            ..Default::default()
        };
        for ratio in [0.25, 0.75] {
            p.blocks.push(Block {
                level: 1,
                presentation: Some(Presentation::Column(Some(ratio))),
                ..Default::default()
            });
            p.blocks.push(Block {
                level: 2,
                text: "content".into(),
                ..Default::default()
            });
        }
        p.blocks.push(Block::default());
        let hidden = vec![false; p.blocks.len()];
        let wide = Plan::new(&p, &hidden, 960.);
        assert!(!wide.groups[&0].stacked);
        assert_eq!(wide.widths[2] * 3., wide.widths[4]);
        assert_eq!(wide.base, vec![0, 0, 2, 0, 2, 0]);
        let small = Plan::new(&p, &hidden, 340.);
        assert!(small.groups[&0].stacked);
        assert!(small.widths.iter().all(|w| *w == 340.));
        assert!(!Plan::new(&p, &[true; 6], 960.).grouped());
    }
}
