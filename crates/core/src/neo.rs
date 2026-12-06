//! Pure, engine-agnostic state and geometry helpers for Evergreen Neo.
//!
//! Covers four-sided edge-hover detection (with corner dead-zones and dwell debounce),
//! Spotlight tab filtering/selection, and overlay visibility state.

use crate::tabs::TabState;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Maximum allowed size for user `mods/theme.css` overrides (256 KiB).
pub const MAX_THEME_CSS_BYTES: usize = 256 * 1024;

/// Window edge along which the NEO search trigger pill can appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EdgeSide {
    Top,
    Right,
    Bottom,
    Left,
}

/// Logical coordinate rectangle in window-client DIPs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl LogicalRect {
    /// Returns true if `(px, py)` lies inside the rectangle (inclusive of top/left, exclusive of bottom/right).
    pub fn contains(&self, px: f64, py: f64) -> bool {
        if !px.is_finite()
            || !py.is_finite()
            || !self.x.is_finite()
            || !self.y.is_finite()
            || !self.width.is_finite()
            || !self.height.is_finite()
            || self.width <= 0.0
            || self.height <= 0.0
        {
            return false;
        }
        px >= self.x && px < self.x + self.width && py >= self.y && py < self.y + self.height
    }
}

/// Per-edge activation toggles for the edge-hover search trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeMask {
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
    pub left: bool,
}

impl Default for EdgeMask {
    fn default() -> Self {
        Self {
            top: true,
            right: true,
            bottom: true,
            left: true,
        }
    }
}

impl EdgeMask {
    pub fn is_enabled(self, side: EdgeSide) -> bool {
        match side {
            EdgeSide::Top => self.top,
            EdgeSide::Right => self.right,
            EdgeSide::Bottom => self.bottom,
            EdgeSide::Left => self.left,
        }
    }
}

/// Configuration for four-sided edge-hover trigger detection and pill sizing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EdgeZoneConfig {
    /// Logical pixel thickness of the active hot-zone along each edge.
    pub edge_thickness: f64,
    /// Minimum logical pixel exclusion from all four window corners (>= 32.0 enforced).
    pub corner_deadzone: f64,
    /// Required cursor dwell duration in milliseconds before showing the trigger pill.
    pub dwell_ms: u64,
    /// Width of the floating trigger pill in logical pixels.
    pub pill_width: f64,
    /// Height of the floating trigger pill in logical pixels.
    pub pill_height: f64,
    /// Inset margin from the outer window border for the floating pill.
    pub edge_margin: f64,
    /// Which edges are enabled.
    pub enabled_edges: EdgeMask,
}

impl Default for EdgeZoneConfig {
    fn default() -> Self {
        Self {
            edge_thickness: 18.0,
            corner_deadzone: 36.0,
            dwell_ms: 110,
            pill_width: 64.0,
            pill_height: 64.0,
            edge_margin: 8.0,
            enabled_edges: EdgeMask::default(),
        }
    }
}

impl EdgeZoneConfig {
    /// Enforces the minimum 32px corner dead-zone invariant so resize handles and window captions stay unobstructed.
    pub fn effective_deadzone(&self) -> f64 {
        if self.corner_deadzone.is_finite() {
            self.corner_deadzone.max(32.0)
        } else {
            32.0
        }
    }
}

/// Determines which window edge (if any) a client-relative logical cursor coordinate hits.
///
/// Rejects non-finite coordinates, negative/out-of-bounds multi-monitor coordinates,
/// undersized windows, and all four corner dead-zones.
pub fn hit_test_edge(
    cursor_x: f64,
    cursor_y: f64,
    win_width: f64,
    win_height: f64,
    cfg: &EdgeZoneConfig,
) -> Option<EdgeSide> {
    if !cursor_x.is_finite()
        || !cursor_y.is_finite()
        || !win_width.is_finite()
        || !win_height.is_finite()
        || !cfg.edge_thickness.is_finite()
        || cfg.edge_thickness <= 0.0
        || win_width <= 0.0
        || win_height <= 0.0
    {
        return None;
    }

    if cursor_x < 0.0 || cursor_y < 0.0 || cursor_x >= win_width || cursor_y >= win_height {
        return None;
    }

    let deadzone = cfg.effective_deadzone();
    let thickness = cfg.edge_thickness;

    let in_horiz_interior =
        win_width > 2.0 * deadzone && cursor_x >= deadzone && cursor_x <= (win_width - deadzone);
    let in_vert_interior =
        win_height > 2.0 * deadzone && cursor_y >= deadzone && cursor_y <= (win_height - deadzone);

    if cfg.enabled_edges.is_enabled(EdgeSide::Top) && in_horiz_interior && cursor_y < thickness {
        return Some(EdgeSide::Top);
    }
    if cfg.enabled_edges.is_enabled(EdgeSide::Bottom)
        && in_horiz_interior
        && cursor_y >= (win_height - thickness)
    {
        return Some(EdgeSide::Bottom);
    }
    if cfg.enabled_edges.is_enabled(EdgeSide::Left) && in_vert_interior && cursor_x < thickness {
        return Some(EdgeSide::Left);
    }
    if cfg.enabled_edges.is_enabled(EdgeSide::Right)
        && in_vert_interior
        && cursor_x >= (win_width - thickness)
    {
        return Some(EdgeSide::Right);
    }

    None
}

/// Computes the clamped logical window-relative bounds for the floating edge trigger pill.
pub fn compute_trigger_bounds(
    edge: EdgeSide,
    cursor_x: f64,
    cursor_y: f64,
    win_width: f64,
    win_height: f64,
    cfg: &EdgeZoneConfig,
) -> Option<LogicalRect> {
    if !cursor_x.is_finite()
        || !cursor_y.is_finite()
        || !win_width.is_finite()
        || !win_height.is_finite()
        || !cfg.pill_width.is_finite()
        || !cfg.pill_height.is_finite()
        || !cfg.edge_margin.is_finite()
        || cfg.pill_width <= 0.0
        || cfg.pill_height <= 0.0
        || cfg.edge_margin < 0.0
    {
        return None;
    }

    if win_width < cfg.pill_width + 2.0 * cfg.edge_margin
        || win_height < cfg.pill_height + 2.0 * cfg.edge_margin
    {
        return None;
    }

    let deadzone = cfg.effective_deadzone();

    let clamp_axis = |cursor: f64, pill_len: f64, win_len: f64| -> f64 {
        let ideal = cursor - pill_len * 0.5;
        let (min_pos, max_pos) = if win_len >= 2.0 * deadzone + pill_len {
            (deadzone, win_len - deadzone - pill_len)
        } else {
            (cfg.edge_margin, win_len - cfg.edge_margin - pill_len)
        };
        ideal.clamp(min_pos, max_pos)
    };

    let (x, y) = match edge {
        EdgeSide::Top => (
            clamp_axis(cursor_x, cfg.pill_width, win_width),
            cfg.edge_margin,
        ),
        EdgeSide::Bottom => (
            clamp_axis(cursor_x, cfg.pill_width, win_width),
            win_height - cfg.edge_margin - cfg.pill_height,
        ),
        EdgeSide::Left => (
            cfg.edge_margin,
            clamp_axis(cursor_y, cfg.pill_height, win_height),
        ),
        EdgeSide::Right => (
            win_width - cfg.edge_margin - cfg.pill_width,
            clamp_axis(cursor_y, cfg.pill_height, win_height),
        ),
    };

    Some(LogicalRect {
        x,
        y,
        width: cfg.pill_width,
        height: cfg.pill_height,
    })
}

/// State of the four-sided edge-hover trigger dwell tracker.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum EdgeDwellState {
    #[default]
    Idle,
    Hovering {
        edge: EdgeSide,
        entered_at_ms: u64,
    },
    Visible {
        edge: EdgeSide,
        bounds: LogicalRect,
    },
}

/// Deterministic state machine managing edge-hover dwell timing and visibility.
#[derive(Debug, Clone, Default)]
pub struct EdgeDwellTracker {
    state: EdgeDwellState,
}

impl EdgeDwellTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> &EdgeDwellState {
        &self.state
    }

    pub fn reset(&mut self) {
        self.state = EdgeDwellState::Idle;
    }

    /// Advances the tracker given the current cursor position (in logical window coordinates)
    /// and window interaction guards.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        cursor: Option<(f64, f64)>,
        win_size: (f64, f64),
        now_ms: u64,
        window_focused: bool,
        command_bar_open: bool,
        pointer_pressed: bool,
        cfg: &EdgeZoneConfig,
    ) -> &EdgeDwellState {
        if !window_focused || command_bar_open {
            self.state = EdgeDwellState::Idle;
            return &self.state;
        }

        let Some((cx, cy)) = cursor else {
            self.state = EdgeDwellState::Idle;
            return &self.state;
        };

        let clicking_visible_pill = matches!(
            self.state,
            EdgeDwellState::Visible { bounds, .. } if bounds.contains(cx, cy)
        );
        if pointer_pressed && !clicking_visible_pill {
            self.state = EdgeDwellState::Idle;
            return &self.state;
        }

        let (win_w, win_h) = win_size;
        let hit = hit_test_edge(cx, cy, win_w, win_h, cfg);

        match self.state {
            EdgeDwellState::Visible { edge, bounds } => {
                if bounds.contains(cx, cy) || hit == Some(edge) {
                    // Remain visible and keep bounds anchored while hovered.
                } else if let Some(new_edge) = hit {
                    if cfg.dwell_ms == 0 {
                        if let Some(new_bounds) =
                            compute_trigger_bounds(new_edge, cx, cy, win_w, win_h, cfg)
                        {
                            self.state = EdgeDwellState::Visible {
                                edge: new_edge,
                                bounds: new_bounds,
                            };
                        } else {
                            self.state = EdgeDwellState::Idle;
                        }
                    } else {
                        self.state = EdgeDwellState::Hovering {
                            edge: new_edge,
                            entered_at_ms: now_ms,
                        };
                    }
                } else {
                    self.state = EdgeDwellState::Idle;
                }
            }
            EdgeDwellState::Hovering {
                edge,
                entered_at_ms,
            } => match hit {
                Some(h) if h == edge => {
                    if now_ms.saturating_sub(entered_at_ms) >= cfg.dwell_ms {
                        if let Some(bounds) =
                            compute_trigger_bounds(edge, cx, cy, win_w, win_h, cfg)
                        {
                            self.state = EdgeDwellState::Visible { edge, bounds };
                        } else {
                            self.state = EdgeDwellState::Idle;
                        }
                    }
                }
                Some(other_edge) => {
                    self.state = EdgeDwellState::Hovering {
                        edge: other_edge,
                        entered_at_ms: now_ms,
                    };
                }
                None => {
                    self.state = EdgeDwellState::Idle;
                }
            },
            EdgeDwellState::Idle => {
                if let Some(edge) = hit {
                    if cfg.dwell_ms == 0 {
                        if let Some(bounds) =
                            compute_trigger_bounds(edge, cx, cy, win_w, win_h, cfg)
                        {
                            self.state = EdgeDwellState::Visible { edge, bounds };
                        }
                    } else {
                        self.state = EdgeDwellState::Hovering {
                            edge,
                            entered_at_ms: now_ms,
                        };
                    }
                }
            }
        }

        &self.state
    }
}

/// Configuration for the fixed Android/Apple-style top gesture handle and expanded top search bar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopGestureConfig {
    /// Width of the centered top gesture handle hit-zone in logical pixels.
    pub handle_width: f64,
    /// Height of the centered top gesture handle hit-zone from `y = 0` in logical pixels.
    pub handle_height: f64,
    /// Preferred width of the expanded top search + menu bar.
    pub bar_width: f64,
    /// Height of the expanded top search + menu bar host bounds.
    pub bar_height: f64,
    /// Top margin for the expanded top bar.
    pub bar_top_margin: f64,
    /// Brief hover confirm delay (ms) before expanding the top search + menu bar.
    pub confirm_dwell_ms: u64,
    /// Grace delay (ms) after cursor leaves an unfocused top bar before collapsing.
    pub dismiss_grace_ms: u64,
}

impl Default for TopGestureConfig {
    fn default() -> Self {
        Self {
            handle_width: 220.0,
            handle_height: 26.0,
            bar_width: 680.0,
            bar_height: 70.0,
            bar_top_margin: 8.0,
            confirm_dwell_ms: 160,
            dismiss_grace_ms: 220,
        }
    }
}

/// Computes the centered logical bounds for the top Android/Apple gesture indicator strip.
pub fn compute_top_handle_bounds(win_width: f64, cfg: &TopGestureConfig) -> Option<LogicalRect> {
    if !win_width.is_finite() || win_width <= 64.0 {
        return None;
    }
    let width = cfg.handle_width.min((win_width - 32.0).max(64.0));
    let x = ((win_width - width) * 0.5).max(0.0);
    Some(LogicalRect {
        x,
        y: 0.0,
        width,
        height: cfg.handle_height,
    })
}

/// Computes the centered logical bounds for the expanded top search + menu bar.
pub fn compute_top_bar_bounds(win_width: f64, cfg: &TopGestureConfig) -> LogicalRect {
    let clamped_w = cfg.bar_width.min((win_width - 24.0).max(260.0));
    let x = ((win_width - clamped_w) * 0.5).max(12.0);
    LogicalRect {
        x,
        y: cfg.bar_top_margin,
        width: clamped_w,
        height: cfg.bar_height,
    }
}

/// State of the top-center Android/Apple gesture bar interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TopGestureState {
    #[default]
    HandleIdle,
    HandleHovering {
        entered_at_ms: u64,
    },
    BarOpen {
        left_at_ms: Option<u64>,
    },
    WaitPointerExit,
}

/// Deterministic state machine controlling top gesture highlight -> confirm delay -> Spotlight open.
#[derive(Debug, Clone, Default)]
pub struct TopGestureTracker {
    state: TopGestureState,
}

impl TopGestureTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> TopGestureState {
        self.state
    }

    pub fn reset(&mut self) {
        self.state = TopGestureState::HandleIdle;
    }

    pub fn force_open_bar(&mut self) {
        self.state = TopGestureState::BarOpen { left_at_ms: None };
    }

    /// Prevents immediate re-triggering if the cursor is still resting over the top handle
    /// right after the Spotlight menu opens or closes.
    pub fn wait_until_exit(&mut self) {
        self.state = TopGestureState::WaitPointerExit;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        cursor: Option<(f64, f64)>,
        win_size: (f64, f64),
        now_ms: u64,
        window_focused: bool,
        command_bar_open: bool,
        top_bar_input_focused: bool,
        pointer_pressed: bool,
        cfg: &TopGestureConfig,
    ) -> TopGestureState {
        let (win_w, _win_h) = win_size;
        if command_bar_open {
            self.state = TopGestureState::WaitPointerExit;
            return self.state;
        }

        let Some(handle_bounds) = compute_top_handle_bounds(win_w, cfg) else {
            self.state = TopGestureState::HandleIdle;
            return self.state;
        };
        let bar_bounds = compute_top_bar_bounds(win_w, cfg);

        let in_handle = cursor.is_some_and(|(cx, cy)| handle_bounds.contains(cx, cy));
        let in_bar = cursor.is_some_and(|(cx, cy)| bar_bounds.contains(cx, cy));

        match self.state {
            TopGestureState::WaitPointerExit => {
                if !in_handle {
                    self.state = TopGestureState::HandleIdle;
                }
            }
            TopGestureState::HandleIdle => {
                if window_focused && in_handle && !pointer_pressed {
                    if cfg.confirm_dwell_ms == 0 {
                        self.state = TopGestureState::BarOpen { left_at_ms: None };
                    } else {
                        self.state = TopGestureState::HandleHovering {
                            entered_at_ms: now_ms,
                        };
                    }
                }
            }
            TopGestureState::HandleHovering { entered_at_ms } => {
                if !window_focused || !in_handle {
                    self.state = TopGestureState::HandleIdle;
                } else if now_ms.saturating_sub(entered_at_ms) >= cfg.confirm_dwell_ms {
                    self.state = TopGestureState::BarOpen { left_at_ms: None };
                }
            }
            TopGestureState::BarOpen { left_at_ms } => {
                if !window_focused && !top_bar_input_focused {
                    self.state = TopGestureState::HandleIdle;
                } else if in_bar || in_handle || top_bar_input_focused {
                    self.state = TopGestureState::BarOpen { left_at_ms: None };
                } else if pointer_pressed {
                    self.state = TopGestureState::HandleIdle;
                } else {
                    match left_at_ms {
                        None => {
                            if cfg.dismiss_grace_ms == 0 {
                                self.state = TopGestureState::HandleIdle;
                            } else {
                                self.state = TopGestureState::BarOpen {
                                    left_at_ms: Some(now_ms),
                                };
                            }
                        }
                        Some(started) => {
                            if now_ms.saturating_sub(started) >= cfg.dismiss_grace_ms {
                                self.state = TopGestureState::HandleIdle;
                            }
                        }
                    }
                }
            }
        }

        self.state
    }
}

/// Overlay visibility state for state-gated keyboard routing (e.g. `Escape` key).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NeoOverlayState {
    pub command_bar_open: bool,
    pub top_bar_open: bool,
    pub top_bar_input_focused: bool,
    pub edge_trigger_side: Option<EdgeSide>,
}

impl NeoOverlayState {
    /// Returns true if any browser-owned overlay is active and should capture `Escape`.
    pub fn should_capture_escape(
        &self,
        is_sidebar_open: bool,
        find_bar_open: bool,
        permission_bar_open: bool,
    ) -> bool {
        self.command_bar_open
            || self.top_bar_open
            || is_sidebar_open
            || find_bar_open
            || permission_bar_open
    }
}

/// Filters and ranks open tabs for the Spotlight command bar list.
///
/// Empty or whitespace-only queries return all tabs in order.
/// Multi-token queries require every whitespace-separated token to match either `title` or `url`
/// (case-insensitive), ranking title prefix matches before title substring matches before URL matches.
pub fn filter_tabs<'a>(tabs: &'a [TabState], query: &str) -> Vec<&'a TabState> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return tabs.iter().collect();
    }

    let tokens: Vec<String> = trimmed
        .split_whitespace()
        .map(|t| t.to_ascii_lowercase())
        .collect();
    let full_query = trimmed.to_ascii_lowercase();

    let mut ranked: Vec<(u8, usize, &'a TabState)> = Vec::new();
    for (idx, tab) in tabs.iter().enumerate() {
        let title_lc = tab.title.to_ascii_lowercase();
        let url_lc = tab.url.to_ascii_lowercase();

        let all_match = tokens
            .iter()
            .all(|tok| title_lc.contains(tok.as_str()) || url_lc.contains(tok.as_str()));

        if !all_match {
            continue;
        }

        let rank = if title_lc.starts_with(&full_query) {
            0
        } else if title_lc.contains(&full_query) || tokens.iter().all(|t| title_lc.contains(t)) {
            1
        } else {
            2
        };

        ranked.push((rank, idx, tab));
    }

    ranked.sort_by_key(|(rank, idx, _)| (*rank, *idx));
    ranked.into_iter().map(|(_, _, tab)| tab).collect()
}

/// Moves a vertical selection cursor with wrap-around, returning `None` when `len == 0`.
pub fn step_selection(current: Option<usize>, delta: isize, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }

    let len_isize = len as isize;
    let next = match current {
        Some(idx) => {
            let clamped = (idx.min(len - 1)) as isize;
            (clamped + delta).rem_euclid(len_isize) as usize
        }
        None => {
            if delta >= 0 {
                0
            } else {
                len - 1
            }
        }
    };
    Some(next)
}

/// Loads `mods/theme.css` under `base_dir` with canonical path containment and a 256 KiB cap.
///
/// Rejects symlinks resolving outside `<base_dir>/mods`, non-regular files, oversized files,
/// and invalid UTF-8.
pub fn load_safe_theme_css(base_dir: &Path) -> Option<String> {
    let mods_dir = base_dir.join("mods");
    let theme_path = mods_dir.join("theme.css");

    let canon_mods = std::fs::canonicalize(&mods_dir).ok()?;
    let canon_theme = std::fs::canonicalize(&theme_path).ok()?;
    if !canon_theme.starts_with(&canon_mods) {
        return None;
    }

    let meta = std::fs::metadata(&canon_theme).ok()?;
    if !meta.is_file() || meta.len() > MAX_THEME_CSS_BYTES as u64 {
        return None;
    }

    std::fs::read_to_string(&canon_theme).ok()
}

/// Builds a JS snippet that injects CSS strictly via DOM `style.textContent` using JSON escaping,
/// preventing `</style><script>` breakout into privileged overlay DOMs.
pub fn build_theme_injection_script(css: &str) -> Option<String> {
    let json_css = serde_json::to_string(css).ok()?;
    Some(format!(
        "(() => {{ let s = document.getElementById('__evergreen_neo_theme'); if (!s) {{ s = document.createElement('style'); s.id = '__evergreen_neo_theme'; document.head.appendChild(s); }} s.textContent = {}; }})();",
        json_css
    ))
}
