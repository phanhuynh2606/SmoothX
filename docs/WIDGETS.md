# Developer widgets and Project Launcher

Turn on **Settings → Bar → Islands → Developer** or choose the Developer profile. Click **Developer** on the bar, then **Configure widgets**. SmoothX opens `%LOCALAPPDATA%\SmoothX\widgets` and creates a commented `projects.toml` if it is missing. With `SMOOTHX_HOME` set, the folder is `%SMOOTHX_HOME%\widgets`.

Save changes and reopen the panel or press **Refresh**. While the panel is visible, a worker takes a new snapshot 15 seconds after the previous one finishes. Closing the panel stops scheduling work. Each file must be UTF-8 and at most 16 KiB.

## Launch a project

Edit [projects.toml](widgets/projects.toml) in the widgets folder. Repeat the block for up to eight projects.

```toml
[[project]]
name = "Storefront"
path = 'C:\Projects\Storefront'
port = 5173
git = true
```

- Click a row to open the folder in Explorer. The code button opens the same folder in VS Code when installed in its standard system or per-user location.
- Use a name of 1–48 characters and an absolute directory on a fixed local drive. Use single quotes in TOML to keep backslashes literal. Network shares, links, junctions and parent traversal are unsupported.
- Optional `port` accepts 1–65535. A green dot means `127.0.0.1` accepted a TCP connection within 150 ms. A dash means it did not. Hover for status and click the port to open the HTTP address in your browser. No HTTP request is made by the check. Start your server separately.
- Enable `git = true` only for a trusted checkout at its repository root. It defaults to off. The row shows the branch or detached commit prefix and the number of changed paths, including staged, unstaged and untracked files. A rename counts as two paths. Submodules are excluded.
- Git for Windows must be installed in its standard location. The worker disables hooks, filesystem monitors and system and global Git config. It skips repositories with custom filters. Global ignores and line ending settings can make counts differ from your terminal. Git calls exceeding 2 seconds or 256 KiB of output show **Git unavailable**.

## Widget SDK v1

Copy [build.json](widgets/build.json) into the widgets folder. Each `.json` file defines one display-only card. SmoothX reads up to 16 cards in filename order, scanning up to 128 directory entries. Keep unrelated files elsewhere.

```json
{
  "version": 1,
  "title": "Build",
  "value": "34 / 40",
  "detail": "Windows · x64",
  "progress": 85,
  "tone": "good"
}
```

| Field | Type | Meaning |
| --- | --- | --- |
| `version` | integer | Required, exactly `1` |
| `title`, `value` | string | Required, 1–48 characters each |
| `detail` | string | Optional second line, up to 96 characters |
| `progress` | integer | Optional bar, 0 through 100 |
| `tone` | string | `accent` (default), `good`, `warn` or `bad` |

Use short, single-line labels. Unknown fields, control characters and unsupported versions are rejected. An invalid JSON file leaves the other cards available. A malformed project list affects the projects section only. **Check your widget files** also appears when a file is too large or the widget count exceeds the limit.

### Publish data from your own script

Run [disk.ps1](widgets/disk.ps1) yourself in PowerShell. It writes the current free space to `disk.json` and replaces that file on subsequent runs. Choose another filename first if you already use `disk.json`.

```powershell
.\docs\widgets\disk.ps1
```

Any language can publish this format. Write to a temporary file in the same directory and atomically replace the final JSON file. Run the producer from your build or scheduler. SmoothX never runs scripts from this folder and has no action, command, HTML or URL fields in the widget schema. Avoid publishing tokens or secrets because the files and panel show plain text.

Preview the panel with sample data using `smoothx --render widget-developer developer.png`.
