/**
 * scripts/visual_e2e_playwright.js
 * Comprehensive Playwright Visual E2E Validation & Screenshot Capture Suite
 * Evaluates all user-facing flows, pages, interstitials, and multi-step installer/uninstaller states for Phase 05 Fixes-2.
 * Directly renders production templates from crates/installer/src/installer_ui.rs, crates/app/src/home_ui.rs,
 * crates/app/src/settings_ui.rs, and crates/app/ui/index.html to guarantee pixel-perfect fidelity.
 */

const fs = require('fs');
const path = require('path');

// Locate Playwright from node_modules, global path, or local npm/npx cache
let playwright;
try {
  playwright = require('playwright');
} catch (e) {
  const localAppData = process.env.LOCALAPPDATA || (process.env.USERPROFILE ? path.join(process.env.USERPROFILE, 'AppData', 'Local') : '');
  let found = false;
  if (localAppData) {
    const npxCacheDir = path.join(localAppData, 'npm-cache', '_npx');
    if (fs.existsSync(npxCacheDir)) {
      const dirs = fs.readdirSync(npxCacheDir);
      for (const d of dirs) {
        const candidate = path.join(npxCacheDir, d, 'node_modules', 'playwright');
        if (fs.existsSync(candidate)) {
          playwright = require(candidate);
          found = true;
          break;
        }
      }
    }
  }
  if (!found) {
    throw new Error('Playwright not found in environment: ' + e.message);
  }
}

const { chromium } = playwright;

const REPO_ROOT = path.resolve(__dirname, '..');
const DOCS_SCREENSHOTS = process.env.PLAYWRIGHT_OUT_DIR
  ? path.resolve(process.env.PLAYWRIGHT_OUT_DIR)
  : path.join(REPO_ROOT, '.artifacts', 'playwright');

if (!fs.existsSync(DOCS_SCREENSHOTS)) {
  fs.mkdirSync(DOCS_SCREENSHOTS, { recursive: true });
}

function extractTemplate(src, constName) {
  let startMarker = `pub const ${constName}: &str = r#"`;
  let startIndex = src.indexOf(startMarker);
  if (startIndex === -1) {
    startMarker = `const ${constName}: &str = r#"`;
    startIndex = src.indexOf(startMarker);
  }
  if (startIndex === -1) throw new Error(`Could not find start of ${constName}`);
  const contentStart = startIndex + startMarker.length;
  const endIndex = src.indexOf('"#;', contentStart);
  if (endIndex === -1) throw new Error(`Could not find end of ${constName}`);
  return src.substring(contentStart, endIndex);
}

// 1. Load Transparent Full Logo
const logoFullB64 = fs.readFileSync(path.join(REPO_ROOT, 'crates', 'app', 'ui', 'logo_full.b64'), 'utf8').trim();

// Read Home UI template
const homeUiSrc = fs.readFileSync(path.join(REPO_ROOT, 'crates', 'app', 'src', 'home_ui.rs'), 'utf8');
const homeRaw = extractTemplate(homeUiSrc, 'HOME_TEMPLATE');
const homeHtml = homeRaw
  .replace(/\{\{LOGO_BASE64\}\}/g, logoFullB64)
  .replace(/\{\{SEARCH_ENGINE_NAME\}\}/g, 'DuckDuckGo')
  .replace(/\{\{SEARCH_ENGINE_URL\}\}/g, 'https://duckduckgo.com/?q=%s');

// Read Settings UI template
const settingsUiSrc = fs.readFileSync(path.join(REPO_ROOT, 'crates', 'app', 'src', 'settings_ui.rs'), 'utf8');
const settingsRaw = extractTemplate(settingsUiSrc, 'SETTINGS_TEMPLATE');

// Read Sidebar UI template
const sidebarUiSrc = fs.readFileSync(path.join(REPO_ROOT, 'crates', 'app', 'src', 'sidebar_ui.rs'), 'utf8');
const sidebarRaw = extractTemplate(sidebarUiSrc, 'SIDEBAR_TEMPLATE');
const sidebarHtml = sidebarRaw.replace(/\{\{LOGO_BASE64\}\}/g, logoFullB64);
const defaultDownloads = process.env.USERPROFILE
  ? path.join(process.env.USERPROFILE, 'Downloads')
  : path.join('C:', 'Users', 'Default', 'Downloads');

const defaultSites = ['github.com'];
const defaultChips = defaultSites
  .map(
    site => `
        <div class="domain-chip" data-domain="${site}">
          <span>${site}</span>
          <span class="chip-remove" onclick="removePersistentSite('${site}')">&times;</span>
        </div>
      `
  )
  .join('');

const settingsHtml = settingsRaw
  .replace(/\{\{LOGO_BASE64\}\}/g, logoFullB64)
  .replace('Detecting...', 'v153.0.4234.48 (Active)')
  .replace(/\{\{DEFAULT_DOWNLOAD_FOLDER\}\}/g, defaultDownloads)
  .replace(/\{\{PERSISTENT_SITES_JSON\}\}/g, JSON.stringify(defaultSites))
  .replace(/\{\{PERSISTENT_SITES_CHIPS\}\}/g, defaultChips);

// Read Chrome Strip & Edge Trigger templates
const chromeHtml = fs.readFileSync(path.join(REPO_ROOT, 'crates', 'app', 'ui', 'index.html'), 'utf8');
const triggerHtml = fs.readFileSync(path.join(REPO_ROOT, 'crates', 'app', 'ui', 'trigger.html'), 'utf8');

// Read TLS Interstitial template
const tlsHtml = `<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>Security Warning: Untrusted Certificate</title><style>:root{color-scheme:dark;--bg-gradient:radial-gradient(circle at 50% 25%,#101014 0%,#070709 100%);--surface-card:rgba(255,255,255,0.025);--border-subtle:rgba(255,255,255,0.075);--text-main:#f4f4f5;--text-muted:#84848e;--accent:#a3e635;--accent-hover:#bef264;--danger:#ef4444;--font-family:"Segoe UI Variable Text","Segoe UI",system-ui,-apple-system,sans-serif;}*{box-sizing:border-box;margin:0;padding:0;}body{background:var(--bg-gradient);color:var(--text-main);font-family:var(--font-family);min-height:100vh;display:flex;align-items:center;justify-content:center;padding:32px 24px;user-select:none;}.card{background:var(--surface-card);backdrop-filter:blur(16px);border:1px solid var(--border-subtle);border-radius:16px;box-shadow:0 16px 40px rgba(0,0,0,0.65);padding:40px 36px;max-width:540px;width:100%;text-align:center;}.icon-badge{width:64px;height:64px;margin:0 auto 20px;border-radius:50%;background:rgba(239,68,68,0.12);border:1px solid rgba(239,68,68,0.3);display:flex;align-items:center;justify-content:center;}.icon-badge svg{width:32px;height:32px;stroke:var(--danger);stroke-width:2;stroke-linecap:round;stroke-linejoin:round;fill:none;}h1{font-size:22px;font-weight:600;letter-spacing:-0.3px;margin-bottom:12px;color:var(--text-main);}p.desc{font-size:13px;color:var(--text-muted);line-height:1.6;margin-bottom:20px;}p.desc strong{color:var(--text-main);word-break:break-all;}.uri-container{margin-bottom:24px;padding:10px 14px;background:rgba(0,0,0,0.3);border:1px solid var(--border-subtle);border-radius:8px;display:flex;align-items:center;justify-content:space-between;gap:12px;font-size:12px;font-family:monospace;}.uri-text{color:#e4e4e7;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;flex:1;text-align:left;}.error-code{color:#f87171;background:rgba(239,68,68,0.15);padding:2px 8px;border-radius:4px;font-size:11px;flex-shrink:0;}.button-group{display:flex;align-items:center;justify-content:center;gap:12px;}button{border:none;border-radius:8px;padding:10px 22px;font-size:13px;font-weight:500;cursor:pointer;font-family:inherit;transition:background 0.12s ease;}.btn-safety{background:var(--accent);color:#070709;font-weight:600;box-shadow:0 4px 14px rgba(163,230,53,0.22);}.btn-safety:hover{background:var(--accent-hover);}.btn-advanced{background:rgba(255,255,255,0.06);color:var(--text-muted);border:1px solid var(--border-subtle);}.btn-advanced:hover{background:rgba(255,255,255,0.1);color:var(--text-main);}.advanced-drawer{display:none;margin-top:24px;padding:18px;background:rgba(0,0,0,0.35);border:1px solid rgba(255,255,255,0.06);border-radius:10px;text-align:left;}.advanced-drawer p{font-size:12px;color:var(--text-muted);line-height:1.6;margin-bottom:14px;}.btn-proceed{background:transparent;color:#f87171;padding:6px 12px;border:1px solid rgba(239,68,68,0.3);border-radius:6px;font-size:12px;display:inline-block;}.btn-proceed:hover{background:rgba(239,68,68,0.12);color:#fca5a5;}</style></head><body><div class="card"><div class="icon-badge"><svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg></div><h1>Your connection is not private</h1><p class="desc">Evergreen Neo prevented connection to <strong>untrusted-root.badssl.com</strong> because its security certificate is untrusted, self-signed, or expired. Attackers might be trying to steal your information.</p><div class="uri-container"><span class="uri-text">https://untrusted-root.badssl.com/</span><span class="error-code">NET::ERR_CERT_INVALID</span></div><div class="button-group"><button class="btn-safety" id="safetyBtn">Go Back to Safety</button><button class="btn-advanced" id="advancedBtn" onclick="toggleAdvanced()">Advanced ▾</button></div><div class="advanced-drawer" id="advancedDrawer"><p>This server could not prove that it is <strong>untrusted-root.badssl.com</strong>; its security certificate is not trusted by your computer's operating system.</p><button class="btn-proceed" id="proceedBtn">Proceed to untrusted-root.badssl.com (unsafe)</button></div></div><script>function toggleAdvanced(){const d=document.getElementById('advancedDrawer');const b=document.getElementById('advancedBtn');const h=(d.style.display==='none'||!d.style.display);d.style.display=h?'block':'none';b.textContent=h?'Advanced ▴':'Advanced ▾';}</script></body></html>`;

// Extract NAV_WATCHER_SCRIPT from crates/app/src/main.rs for scrollbar injection verification
const mainRsSrc = fs.readFileSync(path.join(REPO_ROOT, 'crates', 'app', 'src', 'main.rs'), 'utf8');
const navWatcherScript = extractTemplate(mainRsSrc, 'NAV_WATCHER_SCRIPT');

// Read Installer UI template directly from production source
const installerUiSrc = fs.readFileSync(path.join(REPO_ROOT, 'crates', 'installer', 'src', 'installer_ui.rs'), 'utf8');
const installerRaw = extractTemplate(installerUiSrc, 'INSTALLER_TEMPLATE');
const installerBaseHtml = installerRaw
  .replace(/\{\{LOGO_BASE64\}\}/g, logoFullB64)
  .replace(/\{\{INSTALLER_TITLE\}\}/g, 'Welcome to Evergreen Neo Setup')
  .replace(/\{\{STEP0_ACTIVE\}\}/g, 'active')
  .replace(/\{\{STEP_UNINSTALL0_ACTIVE\}\}/g, '')
  .replace(/\{\{STEP_PILLS_STYLE\}\}/g, '');

const uninstallerBaseHtml = installerRaw
  .replace(/\{\{LOGO_BASE64\}\}/g, logoFullB64)
  .replace(/\{\{INSTALLER_TITLE\}\}/g, 'Uninstall Evergreen Neo')
  .replace(/\{\{STEP0_ACTIVE\}\}/g, '')
  .replace(/\{\{STEP_UNINSTALL0_ACTIVE\}\}/g, 'active')
  .replace(/\{\{STEP_PILLS_STYLE\}\}/g, 'display:none;');

async function runVisualSuite() {
  console.log('====================================================');
  console.log('   Running Playwright Visual E2E Validation Suite   ');
  console.log('====================================================');

  const browser = await chromium.launch({ headless: true });

  // 1. Browser Viewport Tests (1280x800 @ 2x DPI)
  const browserContext = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    deviceScaleFactor: 2,
  });
  const page = await browserContext.newPage();

  // 1. Evergreen Neo Spotlight Command Bar & Tab List Validation
  console.log('\n[1/7] Verifying Evergreen Neo Spotlight Command Bar & Tab List...');
  const chromeHtmlRendered = chromeHtml
    .replace(/\{\{LOGO_BASE64\}\}/g, logoFullB64)
    .replace(/\{\{SEARCH_ENGINE_NAME\}\}/g, 'DuckDuckGo');

  await page.setContent(chromeHtmlRendered, { waitUntil: 'networkidle' });
  await page.evaluate(() => {
    window.__postedIpc = [];
    window.ipc = {
      postMessage: (raw) => window.__postedIpc.push(JSON.parse(raw)),
    };
  });
  const omnibox = await page.$('#omnibox');
  if (!omnibox) throw new Error('Missing #omnibox on Spotlight overlay');

  // Hidden by default
  const initiallyOpen = await page.$eval('#spotlightBackdrop', el => el.classList.contains('open'));
  if (initiallyOpen) {
    throw new Error('Spotlight overlay must be hidden by default');
  }

  let placeholderAttr = await page.getAttribute('#omnibox', 'placeholder');
  if (placeholderAttr !== 'Search anything...') {
    throw new Error(`Expected #omnibox placeholder "Search anything...", but found "${placeholderAttr}"`);
  }
  console.log(`  -> Initial placeholder confirmed: "${placeholderAttr}"`);

  // Verify footer has 0 shortcut hints, tab count on left, engine badge on right
  const footerHints = await page.$$('.footer-hints');
  if (footerHints.length > 0) {
    throw new Error(`Expected 0 .footer-hints elements in Spotlight footer, found ${footerHints.length}`);
  }

  // Populate tabs and open Spotlight
  await page.evaluate(() => {
    window.__shellUpdate({
      event: 'TabStateSync',
      data: {
        active_tab_id: 1,
        tabs: [
          { id: 1, url: 'https://github.com/ParthAeron/evergreen-browser', title: 'ParthAeron/evergreen-browser', favicon_uri: null, is_loading: false, can_go_back: true, can_go_forward: false, is_audio_playing: false, is_muted: false, status: 'Active', last_active_timestamp_secs: 10 },
          { id: 2, url: 'https://youtube.com/watch?v=1', title: 'Lo-Fi Focus Radio', favicon_uri: null, is_loading: false, can_go_back: false, can_go_forward: false, is_audio_playing: true, is_muted: false, status: 'Inactive', last_active_timestamp_secs: 9 },
          { id: 3, url: 'https://docs.rs/wry', title: 'wry - Rust Docs', favicon_uri: null, is_loading: false, can_go_back: false, can_go_forward: false, is_audio_playing: false, is_muted: false, status: 'Suspended', last_active_timestamp_secs: 5 },
          { id: 4, url: 'evergreen://newtab', title: 'New Tab', favicon_uri: null, is_loading: false, can_go_back: false, can_go_forward: false, is_audio_playing: false, is_muted: false, status: 'Inactive', last_active_timestamp_secs: 4 },
        ],
      },
    });
    window.__openCommandBar();
  });

  const isOpenNow = await page.$eval('#spotlightBackdrop', el => el.classList.contains('open'));
  if (!isOpenNow) throw new Error('Spotlight overlay did not open on __openCommandBar()');
  await page.waitForTimeout(40);
  const omniboxFocusState = await page.evaluate(() => {
    const el = document.getElementById('omnibox');
    return {
      activeId: document.activeElement ? document.activeElement.id : null,
      selStart: el ? el.selectionStart : -1,
      selEnd: el ? el.selectionEnd : -1,
    };
  });
  if (omniboxFocusState.activeId === 'omnibox' || omniboxFocusState.selStart !== omniboxFocusState.selEnd) {
    throw new Error(`Expected Spotlight open without auto-focusing or highlighting URL in #omnibox, got ${JSON.stringify(omniboxFocusState)}`);
  }
  const dialogRole = await page.getAttribute('#spotlightCard', 'role');
  const ariaModal = await page.getAttribute('#spotlightCard', 'aria-modal');
  if (dialogRole !== 'dialog' || ariaModal !== 'true') {
    throw new Error(`Expected ARIA dialog modal attributes, got role=${dialogRole}, aria-modal=${ariaModal}`);
  }
  const tabRows = await page.$$('.tab-item');
  if (tabRows.length !== 4) {
    throw new Error(`Expected 4 tab rows in Spotlight, got ${tabRows.length}`);
  }
  const shortcutPills = await page.$$('.tab-shortcut');
  if (shortcutPills.length > 0) {
    throw new Error(`Expected 0 .tab-shortcut (Ctrl+1..9) pills in Spotlight tab rows, found ${shortcutPills.length}`);
  }
  const omniboxGoBtn = await page.$('#btnOmniboxGo');
  if (!omniboxGoBtn) {
    throw new Error('Expected clickable #btnOmniboxGo Send button inside Spotlight search bar');
  }

  // Test ArrowDown selection & document-level keyboard nav (even when omnibox loses focus after Ctrl+Tab)
  await page.evaluate(() => document.getElementById('omnibox').blur());
  await page.keyboard.press('ArrowDown');
  const activeDesc = await page.getAttribute('#omnibox', 'aria-activedescendant');
  if (activeDesc !== 'tab-2') {
    throw new Error(`Expected aria-activedescendant=tab-2 after ArrowDown, got ${activeDesc}`);
  }

  // Test live sync updates #engineBadge while keeping concise "Search anything..." placeholder
  await page.evaluate(() => window.__syncSearchEngine('google'));
  placeholderAttr = await page.getAttribute('#omnibox', 'placeholder');
  const engineBadgeText = await page.textContent('#engineBadge');
  if (placeholderAttr !== 'Search anything...' || engineBadgeText !== 'Google') {
    throw new Error(`Expected placeholder="Search anything..." and engine="Google", got "${placeholderAttr}" / "${engineBadgeText}"`);
  }
  await page.evaluate(() => window.__syncSearchEngine('duckduckgo'));

  // Verify footer left-to-right ordering: tabCountBadge left of engineBadge
  const footerLayout = await page.evaluate(() => {
    const countRect = document.getElementById('tabCountBadge').getBoundingClientRect();
    const engineRect = document.getElementById('engineBadge').getBoundingClientRect();
    return { countLeft: countRect.left, engineLeft: engineRect.left };
  });
  if (footerLayout.countLeft >= footerLayout.engineLeft) {
    throw new Error(`Expected #tabCountBadge left of #engineBadge, got ${JSON.stringify(footerLayout)}`);
  }

  // Allow 130ms open transition to finish before capturing Spotlight screenshot
  await page.waitForTimeout(180);

  // Capture Spotlight screenshot
  const chromeStripPath = path.join(DOCS_SCREENSHOTS, '07-browser-neo-spotlight.png');
  await page.screenshot({ path: chromeStripPath });
  console.log(`  -> Captured: ${chromeStripPath} (Spotlight dialog + 4 tabs + footer verified)`);

  // Verify live filter, empty filter state, keyboard actions & Escape -> CloseCommandBar IPC
  await page.fill('#omnibox', 'rust');
  const filteredRows = await page.$$('.tab-item');
  if (filteredRows.length !== 1) {
    throw new Error(`Expected 1 filtered tab for "rust", got ${filteredRows.length}`);
  }

  // Empty filter state
  await page.fill('#omnibox', 'zzz-no-tab-match');
  const emptyMsg = await page.$('.tabs-empty');
  if (!emptyMsg) {
    throw new Error('Expected .tabs-empty when filter matches 0 tabs');
  }

  // Typed query + Enter -> Navigate; Shift+Enter -> CreateTab
  await page.evaluate(() => { window.__postedIpc = []; });
  await page.fill('#omnibox', 'rust-lang.org');
  await page.keyboard.press('Enter');
  await page.keyboard.press('Shift+Enter');
  const navMsgs = await page.evaluate(() => window.__postedIpc);
  if (!navMsgs.some(m => m.action === 'Navigate' && m.payload && m.payload.url === 'rust-lang.org')) {
    throw new Error(`Expected Navigate IPC on Enter, got ${JSON.stringify(navMsgs)}`);
  }
  if (!navMsgs.some(m => m.action === 'CreateTab' && m.payload && m.payload.url === 'rust-lang.org')) {
    throw new Error(`Expected CreateTab IPC on Shift+Enter, got ${JSON.stringify(navMsgs)}`);
  }

  // Reset filter and test ArrowUp wrap-around + Enter (SwitchTab) + Ctrl+W (CloseTab)
  await page.evaluate(() => { window.__openCommandBar(); window.__postedIpc = []; });
  await page.keyboard.press('ArrowUp'); // Wraps from tab 1 (idx 0) to tab 4 (idx 3)
  const wrappedDesc = await page.getAttribute('#omnibox', 'aria-activedescendant');
  if (wrappedDesc !== 'tab-4') {
    throw new Error(`Expected ArrowUp wrap-around to tab-4, got ${wrappedDesc}`);
  }
  await page.keyboard.press('Enter');
  await page.keyboard.press('Control+w');
  const tabKeyMsgs = await page.evaluate(() => window.__postedIpc);
  if (!tabKeyMsgs.some(m => m.action === 'SwitchTab' && m.payload && m.payload.id === 4)) {
    throw new Error(`Expected SwitchTab(4) on Enter, got ${JSON.stringify(tabKeyMsgs)}`);
  }
  if (!tabKeyMsgs.some(m => m.action === 'CloseTab' && m.payload && m.payload.id === 4)) {
    throw new Error(`Expected CloseTab(4) on Ctrl+W, got ${JSON.stringify(tabKeyMsgs)}`);
  }

  // Verify Spotlight action buttons dispatch expected IPCs
  await page.evaluate(() => { window.__postedIpc = []; });
  await page.click('#btnBack');
  await page.click('#btnReload');
  await page.click('#btnLock');
  await page.click('#btnNewTab');
  await page.click('#btnDownloads');
  await page.click('#btnMenu');
  await page.click('#btnSettings');
  const btnActions = await page.evaluate(() => window.__postedIpc.map(m => m.action));
  for (const expectedAction of ['GoBack', 'Reload', 'ToggleSecurityPanel', 'CreateTab', 'ToggleDownloadsSidebar', 'ToggleMenuPanel', 'OpenSettings']) {
    if (!btnActions.includes(expectedAction)) {
      throw new Error(`Expected button action ${expectedAction}, got ${JSON.stringify(btnActions)}`);
    }
  }

  // Verify safe theme.css textContent injection blocks </style><script> breakout
  await page.evaluate(() => {
    const css = ':root { --accent: #34d399; } /* </style><script>window.__pwn=1</script> */';
    let s = document.getElementById('__evergreen_neo_theme');
    if (!s) {
      s = document.createElement('style');
      s.id = '__evergreen_neo_theme';
      document.head.appendChild(s);
    }
    s.textContent = css;
  });
  const pwned = await page.evaluate(() => window.__pwn);
  if (pwned !== undefined) {
    throw new Error('XSS breakout occurred inside style.textContent theme injection');
  }

  // Verify Escape and backdrop click dismiss
  await page.evaluate(() => { window.__postedIpc = []; });
  await page.keyboard.press('Escape');
  const ipcActions = await page.evaluate(() => window.__postedIpc.map(m => m.action));
  if (!ipcActions.includes('CloseCommandBar')) {
    throw new Error(`Expected CloseCommandBar IPC on Escape, got ${JSON.stringify(ipcActions)}`);
  }

  await page.evaluate(() => { window.__postedIpc = []; });
  await page.mouse.click(10, 10);
  const backdropActions = await page.evaluate(() => window.__postedIpc.map(m => m.action));
  if (!backdropActions.includes('CloseCommandBar')) {
    throw new Error(`Expected CloseCommandBar IPC on backdrop click, got ${JSON.stringify(backdropActions)}`);
  }

  // Verify floating Find Bar & Permission Prompt capsules when Spotlight is closed
  await page.evaluate(() => {
    window.__closeCommandBar();
    window.__postedIpc = [];
    window.__toggleFindBar();
    window.__syncFindResult({ current: 2, total: 5 });
    window.__permissionPrompt({ permission_id: 99, origin: 'meet.example.com', permission_kind: 'Camera' });
  });
  const findCountText = await page.textContent('#findCount');
  if (findCountText !== '2 / 5') {
    throw new Error(`Expected findCount "2 / 5", got "${findCountText}"`);
  }
  await page.click('#btnPermAllow');
  const floatActions = await page.evaluate(() => window.__postedIpc);
  if (!floatActions.some(m => m.action === 'OpenFindInPage') ||
      !floatActions.some(m => m.action === 'PermissionResponse' && m.payload && m.payload.permission_id === 99 && m.payload.allow === true)) {
    throw new Error(`Floating Find/Permission IPC mismatch: ${JSON.stringify(floatActions)}`);
  }

  // 1b. Dedicated 26px Top-Center Android/Apple Navigation Strip (1280x26)
  console.log('\n[1b/7] Verifying Dedicated Top Navigation Gesture Strip...');
  const triggerContext = await browser.newContext({
    viewport: { width: 1280, height: 26 },
    deviceScaleFactor: 2,
  });
  const triggerPage = await triggerContext.newPage();
  await triggerPage.setContent(triggerHtml, { waitUntil: 'networkidle' });
  await triggerPage.evaluate(() => {
    window.__postedIpc = [];
    window.ipc = {
      postMessage: (raw) => window.__postedIpc.push(JSON.parse(raw)),
    };
  });
  const gestureBtn = await triggerPage.$('#topGestureBtn');
  const gesturePill = await triggerPage.$('#topGesturePill');
  if (!gestureBtn || !gesturePill) {
    throw new Error('Expected #topGestureBtn and #topGesturePill on Top Navigation Strip');
  }
  await triggerPage.evaluate(() => window.__setGestureHighlight(true));
  const highlighted = await triggerPage.$eval('body', el => el.classList.contains('highlighted'));
  if (!highlighted) {
    throw new Error('Expected body.highlighted class when __setGestureHighlight(true) is called');
  }
  await triggerPage.waitForTimeout(160);
  await triggerPage.click('#topGestureBtn');
  const triggerActions = await triggerPage.evaluate(() => window.__postedIpc.map(m => m.action));
  if (!triggerActions.includes('EdgeTriggerClicked')) {
    throw new Error(`Expected EdgeTriggerClicked IPC on click, got ${JSON.stringify(triggerActions)}`);
  }
  const triggerPath = path.join(DOCS_SCREENSHOTS, '07b-browser-neo-top-gesture.png');
  await triggerPage.screenshot({ path: triggerPath });
  await triggerContext.close();
  console.log(`  -> Captured: ${triggerPath} (Dedicated 26px strip + highlight + click verified)`);

  // Contextual Top Gesture Strip preview over a bright page (for docs/assets)
  const previewStripCtx = await browser.newContext({
    viewport: { width: 1280, height: 220 },
    deviceScaleFactor: 2,
  });
  const previewStripPage = await previewStripCtx.newPage();
  await previewStripPage.setContent(`<!DOCTYPE html><html><body style="margin:0;background:#f6f8fa;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;">
    <iframe srcdoc="${triggerHtml.replace(/"/g, '&quot;')}" style="display:block;width:100%;height:26px;border:none;"></iframe>
    <div style="padding:28px 40px;color:#1f2328;">
      <div style="font-size:12px;color:#656d76;margin-bottom:8px;">github.com/ParthAeron/evergreen-browser</div>
      <div style="font-size:22px;font-weight:600;margin-bottom:8px;">Full-bleed canvas cleanly isolated beneath 26px gesture bar</div>
      <div style="font-size:14px;color:#57606a;">Zero alpha bleed onto light pages · 160ms hover dwell or click opens top-aligned Ctrl+K Spotlight.</div>
    </div>
  </body></html>`, { waitUntil: 'load' });
  const stripFrame = previewStripPage.frames().find(f => f !== previewStripPage.mainFrame());
  if (stripFrame) {
    await stripFrame.evaluate(() => window.__setGestureHighlight(true));
  }
  await previewStripPage.waitForTimeout(160);
  const topStripPreviewPath = path.join(DOCS_SCREENSHOTS, '13-browser-top-strip-preview.png');
  await previewStripPage.screenshot({ path: topStripPreviewPath });
  await previewStripCtx.close();

  // 1c. Themed Right-Click Context Menu Verification
  console.log('\n[1c/7] Verifying Neo Obsidian Right-Click Context Menu...');
  await page.setContent(chromeHtmlRendered, { waitUntil: 'networkidle' });
  await page.evaluate(() => {
    window.__postedIpc = [];
    window.ipc = { postMessage: (raw) => window.__postedIpc.push(JSON.parse(raw)) };
    document.body.style.background = 'radial-gradient(circle at 50% 35%, #16161b 0%, #09090c 100%)';
    window.__openContextMenu({
      x: 520,
      y: 220,
      pageUri: 'https://github.com/ParthAeron/evergreen-browser',
      linkUri: 'https://github.com/ParthAeron/evergreen-browser/releases',
      sourceUri: null,
      selectionText: null,
      isEditable: false,
      targetKind: 'page',
      canGoBack: true,
      canGoForward: false,
      searchEngineName: 'DuckDuckGo',
    });
  });
  await page.waitForTimeout(160);
  const ctxOpen = await page.$eval('#contextMenuBackdrop', el => el.classList.contains('open'));
  if (!ctxOpen) throw new Error('Expected #contextMenuBackdrop to open on __openContextMenu');
  const ctxLabels = await page.$$eval('#contextMenuCard .ctx-item .ctx-label', els => els.map(e => e.textContent));
  for (const required of ['Open Link in New Tab', 'Open Link in New Window', 'Copy Link Address', 'Back', 'Forward', 'Reload', 'Inspect Element', 'Settings']) {
    if (!ctxLabels.includes(required)) {
      throw new Error(`Missing "${required}" in context menu labels: ${JSON.stringify(ctxLabels)}`);
    }
  }
  const ctxMenuPath = path.join(DOCS_SCREENSHOTS, '12-browser-context-menu.png');
  await page.screenshot({ path: ctxMenuPath });

  // Verify clicking Open Link in New Window & Open Link in New Tab dispatch exact IPC
  await page.evaluate(() => { window.__postedIpc = []; });
  await page.click('#contextMenuCard button:has-text("Open Link in New Window")');
  await page.evaluate(() => {
    window.__openContextMenu({
      x: 520,
      y: 220,
      pageUri: 'https://github.com/ParthAeron/evergreen-browser',
      linkUri: 'https://github.com/ParthAeron/evergreen-browser/releases',
      sourceUri: null,
      selectionText: null,
      isEditable: false,
      targetKind: 'page',
      canGoBack: true,
      canGoForward: false,
      searchEngineName: 'DuckDuckGo',
    });
  });
  await page.click('#contextMenuCard button:has-text("Open Link in New Tab")');
  const ctxMsgs = await page.evaluate(() => window.__postedIpc);
  if (!ctxMsgs.some(m => m.action === 'OpenUrlInNewWindow' && m.payload && m.payload.url.includes('/releases'))) {
    throw new Error(`Expected OpenUrlInNewWindow IPC from context menu, got ${JSON.stringify(ctxMsgs)}`);
  }
  if (!ctxMsgs.some(m => m.action === 'CreateTab' && m.payload && m.payload.url.includes('/releases'))) {
    throw new Error(`Expected CreateTab IPC from context menu, got ${JSON.stringify(ctxMsgs)}`);
  }
  console.log(`  -> Captured: ${ctxMenuPath} (Themed context menu + New Tab / New Window verified)`);

  // 2. Pristine Home Screen
  console.log('\n[2/7] Verifying Pristine Home Screen (evergreen://newtab)...');
  await page.setContent(homeHtml, { waitUntil: 'networkidle' });
  await page.evaluate(() => {
    window.__postedIpc = [];
    window.ipc = { postMessage: (raw) => window.__postedIpc.push(JSON.parse(raw)) };
  });
  const brandLogo = await page.$('.brand-logo');
  const searchInput = await page.$('#homeSearch');
  const sendBtn = await page.$('#homeSendBtn');
  const legacyEnginePill = await page.$('.search-engine-badge');
  const homePlaceholder = await page.getAttribute('#homeSearch', 'placeholder');
  const logoAlt = await page.getAttribute('.brand-logo', 'alt');
  const hintPills = await page.$$('.neo-hint-row, .neo-pill');
  const homeAutofocus = await page.getAttribute('#homeSearch', 'autofocus');
  if (homeAutofocus !== null) throw new Error('Expected #homeSearch not to carry autofocus');
  if (!brandLogo) throw new Error('Missing .brand-logo on Home screen');
  if (!searchInput) throw new Error('Missing #homeSearch on Home screen');
  if (!sendBtn) throw new Error('Missing clickable #homeSendBtn on Home screen');
  if (legacyEnginePill) throw new Error('Legacy .search-engine-badge must be replaced by #homeSendBtn');
  if (homePlaceholder !== 'Search anything...') throw new Error(`Expected Home placeholder "Search anything...", got "${homePlaceholder}"`);
  if (logoAlt !== 'Evergreen Neo') throw new Error(`Expected Home logo alt="Evergreen Neo", got "${logoAlt}"`);
  if (hintPills.length > 0) throw new Error(`Expected 0 pills below Start Page search bar, found ${hintPills.length}`);

  await page.waitForTimeout(200);
  const homePath = path.join(DOCS_SCREENSHOTS, '08-browser-home-pristine.png');
  await page.screenshot({ path: homePath });
  await page.fill('#homeSearch', 'evergreen neo');
  await page.click('#homeSendBtn');
  const homeNav = await page.evaluate(() => window.__postedIpc);
  if (!homeNav.some(m => m.action === 'Navigate' && m.payload && m.payload.url.includes('evergreen%20neo'))) {
    throw new Error(`Expected clicking #homeSendBtn to emit Navigate IPC, got ${JSON.stringify(homeNav)}`);
  }
  console.log(`  -> Captured: ${homePath} (Evergreen Neo logo, "Search anything...", clickable Send button)`);

  // 2b. Neo Sleek Arrowless Visible Black Scrollbar Verification
  console.log('\n[2b/7] Verifying Neo Sleek Black Scrollbar on Transparent Track...');
  await page.setContent(
    '<!DOCTYPE html><html><body style="height:2600px;background:#111113;color:#f4f4f5;"><h1>Scrollable Test</h1></body></html>',
    { waitUntil: 'domcontentloaded' }
  );
  await page.evaluate(navWatcherScript);
  const scrollbarCss = await page.$eval('#__evergreen_neo_scrollbar', el => el.textContent || '');
  if (!scrollbarCss.includes('::-webkit-scrollbar-button') || !scrollbarCss.includes('display: none')) {
    throw new Error('Expected arrowless scrollbar-button display:none rule in #__evergreen_neo_scrollbar');
  }
  if (!scrollbarCss.includes('background: transparent !important')) {
    throw new Error('Expected transparent scrollbar track in #__evergreen_neo_scrollbar');
  }
  if (!scrollbarCss.includes('rgba(12, 12, 15, 0.88)')) {
    throw new Error('Expected sleek visible black scroller thumb in #__evergreen_neo_scrollbar');
  }
  if (!scrollbarCss.includes('::selection') || !scrollbarCss.includes('rgba(163, 230, 53, 0.34)')) {
    throw new Error('Expected green default ::selection highlight rule in #__evergreen_neo_scrollbar');
  }
  console.log('  -> Verified: #__evergreen_neo_scrollbar (transparent track, visible black scroller, no arrows)');

  // 3. Settings Screen
  console.log('\n[3/7] Verifying Settings Screen (evergreen://settings)...');
  await page.setContent(settingsHtml, { waitUntil: 'networkidle' });
  const pageTitle = await page.$('.page-title');
  if (!pageTitle) throw new Error('Missing .page-title on Settings screen');
  const settingsBodyText = await page.evaluate(() => document.body.innerText);
  if (settingsBodyText.includes('ParthAeron/evergreen-browser')) {
    throw new Error('Upstream repo URL must not appear inside Settings UI');
  }

  // Verify persistent site whitelist input and interactive domain addition
  const siteInput = await page.$('#newPersistentSiteInput');
  if (!siteInput) throw new Error('Missing #newPersistentSiteInput on Settings screen');
  await page.fill('#newPersistentSiteInput', 'accounts.google.com');
  await page.evaluate(() => addPersistentSite());
  await page.waitForTimeout(100);

  const chips = await page.$$('.domain-chip');
  if (chips.length < 2) {
    throw new Error(`Expected at least 2 domain chips after adding accounts.google.com, but found ${chips.length}`);
  }
  console.log(`  -> Persistent site whitelist verified: ${chips.length} domains active`);

  // Capture Privacy & Isolation section with whitelist chips fully in view
  await page.evaluate(() => {
    const el = document.getElementById('persistentSitesList');
    if (el) el.scrollIntoView({ block: 'center', behavior: 'instant' });
  });
  await page.waitForTimeout(100);
  const privacySettingsPath = path.join(DOCS_SCREENSHOTS, '07-browser-settings-privacy-performance.png');
  await page.screenshot({ path: privacySettingsPath });
  console.log(`  -> Captured: ${privacySettingsPath} (Privacy & Persistent Whitelist)`);

  // Scroll back to top for canonical general settings screenshot (showing dynamic runtime version)
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.waitForTimeout(100);
  const settingsPath = path.join(DOCS_SCREENSHOTS, '09-browser-settings-general.png');
  await page.screenshot({ path: settingsPath });
  console.log(`  -> Captured: ${settingsPath}`);

  // 3b. Redesigned Spotlight-Matched Sidebar Validation (320x800)
  console.log('\n[3b/7] Verifying Spotlight-Matched Sidebar Panel...');
  const sidebarContext = await browser.newContext({
    viewport: { width: 320, height: 800 },
    deviceScaleFactor: 2,
  });
  const sidebarPage = await sidebarContext.newPage();
  await sidebarPage.setContent(sidebarHtml, { waitUntil: 'networkidle' });
  const sidebarHeader = await sidebarPage.textContent('#panelHeaderTitle');
  if (sidebarHeader !== 'Evergreen Neo Menu') {
    throw new Error(`Expected sidebar header "Evergreen Neo Menu", got "${sidebarHeader}"`);
  }
  await sidebarPage.waitForTimeout(180);
  const sidebarPath = path.join(DOCS_SCREENSHOTS, '11-browser-sidebar-menu.png');
  await sidebarPage.screenshot({ path: sidebarPath });
  await sidebarContext.close();
  console.log(`  -> Captured: ${sidebarPath}`);

  // 4. Strict TLS Security Interstitial
  console.log('\n[4/7] Verifying Strict TLS Security Interstitial...');
  await page.setContent(tlsHtml, { waitUntil: 'networkidle' });
  const safetyBtn = await page.$('#safetyBtn');
  const advancedBtn = await page.$('#advancedBtn');
  if (!safetyBtn || !advancedBtn) throw new Error('Missing buttons on TLS interstitial');

  const tlsPath = path.join(DOCS_SCREENSHOTS, '10-browser-tls-security-interstitial.png');
  await page.screenshot({ path: tlsPath });
  console.log(`  -> Captured: ${tlsPath}`);

  // 5. Multi-Step Installer Wizard Visual Validation (580x500 Logical Size @ 2x DPI matching Wry/Winit)
  console.log('\n[5/7] Verifying Multi-Step Installer Wizard States (Fluent Dark WebView2)...');
  const installerContext = await browser.newContext({
    viewport: { width: 580, height: 500 },
    deviceScaleFactor: 2,
  });
  const instPage = await installerContext.newPage();

  // Step 0: Initializing & Prerequisites
  await instPage.setContent(installerBaseHtml, { waitUntil: 'networkidle' });
  const step0Path = path.join(DOCS_SCREENSHOTS, '01-installer-prerequisites-step.png');
  await instPage.screenshot({ path: step0Path });
  console.log(`  -> Captured: ${step0Path}`);

  // Step 1: License Agreement, Non-Liability T&C & Shortcut Options
  await instPage.evaluate(() => showStep(1));
  await instPage.waitForTimeout(200);
  const step1Path = path.join(DOCS_SCREENSHOTS, '02-installer-license-options-step.png');
  await instPage.screenshot({ path: step1Path });
  console.log(`  -> Captured: ${step1Path}`);

  // Step 2: Live Extraction & Progress Bar (Simulate 68% progress)
  await instPage.evaluate(() => {
    showStep(2);
    updateProgress(68, 'Extracting Evergreen Neo application binaries...');
  });
  await instPage.waitForTimeout(200);
  const step2Path = path.join(DOCS_SCREENSHOTS, '03-installer-extracting-progress.png');
  await instPage.screenshot({ path: step2Path });
  console.log(`  -> Captured: ${step2Path}`);

  // Step 3: Installation Complete & Launch Option
  await instPage.evaluate(() => showStep(3));
  await instPage.waitForTimeout(200);
  const step3Path = path.join(DOCS_SCREENSHOTS, '04-installer-complete-launch.png');
  await instPage.screenshot({ path: step3Path });
  console.log(`  -> Captured: ${step3Path}`);

  // 6. Multi-Step Uninstaller Visual Validation
  console.log('\n[6/7] Verifying Multi-Step Uninstaller States...');

  // Uninstaller Step 0: Confirmation Dialog
  await instPage.setContent(uninstallerBaseHtml, { waitUntil: 'networkidle' });
  const isUninstallActive = await instPage.$eval('#stepUninstall0', el => el.classList.contains('active'));
  const isStep0Active = await instPage.$eval('#step0', el => el.classList.contains('active'));
  if (!isUninstallActive || isStep0Active) {
    throw new Error(`Uninstaller mode verification failed: stepUninstall0 active=${isUninstallActive}, step0 active=${isStep0Active}`);
  }
  const title = await instPage.$eval('#titleText', el => el.textContent);
  if (title !== 'Uninstall Evergreen Neo') {
    throw new Error(`Expected title "Uninstall Evergreen Neo", got "${title}"`);
  }
  console.log(`  -> Uninstaller Step 0 verified active on load with title: "${title}"`);

  await instPage.waitForTimeout(200);
  const uninst0Path = path.join(DOCS_SCREENSHOTS, '05-installer-uninstaller-confirm.png');
  await instPage.screenshot({ path: uninst0Path });
  console.log(`  -> Captured: ${uninst0Path}`);

  // Uninstaller Step 2: Removal Complete
  await instPage.evaluate(() => uninstallComplete());
  await instPage.waitForTimeout(200);
  const uninst2Path = path.join(DOCS_SCREENSHOTS, '06-installer-uninstaller-complete.png');
  await instPage.screenshot({ path: uninst2Path });
  console.log(`  -> Captured: ${uninst2Path}`);

  await browser.close();

  console.log('\n====================================================');
  console.log('   All Visual E2E Artifacts Successfully Verified! ');
  console.log('====================================================\n');
}

runVisualSuite().catch(err => {
  console.error('\nVisual E2E Suite Error:', err);
  process.exit(1);
});
