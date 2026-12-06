<div align="center">
  <img src="docs/assets/logo_full.png" width="280" alt="Evergreen Neo" />
  <p><strong>Chromeless, Spotlight-first Windows desktop browser evolved from <a href="https://github.com/ParthAeron/evergreen-browser">Evergreen Browser</a>.</strong><br>
  Dedicated 26px top gesture navigation bar, top-aligned obsidian Spotlight command center, themed right-click context menu, Spotlight-matched sidebar, and sleek arrowless overlay scrollbars.</p>

  <p>
    <a href="dist/EvergreenNeoSetup.exe"><img src="https://img.shields.io/badge/Download_Setup-EvergreenNeoSetup.exe-a3e635?style=for-the-badge&logo=windows&logoColor=08080a" alt="Download Evergreen Neo Setup" /></a>
  </p>

  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011%20x64-22c55e.svg" alt="Windows Platform" />
    <img src="https://img.shields.io/badge/binary%20size-1.48%20MB-blue.svg" alt="Binary Size" />
    <img src="https://img.shields.io/badge/shell%20RAM-3.84%20MB-blue.svg" alt="Host RAM" />
    <img src="https://img.shields.io/badge/telemetry-zero-success.svg" alt="Zero Telemetry" />
  </p>
</div>

---

## Table of Contents

- [What Evergreen Neo Adds](#what-evergreen-neo-adds)
- [UI & UX Showcase](#ui--ux-showcase)
- [Architecture & Window Layout](#architecture--window-layout)
- [Performance Benchmarks](#performance-benchmarks)
- [Installation & Quickstart](#installation--quickstart)
- [Building & Verifying](#building--verifying)
- [Upstream Documentation & Attribution](#upstream-documentation--attribution)
- [License](#license)

---

## What Evergreen Neo Adds

**Evergreen Neo** builds directly on the ultra-lightweight Rust + **Microsoft Edge WebView2 Evergreen Runtime** core from **[ParthAeron/evergreen-browser](https://github.com/ParthAeron/evergreen-browser)**, replacing traditional browser toolbars with a chromeless obsidian interface:

- **Dedicated `26px` Top Navigation Gesture Bar**: A crisp, opaque `#08080a` strip reserves the top `26px` above webpage content so the centered gesture pill never collides with site headers or suffers DirectComposition bleed on bright pages. Hovering (`160ms` confirm dwell) or clicking opens the Spotlight command center.
- **Top-Aligned Spotlight Command Bar (`Ctrl+K`, `Ctrl+Tab`, `Ctrl+L`, `Alt+Space`)**:
  - `"Search anything..."` omnibox with a clickable send button, subtle light-grey focus borders, left green active indicator on subtle neutral highlight, `N tabs` count on the left, and active search engine badge on the right.
  - Instant live tab search, `ArrowUp`/`ArrowDown` & `Ctrl+Tab` navigation, audio/sleeping/crashed status badges, and right-click tab actions (`Open in New Window`, `Duplicate`, `Reload`, `Close Tab`).
- **Themed Obsidian Right-Click Context Menu**: Intercepts `ICoreWebView2_11::ContextMenuRequested` across all webpages and internal views to replace the stock Edge menu with a matte obsidian menu supporting **Open Link in New Tab**, **Open Link in New Window**, **Copy Link Address**, image/media actions, text selection search & clipboard actions, navigation, Find in Page, Settings, and DevTools.
- **Spotlight-Matched Sidebar Drawer & Pristine Start Page**: Unified dark obsidian surface palette (`#070709`–`#141418`), arrowless visible black overlay scrollbars across every site, and stacked Neo typography.
- **Isolated Neo Profile & Fluent Dark Setup (`EvergreenNeoSetup.exe`)**:
  - Stores profile state in `%APPDATA%\evergreen-neo` (zero lock collision if classic Evergreen Browser is installed or running).
  - Neo-branded 4-step setup wizard and uninstaller targeting `%LOCALAPPDATA%\Programs\EvergreenNeo`.

---

## UI & UX Showcase

### Start Page (`evergreen://newtab`)
Minimalist dark start page featuring the stacked Evergreen Neo mark and a clean centered search bar with a clickable send action:
![Evergreen Neo Start Page](docs/assets/screenshot_home.png)

### Dedicated Top Navigation Gesture Bar
Opaque `26px` strip cleanly separated from bright web pages; hover dwell (`160ms`) or click summons Spotlight:
![Evergreen Neo Top Gesture Bar](docs/assets/screenshot_top_gesture.png)

### Top-Aligned Spotlight Command Bar & Vertical Tab Switcher
Obsidian command overlay over a full-window dark scrim (`Ctrl+K`, `Ctrl+Tab`, `Ctrl+L`, `Alt+Space`):
![Evergreen Neo Spotlight Command Bar](docs/assets/screenshot_spotlight.png)

### Obsidian Right-Click Context Menu
Custom-themed right-click menu with **Open Link in New Tab**, **Open Link in New Window**, copy/edit actions, navigation, and DevTools:
![Evergreen Neo Right-Click Context Menu](docs/assets/screenshot_context_menu.png)

### Spotlight-Matched Sidebar Menu & Settings
Unified sidebar actions drawer and privacy/engine settings with persistent site whitelisting:
<p align="center">
  <img src="docs/assets/screenshot_sidebar.png" width="28%" alt="Evergreen Neo Sidebar Menu" />
  &nbsp;&nbsp;
  <img src="docs/assets/screenshot_settings.png" width="68%" alt="Evergreen Neo Settings" />
</p>

### Strict TLS Interstitial & Fluent Setup Wizard
Untrusted certificate warnings and the Neo-branded setup/uninstaller wizard (`EvergreenNeoSetup.exe`):
<p align="center">
  <img src="docs/assets/screenshot_interstitial.png" width="54%" alt="Evergreen Neo Strict TLS Interstitial" />
  &nbsp;&nbsp;
  <img src="docs/assets/screenshot_installer.png" width="42%" alt="Evergreen Neo Setup Wizard" />
</p>

---

## Architecture & Window Layout

Each tab renders inside an independent Win32 child `HWND` beneath the dedicated `26px` top gesture strip while browser overlays float cleanly above on demand:

```mermaid
graph TD
    TopWin["Top-Level Native Window Frame (winit HWND, e.g. 1280x800)"]

    TopWin --> TriggerHWND["Top Navigation Gesture Strip HWND<br>Bounds: (0, 0, WindowWidth, 26)<br>Opaque #08080a · Hover dwell 160ms / Click -> Spotlight"]
    TopWin --> ActiveTabHWND["Active Tab Content HWND<br>Bounds: (0, 26, ContentWidth, WindowHeight - 26)<br>DirectComposition GPU pipeline + Obsidian ContextMenuRequested"]
    TopWin -.->|Ctrl+K / Ctrl+Tab / Gesture| OverlayHWND["Spotlight & Context Menu Overlay HWND<br>Bounds: (0, 0, WindowWidth, WindowHeight)"]
    TopWin --> InactiveTab1["Inactive Tab HWNDs<br>ShowWindow(SW_HIDE) · TrySuspendAsync() after 5m"]
    TopWin -.->|Menu / Security / Downloads| SidebarHWND["Sidebar Drawer HWND<br>Bounds: (WindowWidth - 320, 26, 320, WindowHeight - 26)"]

    style TopWin fill:#08080a,stroke:#a3e635,stroke-width:2px,color:#f4f4f6
    style TriggerHWND fill:#0b0b0e,stroke:#a3e635,stroke-width:1.5px,color:#f4f4f6
    style ActiveTabHWND fill:#141418,stroke:#3f3f46,color:#f4f4f6
    style OverlayHWND fill:#0e0e12,stroke:#a3e635,stroke-width:2px,color:#f4f4f6
    style InactiveTab1 fill:#08080a,stroke:#27272a,color:#a1a1aa
    style SidebarHWND fill:#0e0e12,stroke:#71717a,color:#f4f4f6
```

---

## Performance Benchmarks

Because Evergreen Neo shares the Rust + WebView2 core from Evergreen Browser, it retains the tiny binary/RAM footprint while running WebView2's OS-updated Chromium engine. Release binaries in this repo measure **1.48 MB** standalone and **2.28 MB** for the self-contained installer (`x86_64-pc-windows-msvc`, LTO enabled); runtime memory and latency metrics below reflect the Windows 11 x64 engine baseline documented in upstream [Evergreen Browser benchmarks](https://github.com/ParthAeron/evergreen-browser/blob/master/docs/benchmarks.md):

| Metric / Dimension | Evergreen Neo | Google Chrome (v128) | Microsoft Edge (v128) | Brave Browser (v1.69) | Mozilla Firefox (v130) | Arc Browser (Windows) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **Setup Package Size** | **2.28 MB** | ~110 MB | ~140 MB | ~115 MB | ~65 MB | ~180 MB |
| **Standalone Binary Footprint** | **1.48 MB** | ~520 MB | ~680 MB | ~560 MB | ~410 MB | ~740 MB |
| **Engine Delivery Model** | **OS-Shared WebView2** | Bundled Blink/V8 | Bundled Blink/V8 | Bundled Blink/V8 | Bundled Gecko/SM | Bundled Blink/V8 |
| **Host Shell Private RAM (Baseline)** | **3.84 MB** | ~145 MB | ~160 MB | ~135 MB | ~110 MB | ~210 MB |
| **Tab Switching Latency** | **0.199 ms** (HWND Z-order) | ~18–35 ms | ~15–30 ms | ~18–35 ms | ~20–40 ms | ~30–60 ms |
| **Cold Start to First Paint** | **694 ms** | ~950 ms | ~880 ms | ~1,020 ms | ~1,150 ms | ~1,650 ms |
| **Suspended Tab Footprint** | **~2–5 MB** (`TrySuspendAsync`) | ~15–25 MB | ~8–15 MB | ~18–30 MB | ~20–35 MB | ~25–40 MB |
| **Background Telemetry Workers** | **0** | Google Update, Metrics | Edge Update, Bing | Brave Ledger, Rewards | Mozilla Telemetry | Arc Sync, Telemetry |
| **Default Session Ephemerality** | **RAM-only (0 residue)** | Persistent DB | Persistent DB | Persistent DB | Persistent DB | Persistent DB |

---

## Installation & Quickstart

### Pre-Built Installer (Recommended)
Download and run **[`EvergreenNeoSetup.exe`](dist/EvergreenNeoSetup.exe)** (`2.28 MB`):
- Installs cleanly per-user to `%LOCALAPPDATA%\Programs\EvergreenNeo\` (no Admin/UAC prompt).
- Stores profile and cache under `%APPDATA%\evergreen-neo\`.
- Registers cleanly in **Settings > Apps > Installed apps** with matching Neo uninstaller support (`uninstall.exe --uninstall`).

> [!NOTE]
> **Windows SmartScreen Notice**: Unsigned open-source binaries may trigger a *"Windows protected your PC"* SmartScreen prompt. Click **More info** and **Run anyway** (or check **Unblock** in file **Properties**).

### Portable Mode & Shortcuts
- **Portable Mode**: Place `portable.ini` or a `data/` directory beside `evergreen-browser.exe` (or pass `--portable`) for zero writes to `%APPDATA%`.
- **Shortcuts**:
  - `Ctrl+K` / `Ctrl+Tab` / `Ctrl+L` / `Alt+Space`: Open or cycle Spotlight command & tab switcher
  - `Ctrl+T` / `Ctrl+W` / `Ctrl+Shift+T`: New tab / Close tab / Reopen closed tab
  - `Ctrl+N`: New window
  - `Ctrl+F` / `Ctrl+J` / `Ctrl+R` / `F12`: Find in page / Downloads / Reload / DevTools
  - `mods/theme.css`: Place custom CSS overrides in a `mods/` folder adjacent to the binary or data directory.

---

## Building & Verifying

### Docker Cross-Build & Test Pipeline (Linux Host / Windows Container)
```powershell
# Format, clippy, core unit & security tests (x86_64-pc-windows-msvc cross-check)
docker compose run --rm rust-test

# Playwright visual UI & E2E verification suite
docker compose run --rm ui-test

# Release Windows binaries (.artifacts/bin/evergreen-browser.exe + dist/EvergreenNeoSetup.exe)
docker compose run --rm build-win
```

### Native Windows MSVC Toolchain
```powershell
cargo test --workspace
cargo clippy --workspace -- -D warnings
powershell -ExecutionPolicy Bypass -File .\scripts\build-installer.ps1
```

---

## Upstream Documentation & Attribution

**Evergreen Neo** is a chromeless UI/UX evolution forked from **[Evergreen Browser (`ParthAeron/evergreen-browser`)](https://github.com/ParthAeron/evergreen-browser)** by **ParthAeron** and contributors.

To avoid maintaining duplicate engine documentation, in-depth technical references live in the upstream repository:
- **[Architecture Specification](https://github.com/ParthAeron/evergreen-browser/blob/master/docs/architecture.md)** — process topology, HWND composition, tab sleep lifecycle, and security boundaries.
- **[Performance Benchmarks](https://github.com/ParthAeron/evergreen-browser/blob/master/docs/benchmarks.md)** — full per-process memory breakdowns and measurement methodology.
- **[Plugin Development Guide](https://github.com/ParthAeron/evergreen-browser/blob/master/docs/plugins.md)** — `BrowserPlugin` trait, custom sidebar panels, and content scripts.
- **[Developer Walkthrough](https://github.com/ParthAeron/evergreen-browser/blob/master/docs/walkthrough.md)** — portable packaging and shell extension basics.

---

## License

Dual-licensed under either:
- **MIT License** ([LICENSE](LICENSE))
- **Apache License, Version 2.0**

*Web rendering is provided by Microsoft Edge WebView2. Microsoft and WebView2 are trademarks of the Microsoft group of companies.*
