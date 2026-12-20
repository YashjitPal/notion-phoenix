use super::*;
use crate::discussion::{Discussion, Post, Prompt};
use std::collections::BTreeSet;

fn post_body(post: &Post, compact: bool, origin: Option<(&Block, u64)>) -> Div {
    if post.suggestion
        && let Some((block, id)) = origin
    {
        let [removed, added] = crate::suggest::context(block, id);
        let replace = !removed.is_empty() && !added.is_empty();
        let mut body = column()
            .min_w_0()
            .mt(px(SUGGEST_PREVIEW_TOP))
            .gap(px(SUGGEST_PREVIEW_GAP))
            .text_size(px(SUGGEST_FONT))
            .line_height(px(SUGGEST_LINE));
        for (deleting, label, value) in [
            (
                true,
                if replace {
                    SUGGEST_REPLACE
                } else {
                    SUGGEST_REMOVE
                },
                removed,
            ),
            (
                false,
                if replace { SUGGEST_WITH } else { SUGGEST_ADD },
                added,
            ),
        ] {
            if value.is_empty() {
                continue;
            }
            let fg = if deleting {
                rgb(MUTED)
            } else if crate::theme::is_light() {
                gpui::rgb(SUGGEST_LIGHT_LABEL)
            } else {
                gpui::rgb(SUGGEST_DARK_LABEL)
            };
            let label = format!("{label}: ");
            let text = StyledText::new(format!("{label}“{value}”")).with_highlights([(
                0..label.len(),
                HighlightStyle {
                    color: Some(fg.into()),
                    ..Default::default()
                },
            )]);
            body = body.child(
                div()
                    .text_color(rgb(if deleting { LABEL } else { MENU_SELECTED_ICON }))
                    .when(compact, |e| e.truncate())
                    .child(text),
            );
            if compact {
                break;
            }
        }
        body
    } else if post.reaction {
        row().child(icons::page_symbol(&post.body, SIDE_GLYPH))
    } else {
        div()
            .when(compact, |e| e.truncate())
            .child(post.body.clone())
    }
}

const CARD_HEIGHT: f32 = 68.;
const RAIL_PAD: f32 = (DISCUSSION_RAIL - THREAD_WIDTH) / 2.;
pub(super) struct Rail {
    pub extra: f32,
    seen: BTreeSet<u64>,
    active: Option<u64>,
    bottom: f32,
    last: f32,
}
pub(super) struct RowContext<'a> {
    pub discussion: &'a mut Discussion,
    pub workspace: &'a Workspace,
    pub scroll: &'a ScrollHandle,
    pub block: &'a Block,
}
impl Rail {
    pub fn new(page: &Page, width: f32, d: &Discussion, popup: Option<Popup>) -> Self {
        let visible = Discussion::margin(page, width)
            && (popup == Some(Popup::Thread)
                || (!d.highlights.open.is_empty()
                    && page
                        .blocks
                        .iter()
                        .flat_map(Block::thread_ids)
                        .any(|id| d.highlights.open.contains(&id))));
        Self {
            extra: if visible { DISCUSSION_RAIL } else { 0. },
            seen: BTreeSet::new(),
            active: d.id.filter(|_| popup == Some(Popup::Thread)),
            bottom: 0.,
            last: 0.,
        }
    }
    pub fn tail(&self) -> f32 {
        (self.bottom - self.last).max(0.)
    }
    pub fn indicator(
        &mut self,
        ctx: RowContext<'_>,
        i: usize,
        w: &mut Window,
        cx: &mut Context<Nori>,
    ) -> Option<Div> {
        let RowContext {
            discussion: d,
            workspace,
            scroll,
            block,
        } = ctx;
        if d.highlights.open.is_empty() {
            return None;
        }
        let ids = block
            .thread_ids()
            .filter(|id| d.highlights.open.contains(id) && self.seen.insert(*id))
            .collect::<Vec<_>>();
        let &id = ids.first()?;
        if self.extra == 0. {
            let count = ids
                .iter()
                .map(|k| workspace.threads[k].posts.len())
                .sum::<usize>();
            let multiple = ids.len() > 1;
            return Some(
                div().absolute().right(px(-44.)).top(px(1.)).child(
                    button(("thread-indicator", i))
                        .track_scroll(d.cards.entry(id).or_default())
                        .h(px(24.))
                        .px(px(3.))
                        .gap(px(3.))
                        .text_size(px(12.))
                        .text_color(rgb(MUTED))
                        .child(icon("thread-count", 16.))
                        .child(count.to_string())
                        .on_click(cx.listener(move |s, _, w, cx| {
                            if multiple {
                                s.show(Popup::ThreadList, w, cx)
                            } else {
                                s.open_thread(id, Some(i), w, cx)
                            }
                        })),
                ),
            );
        }
        let top = scroll
            .bounds_for_item(i + 2)
            .map_or(self.bottom, |b| f32::from(b.top()));
        self.last = top;
        let gap = (self.bottom - top).max(0.);
        let mut stack = column()
            .absolute()
            .top(px(gap))
            .right(px(-THREAD_WIDTH - RAIL_PAD))
            .gap(px(THREAD_GAP));
        self.bottom = top + gap;
        for id in ids {
            let t = &workspace.threads[&id];
            let hover = d.hovered == Some(id);
            let active = self.active == Some(id);
            let shift = d.shifts.entry(id).or_default().animate(
                if active {
                    THREAD_OPEN_SHIFT
                } else if hover {
                    THREAD_HOVER_SHIFT
                } else {
                    0.
                },
                THREAD_MS,
                w,
                cx,
            );
            if active {
                d.active_shift = shift;
            }
            let shade = Hsla::from(rgb(CANVAS)).blend(
                rgba(
                    (THREAD_HOVERED << 8)
                        | ((shift / THREAD_HOVER_SHIFT).clamp(0., 1.) * 255.).round() as u32,
                )
                .into(),
            );
            let mut card = column()
                .id(("margin-comment", id as usize))
                .track_scroll(d.cards.entry(id).or_default())
                .relative()
                .left(px(-shift))
                .cursor_pointer()
                .w(px(THREAD_WIDTH))
                .h(px(CARD_HEIGHT))
                .px(px(THREAD_PAD))
                .rounded(px(THREAD_RADIUS))
                .border_1()
                .border_color(rgb(BORDER))
                .bg(shade)
                .when(active, |e| e.opacity(0.))
                .justify_center()
                .gap(px(THREAD_GAP))
                .font_family("Segoe UI")
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(rgb(TEXT))
                .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                    if *over {
                        s.discussion.hovered = Some(id);
                    } else if s.discussion.hovered == Some(id) {
                        s.discussion.hovered = None;
                    }
                    s.paint_threads(cx);
                }))
                .on_click(cx.listener(move |s, _, w, cx| s.open_thread(id, Some(i), w, cx)));
            let mut author = author(&t.posts[0]);
            if t.posts.len() > 1 {
                author = author
                    .child(div().flex_1())
                    .child(icon("thread-count", 15.))
                    .child((t.posts.len() - 1).to_string());
            }
            card = card
                .child(author)
                .child(post_body(&t.posts[0], true, Some((block, id))));
            stack = stack.child(card);
            self.bottom += CARD_HEIGHT + THREAD_GAP;
        }
        Some(stack)
    }
}

fn author(post: &Post) -> Div {
    let seconds = workspace::now().saturating_sub(post.created);
    let time = match seconds {
        0..60 => "Just now".to_string(),
        60..3600 => format!("{}m", seconds / 60),
        3600..86400 => format!("{}h", seconds / 3600),
        _ => format!("{}d", seconds / 86400),
    };
    row()
        .gap(px(THREAD_GAP))
        .text_size(px(12.))
        .line_height(px(18.))
        .child(
            row()
                .size(px(20.))
                .rounded_full()
                .bg(rgb(HOVER))
                .justify_center()
                .child("Y"),
        )
        .child(div().font_weight(FontWeight::SEMIBOLD).child("You"))
        .child(div().text_color(rgb(MUTED)).child(time))
        .when(post.edited, |e| {
            e.child(div().text_color(rgb(MUTED)).child("(edited)"))
        })
}

impl Nori {
    fn thread_index(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut col = column()
            .id("all-threads")
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(THREAD_GAP));
        if let Some(link) = self
            .workspace
            .notion
            .get(&self.id())
            .filter(|l| l.database.is_none())
        {
            col = col.child(row().justify_between().child("Shared in Notion").when(
                self.sync.connected,
                |r| {
                    r.child(
                        button("load-shared-comments")
                            .text_size(px(12.))
                            .text_color(rgb(BLUE))
                            .child(if link.comments.contains_key(&link.remote) {
                                "Refresh"
                            } else {
                                "Load comments"
                            })
                            .on_click(cx.listener(|s, _, w, cx| s.refresh_shared_comments(w, cx))),
                    )
                },
            ));
            if let Some((_, msg)) = self
                .sync
                .comment_status
                .as_ref()
                .filter(|(id, _)| *id == self.id())
            {
                col = col.child(
                    div()
                        .text_color(rgb(MUTED))
                        .text_size(px(12.))
                        .child(msg.clone()),
                );
            }
            if self.primary && self.sync.connected {
                if let Some((field, reply)) = self.sync.shared_drafts.get(&self.id()) {
                    let label = reply.as_ref().map_or("New shared comment".to_owned(), |r| {
                        let who = link
                            .comments
                            .get(&link.remote)
                            .and_then(|comments| comments.iter().find(|c| &c.discussion == r))
                            .map_or("discussion", |c| c.author.as_str());
                        format!("Reply to {who}")
                    });
                    col = col.child(
                        column()
                            .flex_shrink_0()
                            .gap(px(8.))
                            .p(px(10.))
                            .rounded(px(8.))
                            .bg(rgb(CANVAS))
                            .child(div().text_size(px(12.)).child(label))
                            .child(field.clone())
                            .child(
                                row()
                                    .justify_end()
                                    .child(button("cancel-share").child("Cancel").on_click(
                                        cx.listener(|s, _, _, cx| {
                                            let id = s.id();
                                            s.sync.shared_drafts.remove(&id);
                                            cx.notify();
                                        }),
                                    ))
                                    .child(
                                        button("post-share")
                                            .text_color(rgb(if self.sync.busy {
                                                MUTED
                                            } else {
                                                BLUE
                                            }))
                                            .child("Post to Notion")
                                            .on_click(
                                                cx.listener(|s, _, w, cx| s.post_shared(w, cx)),
                                            ),
                                    ),
                            ),
                    );
                } else {
                    col = col.child(
                        button("write-shared")
                            .text_color(rgb(BLUE))
                            .child("Add shared comment")
                            .on_click(cx.listener(|s, _, w, cx| s.draft_shared(None, w, cx))),
                    );
                }
            }
            if let Some(comments) = link.comments.get(&link.remote) {
                for comment in comments.iter().rev().take(100) {
                    col = col.child(
                        column()
                            .flex_shrink_0()
                            .p(px(THREAD_PAD))
                            .rounded(px(THREAD_RADIUS))
                            .bg(rgb(CANVAS))
                            .child(
                                row()
                                    .gap(px(5.))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::MEDIUM)
                                            .truncate()
                                            .child(comment.author.clone()),
                                    )
                                    .child(div().text_size(px(11.)).text_color(rgb(MUTED)).child(
                                        comment.created.get(..10).unwrap_or_default().to_owned(),
                                    )),
                            )
                            .child(comment.body.clone())
                            .when(
                                self.primary
                                    && self.sync.connected
                                    && !self.sync.shared_drafts.contains_key(&self.id()),
                                |el| {
                                    let thread = comment.discussion.clone();
                                    el.child(
                                        button(SharedString::from(format!("reply-{}", comment.id)))
                                            .text_size(px(12.))
                                            .text_color(rgb(BLUE))
                                            .child("Reply in Notion")
                                            .on_click(cx.listener(move |s, _, w, cx| {
                                                s.draft_shared(Some(thread.clone()), w, cx)
                                            })),
                                    )
                                },
                            )
                            .when(comment.attachments > 0, |el| {
                                el.child(div().text_color(rgb(MUTED)).child(format!(
                                    "{} attachments in Notion",
                                    comment.attachments
                                )))
                            }),
                    );
                }
                if comments.len() > 100 {
                    col = col.child("Showing the latest 100 comments");
                }
            }
            col = col.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(MUTED))
                    .child("Only Post to Notion shares a comment. Page annotations stay local."),
            );
        }
        let entries = self.thread_locations();
        for resolved in [false, true] {
            let mut heading = true;
            for &(id, block) in &entries {
                let thread = &self.workspace.threads[&id];
                if thread.resolved != resolved {
                    continue;
                }
                if heading {
                    col = col.child(
                        div()
                            .text_color(rgb(MUTED))
                            .text_size(px(12.))
                            .child(if resolved { "Resolved" } else { "Open" }),
                    );
                    heading = false;
                }
                let text = block.map_or(THREAD_ORPHAN, |i| self.page().blocks[i].text.as_str());
                col = col.child(
                    column()
                        .id(("thread-link", id as usize))
                        .cursor_pointer()
                        .rounded(px(THREAD_RADIUS))
                        .flex_shrink_0()
                        .gap(px(THREAD_GAP))
                        .p(px(THREAD_PAD))
                        .hover(|v| v.bg(rgb(HOVER)))
                        .when(!text.is_empty(), |e| {
                            e.child(
                                div()
                                    .truncate()
                                    .text_color(rgb(MUTED))
                                    .text_size(px(12.))
                                    .child(text.to_owned()),
                            )
                        })
                        .child(author(&thread.posts[0]))
                        .child(post_body(
                            &thread.posts[0],
                            true,
                            block.map(|i| (&self.page().blocks[i], id)),
                        ))
                        .on_click(cx.listener(move |s, _, w, cx| {
                            if let Some(i) = block {
                                s.scroll.scroll_to_item(i + 2);
                            }
                            s.open_thread(id, block, w, cx);
                        })),
                );
            }
        }
        col
    }

    fn thread_actions(&self, i: usize, cx: &mut Context<Self>) -> Div {
        let reaction = self
            .discussion
            .id
            .and_then(|id| self.workspace.threads.get(&id))
            .and_then(|t| t.posts.get(i))
            .is_some_and(|post| post.reaction);
        column()
            .gap(px(2.))
            .when(!reaction, |el| {
                el.child(
                    button("edit-reply")
                        .child(icon("rename", 16.))
                        .child(THREAD_EDIT)
                        .on_click(cx.listener(move |s, _, w, cx| s.edit_post(i, w, cx))),
                )
            })
            .child(
                button("delete-reply")
                    .child(icon("trash", 16.))
                    .child(THREAD_DELETE)
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.discussion.prompt = Prompt::Delete(i);
                        s.focus.focus(w, cx);
                        cx.notify()
                    })),
            )
    }
    fn thread_content(&self, cx: &mut Context<Self>) -> Div {
        let d = &self.discussion;
        let list = self.popup == Some(Popup::ThreadList);
        let t =
            d.id.and_then(|id| self.workspace.threads.get(&id))
                .filter(|_| !list);
        let mut col = column().min_h_0().gap(px(THREAD_PAD));
        let empty = self.comment.read(cx).content.trim().is_empty();
        if list || t.is_some() {
            col = col.child(
                row()
                    .flex_shrink_0()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(if list {
                        "Comments"
                    } else {
                        THREAD_TITLE
                    }))
                    .child(div().flex_1())
                    .when_some(
                        t.filter(|_| empty && d.edit.is_none() && d.prompt == Prompt::None),
                        |e, t| {
                            if t.posts.first().is_some_and(|post| post.suggestion) {
                                let id = d.id.unwrap();
                                if self.page().locked {
                                    return e;
                                }
                                return e
                                    .child(
                                        button("accept-suggestion")
                                            .child(icon("check", ICON_SM))
                                            .tracked_tip(
                                                d.accept.clone(),
                                                SUGGEST_ACCEPT,
                                                None,
                                                TipPlacement::Above,
                                                GRIP_TIP_MS,
                                            )
                                            .on_click(cx.listener(move |s, _, w, cx| {
                                                s.review_suggestion(id, true, w, cx)
                                            })),
                                    )
                                    .child(
                                        button("reject-suggestion")
                                            .child(icon("find-close", ICON_SM))
                                            .tracked_tip(
                                                d.reject.clone(),
                                                SUGGEST_REJECT,
                                                None,
                                                TipPlacement::Above,
                                                GRIP_TIP_MS,
                                            )
                                            .on_click(cx.listener(move |s, _, w, cx| {
                                                s.review_suggestion(id, false, w, cx)
                                            })),
                                    );
                            }
                            let label = if t.resolved {
                                THREAD_REOPEN
                            } else {
                                THREAD_RESOLVE
                            };
                            e.child(
                                button("resolve-thread")
                                    .child(icon("check", 16.))
                                    .child(label)
                                    .tip(label, None, TipPlacement::Above, GRIP_TIP_MS)
                                    .on_click(cx.listener(|s, _, w, cx| s.resolve_thread(w, cx))),
                            )
                        },
                    )
                    .child(
                        button("close-thread")
                            .child(icon("find-close", ICON_SM))
                            .tip(THREAD_CLOSE, None, TipPlacement::Above, GRIP_TIP_MS)
                            .on_click(cx.listener(|s, _, w, cx| s.close_thread(w, cx))),
                    ),
            );
        }
        if list {
            return col.child(self.thread_index(cx));
        }
        if let Some(t) = t {
            let mut replies = column()
                .id("replies")
                .track_scroll(&d.scroll)
                .min_h_0()
                .overflow_y_scroll()
                .gap(px(THREAD_PAD));
            for (i, post) in t.posts.iter().enumerate() {
                let head = author(post).child(div().flex_1()).when(
                    !t.resolved
                        && !post.suggestion
                        && empty
                        && d.edit.is_none()
                        && d.prompt == Prompt::None,
                    |e| {
                        e.child(
                            button(("post-actions", i))
                                .child(icon("more", 16.))
                                .tip(THREAD_ACTIONS, None, TipPlacement::Above, GRIP_TIP_MS)
                                .on_click(cx.listener(move |s, _, w, cx| {
                                    s.discussion.prompt = Prompt::Actions(i);
                                    s.focus.focus(w, cx);
                                    cx.notify()
                                })),
                        )
                    },
                );
                replies = replies.child(
                    column()
                        .flex_shrink_0()
                        .gap(px(THREAD_GAP))
                        .child(head)
                        .child(
                            div()
                                .pl(px(26.))
                                .when(d.edit == Some(i), |e| e.opacity(0.45))
                                .child(post_body(
                                    post,
                                    false,
                                    d.block.and_then(|i| self.page().blocks.get(i)).zip(d.id),
                                )),
                        ),
                );
            }
            col = col.child(replies);
            if t.resolved || t.posts.is_empty() {
                return col;
            }
        }
        if let Prompt::Actions(i) = d.prompt {
            return col.child(self.thread_actions(i, cx));
        }
        col.child(
            row()
                .flex_shrink_0()
                .gap(px(THREAD_GAP))
                .when(t.is_some(), |e| {
                    e.pt(px(DRAFT_TOP)).border_t_1().border_color(rgb(BORDER))
                })
                .when(d.edit.is_some(), |e| {
                    e.child(div().text_color(rgb(MUTED)).child(THREAD_EDIT))
                })
                .child(div().min_w_0().flex_1().child(self.comment.clone()))
                .child(
                    button("send-comment")
                        .px(px(0.))
                        .child(icon("thread-send", 24.).text_color(rgb(if empty {
                            MUTED
                        } else {
                            BLUE
                        })))
                        .on_click(cx.listener(|s, _, w, cx| s.submit_thread(w, cx))),
                ),
        )
    }

    pub(super) fn thread_popup(
        &mut self,
        frame: MenuFrame,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let view = w.viewport_size();
        let list = self.popup == Some(Popup::ThreadList);
        let d = &self.discussion;
        let margin = !list
            && Discussion::margin(self.page(), self.document_width(w))
            && d.block.is_some_and(|i| !self.page().hidden(i));
        let new = !list && d.id.is_none();
        let width = if margin {
            THREAD_WIDTH
        } else if new {
            DRAFT_WIDTH
        } else {
            THREAD_POPUP
        };
        let mut anchor = Anchor::TopCenter;
        let mut position = d.origin + point(px(0.), px(THREAD_OFFSET));
        if list {
            position = point(
                view.width - px(THREAD_PAD),
                px(tab_height(w) + TOPBAR_HEIGHT),
            );
            anchor = Anchor::TopRight;
        } else if margin
            && let Some(mut bounds) = d.block.and_then(|b| self.scroll.bounds_for_item(b + 2))
        {
            bounds.origin += self.scroll.offset();
            let card =
                d.id.and_then(|id| d.cards.get(&id))
                    .map(|h| h.bounds())
                    .filter(|r| r.size.width == px(THREAD_WIDTH));
            position = point(
                bounds.right()
                    + px(RAIL_PAD
                        - if card.is_some() {
                            d.active_shift
                        } else {
                            THREAD_OPEN_SHIFT
                        }),
                card.map_or(bounds.top(), |r| r.top()),
            );
            anchor = Anchor::TopLeft;
        }
        let panel = menu()
            .id("discussion-panel")
            .occlude()
            .track_scroll(&d.panel)
            .w(px(width).min((view.width - px(THREAD_PAD * 2.)).max(px(1.))))
            .max_h(view.height * (THREAD_MAX_VH / 100.))
            .when(!new, |e| e.min_h(px(THREAD_MIN)))
            .when(margin, |e| {
                e.bg(rgb(THREAD_SELECTED)).rounded(px(THREAD_RADIUS))
            })
            .p(px(THREAD_PAD))
            .when(new, |e| e.pt(px(DRAFT_TOP)))
            .text_size(px(14.))
            .line_height(px(20.))
            .child(self.thread_content(cx))
            .on_click(|_, _, cx| cx.stop_propagation());
        div()
            .id("discussion-dismiss")
            .absolute()
            .inset_0()
            .occlude()
            .child(
                anchored()
                    .position(position)
                    .anchor(anchor)
                    .snap_to_window_with_margin(px(THREAD_OFFSET))
                    .child(self.popup_layers[0].wrap(
                        panel,
                        if list {
                            Origin::TopRight
                        } else if margin {
                            Origin::Fade
                        } else {
                            Origin::TopCenter
                        },
                        frame,
                    )),
            )
            .on_click(cx.listener(|s, _, w, cx| s.close_thread(w, cx)))
    }
}
