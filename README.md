<p align="center"><img src="assets/phoenix.png" width="100" alt="Red phoenix on a notebook"></p>
<h1 align="center">Notion Phoenix</h1>
<p align="center"><strong>A native, offline-first block editor built with Rust and GPUI.</strong></p>
<p align="center"><a href="https://github.com/YashjitPal/notion-phoenix/releases">Desktop downloads</a> · <a href="GUIDE.md">User guide</a> · <a href="#build-from-source">Build from source</a></p>

Open a page, type `/` and start writing. Notes save on your computer. Connect a Notion workspace when you want to work with shared pages or database tables.

![A native GPUI notebook showing a callout, a typeset equation, Rust code and a checklist](assets/showcase.png)

## Choose your desktop

Download the package for your machine from [Releases](https://github.com/YashjitPal/notion-phoenix/releases). Each release includes a `SHA256SUMS` file for checking the downloads.

| Platform | Download | Run |
| --- | --- | --- |
| Windows x64 | `Notion-Phoenix-Windows-x64.zip` | Extract the folder and open **Notion Phoenix.exe**. |
| macOS · Apple silicon | `Notion-Phoenix-macOS-arm64.dmg` | Open the disk image and drag **Notion Phoenix** to Applications. |
| macOS · Intel | `Notion-Phoenix-macOS-x64.dmg` | Use this image for Macs with Intel processors. |
| Linux x64 | `Notion-Phoenix-Linux-x64.tar.gz` | Extract the archive and run `./Notion-Phoenix/notion-phoenix`. |

Windows builds are unsigned. Mac builds have ad hoc signatures and no Apple notarization. Your operating system may warn or block launch. Linux builds target Ubuntu 24.04 with a Vulkan driver and X11 or Wayland.

## First minute

| Try this | How |
| --- | --- |
| Start a page | Press **Ctrl+N**, give it a title and press Enter. |
| Add blocks | Type `/todo`, `/table`, `/code` or `/latex`. |
| Search from the desktop | Background search is on by default. Find the shortcut under **Settings → Preferences** or launch with `--search`. |
| Find a note | Press **Ctrl+P** to search titles and page content offline. |
| Work across pages | Open tabs, pin a reference or link to a heading with **@**. |
| Bring a file in or out | Open the page menu and choose **More** for Markdown import and export. |

## Connect Notion

Choose **Connect Notion** in the title bar. Create an internal connection, share a test page with it and paste the connection token. You can also sign in through a browser with your own OAuth app. Phoenix imports shared pages and tables in the background. Use the workspace name at the bottom left to switch, create an offline workspace, or connect another Notion workspace.

**Read content** lets you import a page and edit your local copy. Enable **Update content** to send changes to existing content and **Insert content** to add pages, blocks and pasted images. Offline notebooks need no account.

In a connected workspace, the pen button and Ctrl+N create a Notion page, even when blank. New subpages, duplicates and Markdown imports also go to Notion. Offline changes wait for reconnection. Switch to an offline workspace to keep new pages on your device. Public OAuth connections default to a private page. For internal connections, expand a shared page in **Settings → Notion sync** and choose **Use as parent** first. New pages inherit its sharing permissions. To upload an older local draft, open it and choose **Settings → Notion sync → Send to Notion**.

Phoenix opens the saved page immediately and checks Notion in the background on open and when you return to the window. Supported edits sync automatically after a short typing pause. Expand a linked page in **Settings → Notion sync** to see its last successful check. [How sync works](SYNC.md) covers timing, offline use and conflict recovery.

[Connection guide](GUIDE.md#optional-notion-sync) · [Files and backups](GUIDE.md#files-and-backups) · [Updates](GUIDE.md#updates) · [See the settings panel](assets/sync.png)

| Area | Preview support |
| --- | --- |
| Pages | Download shared pages with responsive columns, adjustable covers, supported icons and images for offline use. Sync is on by default for new and clean linked pages. Older unsent changes stay paused for review. |
| Automatic sync | Sync supported text, formatting, checkboxes, new blocks, titles, emoji icons, simple tables and existing row properties. Phoenix polls for remote changes and merges separate plain-text edits. Load, post and reply to shared page comments explicitly. Paste clipboard images in a page body to include them in sync. Live cursors and presence are unavailable. |
| Databases | Switch between table, gallery, list, board, calendar, timeline and count summaries. Create local databases or browse saved Notion views. Preview dashboards, form status, location coordinates and supported numeric chart calculations. Advanced controls and form submission open in Notion. |
| Limits | No live collaboration, remote deletion, arbitrary reordering or database schema editing. Standalone calendar integration and chat are inactive. |

Try sync on a disposable page first. The API integration has automated tests with simulated responses. Windows has been tested with live downloads. Live uploads and hands-on Mac testing are pending.

## Storage and privacy

The internal directory name stays `Nori` so existing workspaces still open.

- **Windows** · `%LOCALAPPDATA%\Nori\workspace.json`
- **macOS** · `~/Library/Application Support/Nori/workspace.json`
- **Linux** · `$XDG_DATA_HOME/Nori/workspace.json`, defaulting to `~/.local/share/Nori/workspace.json`

Back up the whole Nori folder, including the workspace index, subfolders and images. Page content and the adjacent SQLite cache are readable on disk. Keep backups private. Credentials use the operating system credential store. Disconnecting keeps downloaded pages.

## Build from source

Install stable Rust. Windows needs the MSVC toolchain, Visual Studio C++ Build Tools and a Windows SDK. macOS needs Xcode and its command line tools. For Linux, see the [Ubuntu packages used in CI](.github/workflows/release.yml).

```sh
cargo run --locked
cargo test --locked
cargo build --release --locked
```

## Inside the editor

GPUI draws the editor and handles input. The app uses [window-local paint groups](vendor/gpui/src/window/paint_group.rs) for animated menus and [content zoom](vendor/gpui/src/window/content_zoom.rs) to keep text and pointer coordinates aligned. A [background writer](src/persistence.rs) coalesces pending saves across windows. [Math rendering](src/ui/equations.rs) and [syntax highlighting](src/code.rs) work offline.

The editor, window management, input and persistence are written in Rust. The Windows renderer uses Direct3D 11. The project pins [GPUI](https://github.com/zed-industries/gpui) 0.3.0 with [local changes for menus, equations and zoom](GUIDE.md#gpui-source-and-popup-rendering). See the [code map](GUIDE.md#source) and [UI source notes](GUIDE.md#checking-the-ui-sources).

Notion Phoenix is an independent project. It is not affiliated with or endorsed by Notion Labs. See the bundled third-party licenses and notices.
