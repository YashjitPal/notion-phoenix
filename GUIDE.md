# Notion Phoenix

Notion Phoenix is an independent, offline-first desktop block editor. Rust owns the interface, page model, input handling and local storage. The project pins GPUI and gpui_platform 0.3.0 from [Zed's standalone GPUI repository](https://github.com/zed-industries/gpui). The Windows backend uses Direct3D 11.

## Run

See the [desktop download table](README.md#choose-your-desktop) for Windows, macOS and Linux. The shortcuts below use Windows key labels. To build from source, use Rust stable with the Windows MSVC toolchain, Visual Studio C++ Build Tools and a Windows SDK. Tested with rustc 1.100.1 on Windows x64.

```powershell
cargo run --locked
cargo test --locked
```

The first launch opens one blank offline page. Existing workspaces keep their pages and tabs. Changes save locally in `%LOCALAPPDATA%\Nori\workspace.json`. Set `NORI_WORKSPACE` to an alternate JSON file path for an isolated workspace. Use one running instance per file. Keep a backup before editing the file manually.
On macOS the default path is `~/Library/Application Support/Nori/workspace.json`. Linux uses `$XDG_DATA_HOME/Nori/workspace.json` when XDG_DATA_HOME is absolute, otherwise `~/.local/share/Nori/workspace.json`. The main window and additional windows share a single background writer. It coalesces pending snapshots and drains the latest one on normal exit. A forced termination can lose recent edits.

## Workspaces

Open the workspace name at the bottom left. Choose **New offline workspace** for a blank notebook or **Add Notion workspace** to authorize a connection. Pick any workspace to switch. Rename it in **Settings → General**. Close extra Phoenix windows before switching. Phoenix remembers the last selection, tabs, and pages across restarts.

The original workspace stays at its current path. On the first upgrade with a saved login, Phoenix creates a separate Notion workspace and refreshes unmodified linked pages. The originals stay available offline, including pending edits. Sync starts automatically for clean linked pages in the new workspace. Pre-existing unsent edits stay paused for review. Reconnecting the same Notion bot opens its existing workspace. A second Notion workspace needs its own authorization. For OAuth, the connection must allow the workspace you choose in Notion.

Back up the whole Nori folder, including the adjacent workspace index, workspace subfolders and media. Workspace names, pages and images are readable on disk. Each connected workspace gets its own account token in the OS credential store. OAuth app credentials are shared across this installation.

## Files and backups

Open **Settings → Files & backups**. Import or export one Markdown page from any workspace. Import into a Notion workspace to queue the new page for upload. Switch to an offline workspace first to keep a file local. Export to a new filename.

In an offline workspace, choose **Open pages folder**. Edit or add UTF-8 `.md` files at the top level of this folder. Use a first line like `# My page` to set the page title. Keep filenames stable. Renaming a file imports it as a new page.

Choose **Refresh files** after saving in either app. This is a manual exchange. Removing a file leaves the local page intact and the next refresh recreates its file. Simultaneous changes, empty files, locked pages and changes to pages that cannot round-trip through Markdown produce separate copies. Trashed and Notion-linked pages are skipped. Markdown files are independent copies, so trashing a page in Phoenix leaves its file on disk.

Choose **Save backup** for a portable JSON snapshot of your local workspace, including Trash and available cached images. Protect this unencrypted file. The size limit is 512 MB. **Restore as new workspace** reads a Phoenix backup into a separate offline workspace. It leaves the original workspace alone and omits sync connections. A snapshot of connected pages is limited to locally stored content. Live database queries and remote comments require a connection.

## Updates

Open **Settings → Updates** or use **What’s new** in the sidebar help menu. Checks for published GitHub releases are manual unless you enable startup checks for this workspace. Include previews to see prereleases during this session. For a private repository, use **Check using GitHub CLI** after signing in to GitHub CLI with repository access. Drafts are skipped.

When a newer release is found, the help button becomes a blue download button. Right-click it for help. Choose a new file path to download a supported package. Phoenix checks its size and SHA-256 digest against GitHub’s release metadata before saving. Installation is manual.

## Creating pages and working offline

In a Notion workspace, the pen button and Ctrl+N queue a page for creation even when you leave it blank. Duplicates and Markdown imports also go to Notion. A subpage waits for its parent to be created if both were added offline. Switch to an offline workspace for local-only pages. Grant **Insert content** to allow page creation. Public OAuth connections can create a private page. For an internal connection, open **Settings → Notion sync**, expand a shared page, then choose **Use as parent**. Children inherit access from that parent. This choice applies to future pages in that workspace. To send an older local page, open it and choose **Send to Notion** in the sync settings. Pre-existing local drafts stay on this device until you choose to send them.

The title bar shows **Local page** when the workspace is connected and this page exists only on your device. **Queued for Notion** means the new page is waiting to be created. **Sync pending** means a linked page has unsent changes. For **Check sync**, open **Settings → Notion sync** and review the message for the current page.

Linked pages are stored locally. Supported edits, including pasted images, can wait for connectivity. Reopen the same workspace after restarting to resume. An automatically opened empty starter page waits for content. Locked pages and paused links wait until resumed. If creation was interrupted and Phoenix could not confirm the remote ID, check for a copy in Notion before choosing **Retry creation**. While an image uploads, the animation shows activity without estimating a percentage. Phoenix does not manage the official app’s offline page selection.

## Optional Notion sync

Notion Phoenix starts with local pages. Tabs, editing and Ctrl+K work from an in-memory copy of the local workspace even when the network is unavailable. Choose **Connect Notion** in the title bar or **Settings → Notion sync** in the main window. Start with a disposable page.

1. For a personal workspace, choose **Open Notion portal** and create an [internal Notion connection](https://developers.notion.com/guides/authorization/overview) with **Read content**. You can import and edit a local copy with this permission alone. Grant **Update content** to send changes to existing content and **Insert content** to add new blocks to Notion. Share the desired pages with the connection from Notion.
2. Copy the token and choose **Paste connection token**. Notion Phoenix validates it with Notion and saves it in the OS credential store for this workspace path. Clear your clipboard after connecting. Keep tokens out of chat, source files and workspace JSON. Alternatively, use the optional OAuth flow below.
3. Phoenix checks [Notion search](https://developers.notion.com/reference/search-optimizations-and-limitations) on connection, when you return to the workspace and about every 30 seconds in the foreground or 90 seconds in the background when the queue allows. It queues shared pages and data sources, follows child pages and downloads one item at a time. The queue skips locked or locally edited copies, continues past failed items and checks again later. **Check for updates** starts a scan. **Pause downloads** pauses discovery and background imports after the active request. Uploads have a separate per-page toggle. If a page is missing from search, check sharing or use **Link copied page**. Child pages appear as separate pages and open locally when linked.
4. **Open** shows the local copy. New links and clean linked pages sync automatically. The main window checks for queued work every 400 ms. It sends supported edits after a short typing pause and prioritizes them over the next import. Opening an automatically synced page or returning to its window queues a fresh read, including when Notion reports the same edit time. The focused page checks for changes roughly every two seconds. Open data sources target ten seconds and embedded data sources target twelve. Expand the page under **Settings → Notion sync** for its last successful check. See [How sync works](SYNC.md). In-flight work, connectivity and API limits can delay these checks. Phoenix can merge edits to separate blocks and strictly separated edits within an unformatted paragraph. Overlapping edits require review. Live cursors and presence are unavailable.
5. **Unlink** retains the local copy and excludes it from discovery until you explicitly link it again. **Disconnect** removes this workspace’s saved credential and turns off automatic sync. Revoke access in Notion if you want to invalidate the credential. Local pages remain on disk.

The official HTTPS client uses Notion API version `2026-12-01`, paces requests and honors bounded Retry-After responses. Notion Phoenix reads nested paragraphs, headings, lists, checkboxes, toggles, callouts, quotes, code, equations, simple tables and common rich text. Page and callout icons can use emoji, built-in icon names, custom emoji and image files. Phoenix caches images locally. The importer contacts external HTTPS image hosts directly without the Notion token. These hosts can see your IP address. Oversized, inaccessible and unsupported images may be skipped. Each download is limited to 20 MiB, with a 128 MiB budget per job. Phoenix keeps covers up to 4096 pixels per side and inline images up to 2560. Short GIF covers can play on the page within memory and frame limits. Larger animations show a still frame. Use **Refresh** to retry missing media.

Pages with imported column groups open at full width unless you choose a width in the page menu. Phoenix uses column proportions supplied by Notion, falls back to equal widths and stacks the columns on narrow screens. Hover over a cover to see **Change cover**, **Reposition** and the download arrow in the upper-right corner. Drag the image vertically, then choose **Save position**. Escape cancels. The crop is local. Solid colors have no image to reposition or download. The crop and width stay local. The API can omit original display settings.

Child pages open locally when downloaded. Phoenix matches embedded views to their source by database ID and lists saved views alongside **Edit properties** on the source. View access depends on what the connection can read. Open the source to edit supported properties, or click a record to open its page. Sorting by name and switching layouts are temporary local display choices. Tables, galleries, boards, lists, calendars and timelines have native layouts. Grouped charts display supported calculations as bars. Single-number charts display the aggregate. Map views plot relative coordinates locally. Dashboard widgets use compact previews and some layouts show up to 12 records. Form views report submission status. Use **Open in Notion** for form entry, street maps, full dashboards, custom views and advanced chart settings. Not all view settings or groupings are reproduced. With multiple data sources you can open individual tables from the workspace. Media and file cards open links. Embedded apps, native audio/video playback and general file downloads are unavailable. When the API supplies only a block type, such as a button, Phoenix links to the original block in Notion. Its actions still run in Notion.

Local JSON stores the document, block ID mapping, content hashes and the previous text of eligible paragraphs for merging. An adjacent SQLite database beside it (`workspace.notion.sqlite3`) holds decoded snapshots and upload recovery data. Routine polls can reuse a snapshot for up to five seconds when the page revision matches. Opening a page, refocusing its window, manual pulls and uploads bypass this snapshot. Old snapshots expire on subsequent sync operations after a day. These files contain readable page data. Keep them private.

Automatic uploads cover existing text, supported inline styles, links, checkboxes, supported new blocks, page titles, emoji icons, simple table edits and supported properties on existing database rows. Remote deletion and arbitrary reordering are unavailable. In **Comments**, use **Load comments** to read shared page comments when the connection has permission. The panel checks about every ten seconds while open and saves the data locally. Choose **Add shared comment** or **Reply in Notion**, then **Post to Notion** to share the text. These require the appropriate comment capabilities. Private page annotations stay local. Unsent shared drafts are held in memory until the workspace closes. Notion Phoenix compares baselines and rechecks a block before writing. The Notion API does not make this sequence atomic. A simultaneous edit after the check can still race. A failed batch may already have sent some updates. Retry compares current values before writing again. Notion Phoenix never deletes remote pages or blocks.

### Quick search and images

Background search is on by default. Turn it off under **Settings → Preferences → Background search** to quit when closing the main window. On Windows the main window hides. On macOS and Linux it minimizes. Search from the tray or menu bar, or use **Ctrl+Shift+K** on Windows and X11 or **Cmd+Shift+K** on macOS. If the shortcut is taken, Phoenix tries **Ctrl+Alt+K** or **Cmd+Option+K**. Preferences shows the registered shortcut. Type part of a title or body, select with the arrow keys and press Enter. Escape dismisses the search window. Choose **Quit Notion Phoenix** from the tray menu to exit. Tray availability depends on the desktop. On Wayland or if the shortcut is taken, bind your desktop shortcut to launch the executable with `--search`.

Use **Ctrl+V** or **Cmd+V** in a page body to paste a clipboard image. Phoenix saves a static PNG in the workspace media folder and keeps a paragraph after it. On linked pages with automatic uploads enabled, new pasted images use Notion's file upload API and require insert access. File size limits apply. Images from the icon and cover pickers stay local.

### Offline databases

On a local page, use **/database** or **/gallery** for Name, URL and Tags. **/board view**, **/list view**, **/calendar view**, **/timeline view** and **/chart view** start with Name, Date and Status. Edit rows in Table, use YYYY-MM-DD for dates and switch layouts in the toolbar. Use **/map view** to plot coordinates offline. In Table, enter a pair such as `48.86, 2.35` in the Place column. Local grids stay in Phoenix.

### Linked databases

Full-page databases can appear in Private and in Recents after opening. Inline sources stay with their parent. A linked database opens its first available saved view. The magnifying glass searches visible properties in that view. Choose **Edit properties** to edit the source table.

Phoenix looks for shared data sources during workspace discovery. The status pill opens sync settings with the current page first. **Queued** means an earlier request is running. **Sending** means Phoenix is checking and uploading the edit. **Sync off** means automatic uploads are disabled. Automatic downloads skip unsent changes. Choose **Enable auto sync** to send supported edits after review, or **Keep draft & refresh** to copy your local content to a separate page and resume syncing from the server version. The workspace icon can arrive on browser login or token renewal when Notion provides one. A custom local icon takes precedence. To add a missing table, copy a database link, choose **Link database**, select a data source and choose **Link table**. Open a row to work with its page separately. Use **Edit properties** to update supported cells. Changes sync when the source has automatic sync enabled.

Linked tables support existing rows and selected properties including simple text, numbers, checkboxes, existing select, multi-select and status options and some dates. Computed and unsupported fields stay read-only. A source can have at most 100 columns, 10,000 records and 12,000 data cells. Schema changes, new rows and creating custom remote views are outside this preview.

### Optional Notion OAuth sign-in

Notion Phoenix can complete OAuth locally. It opens Notion in your default browser, receives the one-time authorization code on `localhost`, and exchanges that code with Notion directly. No hosted callback service is needed. Offline workspaces remain available without a Notion login.

1. In Notion's [Developer portal](https://app.notion.com/developers/connections), create an OAuth connection. For personal use, select **Or select 1 or more workspaces** and choose your workspace. Choose **Read content** for imports, **Update content** to send edits and **Insert content** for new blocks.
2. In **OAuth Domain & URIs**, enter this exact redirect URI. Keep `localhost` spelled out and omit the trailing slash.

   ```text
   http://localhost:43827/callback
   ```

3. Open **Settings → Notion sync** in Notion Phoenix. Choose **Set up OAuth**. Copy the OAuth client ID and client secret from the connection's **Configuration** tab into the matching fields and choose **Save OAuth credentials**. Notion Phoenix stores the secret in the operating system credential store, outside the workspace files.
4. Choose **Sign in with Notion**. Approve the connection in the browser and select the pages to share. Notion Phoenix validates the returned token and stores it in the operating system credential store for this workspace path. Shared content starts downloading in its own workspace.

The desktop build does not contain a shared OAuth client secret. This local flow is for your own Notion Phoenix installation and your own Notion connection. OAuth client credentials remain on the computer. The access token is separate and can be removed with **Disconnect**. **Forget OAuth app** removes the saved client credentials. If you prefer not to create an OAuth connection, use an internal connection token as described above.

The sign-in callback listens only on the loopback interface and uses a random `state` value to verify the response. It accepts one callback and times out after three minutes. Notion's OAuth client secret is required by its token exchange, so Notion Phoenix asks you to provide the credentials for your own connection instead of shipping a shared secret in the desktop app. Notion Phoenix stores the returned access and refresh tokens in the OS credential store and renews the token pair before sync after 30 minutes. For a release where all users connect through one shared OAuth integration, move the code exchange to a trusted server. `tools/oauth_broker.py` is a reference broker and is not used by this local flow.

### Distribution

Run the **Notion Phoenix desktop builds** GitHub Actions workflow manually for Windows x64, macOS arm64 and x64, and Linux x64 artifacts. Pushing a `v*` tag also creates a draft GitHub release with checksums once all jobs succeed. The Linux archive is built on Ubuntu 24.04 with X11 and Wayland. The Windows binary is unsigned. The macOS DMGs contain ad hoc signed app bundles without Apple notarization. The pipeline requires a GitHub repository with Actions enabled. No publishing credentials belong in the repository.


## Editing

| Action | Control |
| --- | --- |
| Search titles and blocks | Ctrl+P, or Ctrl+K with no text or link selected |
| Open a result or copy its local link | Use the arrow keys, then Enter for this tab, Ctrl+Enter for a new tab or Ctrl+L to copy |
| Use the search preview | On a wide window, enable the preview panel. Click the title, body or Open page button to open a result. Copy link stays visible when you scroll the preview |
| Narrow search | Use the filter button to show the filter row. Filter by title, author or parent page. Add a date filter for creation or last edit |
| Edit filters | Drag the first three filters to reorder them. In a page or person picker, type to narrow the list, Enter to select, Backspace on empty input to remove the last selection and Escape to close |
| Keep search filters | Enable Persist filters across sessions in the search settings menu |
| Open the Windows app menu | Click the top-left app button or press F10. Up and Down select a row. Right enters a submenu and Left returns to the six main sections |
| Zoom the entire window | In View, choose Zoom In, Zoom Out or Actual Size. Ctrl+Plus, Ctrl+= and Ctrl+Minus adjust by 10 percentage points. Ctrl+wheel also zooms. Ctrl+0 resets to 100%. The workspace remembers the zoom level across windows and launches |
| Open Settings | Click the workspace name at the bottom of the sidebar and choose Settings. Use Ctrl+F to search the available settings, Enter to jump to a match, Ctrl+Tab to change sections and Escape to close |
| Change theme | In Preferences choose Use system setting, Light or Dark. The original dark theme remains the default for existing workspaces |
| Navigate a crowded tab strip | Use horizontal scrolling or wheel over the tabs. Selecting a tab scrolls it into view. Hover to reveal Close. Pinned tabs keep their page icon or a shortened title |
| Configure new tabs | In Preferences, turn off New Tab Search to open your Default page directly. Choose Last visited page, Top page in sidebar or Library. On startup can restore tabs or open the same default page |
| Write multiline comments | In Preferences enable Use Enter to add a new line. Ctrl+Enter sends the comment. Shift+Enter also inserts a line break |
| Rename the workspace | In General edit Workspace name and press Enter or click Save. If you leave with a changed name, Yes saves it and No discards it |
| Change the workspace icon | In General click Icon and choose an emoji, a symbol or a local image. The workspace and document icons are independent |
| Choose a page icon | Click the icon or hover above the title and click Add icon. Switch between Emoji, Icons and Upload. The two searchable tabs share a filter |
| Use the emoji picker | Search English keywords or click a category at the bottom. Pick a hand variant when prompted or set a default from the ✋ button beside the filter |
| Change the icon color | Choose an icon and one of its ten colors. Use the color dot beside the filter to set a default or turn on Ask every time |
| Try another icon | Click the shuffle button. It changes the current icon and keeps the picker open. Escape closes a nested choice first, then the picker |
| Open Library | Click the four circles at the bottom of the sidebar, then choose Library or Notetaker. Ctrl-click to open a tab. Marketplace opens the templates site in a browser |
| Search Library | Press Ctrl+F, type part of a page title, then use Up, Down and Enter. Escape clears the search. Alt+Left and Alt+Right navigate page and Library history |
| Open Help | Click the question mark in the workspace footer. Choose Documentation or open More to get to Keyboard shortcuts, GitHub, storage information and Notion service status |
| Browse shortcut keys | Press Ctrl+Alt+/ to toggle the reference. Click a category or use more… to jump to another section. Use the magnifier or Ctrl+F to search by description or key |
| Find on the current page | Ctrl+F. Enter and Ctrl+G go forward. Shift+Enter and Ctrl+Shift+G go back. Escape returns to the current match |
| Find and replace | Press Ctrl+Alt+F or click the Replace toggle beside the arrows. Tab switches fields. Undo on the replacement notice restores the text and reopens the panel |
| Create a page | Ctrl+N |
| Create a child page | Hover over a sidebar row and click +, or type /page in an empty block |
| Link to an existing page | Type /ltp or /link to page, press Enter and search by title |
| Go to the parent | Ctrl+Shift+U or click a breadcrumb. Use the ellipsis to reach hidden ancestors |
| Rename | Ctrl+Shift+R, click the current breadcrumb, or choose Rename on a sidebar row |
| Favorite the current page | Ctrl+Alt+Shift+F |
| Move a page | Drag onto a sidebar page, drag to Private for a top-level page, or choose Move to on the row |
| Move selected blocks to a page | Ctrl+Shift+P or choose Move to from the block handle |
| Open a new tab | Ctrl+T or the plus button. New Tab Search is enabled by default |
| Open a second window with shared local pages | Ctrl+Shift+N |
| Open an existing page in a new tab | Ctrl+click a sidebar page |
| Close a tab | Ctrl+W or middle click |
| Reopen a closed tab or batch | Ctrl+Shift+T |
| Cycle tabs | Ctrl+Tab or Ctrl+Shift+Tab |
| Select a tab | Ctrl+1 through Ctrl+8, or Ctrl+9 for the last |
| Duplicate, pin, group or move a tab | Right-click it |
| Reorder tabs | Drag within the pinned or unpinned section |
| Go back or forward | Click a navigation arrow or press Alt+Left or Alt+Right. Ctrl+click an arrow to open the destination in a background tab |
| Jump through tab history | Right-click or middle-click an enabled arrow. Up and Down move through the ten nearest entries. Press Enter to visit, Ctrl+Enter to open a background tab or Escape to dismiss |
| Toggle the sidebar | Ctrl+\ |
| Change the sidebar width | Drag the right edge or focus the divider and press Left or Right |
| Toggle Inbox | Click Inbox beside the new page button or press Ctrl+Alt+U. Click outside an unpinned pane or press Escape to close it |
| Keep Inbox next to the document | Choose Pin. Choose Unpin to return to the floating view. Drag its right edge to resize, or focus the divider and press Left or Right. Clicking the divider closes Inbox |
| Filter Inbox | Click Filter notifications. Use the arrow keys and Enter to select Unread & read, Unread, Archived or All workspace updates |
| Inspect calendar providers | Select Connect your calendar under Upcoming events. Tab or use the arrow keys to select a provider. Press Escape to close |
| Open meeting setup | Select a remaining task in Set up your Notetaker. From Connect calendar, Escape closes the chooser first and a second Escape closes setup |
| Preview a collapsed sidebar | Pause near the upper left edge of the window or hover over the sidebar button |
| Pin or collapse the sidebar | Click the divider or press Enter while it has focus |
| Open a sidebar tab menu | Click the active tab or right-click a tab |
| Browse the rest of a sidebar list | Hover over View all, or click it to keep it open. Typing searches the entire section by title. Choose Open in Library for the full list |
| Adjust a section | Open the section menu for display limits and moving sections between tabs. Private also supports manual or last-edited ordering |
| Change the tab icon | Choose Rename, click the icon next to the name, then search or browse |
| Edit the sidebar | Choose Customize sidebar, drag sections, add or remove sections, then click Done |
| Filter block commands | Type / at the caret, followed by a name or shortcut such as h3 or todo. Use the arrows and Enter to choose a command |
| Change block type | Ctrl+Shift with 0 for text, 1–3 for headings, 4 for task, 5 for bullet, 6 for numbered list, 7 for toggle, 8 for code or 9 for page |
| Insert a table of contents | Type /toc and press Enter. Click a heading to scroll there or Ctrl+click to open its block in another tab |
| Use the floating outline | With at least two headings, hover over the marks at the right edge. The page menu controls visibility. Existing saved preferences are retained |
| Insert the page path | Type /breadcrumb and press Enter. Click an ancestor to navigate |
| Insert a block equation | Type /latex and press Enter. Use Shift+Enter for another line. Changes are saved as you type. Click a formula to reopen it |
| Insert while editing | An insertion replaces an empty text paragraph without children. In other blocks it goes below the entire branch. Accepting the command restores selected text and formatting |
| Keep a literal slash | Press Escape or select Close menu. The query stays in the document |
| Change the current block’s color | Type /red or /blue background and press Enter. The + menu only offers insertions |
| Make a toggle heading | Type /th1, /th2 or /th3. The Turn into menu offers all four levels. Use Ctrl+Enter to expand or collapse the heading |
| Insert a callout | Type /callout and press Enter. Enter after text creates a nested line. Pasting several lines keeps the new lines in the frame |
| Change a callout | Click its icon or open the grip menu and choose Edit icon or Add icon. New callouts remember the last color, emoji or vector icon, including an explicit choice to remove the icon. Local image files stay specific to their block |
| Move a block out of a callout | Drag the six-dot handle toward the bottom edge of the surrounding frame. Release when the line spans the frame you want to move below |
| Insert code | Type /code and press Enter. Hover over the block for language, wrap and copy controls |
| Edit code | Enter keeps the current indentation. Tab and Shift+Tab change indentation inside the code block |
| Insert a simple table | Type /table in an empty block and press Enter |
| Move between cells | Tab or Shift+Tab wraps between rows. Enter moves down while editing. Shift+Enter on the last row adds a row |
| Select cells | Drag across cells, or press Escape while editing and then Shift+Arrow. Enter returns to editing |
| Format cell text | Select text and use the formatting toolbar, Ctrl+B, Ctrl+I or Ctrl+K |
| Change rows and columns | Hover over a table and click a left or top grip. Drag the grip to reorder |
| Resize the table | Click or drag the right or bottom plus control. Drag the bottom-right corner for both dimensions |
| Change column widths | Drag a column boundary, double-click it to fit text, or choose Fit to width on the block handle |
| Merge or unmerge | Select cells and right-click or use the blue cell menu. Merging keeps only the top-left value. Ctrl+Z restores the originals |
| Fill a selection | Ctrl+D fills down. Ctrl+R fills right. Copy and paste tab-separated cells to exchange data with a spreadsheet |
| Choose an option | Arrow keys and Enter |
| Open the block menu | Click or right-click the six dots beside a block, or press Ctrl+/ |
| Color a block | Choose Color in the six-dot menu. With a caret in the block, Ctrl+Shift+H applies the last color or clears it if already applied |
| Copy a link to a block | Press Alt+Shift+L or choose Copy link to block. Paste it into Search to jump there, or Ctrl+click the link in a page |
| Insert below or above | Click the + next to a block. Alt+click inserts above |
| Convert, duplicate, move or delete a block | Open the block menu. Hover over Turn into to pick a new type |
| Set list markers | Open List format on a bullet or numbered item. Options include circles, squares, letters and Roman numerals |
| Enlarge a quote | Select Quote size and then Large. This workspace remembers the last size for new quotes. Choose Default to reset it |
| Nest content in a quote or callout | Type a heading, bullet or task shortcut on the empty first line, or paste several lines. A title with no text gives its place to the first child |
| Change code options | Open the block menu for Copy code, Wrap code and Language |
| Import or export Markdown | Choose More in the page menu. Export requires a new filename |
| Present slides | Ctrl+Alt+P or choose More, then Present. Use dividers between slides, arrows to navigate and Escape to return |
| Create a heading | Type one through four # characters followed by Space |
| Create a bullet, numbered item, task, toggle or quote | Type `-`, `1.`, `[]`, `>` or `"` followed by Space |
| Create a checked task or divider | Type `[x]` followed by Space, or type `---` |
| Split, insert a line break or join blocks | Enter, Shift+Enter or Backspace at the start of a paragraph |
| Indent or outdent | Tab or Shift+Tab |
| Check a task or fold a toggle | Ctrl+Enter |
| Change several tasks at once | Select across rows, then click a selected checkbox or press Ctrl+Enter in a selected task. The visible tasks in the selection follow that checkbox. Ctrl+Z undoes the group |
| Fold all toggles | Ctrl+Alt+T or Shift+click a toggle arrow. Alt+click to include nested toggles |
| Reorder a block and its children | Drag the handle to a row’s upper or lower edge. The blue line shows where the block will go. Drop on the empty prompt to nest inside an open toggle |
| Move blocks among siblings | Ctrl+Shift+Up or Ctrl+Shift+Down |
| Select across blocks | Drag across paragraphs or use Shift+Up and Shift+Down. Repeat Ctrl+A to expand to the page body |
| Apply bold, italic, underline, strikethrough or inline code | Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+Shift+X or Ctrl+E |
| Choose text or background color | Select text and open the color palette. Up and Down move through each option. Enter applies the color. Escape closes the palette. Ctrl+Shift+H repeats the last color |
| Mention a page, heading, date or person | Type @ and a query, or use /mention. Use Up and Down to select a result and Enter or Tab to insert it. Escape keeps the text you typed |
| Link to a page inline | Type + and a page name or use [[name]]. Pick an existing page or choose where to create a new one |
| Add a date or reminder | Use /date or type @today, @next Tuesday 3pm, @remind tomorrow 9am or @tm at 1-4pm |
| Edit a date | Click the inserted date. Pick a day or type a date and press Enter. Add an end date, time, time zone or reminder. Clear removes the date and Ctrl+Z restores it |
| Insert an emoji in text | Type /emoji and press Enter, or type a colon and a keyword at the start of a word. Use arrows and Enter to pick a result. Escape leaves the query in the document |
| Insert an inline equation | Type /inline and press Enter, or select a TeX expression and choose Equation or press Ctrl+Shift+E. Press Enter to save. Click the rendered expression to edit it |
| React to a selection | Choose React to selected text in the selection toolbar and pick an emoji. Open the highlighted range to read or reply |
| Suggest an edit | Choose Suggest edits or press Ctrl+Shift+Alt+X. Type in a body block or table cell. Click Suggesting to leave the mode |
| Review a suggestion | Open the marked text or its comment card. The check accepts the proposed text and the cross beside it rejects the proposal. Ctrl+Z undoes a review decision |
| Clear inline styles | Ctrl+Alt+Backslash |
| Add a link | Select text and press Ctrl+K. Choose a recent page, search local pages or paste a local page link, block link or HTTP(S) URL. Use the arrows and Enter to choose. Ctrl+click to follow the link |
| Find pages linking here | Hover over the page title and click the backlink count. Choose a source to reveal the referring block. Ctrl+click opens a new tab. Use the arrow keys and Enter to navigate the list |
| Preview a destination | Hover over a page mention, heading mention or inactive page tab. Scroll or move away to dismiss it |
| Inspect a text link | Hover over linked text to copy its destination. Click Edit to update the title or destination. Locked pages offer Copy only |
| Edit a link | Place the caret inside a link and press Ctrl+K. Edit the title directly, press Tab to edit the destination or click Remove link to preserve the text without its link |
| Undo or redo an edit | Ctrl+Z or Ctrl+Shift+Z. Ctrl+Y also redoes |
| Add an icon, cover or comment | Hover over the title or the empty area above it. Each action appears when the corresponding item is missing |
| Change the page icon | Click the icon, then browse, filter by name, select a local file or remove it |
| Change a cover | Hover over it and click Change cover to pick a color or a local file, or remove it |
| Duplicate or move the page | Choose Duplicate or Move to from the page’s three-dot menu |
| Search page actions | Type in Search actions. Try `/move`, `serif` or `full width`. Use the arrow keys to select and Enter to run |
| Navigate nested page actions | With Search actions empty, press Right to enter a submenu. Use Left or Escape to leave a level |
| Change typography or page width | Open Appearance & layout and choose Default, Serif or Mono. The small text and full width switches update the editor immediately |
| Show page comments below the title | Enable Page discussions under Appearance & layout. Click a discussion to reply |
| Comment on selected text | Select text in the page body or a table cell and choose Comment or press Ctrl+Shift+M. Enter posts and Shift+Enter starts another line |
| Comment on a whole block | Use Comment in its six-dot menu or press Ctrl+Shift+M with the caret in the block |
| Reply or resolve | Click highlighted text, a margin card or a comment count. Use the three dots on a post to edit or delete it |
| Find a resolved or detached thread | Open Comments in the top bar. Select the thread and use Reopen if it was resolved |
| Change how inline comments appear | Choose Inline comments under Appearance & layout. Default uses margin cards at editor widths of 1,150 logical pixels or more. Minimal keeps compact badges at any width |
| Review local edits | Open Version history, then choose an edit or use Up and Down. Restore this version changes the title and blocks. Ctrl+Z reverses a restore |
| Present a page | Choose More and then Present, or press Ctrl+Alt+P |
| Duplicate blocks or a page | Ctrl+D duplicates the focused block or selection. Outside the body editor it duplicates the page |
| Open Share | Ctrl+Shift+O or click Share. Switch between Share and Publish with the left and right arrows |
| Inspect general access | Open Share and click Only people invited. Escape returns to Share. Press Escape again to return to the editor |
| Copy a local page link | Ctrl+L or Share → Copy link |
| Change search layout | Toggle the highlight pane or filter bar on the right of the search field. The workspace remembers both settings. The pane needs at least 1,006 logical pixels of window width |
| Preview search results | Use the up and down arrows, then Enter to open |
| Move a page to Trash | Use Move to Trash or drag an unlocked sidebar page onto Trash |
| Search deleted pages | Open Trash in the sidebar or choose Search deleted pages when a search returns no matches. The query carries over |
| Review a deleted page | Click a row or use the arrow keys and Enter. The page opens read-only. Use Back or Escape to return to the list |
| Recover a page | Click the curved arrow on its row or choose Restore while reviewing the page |
| Permanently delete a page | Click the trash icon on the row and confirm. This also deletes its subpages. Escape cancels |
| Navigate a confirmation | Tab switches between the two actions. Enter or Space activates the focused action |

Click the star or press Ctrl+Alt+Shift+F to toggle a favorite. To copy Markdown, open the page menu and select Copy page contents. Paste a local link into Search to jump to that page. Ctrl+Shift+C copies the selected search result's link. Comments stay on this computer.

Share describes a private local page. The invite field is an unsaved draft that clears when closed. Sending invitations, changing server permissions, and publishing a site require a connected service and are disabled. The help buttons open public Notion documentation in your browser.

Local notifications stack beside the sidebar. Hover to pause automatic dismissal. The five-second timer restarts when the pointer leaves. Click the × to dismiss one early.

Hover over the page icon in the sidebar to expand or collapse a branch. Right-clicking a row opens actions for that page while the current editor stays open. A Page block owns a child page. A Link to page block points to the same page from another location. Moving a page keeps its descendants together. Duplicating a page copies the branch and redirects internal links within that copy. Restoring a branch from Trash restores its descendants.

The backlink list groups links from one page into a single entry. Recently edited pages appear first. It includes linked-page blocks, page mentions and local page links in text and simple tables. Parent-child relationships, unformatted URLs, deleted sources, comments and remote pages are excluded. The list shows ten sources at a time. Where several blocks on one page refer to the same destination, Notion Phoenix opens the first.

Page and heading mentions and inactive page tabs show a 260 px preview after 400 ms. Moving away starts a 150 ms dismissal timer. Inline text links show the destination immediately and let you move the pointer onto Copy or Edit. Scrolling dismisses either view. Preview content comes from the local workspace. Rich formatting, images inside blocks, databases and complex nested layouts can differ from Notion. Web links display their URL without fetching the site.

Ctrl+K searches the local workspace in visit order. It shows up to three recents or five matches. It does not fetch remote previews or use Notion’s ranking service. An incomplete URL is disabled. Editing a link title updates its text as you type. Notion Phoenix groups those edits for undo and uses the first character’s formatting for a replacement title.

Find waits 300 ms after typing. Navigation and field switching apply a pending query immediately. The Undo action on a replacement notice applies only while that replacement is the latest edit on the current page.

The editor saves inline styles and nested blocks in the workspace. Undo history is local to each page and window for the current session. Cross-page moves are outside this history. Changes to the same page in another window clear its local undo history. Notion Phoenix groups adjacent typing within 750 ms. This interval is a local choice.

Block links use the `nori://local/block/` prefix and work inside this local workspace. Moving a block preserves its link. Duplicating one gives the copy a new ID. Opening a link expands collapsed ancestors. Windows and the Notion service do not resolve these links.

Duplicating a tab opens the same page. Duplicating a page creates an independent copy. Primary window tabs, named groups, the active tab, pins, sidebar width and collapsed state persist. Secondary windows share edits during a session. Their tab lists and closed-tab history do not persist across restarts.

Sidebar tabs control navigation independently of the document tabs at the top of the window. Switching between Home, Chat and Meetings leaves the current document open. You can reorder tabs, hide their names, and add up to six tabs in total. The workspace saves tab names, sections, section visibility, icon choices and the 24 most recently chosen icons.

Hover over the setup checklist and click its close button to hide it in this workspace. Only the desktop installation is marked complete. Opening a task leaves its completion state unchanged. The desktop beta badge opens information about this build.

## GPUI source and popup rendering

Cargo uses the project-local GPUI 0.3.0 crate under `vendor/gpui`. The upstream source is the published package from commit `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9`. The local copy omits the example and test targets. Its window module exports a small extension in `src/window/paint_group.rs`. The extension records and replays GPUI primitives in a single window, keeps image tiles available during dismissal and maps pointer targets during prepaint. The text layout extension reserves the measured advance of an inline equation before wrapping and mapping hit positions. The window extension in `src/window/content_zoom.rs` combines display scaling with desktop zoom. It converts pointer input into layout coordinates and text input bounds back into platform coordinates. No global Cargo installation changes are required.

To compare the vendored upstream sources with the original package, run `python tools/verify_gpui.py`. This uses the original Cargo archive in the local registry cache. If it is absent, pass `--archive` with the path to the published gpui-0.3.0.crate. Verification checks its SHA-256, applies `tools/gpui.patch` to a temporary copy with Git, and compares the result with the vendored files. The patch includes the inline equation changes and the hooks for popup compositing and zoom. The verifier checks that both additional window modules exist. Their contents are local code.

## Checking the UI sources

The optional Python tool reads Notion 7.46.1's installed program archive and pinned public web assets. It records SHA-256 hashes in tools/ui-lock.json and generates src/reference.rs, src/tab_icons.json and src/emoji.json. It also verifies src/twemoji.webp and builds src/twemoji.svgpack from the pinned Twemoji 14.0.2 archive. The icon catalog comes from a public JSON file whose URL has no version number. A changed catalog will fail verification against the recorded hash. The Rust build uses these local files. No Notion installation or account is required to run Notion Phoenix.

```powershell
python tools/extract_ui.py --check
python tools/extract_ui.py --check --offline
python tools/extract_ui.py --check --cache target/reproduction
cargo fmt --check
cargo clippy --locked --all-targets --no-deps -- -D warnings
cargo test --locked
cargo test --locked desktop_test::editor_window -- --ignored --test-threads=1
cargo build --locked
python tools/smoke_windows.py
```

To reproduce the screenshot, set `$env:NORI_TEST_SECTION = "showcase"` and run the ignored editor window test above. It renders a sample notebook to `target/phoenix-showcase.png`.

To test a single area of the GPUI desktop window, set the test section in PowerShell. Valid values are `backlinks`, `hover`, `mentions`, `dates`, `inline`, `advanced`, `media`, `find`, `formatting`, `links`, `share`, `toasts`, `settings`, `footer`, `application`, `zoom`, `help`, `calendar`, `inbox`, `slash`, `trash`, `search`, `discussions`, `actions`, `surface`, `outliner`, `sidebar`, `navigation`, `gutter`, `callout`, `callout_layout`, `quote`, `tasks`, `tab_strip`, `block_actions`, `menus`, `editor`, `table` and `all`. The default runs every section. The test build routes clipboard operations to memory. Set NORI_TEST_PREVIEW=1 with callout_layout, quote, tasks, hover or tab_strip to save the isolated test window as a PNG under target.

```powershell
$env:NORI_TEST_SECTION = "menus"
cargo test --locked desktop_test::editor_window -- --ignored --nocapture --test-threads=1
Remove-Item Env:NORI_TEST_SECTION
```

The first check downloads missing files under target/reference. The offline check uses that cache. The third repeats the extraction with a separate cache. Use --archive to specify a different app.asar location. Review source changes and event handlers before regenerating with python tools/extract_ui.py. Both desktop tests use temporary workspaces. The Rust test dispatches keyboard and pointer events through a GPUI window. The Python smoke test sends input to its own Windows process and assumes a 1920-pixel wide primary display at 125% scaling.

| Source | Native implementation |
| --- | --- |
| Desktop tabs renderer and main process | Desktop colors, navigation and beta controls, caption widths from 50% to 160%, zoom limits, step, reset and wheel direction, tab sizing, inactive title gradient, close fade, drag marker, vertical wheel threshold, menu labels, keyboard shortcuts, groups and pins |
| Tab history popup and Electron router store | Right and middle click, background opening, ordering, limit, menu positioning, maximum height, icon size and keyboard focus |
| Settings | Default route, dialog dimensions, navigation and content spacing, search aliases, field order, preference labels, workspace name limit and confirmation text |
| Appearance | Light and dark desktop palettes, syntax tokens, formatting swatches, search tint, modal underlay, popup and Inbox shadows |
| Workspace footer | Workspace initials, menu geometry, grid icon, action order, menu and Trash offsets |
| Library | Title layout, view labels, header actions, collection row metrics, search width, easing and debounce delay |
| Windows application menu | App button path, anchor offsets, six main sections, classic desktop labels, command order and accelerators |
| HelpButtonContent and KeyboardShortcutsModal | Help placement, 260 px width, release area, More menu, shortcut catalog and Windows key substitutions, 960 × 700 maximum dialog size, category overflow, keycaps and search motion |
| Windows sidebar container, divider and hover handlers | 200 ms slide, docked and floating layouts, hover delay, 270–600 px width range and 10 px keyboard steps |
| Meeting notes onboarding and calendar launch dialogs | Checklist labels and progress geometry, 900 × 608 split view, sample schedule, disabled transcript layout, 460 px provider chooser and multi-color logos |
| SecondarySidebar, notification panel and Inbox header | 390 px initial width, 320–600 px resize limits, 200 ms slide, base shadow, icon paths, desktop header controls, filter placement, four views and empty state typography |
| Sidebar tab defaults, menus and customization panel | Label breakpoints, tab limits, rename field, presets and section controls |
| Icon button, media menu and public icon catalog | Picker dimensions, 885 tintable vectors, ten light and dark palette pairs, category order, tag ranking and recent icons |
| Sidebar and outliner | Header and search insets, tab dimensions, nested row geometry, row actions and their section-specific tooltips, icon fade, chevron rotation, label and divider transitions |
| Desktop breadcrumbs and page link picker | Ancestor overflow, widths, rename field and search prompt |
| Desktop sharing and publishing | Share anchor, panel size, tab padding, access labels, invitation fields, publish controls, shortcuts, top bar icons and copy tooltip |
| Toaster | Placement, stack spacing, close button, caption typography, transition scale, repeat animation and hover timer behavior |
| Shared popup, menu sections and button styles | Desktop row dimensions and spacing, section titles, corner radii, dark shadow layers, transform origins, entrance and exit scale, opacity and easing |
| SidebarTrash, sidebar trigger and record menu | Popup size and anchor, search field, last editor and location controls, title-only query, result batches and separate restore and deletion buttons |
| Generic dialog renderer and modal | Confirmation layout, button variants, keyboard focus, underlay and centered 97% scale transition for page, sidebar tab and comment actions |
| SearchModal | Desktop widths, height limits, top inset, backdrop blur and tint, preview padding, filter transitions, icon shapes and tooltips |
| Search result card, action bar and simple block preview | Header placeholder, icon overlap, sticky buttons, card and action shadows, title and heading typography, nested callouts, text, to-do, quote, code and table previews, content limits |
| SearchModal, token pickers, date filter and react-day-picker | Filter ordering, menu placement, dimensions, result labels, sort choices, shortcuts and calendar grid |
| Page header, page media picker and emoji catalog | Header spacing, controls, 1,843 base emoji, English keywords, search weights, recent-use decay, variation menus, category glyphs, sprite coordinates and solid cover colors |
| Sidebar section menus and flyouts | Item limits, section order, sorting, hover delays, label text and icons |
| Selectable drag and tooltip components | Preview opacity, pointer offset, tooltip padding, font, corner radius, delays and placement |
| Desktop annotation colors, comments, discussion indicator and draft handlers | Text fill and underline palettes, visibility breakpoint, margin card and popup widths, slide distances and duration, action labels, draft prompts and two vector icons |
| TopbarMoreButton and TopbarMoreMenu | Ordinary desktop page command order, labels, child actions, Windows origin gap, menu widths, font samples and transitions |
| Action filtering, extension menus and switch controls | Search normalization, scores, nested section labels, pointer delays, submenu alignment, switch dimensions, timing and colors |
| QuoteBlock and TodoBlock | Quote title visibility, size preferences and insets, task checkbox shape, checkmark, opacity and labels |
| CalloutBlock, format defaults and block icon actions | Frame radius, padding and border, heading offsets, placeholder, icon and color preferences, first-child behavior, direct picker and compact grip menu picker |
| BlockMenu and slashMenu | Popup widths, slash menu height, caret offset, placement gaps, trigger exclusions, dismissal thresholds, fixed footer, prompts, suggestions threshold, frequency and recency weights |
| SelectableHoverMenuOverlay and block padding | Grip and plus geometry, icons, hover hints and heading-specific placement for both text sizes. The grip center is 27 logical pixels left of ordinary text and headings |
| Grip and keyboard action overlays | A 5 px gap to the left of the grip, vertical centering, separate placement below the block for Ctrl+/ and submenu hover delays |
| Block color actions and rich text palettes | Command visibility, swatch size and borders, text and background colors, default highlight, recent choices and the selection toolbar grid |
| Drag and drop handlers | Above and below zones, 25 px edge limit on tall rows, 4 px indicator and drop colors |
| Block action registry and list renderers | Management action order, Comment placement and shortcut, quote and list choices, code commands, bullet glyphs, numbering, marker widths and nested counters |
| Block insertion controller, item renderer and color actions | Restoring the selected range, checking for childless empty text, inserting siblings, separate color sections, shortcut examples, desktop row height and tooltip descriptions |
| Block definitions and text transforms | Order, labels, keywords and vector controls for the 15 basic block types, Code and toggle headings. Separate insertion and conversion lists, heading styles and toggle animation |
| Simple table template, renderer, edit controls, actions and keyboard handlers | Starting dimensions, font sizes, cell layout, menu order, header restrictions, resize thresholds, selector motion and navigation |
| Code block, action bar and stylesheet | Padding, font scale, toolbar position and timing, language picker with 89 entries, default language and syntax colors |
| ClientFramework and KeyboardShortcutsModal | Windows editor shortcuts and inline Markdown markers |
| Rich text menu, linkMenu and main stylesheet | Horizontal selection toolbar sizing and timing, color swatches, selection color, link panel placement, field and preview dimensions, result limits and labels |
| Floating and inline contents | Heading threshold, viewport target, rail dimensions, menu spacing, motion, colors, inline indentation, placeholder and help destination |
| Advanced blocks | Slash registry order, keywords, icons, breadcrumb limits and block equation placeholder, display padding and input size |
| PageBacklinks and header controls | Visibility, button label, icon, panel width, row spacing, path truncation, ordering and expansion count |
| HoverPreviewOverlay and desktop tab events | Immediate link actions, delayed page and heading previews, tab eligibility, dismissal timing, hover color transition, copy and globe icons |
| HoverPagePreview and CollectionItemCover | Width, cover and icon placement, path shortening, title wrapping, block limits, opacity, preview height and fade |
| Inline mentions | Section order, result limits, menu labels, icons, spacing, anchor offset and maximum height |
| Date editor | Calendar and menu controls, date and time format choices, input patterns, weekday and relative date rules, time zone names, reminder labels and offsets |
| Inline emoji commands | Slash labels, colon trigger rules, opening on an empty filter, popup width, anchor gap and keyboard focus |
| Inline equation menu and formatting controls | Selection strip layout, labels and shortcut hints, equation panel controls, anchor gap and reaction entry point |
| Suggestion context, comment actions and TopbarStopSuggestModeButton | Add, Delete, Replace and with labels, review tooltips, text styles, button dimensions, hover and pressed colors and entrance timing |
| inPageFind | Find panel geometry, motion timing, query delay, match controls, tooltips, replacement actions and feedback labels |
| tabSpacesPopup | Group selector dimensions and row sizing |

The desktop default uses a drop indicator for reordering. Set NORI_TAB_SLIDE=1 to try the alternate animated tab layout.

## Scope

This is a partial port of the Windows layout. The installed Electron archive contains the desktop shell. The page editor also depends on web bundles and services. The extractor reads selected constants, labels, icons, shortcuts, styles and ranking data from the archive and pinned web files. Rust implements the interactions. Public web revisions can differ from those enabled for a signed-in account.

Share uses the standard Windows button with the Publish tab available. Notion can select a different button, permission label or set of tabs through account settings and experiments. The owner row, disconnected messages and keyboard traversal are local adaptations. A link copied here is a Notion Phoenix workspace link. The Toaster uses the opaque dark elevated surface, so GPUI omits the backdrop filter behind it.

The keyboard shortcut reference contains the 100 rows in Notion's seven standard Windows categories. Popular duplicates selected rows, so it disappears during a search. The reference includes commands that Notion Phoenix has yet to implement. The controls table above describes Notion Phoenix's available features.

Desktop zoom ranges from 50% to 490%. Above the last tab caption table entry at 160%, Notion Phoenix keeps a constant physical width for the Windows buttons. When the scaled viewport runs out of room, Notion Phoenix temporarily floats the sidebar and Inbox and can hide tab navigation buttons. These are local layout choices. At extreme zoom, some dialogs and editor controls can still be clipped. GPUI handles the Windows caption hit regions. The four caption symbols are custom drawings, and the Connect Notion button opens sync settings. History entries use local page and library routes. Background tabs open beside the current tab or after pinned tabs. The app menu uses GPUI for the menu surface. Spacing, submenu timing and system fonts can differ from the Windows Electron menu. Print, updates, exit without saving tabs, force reload, developer tools and troubleshooting are disabled. About opens Notion Phoenix's build information. The Help menu shows a short list of release highlights and links to the full release notes. Links open in the system browser only when selected.

The page menu scales from 96% to full size around its upper-right corner and fades in over 200 ms. Dismissal reverses the effect, with input disabled immediately. Grip menus scale around the edge facing the handle. Ctrl+/ and desktop submenus fade at full size. Reduced motion bypasses these transitions. The opacity is applied to individual GPUI drawing commands, so overlapping translucent surfaces can still differ from a composited web layer. Switching directly between different root menus can omit the outgoing fade. Fonts, some menu styles, search filters and local dialogs still differ. The desktop tests check selected positions, painted tooltips, animations, interactions and saved data. Full visual parity remains unverified.

Trash is local. The page list shows the top page of each deleted branch. Filtering by location uses the saved parent. The picker has one local editor and no teamspaces. A deleted branch stays in Trash until explicitly restored or permanently deleted. Restoration uses the original parent and position when possible. If the parent is unavailable or locked, the branch returns to the top level. Permanent deletion clears that branch's stored page data and retains empty IDs so existing links cannot point to a later page. It does not erase external files or backups. The retention notice and read-only banner reflect these local rules.

Search runs against the local workspace. It ranks matches by title and body, using recent visits to break ties. The person picker has one local author. A parent filter includes descendants. Date filters use local calendar days and the English Sunday-first calendar. Older pages without a creation time sort last by creation and are excluded from created-date ranges. Search settings can save filters across sessions. Server ranking, other users, permission-dependent filters and remote results are unavailable. Preview snippets come from local blocks. Highlighting, line wrapping and excerpt boundaries can differ from the server. The preview shows up to 200 blocks and represents a table with the compact grid placeholder.

Search blurs a copy of the Notion Phoenix scene held in memory when the dialog opens. A block drag uses the visible part of that block and its descendants. The preview excludes the enclosing callout’s bottom padding. It removes the flat background by color, so matching pixels inside the block may also turn transparent. The GPUI Windows renderer exposes offscreen rendering through its `test-support` feature. These effects use only this window's own GPUI scene. If rendering fails, search falls back to a tinted panel and dragging keeps the insertion line.

The Windows emoji artwork uses [Twemoji](https://github.com/twitter/twemoji), copyright 2019 Twitter, Inc and other contributors, under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). GPUI rasterizes the [Twemoji 14.0.2 vectors](https://github.com/twitter/twemoji/tree/v14.0.2/assets/svg) at the exact physical size of each icon, including the sidebar and picker. This deliberately changes the source’s small-icon sampling to avoid blur under fractional Windows scaling. The Windows WebP atlas provides the original tile coordinates and fallback artwork. The build stores the vectors in a local indexed pack. Custom images remain on the local drive. Moving an image can break its saved file reference. The cover gallery provides four solid colors and local file selection.

Syntax highlighting uses Syntect's bundled grammars with colors taken from the web stylesheet. Token boundaries may differ from Prism. Unsupported languages, blocks over 250,000 bytes and lines over 12,000 bytes use plain text. There is no live code preview.

Refresh rebuilds a local view. Import and export handle the supported Markdown subset. Present uses the current window. This independent implementation includes no Notion application bundle, private page data or sign-in credentials.

Simple tables support rich text, links, colors, headers, merging, search and replacement. Large grids can be slow because each cell has a native input and the local file is saved on each edit. Keyboard selection, drag previews, sizing and menu placement can differ from Notion. Markdown supports pipe tables and fenced code with language tags. Pipe tables lose merged regions, widths, colors and header-column settings. Markdown exports toggle headings as ordinary headings. Import parses block structure only. Keep the JSON workspace for a full copy of the page hierarchy and formatting.

The sidebar supports a subset of the available sections and presets. Chat is inactive. Meeting notes are local pages. The calendar prompt cannot connect an account. The page and workspace pickers share local preferences and recent selections. Sidebar tab identities use the gray-only picker. The English keyword list is bundled. Custom workspace emoji and server uploads are unavailable. Very large variation lists wrap into additional rows. Focus, popup positioning on small displays and the local image chooser can differ from Notion. View all follows the tabbed sidebar flyout. The footer opens a separate Library tab or replaces the current view. Recents, Favorites, Private and Meeting notes use local workspace data. Private lists root pages. Shared and Teamspaces have no connected data. The view tabs, filter options, sort options and visible columns are a local subset. Their layout and behavior can differ from a server-configured collection. Library search matches page titles. The workspace switcher lists local and connected workspaces. Settings includes Preferences, General, Notion sync, Files & backups and Updates. Manage Notion accounts and remote workspace membership in Notion.

Preferences are saved per local workspace and are shared by its open windows. The top-page choice uses the first root page in Private. The startup choice My default page opens one tab instead of restoring the last tab strip. Settings search only covers implemented controls. Appearance follows the window when Use system setting is selected. Some hover colors, illustrations, icons, borders and typography can differ from the original, especially in light mode. The workspace name input counts UTF-16 code units, with a maximum of 65.

Version history previews the current window’s local undo records. It resets on restart and after changes to the same page from another window. Version previews use a simple read-only layout. Restore preserves page settings and comments. Session undo grouping also applies to the version list. Notify me and Updates & analytics are disabled offline. Local pages are always available offline.

Page comments and inline threads are local to the workspace. Formatting runs carry thread IDs across text edits. Duplicates and clipboard copies omit IDs. Deleting all anchored text keeps the thread available in Comments. Undo can restore the original anchor. Replies and resolution state are independent of text history. The compact card preview, list of threads, reply actions, avatars and timestamps use Notion Phoenix’s own layout and local identity. Selection reactions are emoji posts in local threads. Reaction counts, comment mentions, attachments, notifications and cloud synchronization are unavailable.

Suggest edits records local typing and deletion in individual body blocks and table cells. Review decisions preserve the surviving text styles. Structural changes, multi-block operations, formatting commands and title edits remain direct edits. The annotation model and history are implemented locally. A pending replacement contains both versions of the text, so resolve it before exporting or copying. Switching pages exits suggestion mode.

Body text mentions refer to local pages, headings, dates and the local user. Results are ranked locally. People searches only match You or me. There are no invitations or remote lookups. Date parsing supports English relative days, weekdays, numeric and named dates, times and ranges. Ambiguous dates use month first. Natural language support is partial. Reminders appear as local messages while the primary Notion Phoenix window stays open. They do not send system or cloud notifications. Plain text and Markdown use the label saved with each mention. Use the workspace JSON to preserve links, time zones and alarms.

Inline and block equations use [RaTeX](https://github.com/erweixin/RaTeX) 0.1.16 and embedded KaTeX fonts. See LICENSE-RATEX, LICENSE-KATEX and NOTICE-KATEX. The editor fits tall expressions to the existing line height. TeX compatibility and spacing can differ from the web client. Markdown export and plain-text copies use double dollar delimiters. Rich clipboard data preserves editable inline objects where supported. Markdown import does not reconstruct inline equation objects. Block equations round-trip with separate $$ delimiter lines. Breadcrumb and table-of-contents blocks use HTML comments to preserve their dynamic behavior in a Notion Phoenix round trip.

Notion Phoenix stores quote and callout titles and child blocks locally. Quote sizes apply per workspace. Task selection uses the local text range and skips collapsed rows. Hover cards use a compact rendering of quote and callout groups. An empty title with children yields the first line to the first child. This adapts both layouts to the same local format. It does not migrate server records between callout versions. Markdown uses the note marker and omits custom icons and colors. Windows mouse wheel events reported in lines use a 40 px conversion per line for tab scrolling. Trackpad deltas already in pixels use the desktop threshold directly.

Notion sync covers shared page content. Linked databases support edits to selected property types. Live collaboration, AI and calendar integration remain unavailable. Calendar shows the disconnected chooser. Selecting a provider displays a local explanation. Setup uses sample events and a disabled transcript preview. It omits decorative photos and hand illustrations. It never signs in, requests audio access or records meetings. Inbox stores its selected filter, width and pin preference locally. Each view shows the corresponding empty state. There is no notification or workspace activity feed, so unread badges and bulk actions are absent. The experimental notification type filters are excluded. The block submenus support a subset of conversions. Filtering, pointer travel between panels and placement near window edges can differ. Dragging into columns and between pages is incomplete. List overrides persist in JSON. Markdown export uses ordinary list markers. The editor uses the horizontal selection toolbar. Slash command tips use text without preview images. The full slash catalog, alternate toolbar layouts and many block actions remain unimplemented.

## Source

- `src/main.rs` and `src/tabs.rs` handle windows, tabs, groups, navigation and field events.
- `src/ui/callout.rs` paints quote bars, callout frames and icons across nested editor rows. The editor uses the frame boundaries for drag hit testing, preview cropping and insertion lines. `src/ui/preview_tree.rs` groups descendants in Search and hover previews.
- `src/clipboard.rs` routes production clipboard operations through GPUI and isolates native tests.
- `src/block.rs` handles block IDs, local links and block colors. `src/ui/blocks.rs` renders the grip menu, its search field and submenus.
- `src/page_menu.rs` ranks the desktop page actions. `src/ui/actions.rs` handles the menu levels, navigation and local version previews.
- `src/ui/popup.rs` animates native GPUI menu surfaces and their input targets. The desktop tests inspect panel geometry, glyph transforms and hit targets during entrance and dismissal.
- `src/ui/settings.rs` and `src/theme.rs` implement preferences, workspace identity and desktop colors.
- `src/ui/footer.rs` and `src/ui/library.rs` handle the workspace menu, grid shortcuts and local Library views.
- `src/ui/application.rs`, `src/ui/zoom.rs` and `src/ui/help.rs` implement the desktop app menu, zoom controls, footer Help and searchable shortcut reference.
- `src/ui/calendar.rs` implements the setup checklist, permissions preview, calendar preview and nested provider chooser.
- `src/ui/inbox.rs` implements the Inbox panel, divider and filter menu.
- `src/slash.rs` tracks the range typed after a slash and restores text and formatting when the user accepts a command.
- `src/ui.rs` and `src/ui/` render the sidebar, toolbar, editor and menus.
- `src/discussion.rs` and `src/ui/threads.rs` handle text and block anchors, replies, margin cards and compact discussions.
- `src/ui/links.rs` resolves link targets and handles title editing. `src/ui/find_bar.rs` renders Find and Replace.
- `src/editor.rs`, `src/selection.rs`, `src/tree.rs` and `src/rich_text.rs` manage formatting, selections and nested blocks. `src/history.rs` and `src/find.rs` implement undo, redo and in-page search.
- `src/motion.rs` implements CSS easing. `src/markdown.rs` handles file conversions and slides.
- `src/ui/backlinks.rs` groups local references and renders the header button and source list.
- `src/ui/hover.rs` handles inline and tab preview timing, placement, local content, clipboard actions and link editing.
- `src/mention.rs` stores local references, resolves dates and schedules reminders. `src/ui/mentions.rs` implements the menu and inline rendering.
- `src/ui/date_menu.rs` edits date mentions. It shares the calendar in `src/ui/day_grid.rs` with search filters.
- `src/ui/contents.rs` derives the floating and embedded tables of contents from the current page.
- `src/ui/formatting.rs` lays out and animates the selection controls and palette. `src/ui/equations.rs` renders math and handles the formula editor. `src/suggest.rs` tracks text changes and applies review decisions.
- `src/input.rs` adapts [GPUI's text input example](https://github.com/zed-industries/gpui/blob/v0.3.0/crates/gpui/examples/input.rs) for wrapped blocks and Windows shortcuts. See LICENSE-GPUI for the Apache 2.0 license.
- `src/trash.rs` handles local Trash state. `src/ui/trash.rs` draws the popup and review banner. `src/ui/dialog.rs` handles shared confirmation dialogs.
- `src/search.rs` handles filters, dates and keyboard navigation. `src/ui/search.rs` and `src/ui/search_filters.rs` render the dialog and pickers.
- `src/workspace.rs` contains the local page model, search and JSON storage.
- `src/pages.rs` handles hierarchy, page links, sidebar commands and destinations. `src/code.rs` maps Syntect scopes to syntax colors. See LICENSE-SYNTECT.
- `src/list.rs` tracks nested list markers and overrides. `src/ui/gutter.rs` positions the insertion and drag controls.
- `src/table.rs`, `src/table/` and `src/ui/table_view.rs` implement the local simple table model, cell input, merged ranges, resizing, grid and menus.
- `src/ui/header/picker.rs` and `src/emoji.rs` implement the page and workspace pickers, keyword ranking, variant choices and device-resolution drawing.
- `src/icons.rs` renders the extracted controls using GPUI. Tests rasterize each registered control and verify that command icons resolve.

## Image controls

Hover over a picture to comment, align, add a caption, crop, expand or download the original PNG. For small pictures, open **More**. Drag either side handle to resize. In **Crop**, drag an edge or corner, then drag the selection to reposition it. Choose **Done** to keep the change or press Escape to cancel. **More → Reset image** restores the original layout.

New pictures in a connected page report transfer progress. The indicator stays below 100% while Phoenix verifies the block. Offline workspaces keep images entirely local. Captions are shared through Notion when sync is enabled. Comments, crop, alignment and display width stay in Phoenix. Another client may show the original image with a different position. Download and Copy image use the full original.
