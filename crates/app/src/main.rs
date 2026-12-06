#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Evergreen Neo — Main Application Entrypoint

mod accelerator;
mod cert;
mod chrome;
mod home_ui;
mod settings_ui;
mod sidebar_ui;
mod window;

use chrome::{create_bounds, get_chrome_html, get_trigger_html, normalize_url, CHROME_HEIGHT};
use evergreen_core::env::{detect_webview2_runtime, is_process_elevated};
use evergreen_core::ipc::{HostToUiMessage, UiToHostMessage};
use evergreen_core::neo::{
    build_theme_injection_script, load_safe_theme_css, TopGestureConfig, TopGestureState,
    TopGestureTracker,
};
use evergreen_core::tabs::{TabId, TabManager, TabState};
use evergreen_core::updater::run_local_command;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};
use wry::{WebView, WebViewBuilder};

const NAV_WATCHER_SCRIPT: &str = r#"
(() => {
  let lastUrl = location.href;
  let lastTitle = document.title;
  function notifyNav() {
    const curUrl = location.href;
    const curTitle = document.title;
    if (curUrl !== lastUrl || (curTitle && curTitle !== lastTitle)) {
      lastUrl = curUrl;
      lastTitle = curTitle;
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          action: 'PageNavigated',
          payload: { url: curUrl, title: curTitle }
        }));
      }
    }
  }
  window.addEventListener('popstate', () => { setTimeout(notifyNav, 0); setTimeout(notifyNav, 50); });
  window.addEventListener('pageshow', () => { setTimeout(notifyNav, 0); setTimeout(notifyNav, 50); });
  window.addEventListener('hashchange', () => { setTimeout(notifyNav, 0); });
  const origPush = history.pushState;
  history.pushState = function() {
    origPush.apply(this, arguments);
    setTimeout(notifyNav, 0);
  };
  const origReplace = history.replaceState;
  history.replaceState = function() {
    origReplace.apply(this, arguments);
    setTimeout(notifyNav, 0);
  };
  if (window.MutationObserver) {
    const titleEl = document.querySelector('title');
    if (titleEl) {
      new MutationObserver(() => notifyNav()).observe(titleEl, { childList: true, characterData: true, subtree: true });
    }
  }

  // Bottom Status Link Preview Bubble
  let previewTooltip = null;
  function ensureTooltip() {
    if (!previewTooltip) {
      previewTooltip = document.createElement('div');
      previewTooltip.id = '__evergreen_status_bubble';
      previewTooltip.style.cssText = 'position:fixed;bottom:8px;left:10px;max-width:550px;padding:4px 10px;background:rgba(10,10,12,0.96);backdrop-filter:blur(8px);border:1px solid rgba(255,255,255,0.08);border-radius:6px;color:#e4e4e7;font-size:11px;font-family:system-ui,-apple-system,sans-serif;z-index:2147483647;pointer-events:none;display:none;box-shadow:0 4px 14px rgba(0,0,0,0.55);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;transition:opacity 0.1s ease;';
      document.documentElement.appendChild(previewTooltip);
    }
    return previewTooltip;
  }

  document.addEventListener('mouseover', (e) => {
    const a = e.target.closest('a');
    if (a && a.href) {
      const tip = ensureTooltip();
      tip.textContent = a.href;
      tip.style.display = 'block';
    }
  });

  document.addEventListener('mouseout', (e) => {
    const a = e.target.closest('a');
    if (a) {
      const tip = ensureTooltip();
      tip.style.display = 'none';
    }
  });

  // Evergreen Neo sleek, arrowless, visible black scrollbars on transparent tracks
  function injectNeoScrollbarCss() {
    const root = document.head || document.documentElement;
    if (!root || document.getElementById('__evergreen_neo_scrollbar')) return;
    const style = document.createElement('style');
    style.id = '__evergreen_neo_scrollbar';
    style.textContent = [
      '::selection, *::selection { background: rgba(163, 230, 53, 0.34) !important; color: inherit !important; }',
      'html::-webkit-scrollbar, *::-webkit-scrollbar { width: 9px !important; height: 9px !important; background: transparent !important; }',
      'html::-webkit-scrollbar-track, *::-webkit-scrollbar-track, html::-webkit-scrollbar-corner, *::-webkit-scrollbar-corner { background: transparent !important; border: none !important; }',
      'html::-webkit-scrollbar-button, *::-webkit-scrollbar-button, html::-webkit-scrollbar-button:single-button, *::-webkit-scrollbar-button:single-button, html::-webkit-scrollbar-button:double-button, *::-webkit-scrollbar-button:double-button { display: none !important; width: 0 !important; height: 0 !important; background: transparent !important; }',
      'html::-webkit-scrollbar-thumb, *::-webkit-scrollbar-thumb { background: rgba(12, 12, 15, 0.88) !important; border-radius: 999px !important; border: 2px solid transparent !important; background-clip: padding-box !important; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16) !important; }',
      'html::-webkit-scrollbar-thumb:hover, *::-webkit-scrollbar-thumb:hover { background: rgba(6, 6, 8, 0.96) !important; border: 2px solid transparent !important; background-clip: padding-box !important; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.28) !important; }'
    ].join('\n');
    root.appendChild(style);
  }
  injectNeoScrollbarCss();
  document.addEventListener('DOMContentLoaded', injectNeoScrollbarCss, { once: true });
})();
"#;

#[derive(Debug)]
pub(crate) enum BrowserEvent {
    Ipc(WindowId, UiToHostMessage),
    TabTitleChanged(WindowId, TabId, String),
    TabNavigated(WindowId, TabId, String),
    HistoryChanged(WindowId, TabId, bool, bool),
    CommandDone(String, bool, String),
    Shortcut(WindowId, String),
    DownloadProgress {
        download_id: u64,
        filename: String,
        received_bytes: i64,
        total_bytes: i64,
        state: String,
    },
    PermissionPrompt {
        window_id: WindowId,
        permission_id: u64,
        origin: String,
        permission_kind: String,
    },
    TabCrashed(WindowId, TabId, i32),
    ServerCertificateError {
        window_id: WindowId,
        tab_id: TabId,
        request_uri: String,
        error_status: i32,
    },
    ContextMenuRequested(accelerator::ContextMenuPayload),
    EdgeCursorTick,
}

struct WindowContext {
    id: WindowId,
    window: Arc<Window>,
    tab_manager: TabManager,
    chrome_webview: Option<WebView>,
    trigger_webview: Option<WebView>,
    sidebar_webview: Option<WebView>,
    is_sidebar_open: bool,
    sidebar_mode: String,
    tabs: HashMap<TabId, WebView>,
    tab_persisted: HashMap<TabId, bool>,
    window_width: f64,
    window_height: f64,
    find_bar_open: bool,
    permission_bar_open: bool,
    context_menu_open: bool,
    neo_state: evergreen_core::neo::NeoOverlayState,
    command_bar_hide_at_ms: Option<u64>,
    top_tracker: TopGestureTracker,
    top_config: TopGestureConfig,
    top_gesture_highlighted: bool,
    escape_capture: Arc<AtomicBool>,
    custom_theme_script: Option<String>,
}

impl WindowContext {
    pub fn sync_escape_capture(&self) {
        let capture = self.context_menu_open
            || self.neo_state.should_capture_escape(
                self.is_sidebar_open,
                self.find_bar_open,
                self.permission_bar_open,
            );
        self.escape_capture.store(capture, Ordering::Release);
    }

    pub fn current_chrome_height(&self) -> f64 {
        CHROME_HEIGHT
    }

    pub fn update_layout(&self) {
        let chrome_h = self.current_chrome_height();
        let content_width = if self.is_sidebar_open {
            (self.window_width - 320.0).max(1.0)
        } else {
            self.window_width
        };

        let content_bounds = create_bounds(
            0.0,
            chrome_h,
            content_width,
            (self.window_height - chrome_h).max(1.0),
        );
        for wv in self.tabs.values() {
            let _ = wv.set_bounds(content_bounds);
        }

        if self.is_sidebar_open {
            if let Some(sidebar) = &self.sidebar_webview {
                let sidebar_bounds = create_bounds(
                    content_width,
                    chrome_h,
                    320.0,
                    (self.window_height - chrome_h).max(1.0),
                );
                let _ = sidebar.set_bounds(sidebar_bounds);
                accelerator::bring_webview_to_top(sidebar, false);
            }
        }

        if let Some(chrome) = &self.chrome_webview {
            if self.neo_state.command_bar_open || self.context_menu_open {
                let overlay_bounds = create_bounds(
                    0.0,
                    0.0,
                    self.window_width.max(1.0),
                    self.window_height.max(1.0),
                );
                let _ = chrome.set_bounds(overlay_bounds);
                let _ = chrome.set_visible(true);
                accelerator::bring_webview_to_top(chrome, true);
            } else if self.find_bar_open && self.permission_bar_open {
                let capsule_w = (self.window_width - 24.0).max(200.0);
                let strip_bounds = create_bounds(12.0, 12.0, capsule_w, 102.0);
                let _ = chrome.set_bounds(strip_bounds);
                let _ = chrome.set_visible(true);
                accelerator::bring_webview_to_top(chrome, false);
            } else if self.find_bar_open {
                let capsule_w = 360.0_f64.min((self.window_width - 24.0).max(160.0));
                let capsule_x = (self.window_width - capsule_w - 12.0).max(12.0);
                let strip_bounds = create_bounds(capsule_x, 12.0, capsule_w, 48.0);
                let _ = chrome.set_bounds(strip_bounds);
                let _ = chrome.set_visible(true);
                accelerator::bring_webview_to_top(chrome, false);
            } else if self.permission_bar_open {
                let capsule_w = 460.0_f64.min((self.window_width - 24.0).max(200.0));
                let capsule_x = ((self.window_width - capsule_w) * 0.5).max(12.0);
                let strip_bounds = create_bounds(capsule_x, 12.0, capsule_w, 48.0);
                let _ = chrome.set_bounds(strip_bounds);
                let _ = chrome.set_visible(true);
                accelerator::bring_webview_to_top(chrome, false);
            } else if self.command_bar_hide_at_ms.is_none() {
                let _ = chrome.set_visible(false);
            }
        }

        if let Some(trigger) = &self.trigger_webview {
            let strip_bounds = create_bounds(0.0, 0.0, self.window_width.max(1.0), chrome_h);
            let _ = trigger.set_bounds(strip_bounds);
            let _ = trigger.set_visible(true);
            if !self.neo_state.command_bar_open
                && !self.context_menu_open
                && !self.find_bar_open
                && !self.permission_bar_open
            {
                accelerator::bring_webview_to_top(trigger, false);
            }
        }
    }

    pub fn set_gesture_highlighted(&mut self, highlighted: bool) {
        if self.top_gesture_highlighted != highlighted {
            self.top_gesture_highlighted = highlighted;
            if let Some(trigger) = &self.trigger_webview {
                let _ = trigger.evaluate_script(&format!(
                    "if (window.__setGestureHighlight) {{ window.__setGestureHighlight({}); }}",
                    highlighted
                ));
            }
        }
    }

    pub fn tick_edge_trigger(&mut self, now_ms: u64) -> bool {
        let cursor_state = accelerator::query_window_cursor_state(&self.window);
        let Some((cx, cy, pointer_pressed)) = cursor_state else {
            self.set_gesture_highlighted(false);
            if !self.neo_state.command_bar_open {
                self.top_tracker.reset();
            }
            return false;
        };

        let next = self.top_tracker.update(
            Some((cx, cy)),
            (self.window_width, self.window_height),
            now_ms,
            true,
            self.neo_state.command_bar_open,
            false,
            pointer_pressed,
            &self.top_config,
        );

        match next {
            TopGestureState::HandleIdle | TopGestureState::WaitPointerExit => {
                self.set_gesture_highlighted(false);
            }
            TopGestureState::HandleHovering { .. } => {
                self.set_gesture_highlighted(true);
            }
            TopGestureState::BarOpen { .. } => {
                self.set_gesture_highlighted(false);
                if !self.neo_state.command_bar_open {
                    self.open_command_bar();
                }
            }
        }

        true
    }

    pub fn sync_command_bar_state(&self, open: bool) {
        if let Some(chrome) = &self.chrome_webview {
            let msg = HostToUiMessage::CommandBarStateSync { open };
            if let Ok(json_str) = serde_json::to_string(&msg) {
                let script = format!(
                    "if (window.__commandBarState) {{ window.__commandBarState({}); }}",
                    json_str
                );
                let _ = chrome.evaluate_script(&script);
            }
        }
    }

    pub fn open_command_bar(&mut self) {
        if self.context_menu_open {
            self.close_context_menu(true);
        }
        self.set_gesture_highlighted(false);
        self.top_tracker.wait_until_exit();
        self.command_bar_hide_at_ms = None;
        self.neo_state.command_bar_open = true;
        self.sync_escape_capture();
        self.update_layout();
        self.sync_ui_state();
        self.sync_command_bar_state(true);
        if let Some(chrome) = &self.chrome_webview {
            accelerator::wake_webview(chrome);
            accelerator::focus_webview(chrome);
        }
    }

    pub fn open_context_menu(
        &mut self,
        payload: accelerator::ContextMenuPayload,
        search_engine_name: &str,
    ) {
        if self.tab_manager.active_tab().map(|t| t.id) != Some(payload.tab_id) {
            return;
        }
        let chrome_h = self.current_chrome_height();
        let (x, y) = match accelerator::query_window_cursor_state(&self.window) {
            Some((cx, cy, _))
                if cx >= 0.0
                    && cx <= self.window_width
                    && cy >= chrome_h
                    && cy <= self.window_height =>
            {
                (cx, cy)
            }
            _ => (
                payload.loc_x.max(0) as f64,
                (payload.loc_y.max(0) as f64) + chrome_h,
            ),
        };

        let (can_go_back, can_go_forward) = self
            .tab_manager
            .active_tab()
            .map(|t| (t.can_go_back, t.can_go_forward))
            .unwrap_or((false, false));

        self.set_gesture_highlighted(false);
        self.command_bar_hide_at_ms = None;
        self.context_menu_open = true;
        self.sync_escape_capture();
        self.update_layout();

        if let Some(chrome) = &self.chrome_webview {
            let json = serde_json::json!({
                "x": x,
                "y": y,
                "pageUri": payload.page_uri,
                "linkUri": payload.link_uri,
                "sourceUri": payload.source_uri,
                "selectionText": payload.selection_text,
                "isEditable": payload.is_editable,
                "targetKind": payload.target_kind,
                "canGoBack": can_go_back,
                "canGoForward": can_go_forward,
                "searchEngineName": search_engine_name,
            });
            let script = format!(
                "if (window.__openContextMenu) {{ window.__openContextMenu({}); }}",
                json
            );
            let _ = chrome.evaluate_script(&script);
            accelerator::wake_webview(chrome);
            accelerator::focus_webview(chrome);
        }
    }

    pub fn close_context_menu(&mut self, immediate: bool) {
        if !self.context_menu_open {
            return;
        }
        self.context_menu_open = false;
        self.sync_escape_capture();
        if let Some(chrome) = &self.chrome_webview {
            let _ = chrome
                .evaluate_script("if (window.__closeContextMenu) { window.__closeContextMenu(); }");
        }
        if immediate
            || self.neo_state.command_bar_open
            || self.find_bar_open
            || self.permission_bar_open
        {
            self.command_bar_hide_at_ms = None;
        } else {
            self.command_bar_hide_at_ms = Some(BrowserApp::now_millis().saturating_add(115));
        }
        self.update_layout();
        if let Some(active) = self.tab_manager.active_tab() {
            if let Some(wv) = self.tabs.get(&active.id) {
                accelerator::focus_webview(wv);
            }
        }
    }

    pub fn close_command_bar(&mut self) {
        if !self.neo_state.command_bar_open {
            return;
        }
        self.neo_state.command_bar_open = false;
        self.top_tracker.wait_until_exit();
        self.sync_escape_capture();
        self.sync_command_bar_state(false);
        if !self.find_bar_open && !self.permission_bar_open {
            self.command_bar_hide_at_ms = Some(BrowserApp::now_millis().saturating_add(125));
        } else {
            self.command_bar_hide_at_ms = None;
        }
        self.update_layout();
        if let Some(active) = self.tab_manager.active_tab() {
            if let Some(wv) = self.tabs.get(&active.id) {
                accelerator::focus_webview(wv);
            }
        }
    }

    pub fn process_pending_command_bar_hide(&mut self, now_ms: u64) {
        if let Some(hide_at) = self.command_bar_hide_at_ms {
            if now_ms >= hide_at {
                self.command_bar_hide_at_ms = None;
                self.update_layout();
            }
        }
    }

    pub fn toggle_command_bar(&mut self) {
        if self.neo_state.command_bar_open {
            self.close_command_bar();
        } else {
            self.open_command_bar();
        }
    }

    pub fn sync_ui_state(&self) {
        if let Some(chrome) = &self.chrome_webview {
            let sync_msg = HostToUiMessage::TabStateSync {
                tabs: self.tab_manager.tabs().to_vec(),
                active_tab_id: self.tab_manager.active_tab().map(|t| t.id),
            };
            if let Ok(json_str) = serde_json::to_string(&sync_msg) {
                let script = format!(
                    "if (window.__shellUpdate) {{ window.__shellUpdate({}); }}",
                    json_str
                );
                let _ = chrome.evaluate_script(&script);
            }
        }
    }

    pub fn sync_zoom(&self, factor: f64) {
        if let Some(chrome) = &self.chrome_webview {
            let _ = chrome.evaluate_script(&format!(
                "if (window.__syncZoom) {{ window.__syncZoom({}); }}",
                factor
            ));
        }
        if let Some(sidebar) = &self.sidebar_webview {
            let _ = sidebar.evaluate_script(&format!(
                "if (window.__syncZoom) {{ window.__syncZoom({}); }}",
                factor
            ));
        }
    }

    pub fn get_active_zoom(&self) -> f64 {
        #[cfg(target_os = "windows")]
        {
            if let Some(active) = self.tab_manager.active_tab() {
                if let Some(wv) = self.tabs.get(&active.id) {
                    use wry::WebViewExtWindows;
                    unsafe {
                        let controller = wv.controller();
                        let mut factor = 1.0;
                        if controller.ZoomFactor(&mut factor).is_ok() {
                            return factor;
                        }
                    }
                }
            }
        }
        1.0
    }

    pub fn set_active_zoom(&self, factor: f64) {
        let clamped = (factor * 100.0).round() / 100.0;
        let clamped = clamped.clamp(0.25, 3.0);
        #[cfg(target_os = "windows")]
        {
            if let Some(active) = self.tab_manager.active_tab() {
                if let Some(wv) = self.tabs.get(&active.id) {
                    use wry::WebViewExtWindows;
                    unsafe {
                        let controller = wv.controller();
                        let _ = controller.SetZoomFactor(clamped);
                    }
                }
            }
        }
        self.sync_zoom(clamped);
    }

    pub fn handle_find_in_page(&self, query: &str, forward: bool) {
        if let Some(active) = self.tab_manager.active_tab() {
            if let Some(wv) = self.tabs.get(&active.id) {
                let escaped_query = query
                    .replace('\\', "\\\\")
                    .replace('\'', "\\'")
                    .replace('\n', " ");
                let script = format!(
                    r#"
                    (() => {{
                        const q = '{escaped_query}';
                        if (!q) return;
                        const found = window.find(q, false, !{forward}, true, false, false, false);
                        const bodyText = document.body ? document.body.innerText : '';
                        let count = 0;
                        if (bodyText && q) {{
                            const re = new RegExp(q.replace(/[.*+?^${{}}()|[\]\\]/g, '\\$&'), 'gi');
                            const matches = bodyText.match(re);
                            count = matches ? matches.length : 0;
                        }}
                        const current = (found && count > 0) ? 1 : (count > 0 ? 1 : 0);
                        if (window.ipc) {{
                            window.ipc.postMessage(JSON.stringify({{
                                action: 'FindResult',
                                payload: {{ current, total: count }}
                            }}));
                        }}
                    }})();
                    "#
                );
                let _ = wv.evaluate_script(&script);
            }
        }
    }

    pub fn handle_close_find_in_page(&self) {
        if let Some(active) = self.tab_manager.active_tab() {
            if let Some(wv) = self.tabs.get(&active.id) {
                let _ = wv.evaluate_script(
                    "if (window.getSelection) { window.getSelection().removeAllRanges(); }",
                );
            }
        }
    }

    pub fn ensure_sidebar_webview(
        &mut self,
        proxy: EventLoopProxy<BrowserEvent>,
    ) -> Result<(), wry::Error> {
        if self.sidebar_webview.is_none() {
            let window = self.window.clone();
            let chrome_h = self.current_chrome_height();
            let content_width = (self.window_width - 320.0).max(1.0);
            let sidebar_bounds = create_bounds(
                content_width,
                chrome_h,
                320.0,
                (self.window_height - chrome_h).max(1.0),
            );
            let proxy_ipc = proxy.clone();
            let win_id = self.id;
            let mut sb_builder = WebViewBuilder::new()
                .with_bounds(sidebar_bounds)
                .with_html(sidebar_ui::SIDEBAR_HTML.as_str())
                .with_transparent(true)
                .with_background_color((10, 10, 12, 255))
                .with_navigation_handler(|nav_url| {
                    nav_url == "about:blank" || nav_url.starts_with("data:text/html")
                })
                .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
                .with_devtools(true)
                .with_ipc_handler(move |req: wry::http::Request<String>| {
                    if let Ok(msg) = serde_json::from_str::<UiToHostMessage>(req.body()) {
                        let _ = proxy_ipc.send_event(BrowserEvent::Ipc(win_id, msg));
                    }
                });
            if let Some(theme_script) = &self.custom_theme_script {
                sb_builder = sb_builder.with_initialization_script(theme_script);
            }
            let wv = sb_builder.build_as_child(window.as_ref())?;

            accelerator::attach_accelerator_keys(&wv, win_id, proxy, self.escape_capture.clone());
            accelerator::disable_default_context_menu(&wv);
            self.sidebar_webview = Some(wv);
        }
        Ok(())
    }

    pub fn update_sidebar_sync(&self, cert_cache: &cert::CertificateCache) {
        if let Some(sidebar) = &self.sidebar_webview {
            let active = self.tab_manager.active_tab();
            let url = active.map(|t| t.url.clone()).unwrap_or_default();
            let sec_info = cert_cache.query_or_default(&url);

            let sync_msg = HostToUiMessage::SidebarStateSync {
                open: self.is_sidebar_open,
                mode: self.sidebar_mode.clone(),
                security_info: Some(Box::new(sec_info)),
            };

            if let Ok(json_str) = serde_json::to_string(&sync_msg) {
                let script = format!(
                    "if (window.__sidebarSync) {{ window.__sidebarSync({}); }}",
                    json_str
                );
                let _ = sidebar.evaluate_script(&script);
            }
        }
    }

    pub fn open_sidebar(
        &mut self,
        mode: &str,
        cert_cache: &cert::CertificateCache,
        proxy: EventLoopProxy<BrowserEvent>,
    ) {
        self.is_sidebar_open = true;
        self.sidebar_mode = mode.to_string();

        let _ = self.ensure_sidebar_webview(proxy);
        self.sync_escape_capture();
        self.update_layout();
        if let Some(sidebar) = &self.sidebar_webview {
            let _ = sidebar.set_visible(true);
            accelerator::bring_webview_to_top(sidebar, false);
        }
        self.update_sidebar_sync(cert_cache);
    }

    pub fn close_sidebar(&mut self) {
        self.is_sidebar_open = false;
        self.sync_escape_capture();
        if let Some(sidebar) = &self.sidebar_webview {
            let _ = sidebar.set_visible(false);
        }
        self.update_layout();
    }

    pub fn toggle_sidebar(
        &mut self,
        mode: &str,
        cert_cache: &cert::CertificateCache,
        proxy: EventLoopProxy<BrowserEvent>,
    ) {
        if self.is_sidebar_open && self.sidebar_mode == mode {
            self.close_sidebar();
        } else {
            self.open_sidebar(mode, cert_cache, proxy);
        }
    }

    pub fn switch_to_tab_index(&mut self, idx: usize, cert_cache: &cert::CertificateCache) {
        let tabs = self.tab_manager.tabs();
        if idx < tabs.len() {
            let id = tabs[idx].id;
            self.handle_switch_tab(id, cert_cache);
        }
    }

    pub fn wake_active(&self) {
        if let Some(active) = self.tab_manager.active_tab() {
            if let Some(wv) = self.tabs.get(&active.id) {
                accelerator::wake_webview(wv);
            }
        }
        if let Some(chrome) = &self.chrome_webview {
            accelerator::wake_webview(chrome);
        }
        if self.is_sidebar_open {
            if let Some(sidebar) = &self.sidebar_webview {
                accelerator::wake_webview(sidebar);
            }
        }
    }

    pub fn handle_switch_tab(&mut self, target_id: TabId, cert_cache: &cert::CertificateCache) {
        if self
            .tab_manager
            .switch_tab(target_id, BrowserApp::now_secs())
        {
            for (id, wv) in &self.tabs {
                if *id == target_id {
                    let _ = wv.set_visible(true);
                    accelerator::wake_webview(wv);
                    accelerator::focus_webview(wv);
                } else {
                    let _ = wv.set_visible(false);
                }
            }
            self.update_layout();
            self.sync_ui_state();
            self.update_sidebar_sync(cert_cache);
            self.sync_zoom(self.get_active_zoom());
        }
    }
}

/// Tab ids whose current document is an app-owned internal page (`evergreen://...`).
/// Internal pages are trusted; remote pages loaded in the same WebView are not.
static INTERNAL_TABS: Mutex<Option<HashSet<TabId>>> = Mutex::new(None);

fn set_tab_internal(tab_id: TabId, internal: bool) {
    if let Ok(mut guard) = INTERNAL_TABS.lock() {
        let set = guard.get_or_insert_with(HashSet::new);
        if internal {
            set.insert(tab_id);
        } else {
            set.remove(&tab_id);
        }
    }
}

fn is_tab_internal(tab_id: TabId) -> bool {
    INTERNAL_TABS
        .lock()
        .map(|guard| {
            guard
                .as_ref()
                .map(|set| set.contains(&tab_id))
                .unwrap_or(false)
        })
        .unwrap_or(false)
}

/// Messages an untrusted page may send through `window.ipc`.
///
/// Everything else (settings, native dialogs, process launches, history and
/// window manipulation) is reserved for the app-owned chrome/sidebar UI.
fn is_allowed_from_content(msg: &UiToHostMessage) -> bool {
    matches!(
        msg,
        UiToHostMessage::PageNavigated { .. }
            | UiToHostMessage::FindResult { .. }
            | UiToHostMessage::BypassCertificateError { .. }
    )
}

/// Validate a `BypassCertificateError` payload coming from page content.
///
/// Returns the canonical host only when the host is well formed, the URL scheme is
/// HTTP(S), and both agree on the same host.
fn validate_cert_bypass(host: &str, url: &str) -> Result<String, &'static str> {
    let Some(safe_host) = cert::sanitize_host(host) else {
        return Err("invalid host");
    };
    let target = wry::http::Uri::try_from(url).map_err(|_| "invalid url")?;
    if !matches!(target.scheme_str(), Some("http") | Some("https")) {
        return Err("unsupported scheme");
    }
    match target.host() {
        Some(target_host) if target_host.eq_ignore_ascii_case(&safe_host) => Ok(safe_host),
        _ => Err("host/url mismatch"),
    }
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn sanitize_data_uri_fragment(html: &str) -> String {
    html.replace('%', "%25")
        .replace('#', "%23")
        .replace('\n', "%0A")
        .replace('\r', "")
}

/// Resolve a caller-supplied tab URL through the same scheme validator used by the
/// address bar. Anything that fails validation falls back to the new tab page.
fn resolve_tab_url(raw: Option<String>, search_template: &str) -> String {
    raw.and_then(|value| normalize_url(&value, search_template).ok())
        .unwrap_or_else(|| "evergreen://newtab".to_string())
}

pub(crate) fn extract_host(url: &str) -> Option<String> {
    let after_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = after_scheme.split('/').next()?.split(':').next()?;
    if host.contains('.') {
        Some(host.to_string())
    } else {
        None
    }
}

fn get_data_directory() -> std::path::PathBuf {
    let exe_dir = std::env::current_exe()
        .map(|p| p.parent().unwrap_or(&p).to_path_buf())
        .unwrap_or_else(|_| std::path::PathBuf::from("."));
    let args: Vec<String> = std::env::args().collect();
    evergreen_core::env::resolve_data_directory(&exe_dir, &args)
}

fn get_settings_path() -> std::path::PathBuf {
    get_data_directory().join("settings.json")
}

struct BrowserApp {
    windows: HashMap<WindowId, WindowContext>,
    proxy: EventLoopProxy<BrowserEvent>,
    cert_cache: cert::CertificateCache,
    runtime_version: String,
    modifiers: ModifiersState,
    settings: evergreen_core::settings::Settings,
    plugins: evergreen_core::plugins::PluginRegistry,
    next_tab_id: AtomicU64,
    allowed_cert_hosts: Arc<std::sync::Mutex<std::collections::HashSet<String>>>,
    cursor_poll_active: Arc<AtomicBool>,
    cursor_poll_wake: Arc<(Mutex<bool>, Condvar)>,
    custom_theme_script: Option<String>,
}

fn load_overlay_theme_script() -> Option<String> {
    let data_dir = get_data_directory();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let css = load_safe_theme_css(&data_dir)
        .or_else(|| exe_dir.as_deref().and_then(load_safe_theme_css))?;
    let raw_script = build_theme_injection_script(&css)?;
    Some(format!(
        "if (document.head) {{ {raw_script} }} else {{ document.addEventListener('DOMContentLoaded', () => {{ {raw_script} }}); }}"
    ))
}

impl BrowserApp {
    fn new(proxy: EventLoopProxy<BrowserEvent>, runtime_version: String) -> Self {
        let settings_path = get_settings_path();
        let settings =
            evergreen_core::settings::Settings::load_from_path(&settings_path).unwrap_or_default();
        let mut plugins = evergreen_core::plugins::PluginRegistry::new();
        plugins.register(evergreen_core::plugins::FeaturePlugin::new(
            evergreen_core::plugins::PluginMetadata {
                id: "find_in_page".to_string(),
                name: "Find in Page".to_string(),
                version: "1.0.0".to_string(),
                description: "Expandable in-page text search tray".to_string(),
                author: "Evergreen Team".to_string(),
                is_core: false,
                enabled_by_default: true,
            },
            |s| s.features.enable_find_in_page,
        ));
        plugins.register(evergreen_core::plugins::FeaturePlugin::new(
            evergreen_core::plugins::PluginMetadata {
                id: "downloads_manager".to_string(),
                name: "Downloads Manager".to_string(),
                version: "1.0.0".to_string(),
                description: "Toolbar progress ring and drawer manager".to_string(),
                author: "Evergreen Team".to_string(),
                is_core: false,
                enabled_by_default: true,
            },
            |s| s.features.enable_downloads_manager,
        ));
        plugins.register(evergreen_core::plugins::FeaturePlugin::new(
            evergreen_core::plugins::PluginMetadata {
                id: "link_preview".to_string(),
                name: "Link Destination Preview (Status Bubble)".to_string(),
                version: "1.0.0".to_string(),
                description: "Bottom-left destination URL capsule when hovering hyperlinks"
                    .to_string(),
                author: "Evergreen Team".to_string(),
                is_core: false,
                enabled_by_default: true,
            },
            |s| s.features.enable_link_preview,
        ));
        plugins.register(evergreen_core::plugins::FeaturePlugin::new(
            evergreen_core::plugins::PluginMetadata {
                id: "tab_gestures".to_string(),
                name: "Tab Gestures & Detach".to_string(),
                version: "1.0.0".to_string(),
                description: "Tab dragging, reordering, and multi-window migration".to_string(),
                author: "Evergreen Team".to_string(),
                is_core: false,
                enabled_by_default: true,
            },
            |s| s.features.enable_tab_gestures,
        ));
        plugins.register(evergreen_core::plugins::FeaturePlugin::new(
            evergreen_core::plugins::PluginMetadata {
                id: "zoom_controls".to_string(),
                name: "Zoom Controls & Badge".to_string(),
                version: "1.0.0".to_string(),
                description: "Custom zoom badge, reset dialog, and scale shortcuts".to_string(),
                author: "Evergreen Team".to_string(),
                is_core: false,
                enabled_by_default: true,
            },
            |s| s.features.enable_zoom_controls,
        ));
        plugins.register(evergreen_core::plugins::FeaturePlugin::new(
            evergreen_core::plugins::PluginMetadata {
                id: "permissions_prompt".to_string(),
                name: "Site Permissions Prompt".to_string(),
                version: "1.0.0".to_string(),
                description: "Async permission deferral and user consent bar".to_string(),
                author: "Evergreen Team".to_string(),
                is_core: false,
                enabled_by_default: true,
            },
            |s| s.features.enable_permissions_prompt,
        ));

        let cursor_poll_active = Arc::new(AtomicBool::new(false));
        let cursor_poll_wake = Arc::new((Mutex::new(false), Condvar::new()));

        {
            let poll_active = cursor_poll_active.clone();
            let poll_wake = cursor_poll_wake.clone();
            let poll_proxy = proxy.clone();
            std::thread::spawn(move || loop {
                {
                    let (lock, cvar) = &*poll_wake;
                    if let Ok(mut guard) = lock.lock() {
                        while !poll_active.load(Ordering::Acquire) {
                            *guard = false;
                            guard = match cvar.wait(guard) {
                                Ok(g) => g,
                                Err(_) => return,
                            };
                        }
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(33));
                if poll_active.load(Ordering::Acquire)
                    && poll_proxy.send_event(BrowserEvent::EdgeCursorTick).is_err()
                {
                    break;
                }
            });
        }

        let custom_theme_script = load_overlay_theme_script();

        Self {
            windows: HashMap::new(),
            proxy,
            cert_cache: cert::CertificateCache::new(),
            runtime_version,
            modifiers: ModifiersState::default(),
            settings,
            plugins,
            next_tab_id: AtomicU64::new(1),
            allowed_cert_hosts: Arc::new(std::sync::Mutex::new(std::collections::HashSet::new())),
            cursor_poll_active,
            cursor_poll_wake,
            custom_theme_script,
        }
    }

    fn set_cursor_polling(&self, active: bool) {
        if active {
            if !self.cursor_poll_active.swap(true, Ordering::AcqRel) {
                let (lock, cvar) = &*self.cursor_poll_wake;
                if let Ok(mut guard) = lock.lock() {
                    *guard = true;
                    cvar.notify_one();
                }
            }
        } else {
            self.cursor_poll_active.store(false, Ordering::Release);
        }
    }

    pub fn now_millis() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    pub fn now_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    fn next_tab_id(&self) -> TabId {
        TabId(self.next_tab_id.fetch_add(1, Ordering::SeqCst))
    }

    fn create_browser_window(
        &mut self,
        event_loop: &ActiveEventLoop,
        initial_url: Option<String>,
    ) -> Option<WindowId> {
        let mut window_attributes = window::default_window_attributes();
        window_attributes = window_attributes.with_visible(false);

        let window = match event_loop.create_window(window_attributes) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                eprintln!("Failed to create window: {:?}", e);
                return None;
            }
        };
        let win_id = window.id();

        let scale = window.scale_factor();
        let physical_size = window.inner_size();
        let logical = physical_size.to_logical::<f64>(scale);
        let win_width = if logical.width > 0.0 {
            logical.width
        } else {
            1280.0
        };
        let win_height = if logical.height > 0.0 {
            logical.height
        } else {
            800.0
        };

        #[cfg(target_os = "windows")]
        {
            use windows::Win32::Foundation::{COLORREF, HWND};
            use windows::Win32::Graphics::Gdi::{CreateSolidBrush, InvalidateRect};
            use windows::Win32::UI::WindowsAndMessaging::{SetClassLongPtrW, GCLP_HBRBACKGROUND};
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

            #[link(name = "dwmapi")]
            extern "system" {
                fn DwmSetWindowAttribute(
                    hwnd: isize,
                    dwAttribute: u32,
                    pvAttribute: *const std::ffi::c_void,
                    cbAttribute: u32,
                ) -> i32;
            }

            if let Ok(handle) = window.window_handle() {
                if let RawWindowHandle::Win32(win32_handle) = handle.as_raw() {
                    let hwnd = HWND(win32_handle.hwnd.get() as _);
                    let dark_brush = unsafe { CreateSolidBrush(COLORREF(0x000A0808)) }; // RGB(8, 8, 10)
                    let _ = unsafe {
                        SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, dark_brush.0 as isize)
                    };
                    let _ = unsafe { InvalidateRect(Some(hwnd), None, true) };

                    let dark_mode: i32 = 1;
                    let _ = unsafe {
                        DwmSetWindowAttribute(hwnd.0 as _, 20, &dark_mode as *const _ as _, 4)
                    };
                    let caption_color: u32 = 0x000A0808;
                    let _ = unsafe {
                        DwmSetWindowAttribute(hwnd.0 as _, 35, &caption_color as *const _ as _, 4)
                    };
                }
            }
        }

        let mut win_ctx = WindowContext {
            id: win_id,
            window: window.clone(),
            tab_manager: TabManager::new(),
            chrome_webview: None,
            trigger_webview: None,
            sidebar_webview: None,
            is_sidebar_open: false,
            sidebar_mode: "menu".to_string(),
            tabs: HashMap::new(),
            tab_persisted: HashMap::new(),
            window_width: win_width,
            window_height: win_height,
            find_bar_open: false,
            permission_bar_open: false,
            context_menu_open: false,
            neo_state: evergreen_core::neo::NeoOverlayState::default(),
            command_bar_hide_at_ms: None,
            top_tracker: TopGestureTracker::new(),
            top_config: TopGestureConfig::default(),
            top_gesture_highlighted: false,
            escape_capture: Arc::new(AtomicBool::new(false)),
            custom_theme_script: self.custom_theme_script.clone(),
        };

        // Create hidden-by-default Spotlight Command Bar Overlay WebView
        let chrome_bounds = create_bounds(0.0, 0.0, win_width, win_height);
        let chrome_html = get_chrome_html(&self.settings.search_engine);
        let build_chrome = || {
            let proxy_ipc = self.proxy.clone();
            let mut builder = WebViewBuilder::new()
                .with_bounds(chrome_bounds)
                .with_html(&chrome_html)
                .with_transparent(true)
                .with_background_color((0, 0, 0, 0))
                .with_visible(false)
                .with_navigation_handler(|nav_url| {
                    nav_url == "about:blank" || nav_url.starts_with("data:text/html")
                })
                .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
                .with_ipc_handler(move |req: wry::http::Request<String>| {
                    if let Ok(msg) = serde_json::from_str::<UiToHostMessage>(req.body()) {
                        let _ = proxy_ipc.send_event(BrowserEvent::Ipc(win_id, msg));
                    }
                });
            if let Some(theme_script) = &self.custom_theme_script {
                builder = builder.with_initialization_script(theme_script);
            }
            builder.build_as_child(window.as_ref())
        };

        let chrome_result = match build_chrome() {
            Ok(wv) => Ok(wv),
            Err(err) if format!("{:?}", err).contains("0x800700AA") => {
                // Another WebView2 process with incompatible options holds the default folder lock;
                // isolate into a per-PID session subfolder so the UI renders instead of failing blank.
                if let Some(base) = std::env::var_os("WEBVIEW2_USER_DATA_FOLDER") {
                    let fallback_dir = std::path::PathBuf::from(base)
                        .join(format!("session_{}", std::process::id()));
                    let _ = std::fs::create_dir_all(&fallback_dir);
                    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &fallback_dir);
                }
                build_chrome()
            }
            Err(err) => Err(err),
        };

        match chrome_result {
            Ok(chrome_wv) => {
                accelerator::attach_accelerator_keys(
                    &chrome_wv,
                    win_id,
                    self.proxy.clone(),
                    win_ctx.escape_capture.clone(),
                );
                accelerator::disable_default_context_menu(&chrome_wv);
                if let Ok(ver_json) = serde_json::to_string(&self.runtime_version) {
                    let version_script = format!(
                        "if (window.__syncEngineInfo) {{ window.__syncEngineInfo({}); }}",
                        ver_json
                    );
                    let _ = chrome_wv.evaluate_script(&version_script);
                }
                if let Ok(eng_json) = serde_json::to_string(&self.settings.search_engine) {
                    let engine_script = format!(
                        "if (window.__syncSearchEngine) {{ window.__syncSearchEngine({}); }}",
                        eng_json
                    );
                    let _ = chrome_wv.evaluate_script(&engine_script);
                }
                win_ctx.chrome_webview = Some(chrome_wv);
            }
            Err(e) => eprintln!("Failed to create chrome webview: {:?}", e),
        }

        // Create always-available dedicated top Navigation Gesture Strip WebView
        let trigger_bounds = create_bounds(0.0, 0.0, win_width.max(1.0), CHROME_HEIGHT);
        let proxy_trigger_ipc = self.proxy.clone();
        let mut trigger_builder = WebViewBuilder::new()
            .with_bounds(trigger_bounds)
            .with_html(get_trigger_html())
            .with_transparent(false)
            .with_background_color((8, 8, 10, 255))
            .with_visible(true)
            .with_navigation_handler(|nav_url| {
                nav_url == "about:blank" || nav_url.starts_with("data:text/html")
            })
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_ipc_handler(move |req: wry::http::Request<String>| {
                if let Ok(msg) = serde_json::from_str::<UiToHostMessage>(req.body()) {
                    let _ = proxy_trigger_ipc.send_event(BrowserEvent::Ipc(win_id, msg));
                }
            });
        if let Some(theme_script) = &self.custom_theme_script {
            trigger_builder = trigger_builder.with_initialization_script(theme_script);
        }
        match trigger_builder.build_as_child(window.as_ref()) {
            Ok(trigger_wv) => {
                accelerator::attach_accelerator_keys(
                    &trigger_wv,
                    win_id,
                    self.proxy.clone(),
                    win_ctx.escape_capture.clone(),
                );
                accelerator::disable_default_context_menu(&trigger_wv);
                win_ctx.trigger_webview = Some(trigger_wv);
            }
            Err(e) => eprintln!("Failed to create edge trigger webview: {:?}", e),
        }

        // Sidebar webview is lazily instantiated on demand in open_sidebar()
        self.windows.insert(win_id, win_ctx);

        let target_url = initial_url.or_else(|| {
            std::env::args()
                .nth(1)
                .filter(|a| !a.is_empty() && !a.starts_with('-'))
        });
        self.handle_create_tab(win_id, target_url);

        window.set_visible(true);
        self.set_cursor_polling(true);
        Some(win_id)
    }

    #[allow(clippy::too_many_arguments)]
    fn create_tab_webview(
        &self,
        win_id: WindowId,
        tab_id: TabId,
        url: &str,
        window: &Window,
        win_width: f64,
        win_height: f64,
        is_sidebar_open: bool,
        chrome_h: f64,
        escape_capture: Arc<AtomicBool>,
    ) -> Result<WebView, wry::Error> {
        let content_width = if is_sidebar_open {
            (win_width - 320.0).max(1.0)
        } else {
            win_width
        };
        let bounds = create_bounds(
            0.0,
            chrome_h,
            content_width,
            (win_height - chrome_h).max(1.0),
        );

        let proxy_title = self.proxy.clone();
        let proxy_nav = self.proxy.clone();
        let proxy_ipc = self.proxy.clone();

        let runtime_ver = self.runtime_version.clone();
        let is_newtab = url.starts_with("evergreen://newtab") || url == "about:blank";
        let is_settings = url.starts_with("evergreen://settings");

        let plugin_scripts = self.plugins.combined_content_scripts(&self.settings);
        let init_script = if plugin_scripts.is_empty() {
            NAV_WATCHER_SCRIPT.to_string()
        } else {
            format!("{}\n{}", NAV_WATCHER_SCRIPT, plugin_scripts)
        };

        let is_persistent = self.settings.is_site_persistent(url);
        set_tab_internal(tab_id, url.starts_with("evergreen://"));
        let settings_nav = self.settings.clone();

        let mut builder = WebViewBuilder::new()
            .with_bounds(bounds)
            .with_incognito(!is_persistent)
            .with_transparent(true)
            .with_background_color((8, 8, 10, 255))
            .with_initialization_script(&init_script)
            .with_devtools(true);

        let search_name = self.settings.search_engine_display_name().to_string();
        let search_url = self.settings.search_url_template().to_string();
        let home_html_content = home_ui::get_home_html(&search_name, &search_url);
        let home_bytes = home_html_content.as_bytes().to_vec();
        let fallback_runtime_ver = runtime_ver.clone();
        let settings_clone = self.settings.clone();

        // Custom protocol for internal links
        builder = builder.with_custom_protocol("evergreen".into(), move |_webview_id, request| {
            let host = request.uri().host().unwrap_or("");
            let path = request.uri().path();
            if host == "newtab"
                || host == "home"
                || path == "/newtab"
                || path == "/home"
                || path == "newtab"
                || path == "home"
            {
                wry::http::Response::builder()
                    .header("Content-Type", "text/html; charset=utf-8")
                    .body(std::borrow::Cow::Owned(home_bytes.clone()))
                    .unwrap()
            } else if host == "settings" || path == "/settings" || path == "settings" {
                let active_ver = evergreen_core::env::detect_webview2_runtime()
                    .unwrap_or_else(|| fallback_runtime_ver.clone());
                let dynamic_settings_html =
                    settings_ui::get_settings_html(&active_ver, &settings_clone);
                wry::http::Response::builder()
                    .header("Content-Type", "text/html; charset=utf-8")
                    .body(std::borrow::Cow::Owned(dynamic_settings_html.into_bytes()))
                    .unwrap()
            } else {
                wry::http::Response::builder()
                    .status(404)
                    .body(std::borrow::Cow::Borrowed(&b"Not Found"[..]))
                    .unwrap()
            }
        });

        if is_newtab {
            builder = builder.with_html(home_html_content);
        } else if is_settings {
            let active_ver = evergreen_core::env::detect_webview2_runtime()
                .unwrap_or_else(|| runtime_ver.clone());
            builder =
                builder.with_html(settings_ui::get_settings_html(&active_ver, &self.settings));
        } else {
            builder = builder.with_url(url);
        }

        let proxy_nav_interceptor = self.proxy.clone();
        let webview = builder
            .with_document_title_changed_handler(move |title: String| {
                let _ =
                    proxy_title.send_event(BrowserEvent::TabTitleChanged(win_id, tab_id, title));
            })
            .with_navigation_handler(move |nav_url: String| {
                if nav_url.starts_with("data:text/html") {
                    return true;
                }
                if nav_url.starts_with("evergreen://settings") {
                    let _ = proxy_nav_interceptor
                        .send_event(BrowserEvent::Ipc(win_id, UiToHostMessage::OpenSettings));
                    return false;
                }
                if !is_persistent && settings_nav.is_site_persistent(&nav_url) {
                    let _ = proxy_nav_interceptor.send_event(BrowserEvent::Ipc(
                        win_id,
                        UiToHostMessage::Navigate { url: nav_url },
                    ));
                    return false;
                }
                set_tab_internal(tab_id, nav_url.starts_with("evergreen://"));
                let _ = proxy_nav.send_event(BrowserEvent::TabNavigated(win_id, tab_id, nav_url));
                true
            })
            .with_ipc_handler(move |req: wry::http::Request<String>| {
                if let Ok(msg) = serde_json::from_str::<UiToHostMessage>(req.body()) {
                    if !is_tab_internal(tab_id) && !is_allowed_from_content(&msg) {
                        eprintln!(
                            "[IPC] Blocked privileged message from page content (tab {:?}): {:?}",
                            tab_id, msg
                        );
                        return;
                    }
                    let _ = proxy_ipc.send_event(BrowserEvent::Ipc(win_id, msg));
                }
            })
            .build_as_child(window)?;

        accelerator::attach_accelerator_keys(&webview, win_id, self.proxy.clone(), escape_capture);
        accelerator::attach_navigation_events(
            &webview,
            win_id,
            tab_id,
            self.proxy.clone(),
            self.allowed_cert_hosts.clone(),
        );

        Ok(webview)
    }

    fn handle_create_tab(&mut self, win_id: WindowId, url: Option<String>) {
        let tab_id = self.next_tab_id();
        let target_url = resolve_tab_url(url, self.settings.search_url_template());

        if let Some(win_ctx) = self.windows.get_mut(&win_id) {
            let tab_state = TabState {
                id: tab_id,
                url: target_url.clone(),
                title: if target_url == "evergreen://settings" {
                    "Settings".to_string()
                } else {
                    "New Tab".to_string()
                },
                favicon_uri: None,
                is_loading: false,
                can_go_back: false,
                can_go_forward: false,
                is_audio_playing: false,
                is_muted: false,
                status: evergreen_core::tabs::TabStatus::Active,
                last_active_timestamp_secs: Self::now_secs(),
            };
            let actual_id = win_ctx.tab_manager.insert_tab(tab_state, None);

            // Hide other tabs in this window
            for (id, wv) in &win_ctx.tabs {
                if *id != actual_id {
                    let _ = wv.set_visible(false);
                }
            }

            let window = win_ctx.window.clone();
            let win_width = win_ctx.window_width;
            let win_height = win_ctx.window_height;
            let is_sidebar_open = win_ctx.is_sidebar_open;
            let chrome_h = win_ctx.current_chrome_height();
            let escape_capture = win_ctx.escape_capture.clone();

            match self.create_tab_webview(
                win_id,
                actual_id,
                &target_url,
                window.as_ref(),
                win_width,
                win_height,
                is_sidebar_open,
                chrome_h,
                escape_capture,
            ) {
                Ok(wv) => {
                    let _ = wv.set_visible(true);
                    if let Some(win_ctx) = self.windows.get_mut(&win_id) {
                        let is_persistent = self.settings.is_site_persistent(&target_url);
                        win_ctx.tabs.insert(actual_id, wv);
                        win_ctx.tab_persisted.insert(actual_id, is_persistent);
                        win_ctx.update_layout();
                        win_ctx.sync_ui_state();
                        win_ctx.update_sidebar_sync(&self.cert_cache);
                        let default_zoom = self.settings.appearance.default_zoom_level;
                        if (default_zoom - 1.0).abs() > f64::EPSILON {
                            win_ctx.set_active_zoom(default_zoom);
                        } else {
                            win_ctx.sync_zoom(1.0);
                        }
                    }
                }
                Err(e) => eprintln!("Failed to create tab webview: {:?}", e),
            }
        }
    }

    fn handle_open_settings(&mut self, win_id: WindowId) {
        if let Some(win_ctx) = self.windows.get_mut(&win_id) {
            win_ctx.close_sidebar();
            if let Some(existing) = win_ctx
                .tab_manager
                .tabs()
                .iter()
                .find(|t| t.url.starts_with("evergreen://settings"))
            {
                let id = existing.id;
                win_ctx.handle_switch_tab(id, &self.cert_cache);
                return;
            }
        }
        self.handle_create_tab(win_id, Some("evergreen://settings".to_string()));
    }

    fn handle_close_tab(
        &mut self,
        win_id: WindowId,
        target_id: TabId,
        event_loop: &ActiveEventLoop,
    ) {
        let should_close_window = if let Some(win_ctx) = self.windows.get_mut(&win_id) {
            if let Some(wv) = win_ctx.tabs.remove(&target_id) {
                let _ = wv.set_visible(false);
                drop(wv);
            }
            win_ctx.tab_persisted.remove(&target_id);
            set_tab_internal(target_id, false);

            match win_ctx.tab_manager.close_tab(target_id) {
                Some(next_active_id) => {
                    win_ctx.handle_switch_tab(next_active_id, &self.cert_cache);
                    false
                }
                None => true,
            }
        } else {
            false
        };

        if should_close_window {
            self.windows.remove(&win_id);
            if self.windows.is_empty() {
                event_loop.exit();
            }
        }
    }

    fn handle_detach_tab(
        &mut self,
        source_win_id: WindowId,
        tab_id: TabId,
        screen_x: Option<f64>,
        screen_y: Option<f64>,
        event_loop: &ActiveEventLoop,
    ) {
        let tab_state_opt = if let Some(win_ctx) = self.windows.get_mut(&source_win_id) {
            let extracted = win_ctx.tab_manager.extract_tab(tab_id);
            if let Some(wv) = win_ctx.tabs.remove(&tab_id) {
                let _ = wv.set_visible(false);
                drop(wv);
            }
            win_ctx.tab_persisted.remove(&tab_id);
            extracted
        } else {
            None
        };

        if let Some(tab_state) = tab_state_opt {
            let mut target_win_id = None;
            if let (Some(sx), Some(sy)) = (screen_x, screen_y) {
                for (w_id, w_ctx) in &self.windows {
                    if *w_id != source_win_id {
                        if let (Ok(pos), size) =
                            (w_ctx.window.outer_position(), w_ctx.window.outer_size())
                        {
                            let scale = w_ctx.window.scale_factor();
                            let l_pos = pos.to_logical::<f64>(scale);
                            let l_size = size.to_logical::<f64>(scale);
                            if sx >= l_pos.x
                                && sx <= l_pos.x + l_size.width
                                && sy >= l_pos.y
                                && sy <= l_pos.y + l_size.height
                            {
                                target_win_id = Some(*w_id);
                                break;
                            }
                        }
                    }
                }
            }

            if let Some(target_id) = target_win_id {
                self.handle_create_tab(target_id, Some(tab_state.url));
            } else if let Some(new_win_id) =
                self.create_browser_window(event_loop, Some(tab_state.url))
            {
                if let (Some(sx), Some(sy)) = (screen_x, screen_y) {
                    if let Some(new_win) = self.windows.get(&new_win_id) {
                        new_win
                            .window
                            .set_outer_position(winit::dpi::LogicalPosition::new(
                                (sx - 200.0).max(0.0),
                                (sy - 20.0).max(0.0),
                            ));
                    }
                }
            }

            let should_close_source = if let Some(win_ctx) = self.windows.get_mut(&source_win_id) {
                if win_ctx.tab_manager.tabs().is_empty() {
                    true
                } else {
                    if let Some(next_active) = win_ctx.tab_manager.active_tab_id() {
                        win_ctx.handle_switch_tab(next_active, &self.cert_cache);
                    }
                    win_ctx.sync_ui_state();
                    false
                }
            } else {
                false
            };

            if should_close_source {
                self.windows.remove(&source_win_id);
                if self.windows.is_empty() {
                    event_loop.exit();
                }
            }
        }
    }

    fn handle_navigate(&mut self, win_id: WindowId, raw_url: &str) {
        let search_template = self.settings.search_url_template();
        match normalize_url(raw_url, search_template) {
            Ok(target) => {
                if target.starts_with("evergreen://settings") {
                    self.handle_open_settings(win_id);
                    return;
                }
                let desired_persistent = self.settings.is_site_persistent(&target);

                // Scope 1: inspect active tab and determine if partition transition is required
                let tab_info = if let Some(win_ctx) = self.windows.get_mut(&win_id) {
                    if let Some(active) = win_ctx.tab_manager.active_tab() {
                        let active_id = active.id;
                        let current_persistent = win_ctx
                            .tab_persisted
                            .get(&active_id)
                            .copied()
                            .unwrap_or(false);

                        win_ctx.tab_manager.update_url(active_id, target.clone());
                        if let Some(host) = extract_host(&target) {
                            win_ctx.tab_manager.update_favicon(
                                active_id,
                                Some(format!("https://icons.duckduckgo.com/ip3/{}.ico", host)),
                            );
                        }

                        if current_persistent == desired_persistent {
                            if let Some(wv) = win_ctx.tabs.get(&active_id) {
                                let _ = wv.load_url(&target);
                            }
                            win_ctx.sync_ui_state();
                            None
                        } else {
                            Some((
                                active_id,
                                win_ctx.window.clone(),
                                win_ctx.window_width,
                                win_ctx.window_height,
                                win_ctx.is_sidebar_open,
                                win_ctx.current_chrome_height(),
                                win_ctx.escape_capture.clone(),
                            ))
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };

                // Scope 2: partition transition (ephemeral <-> persistent): recreate webview
                if let Some((
                    active_id,
                    window,
                    win_width,
                    win_height,
                    is_sidebar_open,
                    chrome_h,
                    escape_capture,
                )) = tab_info
                {
                    match self.create_tab_webview(
                        win_id,
                        active_id,
                        &target,
                        window.as_ref(),
                        win_width,
                        win_height,
                        is_sidebar_open,
                        chrome_h,
                        escape_capture,
                    ) {
                        Ok(new_wv) => {
                            let _ = new_wv.set_visible(true);
                            if let Some(win_ctx) = self.windows.get_mut(&win_id) {
                                win_ctx.tabs.insert(active_id, new_wv);
                                win_ctx.tab_persisted.insert(active_id, desired_persistent);
                                win_ctx.update_layout();
                                win_ctx.sync_ui_state();
                                win_ctx.update_sidebar_sync(&self.cert_cache);
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to recreate tab on persistence transition: {:?}", e)
                        }
                    }
                }
            }
            Err(err) => eprintln!("Navigation error: {}", err),
        }
    }

    #[cfg(target_os = "windows")]
    fn show_native_menu(
        &mut self,
        win_id: WindowId,
        logical_x: f64,
        logical_y: f64,
        event_loop: &ActiveEventLoop,
    ) {
        use windows::core::w;
        use windows::Win32::Foundation::{HWND, POINT};
        use windows::Win32::UI::WindowsAndMessaging::{
            AppendMenuW, CreatePopupMenu, DestroyMenu, TrackPopupMenuEx, MF_SEPARATOR, MF_STRING,
            TPM_RETURNCMD, TPM_RIGHTALIGN, TPM_TOPALIGN,
        };
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

        if let Some(win_ctx) = self.windows.get(&win_id) {
            if let Ok(handle) = win_ctx.window.window_handle() {
                if let RawWindowHandle::Win32(win32_handle) = handle.as_raw() {
                    let hwnd = HWND(win32_handle.hwnd.get() as _);
                    let scale = win_ctx.window.scale_factor();
                    let mut pt = POINT {
                        x: (logical_x * scale) as i32,
                        y: (logical_y * scale) as i32,
                    };
                    unsafe {
                        use windows::Win32::Graphics::Gdi::ClientToScreen;
                        let _ = ClientToScreen(hwnd, &mut pt);

                        if let Ok(hmenu) = CreatePopupMenu() {
                            let _ = AppendMenuW(hmenu, MF_STRING, 1001, w!("New Tab"));
                            let _ = AppendMenuW(hmenu, MF_STRING, 1002, w!("New Window"));
                            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, None);
                            let _ = AppendMenuW(hmenu, MF_STRING, 1003, w!("DevTools"));
                            let _ = AppendMenuW(hmenu, MF_STRING, 1004, w!("Settings"));

                            let cmd = TrackPopupMenuEx(
                                hmenu,
                                (TPM_RIGHTALIGN | TPM_TOPALIGN | TPM_RETURNCMD).0,
                                pt.x,
                                pt.y,
                                hwnd,
                                None,
                            );
                            let _ = DestroyMenu(hmenu);

                            match cmd.0 {
                                1001 => self.handle_create_tab(win_id, None),
                                1002 => {
                                    self.create_browser_window(event_loop, None);
                                }
                                1003 => {
                                    if let Some(win) = self.windows.get(&win_id) {
                                        if let Some(active) = win.tab_manager.active_tab() {
                                            if let Some(wv) = win.tabs.get(&active.id) {
                                                wv.open_devtools();
                                            }
                                        }
                                    }
                                }
                                1004 => self.handle_open_settings(win_id),
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn show_native_menu(
        &mut self,
        _win_id: WindowId,
        _x: f64,
        _y: f64,
        _event_loop: &ActiveEventLoop,
    ) {
    }
}

impl ApplicationHandler<BrowserEvent> for BrowserApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.windows.is_empty() {
            self.create_browser_window(event_loop, None);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: BrowserEvent) {
        match event {
            BrowserEvent::Ipc(win_id, action) => match action {
                UiToHostMessage::ChromeReady => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.sync_ui_state();
                    }
                }
                UiToHostMessage::CreateTab { url } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        win.close_command_bar();
                    }
                    self.handle_create_tab(win_id, url);
                }
                UiToHostMessage::OpenNewWindow => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        win.close_command_bar();
                    }
                    self.create_browser_window(event_loop, None);
                }
                UiToHostMessage::SwitchTab { id } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        win.handle_switch_tab(id, &self.cert_cache);
                        win.close_command_bar();
                    }
                }
                UiToHostMessage::CloseTab { id } => {
                    self.handle_close_tab(win_id, id, event_loop);
                }
                UiToHostMessage::Navigate { url } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        win.close_command_bar();
                    }
                    self.handle_navigate(win_id, &url);
                }
                UiToHostMessage::GoBack => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                let _ = wv.go_back();
                            }
                        }
                    }
                }
                UiToHostMessage::GoForward => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                let _ = wv.go_forward();
                            }
                        }
                    }
                }
                UiToHostMessage::Reload => {
                    let reload_nav = if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        if let Some(active) = win.tab_manager.active_tab() {
                            let desired = self.settings.is_site_persistent(&active.url);
                            let current =
                                win.tab_persisted.get(&active.id).copied().unwrap_or(false);
                            if current != desired {
                                Some(active.url.clone())
                            } else {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    let _ = wv.reload();
                                }
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if let Some(url) = reload_nav {
                        self.handle_navigate(win_id, &url);
                    }
                }
                UiToHostMessage::Stop => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                let _ = wv.evaluate_script("window.stop()");
                            }
                        }
                    }
                }
                UiToHostMessage::MenuToggled { open } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        if open {
                            win.open_command_bar();
                        } else {
                            win.close_command_bar();
                        }
                    }
                }
                UiToHostMessage::ToggleMenuPanel => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_command_bar();
                        win.toggle_sidebar("menu", &self.cert_cache, self.proxy.clone());
                    }
                }
                UiToHostMessage::ToggleSecurityPanel => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_command_bar();
                        win.toggle_sidebar("security", &self.cert_cache, self.proxy.clone());
                    }
                }
                UiToHostMessage::ToggleDownloadsSidebar => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_command_bar();
                        win.toggle_sidebar("downloads", &self.cert_cache, self.proxy.clone());
                    }
                }
                UiToHostMessage::CloseSidebar => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_sidebar();
                    }
                }
                UiToHostMessage::OpenCertificateDialog { host } => {
                    cert::open_native_certificate_dialog(&host);
                }
                UiToHostMessage::PageNavigated { url, title } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            let active_id = active.id;
                            if !url.starts_with("data:text/html") {
                                win.tab_manager.update_url(active_id, url.clone());
                                if let Some(host) = extract_host(&url) {
                                    win.tab_manager.update_favicon(
                                        active_id,
                                        Some(format!(
                                            "https://icons.duckduckgo.com/ip3/{}.ico",
                                            host
                                        )),
                                    );
                                }
                            }
                            if !title.is_empty() {
                                win.tab_manager.update_title(active_id, title);
                            }
                            win.sync_ui_state();
                            win.update_sidebar_sync(&self.cert_cache);
                        }
                    }
                }
                UiToHostMessage::OpenDevTools => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                wv.open_devtools();
                            }
                        }
                    }
                }
                UiToHostMessage::OpenMenu { x, y } => {
                    self.show_native_menu(win_id, x, y, event_loop);
                }
                UiToHostMessage::OpenSettings => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        win.close_command_bar();
                    }
                    self.handle_open_settings(win_id);
                }
                UiToHostMessage::SetSearchEngine { engine } => {
                    self.settings.search_engine = engine.clone();
                    let path = get_settings_path();
                    let _ = self.settings.save_to_path(&path);
                    if let Ok(eng_json) = serde_json::to_string(&engine) {
                        let script = format!(
                            "if (window.__syncSearchEngine) {{ window.__syncSearchEngine({}); }}",
                            eng_json
                        );
                        for win in self.windows.values() {
                            if let Some(chrome) = &win.chrome_webview {
                                let _ = chrome.evaluate_script(&script);
                            }
                        }
                    }
                }
                UiToHostMessage::ReorderTab {
                    from_index,
                    to_index,
                } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.tab_manager.reorder_tab(from_index, to_index);
                        win.sync_ui_state();
                    }
                }
                UiToHostMessage::DetachTabToNewWindow {
                    tab_id,
                    screen_x,
                    screen_y,
                } => {
                    self.handle_detach_tab(win_id, tab_id, screen_x, screen_y, event_loop);
                }
                UiToHostMessage::SetZoom { factor } => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.set_active_zoom(factor);
                    }
                }
                UiToHostMessage::ZoomIn => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.set_active_zoom(win.get_active_zoom() + 0.1);
                    }
                }
                UiToHostMessage::ZoomOut => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.set_active_zoom(win.get_active_zoom() - 0.1);
                    }
                }
                UiToHostMessage::ZoomReset => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.set_active_zoom(1.0);
                    }
                }
                UiToHostMessage::OpenFindInPage => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        win.close_command_bar();
                        win.find_bar_open = true;
                        win.sync_escape_capture();
                        win.update_layout();
                    }
                }
                UiToHostMessage::FindInPage { query, forward } => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.handle_find_in_page(&query, forward);
                    }
                }
                UiToHostMessage::CloseFindInPage => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.find_bar_open = false;
                        win.sync_escape_capture();
                        win.handle_close_find_in_page();
                        win.update_layout();
                    }
                }
                UiToHostMessage::FindResult { current, total } => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(chrome) = &win.chrome_webview {
                            let _ = chrome.evaluate_script(&format!(
                                "if (window.__syncFindResult) {{ window.__syncFindResult({{ current: {}, total: {} }}); }}",
                                current, total
                            ));
                        }
                    }
                }
                UiToHostMessage::OpenDownloads => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_command_bar();
                        win.toggle_sidebar("downloads", &self.cert_cache, self.proxy.clone());
                    }
                }
                UiToHostMessage::DownloadConfirm { .. } => {}
                UiToHostMessage::CancelDownload { .. } => {}
                UiToHostMessage::OpenPermissionPrompt => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.permission_bar_open = true;
                        win.sync_escape_capture();
                        win.update_layout();
                    }
                }
                UiToHostMessage::ClosePermissionPrompt => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.permission_bar_open = false;
                        win.sync_escape_capture();
                        win.update_layout();
                    }
                }
                UiToHostMessage::PermissionResponse {
                    permission_id,
                    allow,
                } => {
                    accelerator::resolve_permission(permission_id, allow);
                }
                UiToHostMessage::TriggerLinkPreview { url, .. } => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(chrome) = &win.chrome_webview {
                            if let Ok(url_json) = serde_json::to_string(&url) {
                                let _ = chrome.evaluate_script(&format!(
                                    "if (window.__showStatusPreview) {{ window.__showStatusPreview({}); }}",
                                    url_json
                                ));
                            }
                        }
                    }
                }
                UiToHostMessage::SaveSettings { settings_json } => {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&settings_json) {
                        self.settings.update_from_json(&val);
                        let path = get_settings_path();
                        let _ = self.settings.save_to_path(&path);
                        if let Ok(eng_json) = serde_json::to_string(&self.settings.search_engine) {
                            let script = format!(
                                "if (window.__syncSearchEngine) {{ window.__syncSearchEngine({}); }}",
                                eng_json
                            );
                            for win in self.windows.values() {
                                if let Some(chrome) = &win.chrome_webview {
                                    let _ = chrome.evaluate_script(&script);
                                }
                            }
                        }
                    }
                }
                UiToHostMessage::RunEngineUpdate => {
                    let proxy = self.proxy.clone();
                    std::thread::spawn(move || {
                        let cmd = "powershell -NoProfile -Command \"$u='https://go.microsoft.com/fwlink/p/?LinkId=2124703'; $o=\\\"$env:TEMP\\MicrosoftEdgeWebview2Setup.exe\\\"; Invoke-WebRequest -Uri $u -OutFile $o; Start-Process -FilePath $o -ArgumentList '/silent','/install' -Wait\"";
                        match run_local_command(cmd) {
                            Ok(res) => {
                                let _ = proxy.send_event(BrowserEvent::CommandDone(
                                    "Engine Update".to_string(),
                                    res.success,
                                    res.stdout,
                                ));
                            }
                            Err(e) => {
                                let _ = proxy.send_event(BrowserEvent::CommandDone(
                                    "Engine Update".to_string(),
                                    false,
                                    e.to_string(),
                                ));
                            }
                        }
                    });
                }
                UiToHostMessage::RunForkUpdate => {
                    let proxy = self.proxy.clone();
                    std::thread::spawn(move || {
                        let cmd = "git pull && cargo build --release";
                        match run_local_command(cmd) {
                            Ok(res) => {
                                let _ = proxy.send_event(BrowserEvent::CommandDone(
                                    "Fork Update".to_string(),
                                    res.success,
                                    res.stdout,
                                ));
                            }
                            Err(e) => {
                                let _ = proxy.send_event(BrowserEvent::CommandDone(
                                    "Fork Update".to_string(),
                                    false,
                                    e.to_string(),
                                ));
                            }
                        }
                    });
                }
                UiToHostMessage::ReloadTab { tab_id } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        if let Some(tab) = win
                            .tab_manager
                            .tabs_mut()
                            .iter_mut()
                            .find(|t| t.id == tab_id)
                        {
                            if tab.status == evergreen_core::tabs::TabStatus::Crashed {
                                tab.status = evergreen_core::tabs::TabStatus::Active;
                            }
                        }
                        if let Some(wv) = win.tabs.get(&tab_id) {
                            let _ = wv.reload();
                        }
                        win.sync_ui_state();
                    }
                }
                UiToHostMessage::BypassCertificateError { tab_id, host, url } => {
                    let safe_host = match validate_cert_bypass(&host, &url) {
                        Ok(safe_host) => safe_host,
                        Err(reason) => {
                            eprintln!(
                                "[TLS BYPASS REJECTED] {} (host: {:?}, url: {:?})",
                                reason, host, url
                            );
                            return;
                        }
                    };
                    eprintln!("[TLS BYPASS INITIATED] Bypassing certificate error for host: {} on Tab {:?}", safe_host, tab_id);
                    if let Ok(mut set) = self.allowed_cert_hosts.lock() {
                        set.insert(safe_host);
                    }
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(wv) = win.tabs.get(&tab_id) {
                            let _ = wv.load_url(&url);
                        }
                    }
                }
                UiToHostMessage::OpenCommandBar | UiToHostMessage::EdgeTriggerClicked => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.open_command_bar();
                    }
                }
                UiToHostMessage::CloseCommandBar | UiToHostMessage::CloseTopBar => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_command_bar();
                    }
                }
                UiToHostMessage::TopBarFocusChanged { .. } => {}
                UiToHostMessage::OpenUrlInNewWindow { url } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        win.close_command_bar();
                    }
                    let target = resolve_tab_url(Some(url), self.settings.search_url_template());
                    self.create_browser_window(event_loop, Some(target));
                }
                UiToHostMessage::CloseContextMenu => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(false);
                    }
                }
                UiToHostMessage::CopyToClipboard { text } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                    }
                    let _ = accelerator::copy_text_to_clipboard(&text);
                }
                UiToHostMessage::ContextEditAction { op } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                accelerator::focus_webview(wv);
                                match op.as_str() {
                                    "cut" => accelerator::trigger_shortcut_ctrl_key(0x58),
                                    "copy" => accelerator::trigger_shortcut_ctrl_key(0x43),
                                    "paste" => accelerator::trigger_shortcut_ctrl_key(0x56),
                                    "select_all" => {
                                        let _ =
                                            wv.evaluate_script("document.execCommand('selectAll')");
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                UiToHostMessage::SaveMediaUrl { url } => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_context_menu(true);
                        if url.starts_with("http://")
                            || url.starts_with("https://")
                            || url.starts_with("data:image/")
                        {
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    if let Ok(json_url) = serde_json::to_string(&url) {
                                        let script = format!(
                                            "(() => {{ const u = {json_url}; const a = document.createElement('a'); a.href = u; a.download = ''; a.style.display = 'none'; document.body.appendChild(a); a.click(); a.remove(); }})();"
                                        );
                                        let _ = wv.evaluate_script(&script);
                                    }
                                }
                            }
                        }
                    }
                }
            },
            BrowserEvent::ContextMenuRequested(payload) => {
                let win_id = payload.window_id;
                let engine_name = self.settings.search_engine_display_name().to_string();
                if let Some(win) = self.windows.get_mut(&win_id) {
                    win.open_context_menu(payload, &engine_name);
                }
            }
            BrowserEvent::TabTitleChanged(win_id, tab_id, title) => {
                if let Some(win) = self.windows.get_mut(&win_id) {
                    win.tab_manager.update_title(tab_id, title);
                    win.sync_ui_state();
                    win.update_sidebar_sync(&self.cert_cache);
                }
            }
            BrowserEvent::TabNavigated(win_id, tab_id, url) => {
                if url.starts_with("data:text/html") || url == "about:blank" || url == "aboutblank"
                {
                    return;
                }
                if let Some(win) = self.windows.get_mut(&win_id) {
                    win.tab_manager.update_url(tab_id, url.clone());
                    if let Some(host) = extract_host(&url) {
                        win.tab_manager.update_favicon(
                            tab_id,
                            Some(format!("https://icons.duckduckgo.com/ip3/{}.ico", host)),
                        );
                    }
                    win.sync_ui_state();
                    win.update_sidebar_sync(&self.cert_cache);
                }
            }
            BrowserEvent::HistoryChanged(win_id, tab_id, can_back, can_forward) => {
                if let Some(win) = self.windows.get_mut(&win_id) {
                    win.tab_manager
                        .update_history_state(tab_id, can_back, can_forward);
                    win.sync_ui_state();
                }
            }
            BrowserEvent::CommandDone(name, success, output) => {
                println!(
                    "[COMMAND RESULT] {}: success={} (output: {})",
                    name,
                    success,
                    output.trim()
                );
            }
            BrowserEvent::DownloadProgress {
                download_id,
                filename,
                received_bytes,
                total_bytes,
                state,
            } => {
                let json = serde_json::json!({
                    "download_id": download_id,
                    "filename": filename,
                    "received_bytes": received_bytes,
                    "total_bytes": total_bytes,
                    "state": state,
                });
                let script_chrome = format!(
                    "if (window.__downloadProgress) {{ window.__downloadProgress({}); }}",
                    json
                );
                let script_sidebar = format!(
                    "if (window.__syncDownloads) {{ window.__syncDownloads({}); }}",
                    json
                );
                for win in self.windows.values() {
                    if let Some(chrome) = &win.chrome_webview {
                        let _ = chrome.evaluate_script(&script_chrome);
                    }
                    if let Some(sidebar) = &win.sidebar_webview {
                        let _ = sidebar.evaluate_script(&script_sidebar);
                    }
                }
            }
            BrowserEvent::PermissionPrompt {
                window_id,
                permission_id,
                origin,
                permission_kind,
            } => {
                if let Some(win) = self.windows.get(&window_id) {
                    if let Some(chrome) = &win.chrome_webview {
                        let json = serde_json::json!({
                            "permission_id": permission_id,
                            "origin": origin,
                            "permission_kind": permission_kind,
                        });
                        let _ = chrome.evaluate_script(&format!(
                            "if (window.__permissionPrompt) {{ window.__permissionPrompt({}); }}",
                            json
                        ));
                    }
                }
            }
            BrowserEvent::TabCrashed(win_id, tab_id, kind) => {
                eprintln!(
                    "[TAB CRASH CONTAINMENT] Window {:?}, Tab {:?}, kind={}",
                    win_id, tab_id, kind
                );
                if let Some(win) = self.windows.get_mut(&win_id) {
                    win.tab_manager.mark_tab_crashed(tab_id);
                    win.sync_ui_state();

                    // If the entire browser engine process exited (kind == 0), reconstruct state from snapshot
                    if kind == 0 {
                        eprintln!(
                            "[ENGINE PROCESS RECONSTRUCTION] Reconstructing tabs from snapshot"
                        );
                        let snapshot = win.tab_manager.snapshot();
                        for tab in snapshot {
                            if let Some(wv) = win.tabs.get(&tab.id) {
                                let _ = wv.load_url(&tab.url);
                            }
                        }
                    } else if let Some(wv) = win.tabs.get(&tab_id) {
                        // Render per-tab recovery banner directly inside the crashed tab's webview
                        let crash_banner_html = format!(
                            r#"data:text/html,<!DOCTYPE html><html><head><meta charset="utf-8"><title>Tab Stopped Responding</title><style>body{{margin:0;padding:0;background:%23070709;color:%23f4f4f5;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;}}.box{{text-align:center;max-width:480px;padding:32px;background:%23101014;border:1px solid rgba(255,255,255,0.075);border-radius:12px;box-shadow:0 8px 32px rgba(0,0,0,0.65);}}.icon{{font-size:40px;margin-bottom:12px;}}h1{{font-size:20px;font-weight:600;margin:0 0 8px 0;color:%23f87171;}}p{{font-size:13px;color:%2384848e;line-height:1.5;margin:0 0 24px 0;}}button{{background:%23a3e635;color:%23070709;border:none;border-radius:6px;padding:10px 20px;font-size:13px;font-weight:600;cursor:pointer;}}button:hover{{background:%23bef264;}}</style></head><body><div class="box"><div class="icon">⚠️</div><h1>Page Stopped Responding</h1><p>This web page or renderer process encountered a problem and had to be halted. Other tabs and your browser session remain safe.</p><button onclick="if(window.ipc){{window.ipc.postMessage(JSON.stringify({{action:'ReloadTab',payload:{{tab_id:{}}}}}));}}else{{location.reload();}}">Reload Page</button></div></body></html>"#,
                            tab_id.0
                        );
                        let _ = wv.load_url(&crash_banner_html);
                    }
                }
            }
            BrowserEvent::ServerCertificateError {
                window_id,
                tab_id,
                request_uri,
                error_status,
            } => {
                let host = extract_host(&request_uri).unwrap_or_else(|| request_uri.clone());
                let host_html = escape_html(&host);
                let uri_html = escape_html(&request_uri);
                let bypass_ipc_json = serde_json::to_string(&serde_json::json!({
                    "action": "BypassCertificateError",
                    "payload": {
                        "tab_id": tab_id.0,
                        "host": host,
                        "url": request_uri,
                    }
                }))
                .unwrap_or_default()
                .replace("</", "<\\/");
                eprintln!(
                    "[STRICT TLS] Certificate error {} for {} on Tab {:?}",
                    error_status, request_uri, tab_id
                );
                if let Some(win) = self.windows.get(&window_id) {
                    if let Some(wv) = win.tabs.get(&tab_id) {
                        let raw_html = format!(
                            r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>Security Warning: Untrusted Certificate</title><style>:root{{color-scheme:dark;--bg-gradient:radial-gradient(circle at 50% 25%,#101014 0%,#070709 100%);--surface-card:rgba(255,255,255,0.025);--border-subtle:rgba(255,255,255,0.075);--text-main:#f4f4f5;--text-muted:#84848e;--accent:#a3e635;--accent-hover:#bef264;--danger:#ef4444;--font-family:"Segoe UI Variable Text","Segoe UI",system-ui,-apple-system,sans-serif;}}*{{box-sizing:border-box;margin:0;padding:0;}}body{{background:var(--bg-gradient);color:var(--text-main);font-family:var(--font-family);min-height:100vh;display:flex;align-items:center;justify-content:center;padding:32px 24px;user-select:none;}}.card{{background:var(--surface-card);backdrop-filter:blur(16px);border:1px solid var(--border-subtle);border-radius:16px;box-shadow:0 16px 40px rgba(0,0,0,0.55);padding:40px 36px;max-width:540px;width:100%;text-align:center;}}.icon-badge{{width:64px;height:64px;margin:0 auto 20px;border-radius:50%;background:rgba(239,68,68,0.12);border:1px solid rgba(239,68,68,0.3);display:flex;align-items:center;justify-content:center;}}.icon-badge svg{{width:32px;height:32px;stroke:var(--danger);stroke-width:2;stroke-linecap:round;stroke-linejoin:round;fill:none;}}h1{{font-size:22px;font-weight:600;letter-spacing:-0.3px;margin-bottom:12px;color:var(--text-main);}}p.desc{{font-size:13px;color:var(--text-muted);line-height:1.6;margin-bottom:20px;}}p.desc strong{{color:var(--text-main);word-break:break-all;}}.uri-container{{margin-bottom:24px;padding:10px 14px;background:rgba(0,0,0,0.3);border:1px solid var(--border-subtle);border-radius:8px;display:flex;align-items:center;justify-content:space-between;gap:12px;font-size:12px;font-family:monospace;}}.uri-text{{color:#e4e4e7;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;flex:1;text-align:left;}}.error-code{{color:#f87171;background:rgba(239,68,68,0.15);padding:2px 8px;border-radius:4px;font-size:11px;flex-shrink:0;}}.button-group{{display:flex;align-items:center;justify-content:center;gap:12px;}}button{{border:none;border-radius:8px;padding:10px 22px;font-size:13px;font-weight:500;cursor:pointer;font-family:inherit;transition:background 0.12s ease;}}.btn-safety{{background:var(--accent);color:#0b0b0d;font-weight:600;box-shadow:0 4px 14px rgba(163,230,53,0.22);}}.btn-safety:hover{{background:var(--accent-hover);}}.btn-advanced{{background:rgba(255,255,255,0.06);color:var(--text-muted);border:1px solid var(--border-subtle);}}.btn-advanced:hover{{background:rgba(255,255,255,0.1);color:var(--text-main);}}.advanced-drawer{{display:none;margin-top:24px;padding:18px;background:rgba(0,0,0,0.35);border:1px solid rgba(255,255,255,0.06);border-radius:10px;text-align:left;}}.advanced-drawer p{{font-size:12px;color:var(--text-muted);line-height:1.6;margin-bottom:14px;}}.btn-proceed{{background:transparent;color:#f87171;padding:6px 12px;border:1px solid rgba(239,68,68,0.3);border-radius:6px;font-size:12px;display:inline-block;}}.btn-proceed:hover{{background:rgba(239,68,68,0.12);color:#fca5a5;}}</style></head><body><div class="card"><div class="icon-badge"><svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg></div><h1>Your connection is not private</h1><p class="desc">Evergreen Neo prevented connection to <strong>{host_html}</strong> because its security certificate is untrusted, self-signed, or expired. Attackers might be trying to steal your information.</p><div class="uri-container"><span class="uri-text">{uri_html}</span><span class="error-code">NET::ERR_CERT_INVALID</span></div><div class="button-group"><button class="btn-safety" id="safetyBtn" onclick="goBack()">Go Back to Safety</button><button class="btn-advanced" id="advancedBtn" onclick="toggleAdvanced()">Advanced ▾</button></div><div class="advanced-drawer" id="advancedDrawer"><p>This server could not prove that it is <strong>{host_html}</strong>; its security certificate is not trusted by your computer's operating system. This may be caused by a misconfiguration or an attacker intercepting your connection.</p><button class="btn-proceed" id="proceedBtn" onclick="bypass()">Proceed to {host_html} (unsafe)</button></div></div><script>const BYPASS_MSG={bypass_ipc_json};function goBack(){{if(window.history.length>1){{window.history.back();}}else{{location.href='evergreen://newtab';}}}}function toggleAdvanced(){{const d=document.getElementById('advancedDrawer');const b=document.getElementById('advancedBtn');const h=(d.style.display==='none'||!d.style.display);d.style.display=h?'block':'none';b.textContent=h?'Advanced ▴':'Advanced ▾';}}function bypass(){{if(window.ipc){{window.ipc.postMessage(JSON.stringify(BYPASS_MSG));}}else{{location.reload();}}}}</script></body></html>"#,
                            host_html = host_html,
                            uri_html = uri_html,
                            bypass_ipc_json = bypass_ipc_json
                        );
                        let warning_html =
                            format!("data:text/html,{}", sanitize_data_uri_fragment(&raw_html));
                        let _ = wv.load_url(&warning_html);
                    }
                }
            }
            BrowserEvent::Shortcut(win_id, shortcut) => match shortcut.as_str() {
                "Ctrl+T" => self.handle_create_tab(win_id, None),
                "Ctrl+Shift+T" => {
                    let target_url = if let Some(win) = self.windows.get_mut(&win_id) {
                        win.tab_manager.pop_last_closed()
                    } else {
                        None
                    };
                    if let Some(url) = target_url {
                        self.handle_create_tab(win_id, Some(url));
                    }
                }
                "Ctrl+N" => {
                    self.create_browser_window(event_loop, None);
                }
                "Ctrl+Shift+N" => {
                    self.create_browser_window(event_loop, None);
                }
                "Ctrl+W" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            let id = active.id;
                            self.handle_close_tab(win_id, id, event_loop);
                        }
                    }
                }
                "Ctrl+L" | "Ctrl+E" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.open_command_bar();
                    }
                }
                "Ctrl+K" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.toggle_command_bar();
                    }
                }
                "Ctrl+F" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.close_command_bar();
                        win.find_bar_open = true;
                        win.sync_escape_capture();
                        win.update_layout();
                        if let Some(chrome) = &win.chrome_webview {
                            accelerator::focus_webview(chrome);
                            let _ = chrome.evaluate_script(
                                "if (window.__toggleFindBar) { window.__toggleFindBar(); }",
                            );
                        }
                    }
                }
                "Ctrl+J" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.toggle_sidebar("downloads", &self.cert_cache, self.proxy.clone());
                    }
                }
                "Ctrl+P" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                let _ = wv.evaluate_script("window.print()");
                            }
                        }
                    }
                }
                "Ctrl+Shift+R" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                let _ = wv.evaluate_script("location.reload(true)");
                            }
                        }
                    }
                }
                "Ctrl+R" | "F5" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                let _ = wv.reload();
                            }
                        }
                    }
                }
                "Alt+Left" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                let _ = wv.go_back();
                            }
                        }
                    }
                }
                "Alt+Right" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                let _ = wv.go_forward();
                            }
                        }
                    }
                }
                "Ctrl+Tab" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        if win.neo_state.command_bar_open {
                            if let Some(chrome) = &win.chrome_webview {
                                let _ = chrome.evaluate_script(
                                    "if (window.__stepTabSelection) { window.__stepTabSelection(1); }",
                                );
                            }
                        } else {
                            win.open_command_bar();
                        }
                    }
                }
                "Ctrl+Shift+Tab" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        if win.neo_state.command_bar_open {
                            if let Some(chrome) = &win.chrome_webview {
                                let _ = chrome.evaluate_script(
                                    "if (window.__stepTabSelection) { window.__stepTabSelection(-1); }",
                                );
                            }
                        } else {
                            win.open_command_bar();
                        }
                    }
                }
                "Ctrl+1" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.switch_to_tab_index(0, &self.cert_cache);
                    }
                }
                "Ctrl+2" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.switch_to_tab_index(1, &self.cert_cache);
                    }
                }
                "Ctrl+3" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.switch_to_tab_index(2, &self.cert_cache);
                    }
                }
                "Ctrl+4" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.switch_to_tab_index(3, &self.cert_cache);
                    }
                }
                "Ctrl+5" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.switch_to_tab_index(4, &self.cert_cache);
                    }
                }
                "Ctrl+6" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.switch_to_tab_index(5, &self.cert_cache);
                    }
                }
                "Ctrl+7" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.switch_to_tab_index(6, &self.cert_cache);
                    }
                }
                "Ctrl+8" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        win.switch_to_tab_index(7, &self.cert_cache);
                    }
                }
                "Ctrl+9" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        if let Some(last_id) = win.tab_manager.tabs().last().map(|t| t.id) {
                            win.handle_switch_tab(last_id, &self.cert_cache);
                        }
                    }
                }
                "Ctrl+Plus" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.set_active_zoom(win.get_active_zoom() + 0.1);
                    }
                }
                "Ctrl+Minus" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.set_active_zoom(win.get_active_zoom() - 0.1);
                    }
                }
                "Ctrl+Zero" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        win.set_active_zoom(1.0);
                    }
                }
                "Escape" => {
                    if let Some(win) = self.windows.get_mut(&win_id) {
                        if win.neo_state.command_bar_open {
                            win.close_command_bar();
                        } else if win.find_bar_open {
                            win.find_bar_open = false;
                            win.sync_escape_capture();
                            win.handle_close_find_in_page();
                            win.update_layout();
                            if let Some(c) = &win.chrome_webview {
                                let _ = c.evaluate_script(
                                    "if (window.__closeFindBar) { window.__closeFindBar(); }",
                                );
                            }
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    accelerator::focus_webview(wv);
                                }
                            }
                        } else if win.is_sidebar_open {
                            win.close_sidebar();
                            if let Some(c) = &win.chrome_webview {
                                let _ = c.evaluate_script("if (window.__syncSidebarState) window.__syncSidebarState(null);");
                            }
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    accelerator::focus_webview(wv);
                                }
                            }
                        }
                    }
                }
                "F12" => {
                    if let Some(win) = self.windows.get(&win_id) {
                        if let Some(active) = win.tab_manager.active_tab() {
                            if let Some(wv) = win.tabs.get(&active.id) {
                                wv.open_devtools();
                            }
                        }
                    }
                }
                _ => {}
            },
            BrowserEvent::EdgeCursorTick => {
                let now_ms = Self::now_millis();
                let mut any_foreground = false;
                for win_ctx in self.windows.values_mut() {
                    win_ctx.process_pending_command_bar_hide(now_ms);
                    if win_ctx.tick_edge_trigger(now_ms) {
                        any_foreground = true;
                    }
                }
                if !any_foreground {
                    self.set_cursor_polling(false);
                }
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.windows.remove(&window_id);
                if self.windows.is_empty() {
                    self.set_cursor_polling(false);
                    event_loop.exit();
                }
            }
            WindowEvent::Resized(physical_size) => {
                if let Some(win_ctx) = self.windows.get_mut(&window_id) {
                    let scale = win_ctx.window.scale_factor();
                    let logical = physical_size.to_logical::<f64>(scale);
                    win_ctx.window_width = logical.width;
                    win_ctx.window_height = logical.height;
                    if logical.width <= 0.0 || logical.height <= 0.0 {
                        win_ctx.set_gesture_highlighted(false);
                        win_ctx.top_tracker.reset();
                    }
                    win_ctx.update_layout();
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
            }
            WindowEvent::Focused(true) => {
                if let Some(win_ctx) = self.windows.get(&window_id) {
                    win_ctx.wake_active();
                }
                self.set_cursor_polling(true);
            }
            WindowEvent::CursorEntered { .. } => {
                if let Some(win_ctx) = self.windows.get(&window_id) {
                    if accelerator::query_window_cursor_state(&win_ctx.window).is_some() {
                        self.set_cursor_polling(true);
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                match event.logical_key {
                    Key::Named(NamedKey::Tab) if self.modifiers.control_key() => {
                        let delta = if self.modifiers.shift_key() { -1 } else { 1 };
                        if let Some(win) = self.windows.get_mut(&window_id) {
                            if win.neo_state.command_bar_open {
                                if let Some(chrome) = &win.chrome_webview {
                                    let _ = chrome.evaluate_script(&format!(
                                        "if (window.__stepTabSelection) {{ window.__stepTabSelection({}); }}",
                                        delta
                                    ));
                                }
                            } else {
                                win.open_command_bar();
                            }
                        }
                    }
                    Key::Named(NamedKey::F12) => {
                        if let Some(win) = self.windows.get(&window_id) {
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    wv.open_devtools();
                                }
                            }
                        }
                    }
                    Key::Character(ref s)
                        if s.eq_ignore_ascii_case("t") && self.modifiers.control_key() =>
                    {
                        if self.modifiers.shift_key() {
                            let target_url = if let Some(win) = self.windows.get_mut(&window_id) {
                                win.tab_manager.pop_last_closed()
                            } else {
                                None
                            };
                            if let Some(url) = target_url {
                                self.handle_create_tab(window_id, Some(url));
                            }
                        } else {
                            self.handle_create_tab(window_id, None);
                        }
                    }
                    Key::Character(ref s)
                        if s.eq_ignore_ascii_case("n") && self.modifiers.control_key() =>
                    {
                        self.create_browser_window(event_loop, None);
                    }
                    Key::Character(ref s)
                        if s.eq_ignore_ascii_case("w") && self.modifiers.control_key() =>
                    {
                        if let Some(win) = self.windows.get(&window_id) {
                            if let Some(active) = win.tab_manager.active_tab() {
                                let id = active.id;
                                self.handle_close_tab(window_id, id, event_loop);
                            }
                        }
                    }
                    Key::Character(ref s)
                        if (s.eq_ignore_ascii_case("l") || s.eq_ignore_ascii_case("e"))
                            && self.modifiers.control_key() =>
                    {
                        if let Some(win) = self.windows.get_mut(&window_id) {
                            win.open_command_bar();
                        }
                    }
                    Key::Character(ref s)
                        if s.eq_ignore_ascii_case("k") && self.modifiers.control_key() =>
                    {
                        if let Some(win) = self.windows.get_mut(&window_id) {
                            win.toggle_command_bar();
                        }
                    }
                    Key::Character(ref s)
                        if s.eq_ignore_ascii_case("f") && self.modifiers.control_key() =>
                    {
                        if let Some(win) = self.windows.get_mut(&window_id) {
                            win.close_command_bar();
                            win.find_bar_open = true;
                            win.sync_escape_capture();
                            win.update_layout();
                            if let Some(chrome) = &win.chrome_webview {
                                accelerator::focus_webview(chrome);
                                let _ = chrome.evaluate_script(
                                    "if (window.__toggleFindBar) { window.__toggleFindBar(); }",
                                );
                            }
                        }
                    }
                    Key::Character(ref s)
                        if s.eq_ignore_ascii_case("j") && self.modifiers.control_key() =>
                    {
                        if let Some(win) = self.windows.get_mut(&window_id) {
                            win.toggle_sidebar("downloads", &self.cert_cache, self.proxy.clone());
                        }
                    }
                    Key::Character(ref s)
                        if s.eq_ignore_ascii_case("p") && self.modifiers.control_key() =>
                    {
                        if let Some(win) = self.windows.get(&window_id) {
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    let _ = wv.evaluate_script("window.print()");
                                }
                            }
                        }
                    }
                    Key::Character(ref s)
                        if s.eq_ignore_ascii_case("r") && self.modifiers.control_key() =>
                    {
                        if let Some(win) = self.windows.get(&window_id) {
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    if self.modifiers.shift_key() {
                                        let _ = wv.evaluate_script("location.reload(true)");
                                    } else {
                                        let _ = wv.reload();
                                    }
                                }
                            }
                        }
                    }
                    Key::Named(NamedKey::F5) => {
                        if let Some(win) = self.windows.get(&window_id) {
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    if self.modifiers.control_key() || self.modifiers.shift_key() {
                                        let _ = wv.evaluate_script("location.reload(true)");
                                    } else {
                                        let _ = wv.reload();
                                    }
                                }
                            }
                        }
                    }
                    Key::Named(NamedKey::Escape) => {
                        if let Some(win) = self.windows.get_mut(&window_id) {
                            if win.context_menu_open {
                                win.close_context_menu(false);
                            } else if win.neo_state.command_bar_open {
                                win.close_command_bar();
                            } else if win.find_bar_open {
                                win.find_bar_open = false;
                                win.sync_escape_capture();
                                win.handle_close_find_in_page();
                                win.update_layout();
                                if let Some(c) = &win.chrome_webview {
                                    let _ = c.evaluate_script(
                                        "if (window.__closeFindBar) { window.__closeFindBar(); }",
                                    );
                                }
                            } else if win.is_sidebar_open {
                                win.close_sidebar();
                                if let Some(c) = &win.chrome_webview {
                                    let _ = c.evaluate_script("if (window.__syncSidebarState) window.__syncSidebarState(null);");
                                }
                            }
                        }
                    }
                    Key::Character(ref s)
                        if self.modifiers.control_key()
                            && s.len() == 1
                            && s.chars().next().is_some_and(|c| c.is_ascii_digit()) =>
                    {
                        if let Some(digit) = s.chars().next().and_then(|c| c.to_digit(10)) {
                            if let Some(win) = self.windows.get_mut(&window_id) {
                                if (1..=8).contains(&digit) {
                                    win.switch_to_tab_index((digit - 1) as usize, &self.cert_cache);
                                } else if digit == 9 {
                                    if let Some(last_id) =
                                        win.tab_manager.tabs().last().map(|t| t.id)
                                    {
                                        win.handle_switch_tab(last_id, &self.cert_cache);
                                    }
                                }
                            }
                        }
                    }
                    Key::Character(ref s)
                        if self.modifiers.control_key() && (s == "+" || s == "=") =>
                    {
                        if let Some(win) = self.windows.get(&window_id) {
                            win.set_active_zoom(win.get_active_zoom() + 0.1);
                        }
                    }
                    Key::Character(ref s)
                        if self.modifiers.control_key() && (s == "-" || s == "_") =>
                    {
                        if let Some(win) = self.windows.get(&window_id) {
                            win.set_active_zoom(win.get_active_zoom() - 0.1);
                        }
                    }
                    Key::Character(ref s) if self.modifiers.control_key() && s == "0" => {
                        if let Some(win) = self.windows.get(&window_id) {
                            win.set_active_zoom(1.0);
                        }
                    }
                    Key::Named(NamedKey::ArrowLeft) if self.modifiers.alt_key() => {
                        if let Some(win) = self.windows.get(&window_id) {
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    let _ = wv.go_back();
                                }
                            }
                        }
                    }
                    Key::Named(NamedKey::ArrowRight) if self.modifiers.alt_key() => {
                        if let Some(win) = self.windows.get(&window_id) {
                            if let Some(active) = win.tab_manager.active_tab() {
                                if let Some(wv) = win.tabs.get(&active.id) {
                                    let _ = wv.go_forward();
                                }
                            }
                        }
                    }
                    Key::Named(NamedKey::Tab) if self.modifiers.control_key() => {
                        if let Some(win) = self.windows.get_mut(&window_id) {
                            let tabs = win.tab_manager.tabs();
                            if tabs.len() > 1 {
                                let current_idx = tabs
                                    .iter()
                                    .position(|t| {
                                        Some(t.id) == win.tab_manager.active_tab().map(|a| a.id)
                                    })
                                    .unwrap_or(0);
                                if self.modifiers.shift_key() {
                                    let prev_idx = if current_idx == 0 {
                                        tabs.len() - 1
                                    } else {
                                        current_idx - 1
                                    };
                                    let prev_id = tabs[prev_idx].id;
                                    win.handle_switch_tab(prev_id, &self.cert_cache);
                                } else {
                                    let next_idx = (current_idx + 1) % tabs.len();
                                    let next_id = tabs[next_idx].id;
                                    win.handle_switch_tab(next_id, &self.cert_cache);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Elevation check: enforce non-elevated running invariant
    if is_process_elevated() {
        #[cfg(target_os = "windows")]
        {
            use windows::core::w;
            use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
            unsafe {
                let _ = MessageBoxW(
                    None,
                    w!("Running Evergreen Neo with Administrator privileges is prohibited for security reasons.\n\nPlease launch the browser as a standard user."),
                    w!("Evergreen Neo - Security Warning"),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
        eprintln!("SECURITY ERROR: Running as Administrator / elevated is strictly prohibited.");
        std::process::exit(1);
    }

    // 2. Portable mode / Data directory initialization
    let exe_dir = std::env::current_exe()
        .map(|p| p.parent().unwrap_or(&p).to_path_buf())
        .unwrap_or_else(|_| std::path::PathBuf::from("."));
    let args: Vec<String> = std::env::args().collect();

    // If invoked with --uninstall, delegate to uninstall.exe and exit immediately
    if args.iter().any(|a| a == "--uninstall") {
        let uninst_exe = exe_dir.join("uninstall.exe");
        if uninst_exe.exists() {
            let mut cmd = std::process::Command::new(&uninst_exe);
            cmd.arg("--uninstall");
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000);
            }
            let _ = cmd.spawn();
        }
        return Ok(());
    }

    let data_dir = evergreen_core::env::resolve_data_directory(&exe_dir, &args);
    let _ = std::fs::create_dir_all(&data_dir);

    // Direct WebView2 runtime to store all cache, state, and profiles inside data_dir
    let wv2_data_dir = data_dir.join("webview2_data");
    let _ = std::fs::create_dir_all(&wv2_data_dir);
    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &wv2_data_dir);
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--enable-features=OverlayScrollbar,FluentOverlayScrollbar",
        );
    }

    if evergreen_core::env::is_portable_mode(&exe_dir, &args) {
        println!(
            "[PORTABLE MODE] Operating with zero system residue at: {:?}",
            data_dir
        );
    }

    // 3. Preflight runtime check
    let runtime_version = match detect_webview2_runtime() {
        Some(v) => v,
        None => {
            eprintln!("Microsoft WebView2 Runtime is required but was not found.");
            std::process::exit(1);
        }
    };
    println!("Detected Evergreen WebView2 Runtime: {}", runtime_version);

    // 4. Launch event loop
    let event_loop = EventLoop::<BrowserEvent>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    let mut app = BrowserApp::new(proxy, runtime_version);
    event_loop.run_app(&mut app)?;

    Ok(())
}

#[cfg(test)]
mod ipc_trust_tests {
    use super::{
        is_allowed_from_content, is_tab_internal, resolve_tab_url, set_tab_internal,
        validate_cert_bypass,
    };
    use evergreen_core::ipc::UiToHostMessage;
    use evergreen_core::tabs::TabId;

    #[test]
    fn page_content_cannot_reach_privileged_host_actions() {
        let blocked = [
            UiToHostMessage::OpenCertificateDialog {
                host: "'; Write-Output EVERGREEN_INJECTION_PROOF; #".to_string(),
            },
            UiToHostMessage::SaveSettings {
                settings_json: "{}".to_string(),
            },
            UiToHostMessage::RunEngineUpdate,
            UiToHostMessage::RunForkUpdate,
            UiToHostMessage::CreateTab {
                url: Some("file:///C:/Windows/System32/calc.exe".to_string()),
            },
            UiToHostMessage::Navigate {
                url: "file:///C:/Windows/System32/calc.exe".to_string(),
            },
            UiToHostMessage::OpenDevTools,
            UiToHostMessage::OpenNewWindow,
            UiToHostMessage::OpenSettings,
            UiToHostMessage::SwitchTab { id: TabId(1) },
            UiToHostMessage::CloseTab { id: TabId(1) },
            UiToHostMessage::SetSearchEngine {
                engine: "bing".to_string(),
            },
            UiToHostMessage::OpenCommandBar,
            UiToHostMessage::CloseCommandBar,
            UiToHostMessage::EdgeTriggerClicked,
            UiToHostMessage::CloseTopBar,
            UiToHostMessage::TopBarFocusChanged { focused: false },
            UiToHostMessage::OpenUrlInNewWindow {
                url: "https://example.com".to_string(),
            },
            UiToHostMessage::CloseContextMenu,
            UiToHostMessage::CopyToClipboard {
                text: "secret".to_string(),
            },
            UiToHostMessage::ContextEditAction {
                op: "paste".to_string(),
            },
            UiToHostMessage::SaveMediaUrl {
                url: "https://example.com/a.png".to_string(),
            },
        ];

        for message in blocked {
            assert!(
                !is_allowed_from_content(&message),
                "page content must not reach: {:?}",
                message
            );
        }
    }

    #[test]
    fn page_content_keeps_navigation_and_certificate_events() {
        assert!(is_allowed_from_content(&UiToHostMessage::PageNavigated {
            url: "https://example.com/".to_string(),
            title: "Example".to_string(),
        }));
        assert!(is_allowed_from_content(&UiToHostMessage::FindResult {
            current: 1,
            total: 3,
        }));
        assert!(is_allowed_from_content(
            &UiToHostMessage::BypassCertificateError {
                tab_id: TabId(7),
                host: "example.com".to_string(),
                url: "https://example.com/".to_string(),
            }
        ));
    }

    #[test]
    fn cert_bypass_requires_matching_host_and_http_scheme() {
        assert_eq!(
            validate_cert_bypass("example.com", "https://example.com/"),
            Ok("example.com".to_string())
        );
        assert_eq!(
            validate_cert_bypass("example.com", "http://example.com/login"),
            Ok("example.com".to_string())
        );

        for (host, url) in [
            ("example.com", "https://other.example/"),
            ("example.com", "https://evil.example/?h=example.com"),
            ("example.com", "file:///C:/Windows/System32/calc.exe"),
            ("example.com", "javascript:alert(1)"),
            ("example.com", "data:text/html,<h1>x</h1>"),
            ("'; Start-Process calc; #", "https://evil.example/"),
            ("example.com:443", "https://example.com:443/"),
            ("", "https://example.com/"),
            ("example.com", ""),
            ("example.com", "not a url"),
        ] {
            assert!(
                validate_cert_bypass(host, url).is_err(),
                "should be rejected: host={:?} url={:?}",
                host,
                url
            );
        }
    }

    #[test]
    fn tab_url_resolution_rejects_unsafe_schemes() {
        let template = "https://duckduckgo.com/?q=%s";
        assert_eq!(
            resolve_tab_url(Some("https://example.com".to_string()), template),
            "https://example.com"
        );
        assert_eq!(
            resolve_tab_url(Some("github.com".to_string()), template),
            "https://github.com"
        );
        assert_eq!(resolve_tab_url(None, template), "evergreen://newtab");

        for raw in [
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            "data:text/html,<h1>x</h1>",
            "vbscript:msgbox(1)",
        ] {
            assert_eq!(
                resolve_tab_url(Some(raw.to_string()), template),
                "evergreen://newtab",
                "should fall back to the new tab page: {:?}",
                raw
            );
        }
    }

    #[test]
    fn internal_tab_state_tracks_lifecycle() {
        let tab = TabId(9_000_001);
        assert!(!is_tab_internal(tab));

        set_tab_internal(tab, true);
        assert!(is_tab_internal(tab));

        set_tab_internal(tab, true);
        assert!(is_tab_internal(tab));

        set_tab_internal(tab, false);
        assert!(!is_tab_internal(tab));

        assert!(!is_tab_internal(TabId(9_000_002)));
    }

    /// Guards the plumbing, not just the predicate: if someone removes the check from
    /// the tab WebView's IPC handler, the behavioural tests above still pass, so this
    /// asserts the call site itself.
    #[test]
    fn tab_webview_ipc_handler_enforces_the_allowlist() {
        const SOURCE: &str = include_str!("main.rs");

        let start = SOURCE
            .find("fn create_tab_webview(")
            .expect("create_tab_webview must exist");
        let end = SOURCE[start..]
            .find("\n    fn ")
            .map(|offset| start + offset)
            .unwrap_or(SOURCE.len());
        let body = &SOURCE[start..end];

        let handler = body
            .find(".with_ipc_handler(")
            .expect("the tab WebView must register an IPC handler");
        let handler = &body[handler..];

        assert!(
            handler.contains("is_allowed_from_content(&msg)"),
            "the tab WebView IPC handler must call is_allowed_from_content"
        );
        assert!(
            handler.contains("is_tab_internal(tab_id)"),
            "the tab WebView IPC handler must exempt internal pages via is_tab_internal"
        );

        let guard_at = handler
            .find("is_allowed_from_content(&msg)")
            .expect("guard present");
        let forward_at = handler
            .find("BrowserEvent::Ipc(")
            .expect("the handler forwards messages to the host");
        assert!(
            guard_at < forward_at,
            "the allowlist check must run before the message is forwarded"
        );
    }

    #[test]
    fn tab_webview_navigation_handler_orders_internal_trust_after_cancellation() {
        const SOURCE: &str = include_str!("main.rs");

        let start = SOURCE
            .find("fn create_tab_webview(")
            .expect("create_tab_webview must exist");
        let end = SOURCE[start..]
            .find("\n    fn ")
            .map(|offset| start + offset)
            .unwrap_or(SOURCE.len());
        let body = &SOURCE[start..end];

        let nav_handler = body
            .find(".with_navigation_handler(")
            .expect("the tab WebView must register a navigation handler");
        let nav_body = &body[nav_handler..];

        let cancel_settings = nav_body
            .find("nav_url.starts_with(\"evergreen://settings\")")
            .expect("settings navigation intercept must exist");
        let set_internal = nav_body
            .find("set_tab_internal(tab_id, nav_url.starts_with(\"evergreen://\"))")
            .expect("set_tab_internal must exist in navigation handler");

        assert!(
            cancel_settings < set_internal,
            "set_tab_internal must run AFTER cancelled navigation checks to prevent trust leaks"
        );
    }
}
