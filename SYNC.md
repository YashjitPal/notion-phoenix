# How sync works

**Unofficial client, not affiliated with Notion Labs.**

Workspace sync goes directly to Notion’s API. The desktop OAuth flow uses your own connection and a localhost callback. [The optional broker](tools/oauth_broker.py) demonstrates a separate login exchange and does not relay page content. See [installation warnings](README.md#choose-your-desktop) and [storage and privacy](README.md#storage-and-privacy).

Open a linked page in a connected workspace and start working. Phoenix draws the saved copy immediately. The primary window runs one network job at a time for the active workspace, including requests from its other windows. A local workspace never contacts Notion for page sync.

## What triggers a check

| Event | Action |
| --- | --- |
| Open a linked page, switch back to a tab or focus a Phoenix window | Queue a fresh background read of the visible page. Restoring an offloaded tab uses the local copy and skips the extra read while its last check is still fresh. Bypass the saved block snapshot even when Notion reports the same edit time. |
| Keep an ordinary page focused | Check metadata about every two seconds. Pull the blocks when the revision changes or the matching snapshot is more than five seconds old. |
| View a database | Aim for a new query every ten seconds for an open data source and twelve seconds for an embedded one. |
| Leave a window in the background | Slow its open page to about fifteen seconds and its databases to about a minute while Phoenix is running. |
| Edit a linked page | After about two seconds of typing inactivity, compare against Notion and send supported changes. Keep any newer local edits pending. |
| Share more content in Notion | Scan about every thirty seconds in the foreground or ninety in the background once earlier imports drain. Follow child pages as they become known. [Notion search](https://developers.notion.com/reference/search-optimizations-and-limitations) can lag. |

These are scheduling targets. Large pages can require multiple requests. When you switch quickly, Phoenix combines repeated opens and drops obsolete queued reads. An in-progress discovery scan or automatic read can yield between requests. A write already in progress finishes first. A linked page with unsent edits needs a comparison before a fresh copy can safely replace it.

## What happens offline or during a conflict

- The saved workspace and pending changes survive a restart. Phoenix retries connectivity failures after about 2, 4, 8, 16 and then 30 seconds. It resumes eligible work when the connection returns.
- A new page in a connected workspace waits for a Notion destination and the required permissions. A subpage waits for its parent. If Notion might have accepted a create request but the reply was lost, check for the page in Notion before retrying.
- Separate block edits and some non-overlapping plain text edits merge automatically. If both clients inserted blocks and the IDs cannot be reconciled, Phoenix preserves the entire local page as a draft and resumes the linked page from Notion after a complete read. **Open local draft** in the expanded entry shows the saved copy. A new, previously untitled page can finish a partially saved plain title when the local title extends it exactly. If both clients changed the same text incompatibly, open **Settings → Notion sync** and expand the affected page. **Keep draft & refresh** preserves a local copy before replacing the linked content. See the [supported edits](GUIDE.md#optional-notion-sync).
- A locked page, paused link or disabled download setting prevents routine refresh. Pausing downloads leaves automatic uploads configured separately. Unlinked drafts remain local.

## Limits and verification

Phoenix budgets up to 175 Notion API requests per minute per process, with at most 14 in five seconds. Data source queries are spaced by at least 350 ms. Phoenix observes server cooldowns on rate limiting or overload. Other clients sharing a connection can also consume its [Notion request budget](https://developers.notion.com/reference/request-limits).

This desktop setup uses polling. [Notion webhooks](https://developers.notion.com/reference/webhooks) require a public HTTPS endpoint and can batch events. Phoenix needs no relay to check a page, and cannot guarantee instant delivery or show live cursors.

To check the connection with a disposable shared page, change a checkbox in Notion and return to Phoenix. The checkbox should update without clicking Refresh. Expand the page under **Settings → Notion sync** to see the last successful check. Then edit a different paragraph in Phoenix, stop typing and check the result in Notion. If an edit remains queued, check permissions, connectivity and the page's sync status before making further changes.
