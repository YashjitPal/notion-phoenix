<div align="center">
  <h1><img src="assets/phoenix-96.png" width="44" alt=""> Notion Phoenix</h1>
  <p>A native editor for your Notion pages and offline notebooks, built with Rust and GPUI.</p>
  <p><strong>Unofficial client, not affiliated with Notion Labs.</strong></p>
  <p><a href="#choose-your-desktop"><strong>Download for Windows, macOS or Linux</strong></a> · <a href="https://github.com/YashjitPal/notion-phoenix/releases/download/v0.1.7/Phoenix-Sync.mp4">Watch two-way sync</a> · <a href="GUIDE.md">User guide</a> · <a href="#build-from-source">Build from source</a></p>
</div>

[![Preview of Phoenix opening Links and editing a page. Select to download the full tour.](assets/tour.webp)](https://github.com/YashjitPal/notion-phoenix/releases/download/v0.1.7/Phoenix-Landscape.mp4)

**[Watch the 28-second tour ↗](https://github.com/YashjitPal/notion-phoenix/releases/download/v0.1.7/Phoenix-Landscape.mp4)** · [See a round trip between Phoenix and Notion in 26 seconds ↗](https://github.com/YashjitPal/notion-phoenix/releases/download/v0.1.7/Phoenix-Sync.mp4)

Open a cached page on a train, keep writing through a dead zone, then let Phoenix send supported edits when you reconnect. For notes that should stay on your computer, create a separate offline workspace. You can use it without an account.

## Choose your desktop

| Platform | Latest download | Getting started |
| --- | --- | --- |
| Windows x64 | [Windows ZIP](https://github.com/YashjitPal/notion-phoenix/releases/latest/download/Notion-Phoenix-Windows-x64.zip) | **Extract the entire ZIP** before opening **Notion Phoenix.exe**. Running it from the ZIP preview can leave files behind. |
| macOS | [Apple silicon](https://github.com/YashjitPal/notion-phoenix/releases/latest/download/Notion-Phoenix-macOS-arm64.dmg) · [Intel](https://github.com/YashjitPal/notion-phoenix/releases/latest/download/Notion-Phoenix-macOS-x64.dmg) | Open the disk image and drag **Notion Phoenix** into Applications. |
| Linux x64 | [Linux tar.gz](https://github.com/YashjitPal/notion-phoenix/releases/latest/download/Notion-Phoenix-Linux-x64.tar.gz) | Extract and run `./Notion-Phoenix/notion-phoenix`. Built for Ubuntu 24.04 with Vulkan and X11 or Wayland. |

> [!IMPORTANT]
> Check the [release](https://github.com/YashjitPal/notion-phoenix/releases/latest) and [SHA256SUMS](https://github.com/YashjitPal/notion-phoenix/releases/latest/download/SHA256SUMS) before running a download. Windows v0.1 builds are unsigned. SmartScreen may say “Windows protected your PC”. Only if you trust the source and verified the file, choose **More info → Run anyway**. macOS builds are ad hoc signed without Apple notarization. Gatekeeper may report an unidentified developer or say the app cannot be verified.

## First minute

![The Links page in Phoenix with a cover, a quote and three columns of illustrated bookmarks](assets/links-cards.png)

| Try this | How |
| --- | --- |
| Start a page | Press **Ctrl+N**, give it a title and press Enter. |
| Add blocks | Type `/todo`, `/table`, `/code` or `/latex`. |
| Search from the desktop | Background search is on by default. Find the shortcut under **Settings → Preferences** or launch with `--search`. |
| Find a note | Press **Ctrl+P** to search titles and page content offline. |
| Work across pages | Open tabs, pin a reference or link to a heading with **@**. |
| Bring a file in or out | Open the page menu and choose **More** for Markdown import and export. |

## How the demo was recorded

[![One continuous take. Phoenix sends a line to Notion, then receives the reply.](assets/sync-demo.webp)](https://github.com/YashjitPal/notion-phoenix/releases/download/v0.1.7/Phoenix-Sync.mp4)

**[Watch the full-resolution recording · 26s](https://github.com/YashjitPal/notion-phoenix/releases/download/v0.1.7/Phoenix-Sync.mp4)**

Notion 7.46.1 is on the left and Phoenix 0.1.7 is on the right. Both start on **Links**. A script opens a shared test page in both clients.

| Watch for | What happens |
| --- | --- |
| Phoenix → Notion | The script types “Ping from Phoenix.” on the right. The line appears in Notion on the left. |
| Notion → Phoenix | The script types “Pong from Notion.” on the left, then returns focus to Phoenix. A [background check](SYNC.md) brings the reply across. |

The 26-second recording runs at the original speed, including both waits. We cropped both windows to the page area and added captions and a timer. The apps had different numbers of tabs open, so we left out the memory comparison. The 28-second tour includes a short excerpt of the reply.

## Connect Notion

Choose **Connect Notion** in the title bar. Create an internal connection, share a test page with it and paste the connection token. You can also sign in through a browser with your own OAuth app. Phoenix imports shared pages and tables in the background. Use the workspace name at the bottom left to switch, create an offline workspace, or connect another Notion workspace.

**Read content** lets you import a page and edit your local copy. Enable **Update content** to send changes to existing content and **Insert content** to add pages, blocks and pasted images. Offline notebooks need no account.

In a connected workspace, the pen button and Ctrl+N queue a Notion page, even when blank. New subpages, duplicates and Markdown imports also go to Notion. Offline changes wait for reconnection. Switch to an offline workspace to keep new pages on your device. Public OAuth connections default to a private page. For internal connections, expand a shared page in **Settings → Notion sync** and choose **Use as parent** first. New pages inherit its sharing permissions. To upload an older local draft, open it and choose **Settings → Notion sync → Send to Notion**.

Phoenix opens the saved page immediately and checks Notion in the background on open and when you return to the window. Supported edits sync automatically after a short typing pause. Expand a linked page in **Settings → Notion sync** to see its last successful check. [How sync works](SYNC.md) covers timing, offline use and conflict recovery.

[Connection guide](GUIDE.md#optional-notion-sync) · [Files and backups](GUIDE.md#files-and-backups) · [Updates](GUIDE.md#updates) · [See the settings panel](assets/sync.png)

| Area | Preview support |
| --- | --- |
| Pages | Download shared pages with responsive columns, adjustable covers, supported icons and images for offline use. Sync is on by default for new and clean linked pages. Older unsent changes stay paused for review. |
| Automatic sync | Sync supported text, formatting, checkboxes, new blocks, titles, emoji icons, simple tables and existing row properties. Phoenix polls for remote changes and merges separate plain-text edits. Load, post and reply to shared page comments explicitly. Paste clipboard images in a page body to include them in sync. Live cursors and presence are unavailable. |
| Databases | Explore Table, Gallery, List, Board, Calendar, Timeline, Chart and Map views. Create local databases or browse saved Notion views. Preview dashboards, form status, location coordinates and supported numeric chart calculations. Advanced controls and form submission open in Notion. |
| Limits | No live collaboration, remote deletion, arbitrary reordering or database schema editing. Standalone calendar integration and chat are inactive. |

Start with a disposable shared page. If both clients change the same passage incompatibly, Phoenix pauses sync for that page. **Keep draft & refresh** saves the local version separately before loading the remote page.

**Why the pause?** Phoenix waits for about two seconds of typing inactivity to batch writes. Checks and uploads share [Notion’s API budget](https://developers.notion.com/reference/request-limits). Large pages, queued work and retries can extend the delay. The editor stays usable throughout.

**Planned** · Faster checks for changed blocks and optional AI tools using your own provider key (BYOK). Neither has a release date.

## Storage and privacy

Shared content goes directly between Phoenix and Notion’s API. For browser login the desktop app exchanges the authorization code directly with Notion using your own OAuth app and a localhost callback. The [optional broker example](tools/oauth_broker.py) can handle the login exchange for a separate deployment. Phoenix does not call it for login or workspace sync. Images may load from external HTTPS hosts. Update checks contact GitHub.

The internal directory name stays `Nori` so existing workspaces still open.

- **Windows** · `%LOCALAPPDATA%\Nori\workspace.json`
- **macOS** · `~/Library/Application Support/Nori/workspace.json`
- **Linux** · `$XDG_DATA_HOME/Nori/workspace.json`, defaulting to `~/.local/share/Nori/workspace.json`

Back up the whole Nori folder, including the workspace index, subfolders and images. Page content and the adjacent SQLite cache are readable on disk. Keep backups private. Credentials use the operating system credential store. Disconnecting keeps downloaded pages.

## Memory use with two tabs open

We switched between **Links** and **Phoenix flight log** in both apps on Windows 11. Across [24 one-second samples](assets/two-tabs.csv), the median reading in Task Manager’s Memory column was **827.8 MB for Notion** and **84.0 MB for Phoenix**.

[![Notion and Phoenix with two tabs each, with Windows Task Manager below the two windows](assets/two-tabs.webp)](https://github.com/YashjitPal/notion-phoenix/releases/download/v0.1.7/Phoenix-Two-Tabs-Sync-24s.mp4)

**[Watch the comparison · 24s, 1080p ↗](https://github.com/YashjitPal/notion-phoenix/releases/download/v0.1.7/Phoenix-Two-Tabs-Sync-24s.mp4)**

These figures come from one navigation run. Both apps were already open, Notion had been running longer, and Phoenix had paused sync on Links over a local image edit. The middle of the clip shows the [earlier sync demo](#how-the-demo-was-recorded) with shorter waits. The memory readings cover the original navigation run only.

## Build from source

Install stable Rust. Windows needs the MSVC toolchain, Visual Studio C++ Build Tools and a Windows SDK. macOS needs Xcode and its command line tools. For Linux, see the [Ubuntu packages used in CI](.github/workflows/release.yml).

```sh
cargo run --locked
cargo test --locked
cargo build --release --locked
```

## Inside the editor

![A native GPUI notebook showing a callout, a typeset equation, Rust code and a checklist](assets/showcase.png)

GPUI draws the editor and handles input. The app uses [window-local paint groups](vendor/gpui/src/window/paint_group.rs) for animated menus and [content zoom](vendor/gpui/src/window/content_zoom.rs) to keep text and pointer coordinates aligned. A [background writer](src/persistence.rs) coalesces pending saves across windows. [Math rendering](src/ui/equations.rs) and [syntax highlighting](src/code.rs) work offline.

On the main branch, Phoenix keeps the active editor and two recently used page editors warm. [Older tabs](src/residency.rs) restore their blocks from local storage. The Windows renderer uses Direct3D 11. The project pins [GPUI](https://github.com/zed-industries/gpui) 0.3.0 with [local changes for menus, equations and zoom](GUIDE.md#gpui-source-and-popup-rendering). See the [code map](GUIDE.md#source) and [UI source notes](GUIDE.md#checking-the-ui-sources).

## License

Notion Phoenix is licensed under [Apache-2.0](LICENSE). Third-party components and artwork retain their own licenses. See the bundled `LICENSE-*` and `NOTICE-*` files.
