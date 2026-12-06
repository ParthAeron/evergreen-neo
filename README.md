<div align="center">
  <img src="docs/assets/logo_full.png" width="280" alt="Evergreen Neo" />
  <p><strong>A calm, chromeless, Spotlight-first UI/UX evolution of the <a href="https://github.com/ParthAeron/evergreen-browser">Evergreen Browser repo</a>.</strong><br>
  Top gesture navigation dock, instant Spotlight command &amp; tab palette, obsidian right-click menus, and distraction-free browsing.</p>

  <p>
    <a href="dist/EvergreenNeoSetup.exe"><img src="https://img.shields.io/badge/Download_Setup-EvergreenNeoSetup.exe-a3e635?style=for-the-badge&logo=windows&logoColor=08080a" alt="Download Evergreen Neo Setup" /></a>
  </p>

  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011%20x64-22c55e.svg" alt="Windows Platform" />
    <img src="https://img.shields.io/badge/installer-2.37%20MB-a3e635.svg" alt="Installer Size" />
    <img src="https://img.shields.io/badge/telemetry-zero-success.svg" alt="Zero Telemetry" />
  </p>
</div>

---

## A New Way to Browse

Traditional browsers surround every webpage with permanent tab strips, bookmarks toolbars, extension icons, and bright system menus. **Evergreen Neo** rethinks the desktop browsing experience as a **pure UI/UX upgrade** built on the ultra-lightweight foundation of the **[Evergreen Browser repo](https://github.com/ParthAeron/evergreen-browser)**.

Web content owns the viewport, while navigation, tab switching, actions, and menus appear only when summoned — finished in a cohesive dark obsidian and subtle green visual language.

---

## What Changed in Neo

### 1. Dedicated Top Navigation Dock
Instead of a cluttered top toolbar or awkward edge hotspots that clash with websites, Evergreen Neo introduces a slim, dedicated **navigation dock** along the top edge:
- **Clean Separation**: Reserves a quiet obsidian strip above the page so the gesture pill never overlaps site headers, sticky navbars, or bright white pages.
- **Snap-Confirmed Hover & Click**: Resting your cursor gently on the pill highlights it and opens the Spotlight command center after a brief confirmation dwell — or click it anytime for immediate access.

![Evergreen Neo Top Navigation Dock](docs/assets/screenshot_top_gesture.png)

### 2. Top-Aligned Spotlight Command Center (`Ctrl+K` / `Ctrl+Tab`)
Everything you used to hunt for across toolbars now lives inside one fluid, top-aligned command overlay:
- **Keyboard-First, Zero Forced Focus**: Opening Spotlight never hijacks your cursor into selecting/highlighting the URL in the search bar. You can immediately flip between tabs with `ArrowUp`, `ArrowDown`, or `Ctrl+Tab` and press `Enter` to switch, or click the `"Search anything..."` bar with its clickable Send button whenever you want to search or navigate.
- **Live Tab Search & Subtle Indicators**: Open tabs display crisp favicons, muted domain names, optional status tags (`Audio`, `Sleeping`), a clean left green accent bar on the active selection, a live tab counter on the left footer, and your active search engine on the right.

![Evergreen Neo Spotlight Command Bar](docs/assets/screenshot_spotlight.png)

### 3. Obsidian Right-Click Context Menu
Evergreen Neo replaces the stock browser right-click menu with a bespoke dark floating menu tuned to match Spotlight:
- **Links**: **Open Link in New Tab**, **Open Link in New Window**, and **Copy Link Address**.
- **Images & Media**: **Open in New Tab**, **Save As**, and **Copy Address**.
- **Text & Inputs**: **Cut**, **Copy**, **Paste**, **Select All**, and quick web search for selected text.
- **Page & Tab Actions**: **Back**, **Forward**, **Reload**, **New Tab**, **New Window**, **Find in Page**, **Settings**, and **Inspect Element** — plus right-clicking any tab inside Spotlight lets you switch, move it to a new window, duplicate, reload, or close it.

![Evergreen Neo Obsidian Context Menu](docs/assets/screenshot_context_menu.png)

### 4. Pristine Start Page, Matching Sidebar & Refined Micro-Interactions
Every surface follows the same matte obsidian aesthetic:
- **Start Page (`evergreen://newtab`)**: Centered stacked *evergreen Neo* wordmark paired with a calm `"Search anything..."` bar and clickable Send arrow.
- **Spotlight-Matched Sidebar**: Slide-over drawer for browser actions, live zoom controls, TLS site security inspection, and downloads tracking.
- **Arrowless Dark Overlay Scrollbars & Green Highlights**: Custom arrowless black scrollbar thumbs on transparent tracks across every website, paired with soft Evergreen green default text selection highlights instead of harsh system blue.

![Evergreen Neo Start Page](docs/assets/screenshot_home.png)

<p align="center">
  <img src="docs/assets/screenshot_sidebar.png" width="28%" alt="Evergreen Neo Sidebar Menu" />
  &nbsp;&nbsp;
  <img src="docs/assets/screenshot_settings.png" width="68%" alt="Evergreen Neo Settings" />
</p>

### 5. Branded Setup & Security Polish
Evergreen Neo ships with a matching dark-mode setup & uninstaller wizard (`EvergreenNeoSetup.exe`), dedicated Neo profile isolation (`%APPDATA%\evergreen-neo`) so it runs smoothly alongside classic installations, and Neo-styled strict certificate warning screens.

<p align="center">
  <img src="docs/assets/screenshot_interstitial.png" width="54%" alt="Evergreen Neo Strict TLS Warning" />
  &nbsp;&nbsp;
  <img src="docs/assets/screenshot_installer.png" width="42%" alt="Evergreen Neo Setup Wizard" />
</p>

---

## Quickstart & Shortcuts

### Install
Download and run **[`EvergreenNeoSetup.exe`](dist/EvergreenNeoSetup.exe)** (`2.37 MB`). It installs per-user cleanly with zero Admin/UAC prompts and includes desktop/Start Menu Neo shortcuts plus Windows Settings uninstallation.

> [!NOTE]
> Unsigned open-source Windows binaries may trigger a *"Windows protected your PC"* SmartScreen prompt. Click **More info** and **Run anyway** (or check **Unblock** in file **Properties**).

### Essential Shortcuts
| Shortcut | Action |
| :--- | :--- |
| `Ctrl+K` / `Ctrl+Tab` / `Alt+Space` | Open Spotlight & switch tabs |
| `Ctrl+T` / `Ctrl+Shift+T` | New tab / Reopen closed tab |
| `Ctrl+N` / `Ctrl+W` | New window / Close current tab |
| `Ctrl+F` / `Ctrl+J` / `Ctrl+R` | Find in page / Downloads / Reload |
| `Alt+Left` / `Alt+Right` / `F12` | Back / Forward / Inspect (DevTools) |

---

## Lightweight Core & Benchmarks

Because Evergreen Neo is a streamlined UI/UX layer over the OS WebView2 engine architecture from the **[Evergreen Browser repo](https://github.com/ParthAeron/evergreen-browser)**, it retains a fraction of the footprint of bundled Chromium browsers:

| Dimension | Evergreen Neo | Typical Bundled Browsers |
| :--- | :---: | :---: |
| **Installer / Binary Size** | **2.37 MB** setup / **1.53 MB** exe | ~65–180 MB setup / ~410–740 MB disk |
| **Host Shell RAM** | **~3.84 MB** (upstream core baseline) | ~95–210 MB shell overhead |
| **Tab Switch Latency** | **~0.2 ms** native window switching | ~15–60 ms compositor sync |
| **Privacy & Telemetry** | **Ephemeral RAM-only default · 0 telemetry** | Persistent disk tracking & background daemons |

For in-depth engine architecture, complete multi-browser benchmark tables, per-process memory breakdowns, plugin API documentation, and build walkthroughs, see the **[Evergreen Browser repo](https://github.com/ParthAeron/evergreen-browser)**.

---

## License

Dual-licensed under **MIT** ([LICENSE](LICENSE)) or **Apache-2.0**.

*Web rendering is provided by Microsoft Edge WebView2. Microsoft and WebView2 are trademarks of the Microsoft group of companies.*
