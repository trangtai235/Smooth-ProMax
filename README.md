<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Smooth Pro Max</h1>
<p align="center">A customizable desktop shell for Windows 11 and Windows 10 (preview).</p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Smooth Pro Max takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **Smooth Pro Max 1.1.0** fixes overlapping dates in Home at high display scaling and centres alerts on compact Taskbars. The x64 MSI supports Windows 11 and Windows 10 version 1909 (build 18363) or newer in preview. Based on [Smooth Pro 1.2.2](https://github.com/100dayvibecoding/smooth-pro/releases/tag/v1.2.2) and [Smooth 0.7.1](https://github.com/fursonek/smooth/releases/tag/v0.7.1).
> [Download the latest x64 MSI](https://github.com/trangtai235/Smooth-ProMax/releases/latest) · [Release notes](CHANGELOG.md)

## Smooth Pro Max (English first)

Smooth Pro Max is a modification maintained by **trangtai235**, based on [Smooth Pro by 100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro) and [Smooth by fursonek](https://github.com/fursonek/smooth). It keeps the original project’s native Windows shell approach and extends it with additional Taskbar layout, Home, appearance, widget, tray, browser-profile, folder, preset, context-rule and MSI installation controls, with independent installer GUIDs and update signing keys.

**Author and maintainer:** trangtai235 (`trangtai.sys@gmail.com`)
**Repository:** [github.com/trangtai235/Smooth-ProMax](https://github.com/trangtai235/Smooth-ProMax)
**Upstream sources:** [github.com/100dayvibecoding/smooth-pro](https://github.com/100dayvibecoding/smooth-pro) · [github.com/fursonek/smooth](https://github.com/fursonek/smooth)
**Modified project:** Smooth Pro Max, released under the applicable terms of the upstream GPL-3.0 project.

### Tiếng Việt

**Smooth Pro Max 1.1.0** sửa lỗi chồng ngày trong lịch Home khi tăng tỉ lệ hiển thị, thêm mũi tên chuyển trang cho danh sách dài và căn giữa thông báo trên Taskbar nhỏ. Windows 11 và **Windows 10 x64 từ phiên bản 1909 (build 18363, hỗ trợ thử nghiệm)** dùng chung bộ cài MSI. Bạn có thể dùng `winver` để xem build và chạy `smooth.exe --try` để trải nghiệm bên cạnh Taskbar gốc. Dựa trên [Smooth Pro 1.2.2](https://github.com/100dayvibecoding/smooth-pro/releases/tag/v1.2.2) và [Smooth 0.7.1](https://github.com/fursonek/smooth/releases/tag/v0.7.1). [Tải MSI x64 mới nhất](https://github.com/trangtai235/Smooth-ProMax/releases/latest) · [Ghi chú cập nhật](CHANGELOG.md)

Smooth Pro Max là bản tùy biến do **trangtai235** duy trì, dựa trên [Smooth Pro của 100dayvibecoding](https://github.com/100dayvibecoding/smooth-pro) và [Smooth của fursonek](https://github.com/fursonek/smooth). Dự án giữ hướng tiếp cận native Windows của bản gốc và dùng tên ứng dụng, MSI GUID, thư mục dữ liệu và khóa ký cập nhật riêng biệt.

**Tác giả và maintainer:** trangtai235 (`trangtai.sys@gmail.com`)
**Kho mã nguồn:** [github.com/trangtai235/Smooth-ProMax](https://github.com/trangtai235/Smooth-ProMax)
**Nguồn upstream:** [github.com/100dayvibecoding/smooth-pro](https://github.com/100dayvibecoding/smooth-pro) · [github.com/fursonek/smooth](https://github.com/fursonek/smooth)
**Tên dự án hiện tại:** Smooth Pro Max.
## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, GPU, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, with the system tray on the right. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

Enable *Settings → Widgets → GPU* to show load, graphics memory or temperature on the bar or in Resources.
Choose a graphics card or follow the busiest one. If the driver has no temperature reading, the bar shows load.

To keep maximised windows clear of Smooth Pro Max, enable *General → Replace the taskbar*, set
*Taskbar → Hide by itself* to *Never* and turn on *Keep space for the bar*.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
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

Turn off *Settings → Notifications → Home popups* to keep Home steady when changing volume, receiving
notifications or login codes, or taking screenshots. You can still open Home and adjust the volume.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.
Select a link to show its QR code or a picture to extract text using Windows OCR. Set the history size and automatic expiry of unpinned items in *Settings → Privacy*.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter or press a number to jump. Hover over a window and click **×**
to close it, or press <kbd>Delete</kbd> to close the selected window.

**AI plan limits** show remaining or used percentages and reset times for Codex, Claude Code, Antigravity,
[T3 Code](https://github.com/pingdotgg/t3code) and [custom sources](#limits-from-anywhere). Click the AI tile or the AI
card in Resources to see each limit. In *Settings → AI limits*, preview Bars, Rings, Tiles and Compact. Choose Rings,
Logos, Logo + % or Name + % for the Taskbar independently. Circular or square avatars and seven OpenAI colours carry
through to the Taskbar, Resources and the panel.

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker and night light. Click the network, volume or battery icon to open it. Right-click an icon for its
own menu. Scroll over the status area to change the volume or middle-click the speaker to toggle mute.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There are dark and light themes, English, Polish and Vietnamese, keyboard control everywhere, names
and values for screen readers, and no movement when Windows is told to show no animations.

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus background apps. Use arrows to choose an icon, <kbd>Enter</kbd> to activate it, <kbd>Shift</kbd>+<kbd>F10</kbd> for its menu and <kbd>Esc</kbd> to close |
| <kbd>Win</kbd>+<kbd>N</kbd> | calendar, agenda and notifications |
| <kbd>Win</kbd>+<kbd>X</kbd> | Windows tools and power options, also available by right-clicking Start |
| <kbd>Win</kbd>+<kbd>Space</kbd> | switch keyboard layouts in Windows |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Taskbar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

**Arrange the taskbar.** Right-click CPU or Disk and choose *Taskbar layout*, or search for `taskbar` in Start.
Align the row to the left, centre or right.
*Whole row* centres everything together. *Start + apps* centres the app buttons when space permits.
If one side runs out of room, use *Balance sides* to move the app group between tiles while keeping the other tiles in order.
Choose *Right edge* to keep the system tray and clock on the right.

Drag a tile on the bar, or use *Move left* and *Move right* in its menu. In *Settings → Taskbar*, drag a row, select
a row and then its destination, or use the arrows. Press <kbd>Esc</kbd> to cancel. The same page lets you lock dragging
on the bar, adjust spacing, switch to compact readings and bring back hidden widgets.

To use Vietnamese, select *Settings → General → Language → Tiếng Việt*.

Turn on *Settings → Taskbar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Taskbar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

**System tray.** Click the arrow to see hidden icons. Drag icons between this panel and the bar to pin or unpin them.
Drag within either area to change their order. On narrow monitors extra pins move into the panel until there is room again.
*Settings → System tray* controls the position, grid size, status buttons, privacy indicators and clock.
The language indicator follows the focused window. Select it to pick a keyboard layout. During initial setup Smooth
pins a running EVKey or UniKey switch if the tray has no pins yet.

Click the clock or bell to see the month, agenda and notifications. The moon button quiets Smooth alerts.
Right-click the clock for the Windows notification centre. Select the far right corner to show or restore the desktop.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

Run `winver` to check your build. The `Smooth-Pro-Max-<version>-x64.msi` installer supports Windows 11 x64 and, from Smooth Pro Max 1.1.0, Windows 10 x64 build 18363 or newer in preview. It installs for the current user in
`%LOCALAPPDATA%\Programs\Smooth Pro Max`. Open **Smooth Pro Max** from Start. The package is unsigned and Windows may show
a warning on first use.

Enable *Settings → General → Start with Windows* to launch Smooth Pro Max when you sign in.

To build the installer locally, use [Rust](https://rustup.rs) with the x64 MSVC toolchain, the Visual Studio C++ build
tools and the .NET 10 SDK. In PowerShell at the repository root run

```powershell
.\build-msi.ps1
```

The script restores the WiX SDK, builds the release binary, checks its version and writes the MSI to `out\`.
To try the installed program beside the Windows taskbar, run the following in PowerShell.

```powershell
& "$env:LOCALAPPDATA\Programs\Smooth Pro Max\smooth.exe" --try
```

On Windows 10, try this before starting Smooth Pro Max normally. The Taskbar uses Segoe UI and Segoe MDL2 Assets when newer fonts are missing. If Windows cannot enable Live glass on a display, Smooth Pro Max uses Wallpaper on that display. With Windows transparency turned off, it uses Solid unless you enable the wallpaper fallback in Appearance.

Under *Settings → Updates*, choose **Check now** and **See what is new**. **Update now** downloads the MSI, checks its size,
SHA-256 and detached signature and installs it. Closing the panel while it downloads defers installation. With optional background
downloads enabled, choose **Install now** when ready. Smooth Pro Max saves a settings backup in `backups\config-before-update.toml`,
restores the Windows taskbar, and reopens after Windows Installer finishes. Restart Windows if the installer requests it.

For a manual upgrade, quit Smooth Pro Max and run the newer MSI. The updater uses the accompanying `.msi.sig` file automatically.
Use *Settings → Apps → Installed apps → Smooth Pro Max* to remove it. Settings, to-dos and events live in
`%LOCALAPPDATA%\Smooth Pro Max` and survive upgrades and removal.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 3.6 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. Smooth Pro Max checks GitHub for stable releases after startup and every six hours by default.
Turn off automatic checks under *Settings → Updates*. GitHub receives your network address and the app name and version.
Other network features depend on what you enable.

| | |
|---|---|
| New versions | A public request for the latest release and, when downloading, its assets on [GitHub](https://github.com/trangtai235/Smooth-ProMax/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the HTTPS calendar addresses you add. Local `.ics` files are read on the PC |
| AI plan limits | the `https://` addresses you add, plus Google quota checks through `agy` if you enable Antigravity |

Login codes are found in local notifications. Clipboard history can be switched off and skips items marked private by password managers.
Smooth Pro Max uses Windows DPAPI for the current Windows account to encrypt the history list and new clipboard pictures on disk.
Existing history is migrated automatically. Older PNGs stay readable. Opening, editing, revealing or dragging a picture as a file
leaves a regular PNG on disk so other apps can keep using it.

Smooth Pro Max reads T3 Code and Codex limits from local files. After you connect Claude Code, it reads the status line
and checks for a recent local `/usage` report for the signed-in account. For optional Antigravity checks, the CLI
handles sign-in and Smooth Pro Max keeps the latest quota reading in memory.
The pictures of people in notifications come from the list of notifications Windows keeps.

## Limits from anywhere

For **Claude Code**, choose *Settings → AI limits → Claude Code → Connect*. The status line can supply the five-hour
and seven-day limits after your first response. To check sooner, run `/usage` inside Claude Code in a terminal, then
choose *Refresh* in Smooth Pro. This rereads local data. Claude Code needs to report percentages for your plan.
If Smooth Pro Max moved, choose *Reconnect* to update the command. An existing custom status line still receives its
original input. [Claude Code status line](https://code.claude.com/docs/en/statusline)

For **Antigravity**, sign in to the Antigravity CLI (`agy` 1.4.8 or later) and enable *Settings → AI limits → Antigravity*.
This starts off disabled. The panel shows each window with a percentage or both a remaining count and a total in the
[CLI usage report](https://antigravity.google/docs/cli/commands/usage/). When several groups are available, choose
*Automatic*, *Gemini* or *Claude & GPT* under *Antigravity on Taskbar*. Automatic shows the tightest limit for the
selected period. Use the refresh button for an immediate check. You can also add a UTF-8 JSON usage report as a file
under *Other sources*.

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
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
OpenAI, Claude and Antigravity icons by [LobeHub](https://github.com/lobehub/lobe-icons), used under the
[MIT licence](crates/shell/res/LobeIcons.LICENSE.txt).

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
