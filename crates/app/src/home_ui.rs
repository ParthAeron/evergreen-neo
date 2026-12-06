//! Default Home Screen (New Tab Page) for Evergreen NEO
//! Styled in Direction 01 — Fluent Desktop (WinUI 3 / Edge Dev minimal).
//! Clean start page with search input and zero clutter (no quick link tiles).
//! Uses official project logo with transparent background.

pub const LOGO_BASE64: &str = include_str!("../ui/logo_full.b64");

pub const HOME_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>New Tab - Evergreen Neo</title>
  <link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%239595a6' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E%3Crect x='3' y='3' width='18' height='18' rx='3'/%3E%3Cpath d='M3 9h18'/%3E%3Cpath d='M9 3v6'/%3E%3C/svg%3E">
  <style>
    :root {
      color-scheme: dark;
      --bg-gradient: radial-gradient(circle at 50% 25%, #101013 0%, #070709 100%);
      --surface-card: rgba(255, 255, 255, 0.03);
      --border-subtle: rgba(255, 255, 255, 0.075);
      --border-focus: rgba(255, 255, 255, 0.22);
      --text-main: #f4f4f6;
      --text-muted: #84848e;
      --accent: #a3e635;
      --accent-green: #a3e635;
      --font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif;
    }

    * {
      box-sizing: border-box;
      margin: 0;
      padding: 0;
    }

    ::selection {
      background: rgba(163, 230, 53, 0.34);
      color: var(--text-main);
    }

    body {
      background: var(--bg-gradient);
      color: var(--text-main);
      font-family: var(--font-family);
      min-height: 100vh;
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      padding: 40px 24px;
      user-select: none;
    }

    .main-content {
      display: flex;
      flex-direction: column;
      align-items: center;
      max-width: 600px;
      width: 100%;
      margin-top: -5vh;
      animation: homeIn 180ms cubic-bezier(0.16, 1, 0.3, 1);
    }

    @keyframes homeIn {
      from {
        opacity: 0;
        transform: translateY(8px) scale(0.985);
      }
      to {
        opacity: 1;
        transform: translateY(0) scale(1);
      }
    }

    /* Logo & Branding */
    .brand {
      display: flex;
      flex-direction: column;
      align-items: center;
      margin-bottom: 28px;
    }

    .brand-logo {
      width: 255px;
      height: 85px;
      max-width: 90vw;
      object-fit: contain;
      background: transparent;
      margin-bottom: 4px;
    }

    .brand-title {
      font-size: 32px;
      font-weight: 600;
      letter-spacing: -0.5px;
      margin-bottom: 10px;
    }

    .brand-badges {
      display: flex;
      gap: 8px;
      font-size: 11px;
    }

    .badge {
      background: rgba(255, 255, 255, 0.06);
      border: 1px solid var(--border-subtle);
      padding: 3px 10px;
      border-radius: 12px;
      color: var(--text-muted);
    }

    .badge.ephemeral {
      color: var(--accent-green);
      border-color: rgba(52, 211, 153, 0.3);
      background: rgba(52, 211, 153, 0.08);
      font-weight: 500;
    }

    /* Search Bar */
    .search-container {
      width: 100%;
      position: relative;
      display: flex;
      align-items: center;
    }

    .search-box {
      width: 100%;
      height: 50px;
      background: #101014;
      border: 1px solid var(--border-subtle);
      border-radius: 14px;
      padding: 0 54px 0 46px;
      color: var(--text-main);
      font-family: inherit;
      font-size: 14.5px;
      font-weight: 400;
      letter-spacing: -0.01em;
      outline: none;
      transition:
        border-color 130ms ease,
        background 130ms ease,
        box-shadow 130ms ease;
      box-shadow: 0 10px 30px rgba(0, 0, 0, 0.55);
    }

    .search-box::placeholder {
      color: #71717a;
    }

    .search-box:hover {
      border-color: rgba(255, 255, 255, 0.13);
    }

    .search-box:focus {
      border-color: var(--border-focus);
      background: #141418;
      box-shadow:
        0 12px 34px rgba(0, 0, 0, 0.65),
        0 0 0 2px rgba(255, 255, 255, 0.05);
    }

    .search-icon {
      position: absolute;
      left: 16px;
      top: 50%;
      transform: translateY(-50%);
      width: 17px;
      height: 17px;
      color: #84848f;
      pointer-events: none;
      transition: color 130ms ease;
    }

    .search-container:focus-within .search-icon {
      color: #d4d4d8;
    }

    .search-send-btn {
      position: absolute;
      right: 7px;
      top: 50%;
      transform: translateY(-50%);
      width: 36px;
      height: 36px;
      border-radius: 10px;
      border: 1px solid rgba(255, 255, 255, 0.08);
      background: rgba(255, 255, 255, 0.06);
      color: #d4d4d8;
      display: flex;
      align-items: center;
      justify-content: center;
      cursor: pointer;
      transition:
        background 110ms ease,
        border-color 110ms ease,
        color 110ms ease,
        transform 100ms ease;
    }

    .search-send-btn:hover {
      background: rgba(255, 255, 255, 0.14);
      border-color: rgba(255, 255, 255, 0.22);
      color: #ffffff;
    }

    .search-send-btn:active {
      transform: translateY(-50%) scale(0.93);
    }

    .search-send-btn svg {
      width: 16px;
      height: 16px;
      stroke: currentColor;
      stroke-width: 1.75;
      stroke-linecap: round;
      stroke-linejoin: round;
      fill: none;
    }

  </style>
</head>
<body>
  <div class="main-content">
    <div class="brand">
      <img src="data:image/png;base64,{{LOGO_BASE64}}" class="brand-logo" alt="Evergreen Neo" />
    </div>

    <!-- Search / Address input -->
    <div class="search-container">
      <svg class="search-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
        <circle cx="11" cy="11" r="8"/>
        <path d="m21 21-4.35-4.35"/>
      </svg>
      <input
        type="text"
        class="search-box"
        id="homeSearch"
        placeholder="Search anything..."
        autocomplete="off"
      />
      <button
        type="button"
        id="homeSendBtn"
        class="search-send-btn"
        title="Search or open address"
        aria-label="Search or open address"
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <line x1="5" y1="12" x2="19" y2="12"/>
          <polyline points="12 5 19 12 12 19"/>
        </svg>
      </button>
    </div>
  </div>

  <script>
    const searchBox = document.getElementById('homeSearch');
    const sendBtn = document.getElementById('homeSendBtn');
    const searchTemplate = "{{SEARCH_ENGINE_URL}}";

    function submitHomeQuery() {
      const query = searchBox.value.trim();
      if (!query) {
        searchBox.focus();
        return;
      }

      let target = '';
      if (query.startsWith('http://') || query.startsWith('https://') || query.startsWith('evergreen://')) {
        target = query;
      } else if (query.includes('.') && !query.includes(' ')) {
        target = 'https://' + query;
      } else {
        target = searchTemplate.replace('%s', encodeURIComponent(query));
      }

      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({ action: 'Navigate', payload: { url: target } }));
      } else {
        window.location.href = target;
      }
    }

    searchBox.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        submitHomeQuery();
      }
    });

    sendBtn.addEventListener('click', submitHomeQuery);
  </script>
</body>
</html>
"#;

pub fn get_home_html(search_name: &str, search_url: &str) -> String {
    HOME_TEMPLATE
        .replace("{{LOGO_BASE64}}", LOGO_BASE64.trim())
        .replace("{{SEARCH_ENGINE_NAME}}", search_name)
        .replace("{{SEARCH_ENGINE_URL}}", search_url)
}
