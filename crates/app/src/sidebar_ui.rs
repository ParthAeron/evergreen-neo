//! Sidebar / Side-Panel UI for Evergreen Neo
//! Spotlight-matched obsidian panel for:
//! 1) Neo Browser Menu (New Tab, New Window, DevTools, Settings)
//! 2) Site Information & Certificate Inspector (HTTPS status, encryption, ephemeral storage)

use std::sync::LazyLock;

pub const LOGO_BASE64: &str = include_str!("../ui/logo.b64");

pub const SIDEBAR_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Evergreen Neo Panel</title>
  <link rel="icon" type="image/png" href="data:image/png;base64,{{LOGO_BASE64}}">
  <style>
    :root {
      color-scheme: dark;
      --bg-panel: #0a0a0c;
      --bg-card: #101014;
      --bg-row-hover: #18181c;
      --border-subtle: rgba(255, 255, 255, 0.075);
      --border-focus: rgba(255, 255, 255, 0.20);
      --text-main: #f4f4f6;
      --text-muted: #84848e;
      --accent-green: #a3e635;
      --accent-amber: #f59e0b;
      --danger-color: #ef4444;
      --font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif;
    }

    * {
      box-sizing: border-box;
      margin: 0;
      padding: 0;
      user-select: none;
    }

    ::selection {
      background: rgba(163, 230, 53, 0.34);
      color: var(--text-main);
    }

    body {
      background-color: var(--bg-panel);
      color: var(--text-main);
      font-family: var(--font-family);
      font-size: 13px;
      height: 100vh;
      display: flex;
      flex-direction: column;
      border-left: 1px solid var(--border-subtle);
      overflow-y: auto;
      animation: panelSlideIn 150ms cubic-bezier(0.16, 1, 0.3, 1);
    }

    @keyframes panelSlideIn {
      from {
        opacity: 0;
        transform: translateX(12px);
      }
      to {
        opacity: 1;
        transform: translateX(0);
      }
    }

    body::-webkit-scrollbar,
    #sidebarDownloadsList::-webkit-scrollbar {
      width: 9px;
      background: transparent;
    }
    body::-webkit-scrollbar-button,
    #sidebarDownloadsList::-webkit-scrollbar-button {
      display: none;
      width: 0;
      height: 0;
    }
    body::-webkit-scrollbar-track,
    #sidebarDownloadsList::-webkit-scrollbar-track {
      background: transparent;
    }
    body::-webkit-scrollbar-thumb,
    #sidebarDownloadsList::-webkit-scrollbar-thumb {
      background: rgba(12, 12, 15, 0.9);
      border-radius: 999px;
      border: 2px solid transparent;
      background-clip: padding-box;
      box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16);
    }
    body::-webkit-scrollbar-thumb:hover,
    #sidebarDownloadsList::-webkit-scrollbar-thumb:hover {
      background: rgba(6, 6, 8, 0.96);
      background-clip: padding-box;
      box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.28);
    }

    svg {
      stroke: currentColor;
      stroke-width: 1.75;
      stroke-linecap: round;
      stroke-linejoin: round;
      fill: none;
      flex-shrink: 0;
    }

    /* Panel Header */
    .panel-header {
      height: 50px;
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: 0 14px;
      border-bottom: 1px solid var(--border-subtle);
      background: rgba(10, 10, 12, 0.96);
      position: sticky;
      top: 0;
      z-index: 10;
    }

    .header-title-group {
      display: flex;
      align-items: center;
      gap: 9px;
    }

    .header-icon {
      width: 16px;
      height: 16px;
      color: var(--accent-green);
    }

    .header-title {
      font-size: 13.5px;
      font-weight: 600;
      letter-spacing: -0.01em;
    }

    .btn-close {
      width: 28px;
      height: 28px;
      display: flex;
      align-items: center;
      justify-content: center;
      background: transparent;
      border: 1px solid transparent;
      color: var(--text-muted);
      border-radius: 8px;
      cursor: pointer;
      transition: background 100ms ease, color 100ms ease, transform 90ms ease;
    }

    .btn-close:hover {
      background: var(--bg-row-hover);
      color: var(--text-main);
    }

    .btn-close:active {
      transform: scale(0.92);
    }

    .btn-close svg {
      width: 15px;
      height: 15px;
    }

    /* Segmented Mode Switcher matching Spotlight */
    .mode-nav {
      display: flex;
      margin: 12px 14px 0;
      padding: 3px;
      gap: 3px;
      background: rgba(255, 255, 255, 0.035);
      border: 1px solid var(--border-subtle);
      border-radius: 10px;
    }

    .mode-tab {
      flex: 1;
      padding: 6px 8px;
      font-size: 11.5px;
      font-weight: 500;
      color: var(--text-muted);
      background: transparent;
      border: 1px solid transparent;
      border-radius: 7px;
      cursor: pointer;
      position: relative;
      transition:
        color 110ms ease,
        background 110ms ease,
        border-color 110ms ease;
    }

    .mode-tab.active {
      color: var(--text-main);
      background: var(--bg-row-hover);
      border-color: rgba(255, 255, 255, 0.10);
    }

    .mode-tab:hover:not(.active) {
      color: var(--text-main);
      background: rgba(255, 255, 255, 0.04);
    }

    /* Content Area */
    .panel-content {
      padding: 12px 14px 16px;
      display: flex;
      flex-direction: column;
      gap: 12px;
      flex: 1;
    }

    .view-section {
      display: none;
      flex-direction: column;
      gap: 12px;
    }

    .view-section.active {
      display: flex;
      animation: viewIn 120ms cubic-bezier(0.16, 1, 0.3, 1);
    }

    @keyframes viewIn {
      from {
        opacity: 0;
        transform: translateY(4px);
      }
      to {
        opacity: 1;
        transform: translateY(0);
      }
    }

    /* Spotlight-style Card Containers */
    .card {
      background: var(--bg-card);
      border: 1px solid var(--border-subtle);
      border-radius: 12px;
      padding: 12px;
      display: flex;
      flex-direction: column;
      gap: 8px;
    }

    .card.action-list {
      padding: 6px;
      gap: 2px;
    }

    .card-title {
      font-size: 11px;
      text-transform: uppercase;
      letter-spacing: 0.05em;
      color: var(--text-muted);
      font-weight: 600;
    }

    /* Spotlight-style Action Rows */
    .action-item {
      display: flex;
      align-items: center;
      gap: 10px;
      padding: 8px 10px 8px 12px;
      border-radius: 9px;
      border: 1px solid transparent;
      color: var(--text-main);
      cursor: pointer;
      position: relative;
      transition: background 95ms ease, border-color 95ms ease;
    }

    .action-item::before {
      content: "";
      position: absolute;
      left: 4px;
      top: 9px;
      bottom: 9px;
      width: 2.5px;
      border-radius: 999px;
      background: var(--accent-green);
      opacity: 0;
      transition: opacity 95ms ease;
    }

    .action-item:hover {
      background: var(--bg-row-hover);
      border-color: rgba(255, 255, 255, 0.10);
    }

    .action-item:hover::before {
      opacity: 1;
    }

    .action-item svg {
      width: 15px;
      height: 15px;
      color: var(--text-muted);
      transition: color 95ms ease;
    }

    .action-item:hover svg {
      color: var(--text-main);
    }

    .action-label {
      flex: 1;
      font-size: 13px;
      font-weight: 500;
      letter-spacing: -0.01em;
    }

    .action-shortcut {
      font-size: 10.5px;
      color: var(--text-muted);
      background: rgba(255, 255, 255, 0.05);
      border: 1px solid rgba(255, 255, 255, 0.08);
      border-radius: 5px;
      padding: 1px 6px;
    }

    .action-divider {
      height: 1px;
      background: var(--border-subtle);
      margin: 4px 6px;
    }

    .zoom-action-row {
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: 6px 10px 6px 12px;
      height: 36px;
    }

    .zoom-controls {
      display: flex;
      align-items: center;
      gap: 4px;
    }

    .zoom-btn {
      width: 26px;
      height: 26px;
      display: flex;
      align-items: center;
      justify-content: center;
      background: rgba(255, 255, 255, 0.04);
      border: 1px solid var(--border-subtle);
      border-radius: 7px;
      color: var(--text-main);
      cursor: pointer;
      font-size: 13px;
      font-weight: 500;
      transition: background 95ms ease, border-color 95ms ease;
    }

    .zoom-btn:hover {
      background: var(--bg-row-hover);
      border-color: var(--border-focus);
    }

    .zoom-val {
      font-size: 11.5px;
      font-weight: 500;
      color: var(--text-muted);
      min-width: 40px;
      text-align: center;
      cursor: pointer;
      padding: 3px 5px;
      border-radius: 6px;
      transition: background 95ms ease, color 95ms ease;
    }

    .zoom-val:hover {
      background: var(--bg-row-hover);
      color: var(--text-main);
    }

    /* Security Status Banner */
    .security-status-card {
      padding: 13px 14px;
      border-radius: 12px;
      display: flex;
      flex-direction: column;
      gap: 6px;
      background: var(--bg-card);
      border: 1px solid var(--border-subtle);
      position: relative;
      overflow: hidden;
    }

    .security-status-card::before {
      content: "";
      position: absolute;
      left: 0;
      top: 10px;
      bottom: 10px;
      width: 3px;
      border-radius: 0 3px 3px 0;
      background: var(--accent-green);
    }

    .security-status-card.insecure::before {
      background: var(--accent-amber);
    }

    .status-badge-row {
      display: flex;
      align-items: center;
      gap: 8px;
      font-weight: 600;
      font-size: 13px;
      color: var(--text-main);
    }

    .security-status-card.secure .status-badge-row svg,
    .security-status-card.internal .status-badge-row svg {
      color: var(--accent-green);
    }
    .security-status-card.insecure .status-badge-row svg {
      color: var(--accent-amber);
    }

    .status-desc {
      font-size: 12px;
      color: var(--text-muted);
      line-height: 1.45;
    }

    /* Property Row */
    .prop-row {
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 3px 0;
      font-size: 12px;
    }

    .prop-label {
      color: var(--text-muted);
    }

    .prop-value {
      font-weight: 500;
      color: var(--text-main);
      text-align: right;
      max-width: 180px;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }

    .btn-cert-details {
      width: 100%;
      margin-top: 8px;
      padding: 8px 12px;
      background: var(--bg-row-hover);
      border: 1px solid var(--border-subtle);
      border-radius: 9px;
      color: var(--text-main);
      font-size: 12px;
      font-family: inherit;
      font-weight: 500;
      display: flex;
      align-items: center;
      justify-content: center;
      gap: 8px;
      cursor: pointer;
      transition: background 110ms ease, border-color 110ms ease, transform 90ms ease;
    }

    .btn-cert-details:hover {
      background: rgba(255, 255, 255, 0.10);
      border-color: var(--border-focus);
    }

    .btn-cert-details:active {
      transform: scale(0.98);
    }

    /* Privacy Guarantee Pill */
    .privacy-pill {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      background: rgba(255, 255, 255, 0.05);
      border: 1px solid var(--border-subtle);
      color: var(--text-main);
      font-size: 11px;
      font-weight: 500;
      padding: 4px 10px;
      border-radius: 999px;
      width: fit-content;
    }

    .privacy-pill svg {
      color: var(--accent-green);
    }
  </style>
</head>
<body>
  <!-- Header -->
  <div class="panel-header">
    <div class="header-title-group">
      <svg class="header-icon" id="panelHeaderIcon" viewBox="0 0 24 24">
        <line x1="4" y1="7" x2="20" y2="7"/>
        <line x1="4" y1="12" x2="20" y2="12"/>
        <line x1="4" y1="17" x2="20" y2="17"/>
      </svg>
      <span class="header-title" id="panelHeaderTitle">Evergreen Neo Menu</span>
    </div>
    <button class="btn-close" onclick="sendAction('CloseSidebar')" title="Close panel" aria-label="Close">
      <svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
    </button>
  </div>

  <!-- Mode Switcher Tabs -->
  <div class="mode-nav">
    <button class="mode-tab active" id="tabMenu" onclick="switchMode('menu')">Menu</button>
    <button class="mode-tab" id="tabSecurity" onclick="switchMode('security')">Security</button>
    <button class="mode-tab" id="tabDownloads" onclick="switchMode('downloads')">Downloads</button>
  </div>

  <div class="panel-content">
    <!-- VIEW 1: Browser Menu Mode -->
    <div class="view-section active" id="viewMenu">
      <div class="card action-list">
        <div class="action-item" onclick="sendAction('CreateTab')">
          <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>
          <span class="action-label">New tab</span>
          <span class="action-shortcut">Ctrl+T</span>
        </div>
        <div class="action-item" onclick="sendAction('OpenNewWindow')">
          <svg viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/></svg>
          <span class="action-label">New window</span>
          <span class="action-shortcut">Ctrl+N</span>
        </div>
        <div class="action-item" onclick="sendAction('Reload')">
          <svg viewBox="0 0 24 24">
            <path d="M21 2v6h-6"/>
            <path d="M3 12a9 9 0 0 1 15-6.7L21 8"/>
            <path d="M3 22v-6h6"/>
            <path d="M21 12a9 9 0 0 1-15 6.7L3 16"/>
          </svg>
          <span class="action-label">Reload page</span>
          <span class="action-shortcut">Ctrl+R</span>
        </div>
        <div class="action-divider"></div>
        <!-- Zoom Controls -->
        <div class="zoom-action-row">
          <span class="action-label">Zoom</span>
          <div class="zoom-controls">
            <button class="zoom-btn" id="sidebarZoomOut" onclick="sendAction('ZoomOut')" title="Zoom Out (Ctrl+-)">−</button>
            <span class="zoom-val" id="sidebarZoomVal" onclick="sendAction('ZoomReset')" title="Reset (Ctrl+0)">100%</span>
            <button class="zoom-btn" id="sidebarZoomIn" onclick="sendAction('ZoomIn')" title="Zoom In (Ctrl++)">+</button>
          </div>
        </div>
        <div class="action-item" onclick="sendAction('OpenFindInPage')">
          <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/></svg>
          <span class="action-label">Find in page</span>
          <span class="action-shortcut">Ctrl+F</span>
        </div>
        <div class="action-item" onclick="sendAction('OpenDownloads')">
          <svg viewBox="0 0 24 24"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"/></svg>
          <span class="action-label">Downloads</span>
          <span class="action-shortcut">Ctrl+J</span>
        </div>
        <div class="action-divider"></div>
        <div class="action-item" onclick="sendAction('OpenDevTools')">
          <svg viewBox="0 0 24 24"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>
          <span class="action-label">Developer tools</span>
          <span class="action-shortcut">F12</span>
        </div>
        <div class="action-item" onclick="sendAction('OpenSettings')">
          <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
          <span class="action-label">Settings</span>
        </div>
      </div>

      <!-- Ephemeral Mode Status Card -->
      <div class="card">
        <span class="card-title">Session Protection</span>
        <div class="privacy-pill">
          <svg viewBox="0 0 24 24" style="width: 12px; height: 12px;"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
          Ephemeral Mode Active
        </div>
        <p class="status-desc">All cache, cookies, and browsing partitions are isolated in volatile memory and wiped upon exiting.</p>
      </div>
    </div>

    <!-- VIEW 2: Site Security & Certificate Mode -->
    <div class="view-section" id="viewSecurity">
      <!-- Status Banner -->
      <div class="security-status-card secure" id="securityBanner">
        <div class="status-badge-row">
          <svg id="statusIcon" viewBox="0 0 24 24" style="width: 18px; height: 18px;">
            <rect x="3" y="11" width="18" height="11" rx="2" ry="2"/>
            <path d="M7 11V7a5 5 0 0 1 10 0v4"/>
          </svg>
          <span id="statusTitle">Connection is secure</span>
        </div>
        <p class="status-desc" id="statusDesc">Your information (for example, passwords or credit card numbers) is private when sent to this site.</p>
      </div>

      <!-- Certificate & Encryption Details -->
      <div class="card">
        <span class="card-title">Certificate & Cryptography</span>
        <div class="prop-row">
          <span class="prop-label">Host</span>
          <span class="prop-value" id="propHost">example.com</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Status</span>
          <span class="prop-value" id="propCert">Valid (System Verified)</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Issued To</span>
          <span class="prop-value" id="propSubject">CN=example.com</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Issued By</span>
          <span class="prop-value" id="propIssuer">DigiCert Global Root</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Validity</span>
          <span class="prop-value" id="propValid">Active</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Algorithm</span>
          <span class="prop-value" id="propSigAlg">sha256ECDSA</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Thumbprint</span>
          <span class="prop-value" id="propThumbprint" style="font-family: monospace; font-size: 11px;">D3B63E...</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Protocol</span>
          <span class="prop-value" id="propProtocol">TLS 1.3</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Encryption</span>
          <span class="prop-value" id="propCipher">256-bit AES-GCM</span>
        </div>

        <button class="btn-cert-details" id="btnOpenCertDialog" onclick="openCertificateDialog()">
          <svg viewBox="0 0 24 24" style="width: 14px; height: 14px;"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/><polyline points="10 9 9 9 8 9"/></svg>
          View Certificate Details (Windows Dialog)
        </button>
      </div>

      <!-- Ephemeral Privacy -->
      <div class="card">
        <span class="card-title">Storage & Partitioning</span>
        <div class="prop-row">
          <span class="prop-label">Persistent Disk Cookies</span>
          <span class="prop-value" style="color: var(--accent-green);">0 (RAM Only)</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Cache Storage</span>
          <span class="prop-value">Ephemeral</span>
        </div>
      </div>

      <!-- Site Permissions -->
      <div class="card">
        <span class="card-title">Site Permissions</span>
        <div class="prop-row">
          <span class="prop-label">Location</span>
          <span class="prop-value">Blocked</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Camera & Microphone</span>
          <span class="prop-value">Blocked</span>
        </div>
        <div class="prop-row">
          <span class="prop-label">Notifications</span>
          <span class="prop-value">Blocked</span>
        </div>
      </div>
    </div>

    <!-- VIEW 3: Downloads Mode -->
    <div class="view-section" id="viewDownloads">
      <div class="card" style="padding: 12px;">
        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px;">
          <span class="card-title">Downloads</span>
          <button id="sidebarClearDownloadsBtn" onclick="clearDownloads()" style="background: transparent; border: 1px solid var(--border-subtle); color: var(--text-muted); font-size: 11px; padding: 3px 8px; border-radius: 4px; cursor: pointer;">Clear List</button>
        </div>
        <div id="sidebarDownloadsList" style="display: flex; flex-direction: column; gap: 8px; max-height: 520px; overflow-y: auto;">
          <div id="emptyDownloadsNotice" style="color: var(--text-muted); font-size: 12px; text-align: center; padding: 30px 0;">No active downloads</div>
        </div>
      </div>
    </div>
  </div>

  <script>
    let currentMode = 'menu';

    function postIpc(action, payload = null) {
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({ action, payload }));
      } else {
        console.log('[SIDEBAR IPC]', action, payload);
      }
    }

    function sendAction(action, payload = null) {
      if (action === 'CreateTab') {
        postIpc('CreateTab', { url: null });
      } else if (action === 'OpenSettings') {
        postIpc('CloseSidebar');
        postIpc('OpenSettings');
      } else {
        postIpc(action, payload);
      }
    }

    const activeDownloads = new Map();

    function switchMode(mode) {
      currentMode = mode;
      const tabMenu = document.getElementById('tabMenu');
      const tabSec = document.getElementById('tabSecurity');
      const tabDl = document.getElementById('tabDownloads');
      const viewMenu = document.getElementById('viewMenu');
      const viewSec = document.getElementById('viewSecurity');
      const viewDl = document.getElementById('viewDownloads');
      const title = document.getElementById('panelHeaderTitle');
      const icon = document.getElementById('panelHeaderIcon');

      [tabMenu, tabSec, tabDl].forEach(t => t && t.classList.remove('active'));
      [viewMenu, viewSec, viewDl].forEach(v => v && v.classList.remove('active'));

      if (mode === 'security') {
        if (tabSec) tabSec.classList.add('active');
        if (viewSec) viewSec.classList.add('active');
        title.textContent = 'Site Information';
        icon.innerHTML = '<rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>';
      } else if (mode === 'downloads') {
        if (tabDl) tabDl.classList.add('active');
        if (viewDl) viewDl.classList.add('active');
        title.textContent = 'Downloads';
        icon.innerHTML = '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"/>';
        renderSidebarDownloads();
      } else {
        if (tabMenu) tabMenu.classList.add('active');
        if (viewMenu) viewMenu.classList.add('active');
        title.textContent = 'Evergreen Neo Menu';
        icon.innerHTML = '<line x1="4" y1="7" x2="20" y2="7"/><line x1="4" y1="12" x2="20" y2="12"/><line x1="4" y1="17" x2="20" y2="17"/>';
      }
    }

    window.__syncDownloads = function(dl) {
      if (Array.isArray(dl)) {
        dl.forEach(item => activeDownloads.set(item.download_id, item));
      } else if (dl && dl.download_id) {
        activeDownloads.set(dl.download_id, dl);
      }
      renderSidebarDownloads();
    };

    function renderSidebarDownloads() {
      const list = document.getElementById('sidebarDownloadsList');
      if (!list) return;
      list.textContent = '';
      if (activeDownloads.size === 0) {
        const emptyNotice = document.createElement('div');
        emptyNotice.id = 'emptyDownloadsNotice';
        emptyNotice.style.cssText = 'color: var(--text-muted); font-size: 12px; text-align: center; padding: 30px 0;';
        emptyNotice.textContent = 'No active downloads';
        list.appendChild(emptyNotice);
        return;
      }

      for (const [id, item] of activeDownloads.entries()) {
        const isDone = item.state === 'Completed' || (item.total_bytes > 0 && item.received_bytes >= item.total_bytes);
        const pct = isDone ? 100 : (item.total_bytes > 0 ? Math.min(100, Math.round((item.received_bytes / item.total_bytes) * 100)) : 0);
        const mbReceived = (item.received_bytes / (1024 * 1024)).toFixed(1);
        const mbTotal = (item.total_bytes / (1024 * 1024)).toFixed(1);
        const barColor = 'var(--accent-green)';

        const card = document.createElement('div');
        card.className = 'download-card';
        card.id = `sidebar-dl-${id}`;
        card.style.cssText = 'background: var(--bg-card); border: 1px solid var(--border-subtle); border-radius: 8px; padding: 10px; display: flex; flex-direction: column; gap: 6px;';

        const topRow = document.createElement('div');
        topRow.style.cssText = 'display: flex; justify-content: space-between; font-size: 12px; font-weight: 500;';
        const nameSpan = document.createElement('span');
        nameSpan.style.cssText = 'overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 180px;';
        nameSpan.title = String(item.filename || '');
        nameSpan.textContent = String(item.filename || '');
        const sizeSpan = document.createElement('span');
        sizeSpan.style.cssText = 'color: var(--text-muted); font-size: 11px;';
        sizeSpan.textContent = `${mbReceived} / ${mbTotal} MB`;
        topRow.appendChild(nameSpan);
        topRow.appendChild(sizeSpan);
        card.appendChild(topRow);

        const track = document.createElement('div');
        track.style.cssText = 'height: 4px; background: rgba(255,255,255,0.1); border-radius: 2px; overflow: hidden;';
        const fill = document.createElement('div');
        fill.style.cssText = `height: 100%; width: ${pct}%; background: ${barColor}; transition: width 0.2s linear;`;
        track.appendChild(fill);
        card.appendChild(track);

        const bottomRow = document.createElement('div');
        bottomRow.style.cssText = 'display: flex; justify-content: space-between; font-size: 11px; color: var(--text-muted);';
        const statusSpan = document.createElement('span');
        if (isDone) {
          statusSpan.style.cssText = 'color: var(--accent-green); font-weight: 500;';
          statusSpan.textContent = 'Done';
        } else if (item.state === 'Interrupted') {
          statusSpan.style.cssText = 'color: var(--danger-color);';
          statusSpan.textContent = 'Interrupted';
        } else {
          statusSpan.textContent = `${pct}% · Downloading`;
        }
        bottomRow.appendChild(statusSpan);

        if (isDone) {
          const finSpan = document.createElement('span');
          finSpan.style.cssText = 'color: var(--accent-green); font-weight: 500;';
          finSpan.textContent = 'Finished';
          bottomRow.appendChild(finSpan);
        } else {
          const cancelBtn = document.createElement('button');
          cancelBtn.type = 'button';
          cancelBtn.style.cssText = 'background: transparent; border: none; color: var(--danger-color); cursor: pointer; font-size: 11px;';
          cancelBtn.textContent = 'Cancel';
          cancelBtn.addEventListener('click', () => sendAction('CancelDownload', { download_id: id }));
          bottomRow.appendChild(cancelBtn);
        }

        card.appendChild(bottomRow);
        list.appendChild(card);
      }
    }

    function clearDownloads() {
      activeDownloads.clear();
      renderSidebarDownloads();
    }

    function openCertificateDialog() {
      const host = document.getElementById('propHost').textContent;
      postIpc('OpenCertificateDialog', { host });
    }

    // Called by host to update sidebar data
    window.__sidebarSync = function(msg) {
      if (!msg) return;
      const data = msg.data || msg;
      if (data.mode) {
        switchMode(data.mode);
      }

      const sec = data.security_info;
      if (sec) {
        document.getElementById('propHost').textContent = sec.host || 'Unknown';
        document.getElementById('propCert').textContent = sec.certificate_status || 'Unknown';
        document.getElementById('propProtocol').textContent = sec.protocol || 'Unknown';
        document.getElementById('propCipher').textContent = sec.cipher || 'Standard';

        if (document.getElementById('propSubject')) {
          document.getElementById('propSubject').textContent = sec.subject || 'None';
        }
        if (document.getElementById('propIssuer')) {
          document.getElementById('propIssuer').textContent = sec.issuer || 'None';
        }
        if (document.getElementById('propValid')) {
          document.getElementById('propValid').textContent = (sec.valid_from && sec.valid_to) ? (sec.valid_from + ' to ' + sec.valid_to) : 'Valid';
        }
        if (document.getElementById('propThumbprint')) {
          document.getElementById('propThumbprint').textContent = sec.thumbprint || 'None';
        }
        if (document.getElementById('propSigAlg')) {
          document.getElementById('propSigAlg').textContent = sec.signature_algorithm || 'None';
        }

        const banner = document.getElementById('securityBanner');
        const icon = document.getElementById('statusIcon');
        const title = document.getElementById('statusTitle');
        const desc = document.getElementById('statusDesc');

        banner.className = 'security-status-card';
        if (sec.host.startsWith('evergreen://') || sec.protocol.includes('Sandbox') || sec.protocol.includes('Local')) {
          banner.classList.add('internal');
          icon.innerHTML = '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>';
          title.textContent = 'Secure Sandbox Surface';
          desc.textContent = 'This is a local, sandboxed Evergreen Neo system surface.';
        } else if (sec.is_secure) {
          banner.classList.add('secure');
          icon.innerHTML = '<rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>';
          title.textContent = 'Connection is secure';
          desc.textContent = 'Your information (for example, passwords or credit card numbers) is private when sent to this site.';
        } else {
          banner.classList.add('insecure');
          icon.innerHTML = '<rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 9.9-1"/>';
          title.textContent = 'Connection is not secure';
          desc.textContent = 'You should not enter any sensitive information on this site (passwords, cards), as it could be intercepted by attackers.';
        }
      }
    };

    window.__syncZoom = function(factor) {
      const el = document.getElementById('sidebarZoomVal');
      if (el) el.textContent = Math.round(factor * 100) + '%';
    };
  </script>
</body>
</html>
"#;

pub fn get_sidebar_html() -> String {
    SIDEBAR_TEMPLATE.replace("{{LOGO_BASE64}}", LOGO_BASE64.trim())
}

pub static SIDEBAR_HTML: LazyLock<String> = LazyLock::new(get_sidebar_html);
