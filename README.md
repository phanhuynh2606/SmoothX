# SmoothX

SmoothX is an independently maintained Windows 11 desktop shell based on [Smooth](https://github.com/fursonek/smooth) by fursonek and its contributors.
Development happens on `main`. Maintainers can [import changes from Smooth](CONTRIBUTING.md#updating-from-smooth) on a separate branch for review.

SmoothX uses its own executable, settings folder and [release channel](https://github.com/phanhuynh2606/SmoothX/releases).
Quit Smooth before using SmoothX as your taskbar. To preview it alongside the Windows taskbar, [build the app](#getting-it) and run `smoothx.exe --try`.

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

SmoothX takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

## Windows 11 in SmoothX 1.0.0

[Try the interactive web demo and read the benchmark table](https://phanhuynh2606.github.io/SmoothX/). The demo runs in your browser. The images below come from the native Windows renderer with sample data.

| Liquid Glass with a focus timer | MacBook Pro with an app menu |
| --- | --- |
| ![Liquid Glass](docs/images/native-liquid-glass.png) | ![MacBook Pro](docs/images/native-macbook-pro.png) |
| **Control Center** | **Spotlight search in Vietnamese** |
| ![Control Center](docs/images/native-control-center.png) | ![Spotlight](docs/images/native-spotlight.png) |
| **Launchpad** | **Theme Editor** |
| ![Launchpad](docs/images/native-launchpad.png) | ![Theme Editor](docs/images/native-theme-editor.png) |

In *Settings → Appearance*, preview **SmoothX** for the original islands or Dual Bar, **MacBook Pro** for a flush Menu Bar, **Liquid Glass** for a floating bar, **Classic** for a continuous bar without a notch, **Minimal** for the clock, essential status and live activities, or **Custom** for your own layout. Apply the preview to switch. A narrow display limits the rendered dimensions while preserving your saved values.

- *Bar* controls widget positions, the notch and its activities, the Dock on the bottom, left or right edge, icon magnification and Control Center. Turn off Control Center to return to Quick Settings.
- In **Bar → Hide by itself**, set the menu bar and Dock independently. Pick **Always visible** for the menu bar and **Hide by itself** for the Dock to reveal it at the screen edge. **When in the way** hides a bar only when a window reaches it.
- **Alt+Space** passes clicks through the menu bar, Dock and widgets. Press it again to restore clicks everywhere. If only widgets are in click-through mode, one press also clears that saved setting. While SmoothX owns this shortcut it takes the place of the Windows window menu. In trial mode use a click-through switch first. If the shortcut is unavailable, the bars stay clickable.
- *Start and search* lets you assign Start, Spotlight search or the Launchpad grid separately to the Start button, Win and Win+S. Trial mode leaves Windows shortcuts alone.
- *Motion* controls Mac-style launch bounce, speed, height and panel transitions. Windows animation preferences take priority. Turn off magnification separately in *Bar*.
- *Theme editor* previews changes live. Undo, redo or reset a section. Under *Saved themes*, enter a name before saving, duplicating or renaming. Apply writes the changes, Cancel discards them. Themes store visual settings and leave notes, shortcuts and AI permissions alone.

**Windows support.** The active app must expose its menu to UI Automation. Some custom or elevated windows do not. Click the app name for the SmoothX bar menu, or use the app's own menu inside its window. Live Glass uses Windows Composition GaussianBlur, a specular rim, pointer glint and a shadow. The compositor path does not support DisplacementMap, so it uses blurred glass without geometric refraction. Turn off Highlight or adjust blur, rim, opacity, tint and shadow under Glass. Try Wallpaper or Solid on slower GPUs or high-DPI displays. Turning off Windows Transparency effects forces Solid.

## What it does

The Dock folder, Spotlight folder results, **Finder** search and Win+E use Windows File Explorer. Right-click the Dock folder for common locations and saved favourites. `smoothx.exe --files "D:\Projects"` opens the given folder in Explorer.

Under **Settings → General → File Explorer**, enable **Glass** for a translucent header and subtly tinted sidebar. Live uses Acrylic, Wallpaper uses Mica and Solid restores the native frame. On supported Windows 11 layouts SmoothX draws click-through highlights around the navigation, address and search controls. The file list and preview retain their native contrast. **Hide the command bar** also reduces the spacing in the navigation pane on supported Windows 11 layouts.

**Blue folders** changes the default folder icon for all users of the PC. Windows requests administrator approval when you switch it on or off. SmoothX keeps running as a regular user. This setting persists after exit and leaves project folders untouched. Custom icons, special folders and thumbnails can still look different. Reopen Explorer or sign back in if Windows caches the previous icons.

**Personal folder icons** applies static Liquid Glass icons to Desktop, Downloads, Documents, Pictures, Music, Videos, Home, Gallery, This PC, Network, supported OneDrive installations and fixed drive letters. Drive icons can cover Windows status symbols. It updates matching Windows defaults in existing UTF-16 desktop.ini files and sets per-user icons for Quick access and the navigation pane. Turning it off restores the original entries and removes matching SmoothX overrides.

**Folder icon menu** adds **SmoothX · Change icon…** to Explorer’s classic context menu for one folder. On Windows 11, right-click a folder and choose **Show more options**. Confirm to apply a blue icon or restore the original. This adds hidden `desktop.ini` and `.smoothx-folder.ico` files that persist after exit. Existing customizations are skipped.

**Profiles** in *Settings → General* remember your layout and appearance. Pick *Developer* for a top row with
widgets and a bottom app dock. *Gaming* starts with quieter notifications, solid panels and calmer motion.
You can also switch on *Dual Bar* and change the corner radius in *Settings → Bar*, or try the four colour
presets in *Appearance*. [Hướng dẫn sử dụng bằng tiếng Việt](docs/SMOOTHX-vi.md)

**Developer** opens your project folders, VS Code and local sites. It can show Git changes, test a local
port and display cards written by your own tools. The [Widget SDK and examples](docs/WIDGETS.md) use local JSON files.
SmoothX never runs scripts from the widgets folder.

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, and always in the middle, whatever is on it. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

Hover over a player on the bar to play, pause or skip tracks from its window preview. SmoothX shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.
- **Home panel → Vietnamese lunar calendar** shows lunar dates offline for 1900–2100 (UTC+7). It defaults to on in Vietnamese. Type `Giỗ ông 15/8 âm 09:00` in the calendar for the next occurrence or `Họp 1/6/2025 âm nhuận` for a specific leap month. Press Enter to save a single event on the corresponding Gregorian date.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close.

**AI dashboard** shows visible accounts, active T3 Code threads and requests awaiting a reply. Codex and Claude Code
can supply session token totals, and Claude Code can also supply the session cost. A dash means the agent source is
off or unavailable. Use the arrow on the pill to cycle through live activities, including the progress of an update.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), the Claude app, Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker, night light, and the icons other programs keep in the notification area.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations.

**Languages:** English, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語,
简体中文, 繁體中文 and 한국어. SmoothX follows the display language of Windows, or the one you choose under *Settings → General*. A better word
or another language is [a small change](CONTRIBUTING.md#languages).

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Bar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

Turn on *Settings → Bar → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

On the menu bar, click Wi-Fi to pick a network, the speaker to adjust output and individual apps, or Control Center for all controls.
Open *Control Center → In the background* or press **Win+B** while SmoothX handles Windows shortcuts. Click a tray app, use **…** for SmoothX controls, or right-click the row for the app’s own menu. Task Manager also lists processes without tray icons.
You can also use *Settings → Bar → Tray icons*. Pinned icons appear together while their apps are running.
Drag the group to move it. When space runs out, select the count to see the rest in quick settings.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When SmoothX quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts SmoothX again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smoothx --restore`.

## Getting it

Download `smoothx.exe` and `SHA256SUMS.txt` from the same [release](https://github.com/phanhuynh2606/SmoothX/releases). Compare the hash with the line for `smoothx.exe` before starting it. Stop if the line is absent or the hashes differ.

```powershell
Get-FileHash .\smoothx.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

To build from source, build the `main` branch on Windows 11 x64 with [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
cargo build --release --locked -p smooth-shell
.\target\release\smoothx.exe --try
```

After previewing, quit the trial with `smoothx.exe --quit`. Run `smoothx.exe` to use it as your shell or
`smoothx.exe --install` to install it for the current user. Windows may warn about unsigned builds.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\SmoothX`; `config.toml` can be edited by hand. They are only deleted if you say so.

**Updates** come from [SmoothX releases](https://github.com/phanhuynh2606/SmoothX/releases). Choose a mode in *Settings → About*.

- *Notify Only* is the default. Click the pill to read the release notes, then choose *Update now* to install.
- *Off* stops background checks. You can still check manually.
- *Automatic* checks the download and restarts SmoothX when no game or full-screen window is detected.
  The timer carries over. If the new version fails to start, SmoothX restores the previous one and skips automatic retries of that release.

## What it costs

See [SmoothX 1.0.0 measurements](https://phanhuynh2606.github.io/SmoothX/#compare) for per-process memory, CPU and GPU ranges across layouts and glass modes. The older figures below belong to upstream Smooth 0.6.0 on different hardware.

Upstream used a release build on a Ryzen 7 9800X3D and Radeon RX 7900 XTX running Windows 11 build 26300 in December 2026.

| | |
|---|---|
| Program file | 4.2 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a
day SmoothX asks GitHub whether there is a new version. GitHub sees what it sees of every visitor, an address and the name of the program. Everything
else talks to the network only once you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/phanhuynh2606/SmoothX/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |

Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you
pin one. The clipboard list, pictures included, is a folder on your computer and nothing else. It can be switched off, and
leaves out what password managers mark as private. AI plan limits come from files T3 Code, the Claude app and Codex keep on
your computer and from the status line of Claude Code, which you can connect and disconnect in the settings; SmoothX never
signs in anywhere for them. The pictures of people in notifications come from the list of notifications Windows keeps, which
is only read while the home panel, the pill or login codes need it.

## Limits from anywhere

*Settings → AI dashboard → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

SmoothX is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
