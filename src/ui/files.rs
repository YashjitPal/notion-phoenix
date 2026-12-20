use super::*;
use crate::{
    local_files,
    spaces::{Catalog, Space},
};

impl Nori {
    fn refresh_pages(&mut self, open: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.settings.files_busy || !self.offline(cx) {
            return;
        }
        if !self.primary || cx.windows().len() > 1 {
            self.settings.files_message =
                "Close other Phoenix windows before refreshing files.".into();
            cx.notify();
            return;
        }
        let file = self.file.clone();
        let ws = self.workspace.clone();
        let n = ws.pages.len();
        self.settings.files_busy = true;
        self.settings.files_message = "Reading Markdown files…".into();
        cx.notify();
        cx.spawn_in(w, async move |weak, cx| {
            let dir = file.with_extension("pages");
            let dest = dir.clone();
            let result = cx
                .background_spawn(async move { local_files::refresh(&dest, &ws) })
                .await;
            let _ = cx.update(|w, cx| {
                weak.update(cx, |s, cx| {
                    if file != s.file {
                        return;
                    }
                    s.settings.files_busy = false;
                    s.settings.files_message = match result {
                        Err(e) => format!("Could not refresh files. {e}"),
                        Ok(changes) => s.apply_files(changes, n, w, cx),
                    };
                    if open && dir.is_dir() {
                        cx.open_with_system(&dir);
                    }
                    cx.notify();
                })
            });
        })
        .detach();
    }
    fn apply_files(
        &mut self,
        changes: local_files::Changes,
        n: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> String {
        let stale = changes
            .edits
            .iter()
            .any(|(i, old, _)| self.workspace.pages.get(*i) != Some(old));
        if self.workspace.pages.len() != n || stale {
            return "Pages changed during refresh. Refresh again.".into();
        }
        let count = changes.edits.len();
        let added = changes.additions.len();
        let mut rebuild = false;
        for (i, _, page) in changes.edits {
            rebuild |= self.id() == i;
            self.workspace.pages[i] = page;
        }
        self.workspace.pages.extend(changes.additions);
        self.workspace.markdown_files = changes.index;
        if rebuild {
            self.rebuild(w, cx);
        }
        self.save(cx);
        format!(
            "{} written · {count} updated · {added} added · {} protected copies · {} skipped",
            changes.exported, changes.copies, changes.skipped
        )
    }
    fn save_backup(&mut self, cx: &mut Context<Self>) {
        if self.settings.files_busy {
            return;
        }
        let dir = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_default();
        let picker = cx.prompt_for_new_path(&dir, Some("Phoenix-backup.json"));
        let ws = self.workspace.clone();
        let file = self.file.clone();
        self.settings.files_busy = true;
        self.settings.files_message = "Saving backup…".into();
        cx.notify();
        cx.spawn(async move |weak, cx| {
            let message = match picker.await {
                Ok(Ok(Some(path))) => {
                    let dest = path.clone();
                    match cx
                        .background_spawn(async move { local_files::backup(ws, &dest) })
                        .await
                    {
                        Ok(n) => {
                            cx.update(|cx| cx.reveal_path(&path));
                            if n == 0 {
                                "Backup saved.".into()
                            } else {
                                format!(
                                    "Backup saved. {n} missing media files could not be included."
                                )
                            }
                        }
                        Err(e) => format!("Could not save backup. {e}"),
                    }
                }
                Ok(Err(e)) => e.to_string(),
                _ => "Backup cancelled.".into(),
            };
            let _ = weak.update(cx, |s, cx| {
                if s.file == file {
                    s.settings.files_message = message;
                    s.settings.files_busy = false;
                    cx.notify()
                }
            });
        })
        .detach();
    }
    fn import_backup(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.settings.files_busy {
            return;
        }
        if !self.primary || cx.windows().len() > 1 || !cx.has_global::<Catalog>() {
            self.settings.files_message =
                "Restore from the main window with other Phoenix windows closed.".into();
            cx.notify();
            return;
        }
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Restore Phoenix backup".into()),
        });
        let file = self.file.clone();
        let mut catalog = cx.global::<Catalog>().clone();
        let index = catalog.entries.len();
        catalog.entries.push(Space {
            id: uuid::Uuid::new_v4().to_string(),
            name: String::new(),
            icon: String::new(),
            bot: None,
            legacy_key: false,
        });
        let dest = catalog.file(index);
        self.settings.files_busy = true;
        self.settings.files_message = "Restoring a separate offline workspace…".into();
        cx.notify();
        cx.spawn_in(w, async move |weak, cx| {
            let result = match picker.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => {
                    cx.background_spawn(async move { local_files::restore(&paths[0], &dest) })
                        .await
                }
                Ok(Err(e)) => Err(e),
                _ => Err(anyhow::anyhow!("Restore cancelled.")),
            };
            let _ = cx.update(|w, cx| {
                weak.update(cx, |s, cx| {
                    if file != s.file {
                        return;
                    }
                    s.settings.files_busy = false;
                    s.settings.files_message = match result {
                        Err(e) => e.to_string(),
                        Ok((name, icon)) => {
                            let mut current = cx.global::<Catalog>().clone();
                            let mut entry = catalog.entries.pop().unwrap();
                            entry.icon = icon;
                            entry.name = name;
                            let i = current.entries.len();
                            current.entries.push(entry);
                            match current.write() {
                                Ok(()) => {
                                    cx.set_global(current);
                                    s.open_space(i, w, cx);
                                    return;
                                }
                                Err(e) => e.to_string(),
                            }
                        }
                    };
                    cx.notify()
                })
            });
        })
        .detach();
    }
    pub(super) fn files_preferences(&self, cx: &mut Context<Self>) -> Div {
        let action = |id: &'static str, label: &'static str| {
            button(id)
                .border_1()
                .border_color(rgba(SIDE_DIVIDER_COLOR))
                .px(px(10.))
                .h(px(32.))
                .child(label)
        };
        let section = |title: &'static str| {
            div()
                .mt(px(8.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title)
        };
        let note = |text: &'static str| div().text_color(rgb(LABEL)).child(text);
        let actions = || row().flex_wrap().gap(px(8.));
        let import = action(
            "import-md",
            if self.offline(cx) {
                "Import page"
            } else {
                "Import into Notion"
            },
        )
        .on_click(cx.listener(|s, _, w, cx| {
            s.close_settings(w, cx);
            s.import_page(w, cx)
        }));
        let export = action("export-md", "Export current page")
            .on_click(cx.listener(|s, _, w, cx| s.export_page(w, cx)));
        let mut pane = column()
            .flex_shrink_0()
            .gap(px(12.))
            .child(section("Markdown"))
            .child(actions().child(import).child(export));
        if self.offline(cx) {
            let browse = action("browse-files", "Open pages folder")
                .on_click(cx.listener(|s, _, w, cx| s.refresh_pages(true, w, cx)));
            let refresh = action("refresh-files", "Refresh files")
                .on_click(cx.listener(|s, _, w, cx| s.refresh_pages(false, w, cx)));
            let details = "Add or edit .md files, then refresh here to exchange changes. Removing a file keeps its page. Conflicts and edits to rich pages create separate copies. Linked pages are skipped.";
            pane = pane
                .child(section("Offline pages folder"))
                .child(note(details))
                .child(actions().child(browse).child(refresh));
        } else {
            let details = "Switch to an offline workspace to edit pages directly in a Markdown folder. Imported pages stay local.";
            pane = pane.child(note(details));
        }
        let backup = action("save-backup", "Save backup")
            .on_click(cx.listener(|s, _, _, cx| s.save_backup(cx)));
        let restore = action("restore-backup", "Restore as new workspace")
            .on_click(cx.listener(|s, _, w, cx| s.import_backup(w, cx)));
        let info = "Save all local pages, including Trash and cached media, in an unencrypted JSON file. Restore creates a separate offline workspace without sync or credentials.";
        pane.child(section("Workspace backup"))
            .child(note(info))
            .child(actions().child(backup).child(restore))
            .child(
                div()
                    .text_color(rgb(LABEL))
                    .child(self.settings.files_message.clone()),
            )
    }
}
