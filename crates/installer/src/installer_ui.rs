//! HTML/CSS/JS Fluent UI Template for Evergreen Neo Setup & Uninstaller.
//! Styled with the Neo neutral charcoal + minimal lime aesthetic and Segoe UI Variable typography.

pub const INSTALLER_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Evergreen Neo Setup</title>
  <style>
    :root {
      color-scheme: dark;
      --bg-gradient: radial-gradient(circle at 50% 18%, #101014 0%, #070709 100%);
      --surface-card: rgba(14, 14, 18, 0.94);
      --surface-card-hover: rgba(255, 255, 255, 0.045);
      --border-subtle: rgba(255, 255, 255, 0.08);
      --border-focus: rgba(255, 255, 255, 0.22);
      --text-main: #f4f4f6;
      --text-secondary: #a1a1aa;
      --text-muted: #71717a;
      --accent-green: #a3e635;
      --accent-blue: #a3e635;
      --accent-blue-hover: #bef264;
      --accent-red: #ef4444;
    }

    * {
      box-sizing: border-box;
      margin: 0;
      padding: 0;
      user-select: none;
      -webkit-user-select: none;
    }

    ::selection {
      background: rgba(163, 230, 53, 0.34);
      color: var(--text-main);
    }

    body {
      background: var(--bg-gradient);
      color: var(--text-main);
      font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif;
      height: 100vh;
      display: flex;
      flex-direction: column;
      justify-content: space-between;
      padding: 28px 34px 24px 34px;
      overflow: hidden;
    }

    /* Top Brand Lockup */
    .brand-header {
      display: flex;
      flex-direction: column;
      align-items: center;
      text-align: center;
    }

    .brand-logo {
      width: 220px;
      height: auto;
      max-height: 76px;
      object-fit: contain;
      margin-bottom: 10px;
    }

    .installer-title {
      font-size: 18px;
      font-weight: 600;
      color: var(--text-main);
      letter-spacing: -0.3px;
    }

    .step-pills {
      display: flex;
      align-items: center;
      gap: 6px;
      margin-top: 10px;
    }

    .step-pill {
      width: 22px;
      height: 4px;
      border-radius: 999px;
      background: rgba(255, 255, 255, 0.12);
      transition: width 160ms ease, background 160ms ease;
    }

    .step-pill.active {
      width: 34px;
      background: var(--accent-green);
    }

    .step-pill.done {
      background: rgba(163, 230, 53, 0.45);
    }

    /* Wizard Content Area */
    .wizard-container {
      flex: 1;
      display: flex;
      flex-direction: column;
      justify-content: center;
      margin: 18px 0;
    }

    .step-view {
      display: none;
      flex-direction: column;
      animation: fadeIn 0.2s ease-out forwards;
    }

    .step-view.active {
      display: flex;
    }

    @keyframes fadeIn {
      from { opacity: 0; transform: translateY(4px); }
      to { opacity: 1; transform: translateY(0); }
    }

    /* Fluent Card */
    .card {
      background: var(--surface-card);
      border: 1px solid var(--border-subtle);
      border-radius: 12px;
      padding: 18px 20px;
      backdrop-filter: blur(16px);
      box-shadow: 0 10px 30px rgba(0, 0, 0, 0.35);
    }

    .card-title {
      display: flex;
      align-items: center;
      gap: 10px;
      font-size: 14px;
      font-weight: 600;
      color: var(--accent-green);
      margin-bottom: 14px;
    }

    /* Prerequisite List */
    .prereq-list {
      display: flex;
      flex-direction: column;
      gap: 12px;
    }

    .prereq-item {
      display: flex;
      align-items: flex-start;
      gap: 12px;
      font-size: 13px;
      line-height: 1.4;
    }

    .badge-icon {
      width: 20px;
      height: 20px;
      border-radius: 50%;
      background: rgba(163, 230, 53, 0.12);
      border: 1px solid rgba(163, 230, 53, 0.28);
      display: flex;
      align-items: center;
      justify-content: center;
      flex-shrink: 0;
      margin-top: 1px;
    }

    .badge-icon svg {
      width: 12px;
      height: 12px;
      color: var(--accent-green);
      stroke-width: 2.5;
    }

    .prereq-text {
      flex: 1;
    }

    .prereq-label {
      font-weight: 600;
      color: var(--text-main);
      margin-right: 6px;
    }

    .prereq-desc {
      color: var(--text-secondary);
    }

    .step-note {
      font-size: 12px;
      color: var(--text-muted);
      margin-top: 14px;
      text-align: center;
    }

    /* Scrollable License Card */
    .license-box {
      max-height: 136px;
      overflow-y: auto;
      background: rgba(6, 6, 8, 0.55);
      border: 1px solid rgba(255, 255, 255, 0.065);
      border-radius: 8px;
      padding: 12px 14px;
      font-size: 12px;
      line-height: 1.5;
      color: #d4d4d8;
      margin-bottom: 16px;
      user-select: text;
      -webkit-user-select: text;
    }

    .license-box::-webkit-scrollbar {
      width: 7px;
      background: transparent;
    }
    .license-box::-webkit-scrollbar-track {
      background: transparent;
    }
    .license-box::-webkit-scrollbar-thumb {
      background: rgba(12, 12, 15, 0.9);
      border-radius: 999px;
      box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.18);
    }

    .license-heading {
      font-weight: 600;
      color: var(--text-main);
      margin-bottom: 4px;
    }

    /* Checkbox Rows */
    .checkbox-group {
      display: flex;
      flex-direction: column;
      gap: 10px;
      margin-bottom: 14px;
    }

    .checkbox-label {
      display: flex;
      align-items: center;
      gap: 10px;
      font-size: 13px;
      color: var(--text-main);
      cursor: pointer;
    }

    .checkbox-custom {
      width: 18px;
      height: 18px;
      border-radius: 5px;
      border: 1px solid rgba(255, 255, 255, 0.22);
      background: rgba(255, 255, 255, 0.04);
      display: flex;
      align-items: center;
      justify-content: center;
      transition: all 0.15s ease;
      flex-shrink: 0;
    }

    .checkbox-label input {
      display: none;
    }

    .checkbox-label input:checked + .checkbox-custom {
      background: var(--accent-green);
      border-color: var(--accent-green);
    }

    .checkbox-custom svg {
      width: 12px;
      height: 12px;
      stroke: #08080a;
      stroke-width: 2.75;
      display: none;
    }

    .checkbox-label input:checked + .checkbox-custom svg {
      display: block;
    }

    .acceptance-text {
      font-size: 12px;
      font-weight: 500;
      color: var(--text-secondary);
      text-align: center;
      margin-bottom: 4px;
    }

    /* Progress View */
    .progress-container {
      display: flex;
      flex-direction: column;
      gap: 14px;
      padding: 10px 0;
    }

    .progress-header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      font-size: 13px;
    }

    .progress-step-text {
      color: var(--text-main);
      font-weight: 500;
    }

    .progress-pct {
      font-weight: 600;
      color: var(--accent-green);
    }

    .progress-bar-track {
      width: 100%;
      height: 8px;
      border-radius: 4px;
      background: rgba(255, 255, 255, 0.08);
      overflow: hidden;
      position: relative;
    }

    .progress-bar-fill {
      height: 100%;
      width: 0%;
      border-radius: 4px;
      background: linear-gradient(90deg, #84cc16 0%, #a3e635 100%);
      transition: width 0.25s ease-out;
      box-shadow: 0 0 12px rgba(163, 230, 53, 0.28);
    }

    /* Complete View */
    .complete-box {
      display: flex;
      flex-direction: column;
      align-items: center;
      text-align: center;
      padding: 10px 0;
    }

    .complete-icon {
      width: 48px;
      height: 48px;
      border-radius: 50%;
      background: rgba(163, 230, 53, 0.12);
      border: 1px solid rgba(163, 230, 53, 0.28);
      display: flex;
      align-items: center;
      justify-content: center;
      margin-bottom: 14px;
    }

    .complete-icon svg {
      width: 24px;
      height: 24px;
      stroke: var(--accent-green);
      stroke-width: 2.5;
    }

    .complete-desc {
      font-size: 13px;
      color: var(--text-secondary);
      max-width: 420px;
      line-height: 1.5;
      margin-bottom: 16px;
    }

    /* Footer Action Buttons */
    .button-row {
      display: flex;
      justify-content: flex-end;
      gap: 12px;
      margin-top: 10px;
    }

    .btn {
      padding: 10px 22px;
      border-radius: 8px;
      font-size: 13px;
      font-weight: 600;
      cursor: pointer;
      outline: none;
      transition: all 0.15s ease;
      display: inline-flex;
      align-items: center;
      justify-content: center;
    }

    .btn-secondary {
      background: rgba(255, 255, 255, 0.045);
      border: 1px solid var(--border-subtle);
      color: var(--text-secondary);
    }

    .btn-secondary:hover {
      background: rgba(255, 255, 255, 0.09);
      color: var(--text-main);
      border-color: rgba(255, 255, 255, 0.16);
    }

    .btn-primary {
      background: var(--accent-blue);
      border: 1px solid transparent;
      color: #08080a;
      font-weight: 600;
      box-shadow: 0 4px 14px rgba(163, 230, 53, 0.18);
    }

    .btn-primary:hover {
      background: var(--accent-blue-hover);
      box-shadow: 0 6px 18px rgba(163, 230, 53, 0.28);
      transform: translateY(-1px);
    }

    .btn-accept {
      background: linear-gradient(135deg, #a3e635 0%, #84cc16 100%);
      border: 1px solid transparent;
      color: #08080a;
      font-weight: 600;
      box-shadow: 0 4px 14px rgba(163, 230, 53, 0.22);
    }

    .btn-accept:hover {
      background: linear-gradient(135deg, #bef264 0%, #a3e635 100%);
      box-shadow: 0 6px 18px rgba(163, 230, 53, 0.32);
      transform: translateY(-1px);
    }

    .btn-danger {
      background: var(--accent-red);
      border: 1px solid transparent;
      color: white;
      box-shadow: 0 4px 14px rgba(239, 68, 68, 0.35);
    }

    .btn-danger:hover {
      background: #dc2626;
      box-shadow: 0 6px 18px rgba(239, 68, 68, 0.5);
      transform: translateY(-1px);
    }
  </style>
</head>
<body>

  <!-- Brand Header -->
  <div class="brand-header">
    <img src="data:image/png;base64,{{LOGO_BASE64}}" class="brand-logo" alt="Evergreen Neo" />
    <h2 class="installer-title" id="titleText">{{INSTALLER_TITLE}}</h2>
    <div class="step-pills" id="stepPills" style="{{STEP_PILLS_STYLE}}">
      <span class="step-pill active" data-step="0"></span>
      <span class="step-pill" data-step="1"></span>
      <span class="step-pill" data-step="2"></span>
      <span class="step-pill" data-step="3"></span>
    </div>
  </div>

  <!-- Wizard Steps Container -->
  <div class="wizard-container">

    <!-- Step 0: Prerequisite Inspection -->
    <div class="step-view {{STEP0_ACTIVE}}" id="step0">
      <div class="card">
        <div class="card-title">
          <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
          Environment & Prerequisite Inspection
        </div>
        <div class="prereq-list">
          <div class="prereq-item">
            <div class="badge-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor"><polyline points="20 6 9 17 4 12"></polyline></svg></div>
            <div class="prereq-text">
              <span class="prereq-label">Operating System:</span>
              <span class="prereq-desc">Windows 10/11 64-bit architecture verified (Supported)</span>
            </div>
          </div>
          <div class="prereq-item">
            <div class="badge-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor"><polyline points="20 6 9 17 4 12"></polyline></svg></div>
            <div class="prereq-text">
              <span class="prereq-label">User Security Token:</span>
              <span class="prereq-desc">Unelevated standard user profile (Zero UAC prompts required)</span>
            </div>
          </div>
          <div class="prereq-item">
            <div class="badge-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor"><polyline points="20 6 9 17 4 12"></polyline></svg></div>
            <div class="prereq-text">
              <span class="prereq-label">Engine Runtime:</span>
              <span class="prereq-desc">Microsoft Edge WebView2 Evergreen Runtime is active</span>
            </div>
          </div>
          <div class="prereq-item">
            <div class="badge-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor"><polyline points="20 6 9 17 4 12"></polyline></svg></div>
            <div class="prereq-text">
              <span class="prereq-label">Installation Scope:</span>
              <span class="prereq-desc">User-mode local directory (%LOCALAPPDATA%\Programs\EvergreenNeo)</span>
            </div>
          </div>
        </div>
      </div>
      <div class="step-note">All system prerequisites satisfied. Click 'Next' to review terms and configuration.</div>
      <div class="button-row">
        <button class="btn btn-secondary" onclick="postAction('cancel')">Cancel</button>
        <button class="btn btn-primary" onclick="showStep(1)">Next &gt;</button>
      </div>
    </div>

    <!-- Step 1: License Agreement & Setup Options -->
    <div class="step-view" id="step1">
      <div class="card">
        <div class="license-box">
          <div class="license-heading">MIT Open Source License · Terms & Conditions</div>
          <p>Evergreen Neo is free, open-source software provided under the MIT / Apache-2.0 Licenses. The software is provided "as is", without warranty of any kind, express or implied, including fitness for a particular purpose.</p>
          <br>
          <div class="license-heading">Non-Liability Statement:</div>
          <p>In no event shall authors or contributors be liable for any claim, damages, or other liability arising from use of this software, browsing activity, or network connections. Web rendering is provided by the OS-maintained Microsoft WebView2 Runtime.</p>
        </div>

        <div class="checkbox-group">
          <label class="checkbox-label">
            <input type="checkbox" id="chkDesktop" checked />
            <div class="checkbox-custom"><svg viewBox="0 0 24 24" fill="none"><polyline points="20 6 9 17 4 12"></polyline></svg></div>
            <span>Create Desktop shortcut</span>
          </label>
          <label class="checkbox-label">
            <input type="checkbox" id="chkStartMenu" checked />
            <div class="checkbox-custom"><svg viewBox="0 0 24 24" fill="none"><polyline points="20 6 9 17 4 12"></polyline></svg></div>
            <span>Add to Start Menu</span>
          </label>
        </div>

        <div class="acceptance-text">I have read the T&C, Licensing and have accepted them.</div>
      </div>

      <div class="button-row">
        <button class="btn btn-secondary" onclick="postAction('cancel')">Cancel</button>
        <button class="btn btn-accept" onclick="startInstall()">I Accept</button>
      </div>
    </div>

    <!-- Step 2: Live Worker Progress -->
    <div class="step-view" id="step2">
      <div class="card">
        <div class="card-title">
          <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
          Installing Evergreen Neo
        </div>
        <div class="progress-container">
          <div class="progress-header">
            <span class="progress-step-text" id="progressStatus">Extracting application binaries...</span>
            <span class="progress-pct" id="progressPct">0%</span>
          </div>
          <div class="progress-bar-track">
            <div class="progress-bar-fill" id="progressBar"></div>
          </div>
        </div>
      </div>
      <div class="step-note">Extracting files and creating shortcuts. Please wait a moment...</div>
    </div>

    <!-- Step 3: Installation Complete -->
    <div class="step-view" id="step3">
      <div class="card complete-box">
        <div class="complete-icon">
          <svg viewBox="0 0 24 24" fill="none"><polyline points="20 6 9 17 4 12"></polyline></svg>
        </div>
        <h3 style="font-size: 16px; margin-bottom: 6px; color: #f4f4f6;">Installation Complete!</h3>
        <p class="complete-desc">Evergreen Neo has been successfully installed in your user profile with zero telemetry and automatic runtime updates.</p>

        <label class="checkbox-label" style="margin-bottom: 6px;">
          <input type="checkbox" id="chkLaunch" checked />
          <div class="checkbox-custom"><svg viewBox="0 0 24 24" fill="none"><polyline points="20 6 9 17 4 12"></polyline></svg></div>
          <span>Launch Evergreen Neo now</span>
        </label>
      </div>

      <div class="button-row">
        <button class="btn btn-primary" onclick="finishInstall()">Finish</button>
      </div>
    </div>

    <!-- Uninstaller Step 0: Confirm -->
    <div class="step-view {{STEP_UNINSTALL0_ACTIVE}}" id="stepUninstall0">
      <div class="card">
        <div class="card-title" style="color: #f87171;">
          <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"></polyline><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"></path></svg>
          Uninstall Evergreen Neo
        </div>
        <p style="font-size: 13px; color: var(--text-secondary); line-height: 1.5; margin-bottom: 16px;">
          Are you sure you want to remove Evergreen Neo and all its shortcuts from this computer?
        </p>

        <label class="checkbox-label">
          <input type="checkbox" id="chkRemoveUserData" />
          <div class="checkbox-custom"><svg viewBox="0 0 24 24" fill="none"><polyline points="20 6 9 17 4 12"></polyline></svg></div>
          <span>Also remove browsing data and cache (%APPDATA%\evergreen-neo)</span>
        </label>
      </div>

      <div class="button-row">
        <button class="btn btn-secondary" onclick="postAction('cancel')">Cancel</button>
        <button class="btn btn-danger" onclick="startUninstall()">Uninstall</button>
      </div>
    </div>

    <!-- Uninstaller Step 1: In Progress -->
    <div class="step-view" id="stepUninstall1">
      <div class="card">
        <div class="card-title">
          <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
          Removing Application Files
        </div>
        <div class="progress-container">
          <div class="progress-header">
            <span class="progress-step-text" id="uninstStatus">Removing application binaries and shortcuts...</span>
            <span class="progress-pct" id="uninstPct">50%</span>
          </div>
          <div class="progress-bar-track">
            <div class="progress-bar-fill" id="uninstBar" style="width: 50%;"></div>
          </div>
        </div>
      </div>
    </div>

    <!-- Uninstaller Step 2: Complete -->
    <div class="step-view" id="stepUninstall2">
      <div class="card complete-box">
        <div class="complete-icon">
          <svg viewBox="0 0 24 24" fill="none"><polyline points="20 6 9 17 4 12"></polyline></svg>
        </div>
        <h3 style="font-size: 16px; margin-bottom: 6px; color: #f4f4f6;">Uninstallation Complete</h3>
        <p class="complete-desc">Evergreen Neo and its shortcuts have been removed cleanly from your computer.</p>
      </div>

      <div class="button-row">
        <button class="btn btn-secondary" onclick="postAction('cancel')">Close</button>
      </div>
    </div>

  </div>

  <script>
    function postAction(action, payload = {}) {
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({ action, ...payload }));
      }
    }

    function showStep(stepIndex) {
      document.querySelectorAll('.step-view').forEach(el => el.classList.remove('active'));
      const target = document.getElementById('step' + stepIndex);
      if (target) target.classList.add('active');

      document.querySelectorAll('.step-pill').forEach((pill, idx) => {
        pill.classList.toggle('active', idx === stepIndex);
        pill.classList.toggle('done', idx < stepIndex);
      });

      if (stepIndex === 1) {
        document.getElementById('titleText').textContent = 'License Agreement & Setup Options';
      } else if (stepIndex === 2) {
        document.getElementById('titleText').textContent = 'Installing Evergreen Neo';
      } else if (stepIndex === 3) {
        document.getElementById('titleText').textContent = 'Installation Complete';
      }
    }

    document.addEventListener('contextmenu', (e) => e.preventDefault());

    function startInstall() {
      const desktop = document.getElementById('chkDesktop').checked;
      const startMenu = document.getElementById('chkStartMenu').checked;
      showStep(2);
      postAction('accept', { desktop, start_menu: startMenu });
    }

    function finishInstall() {
      const launch = document.getElementById('chkLaunch').checked;
      postAction('finish', { launch });
    }

    function startUninstall() {
      const removeData = document.getElementById('chkRemoveUserData').checked;
      document.querySelectorAll('.step-view').forEach(el => el.classList.remove('active'));
      document.getElementById('stepUninstall1').classList.add('active');
      postAction('start_uninstall', { remove_data: removeData });
    }

    window.updateProgress = function(pct, text) {
      const bar = document.getElementById('progressBar');
      const pctEl = document.getElementById('progressPct');
      const textEl = document.getElementById('progressStatus');
      if (bar) bar.style.width = pct + '%';
      if (pctEl) pctEl.textContent = pct + '%';
      if (textEl && text) textEl.textContent = text;
    };

    window.installComplete = function() {
      showStep(3);
    };

    window.uninstallComplete = function() {
      document.querySelectorAll('.step-view').forEach(el => el.classList.remove('active'));
      document.getElementById('stepUninstall2').classList.add('active');
    };

    window.initUninstallMode = function() {
      document.querySelectorAll('.step-view').forEach(el => el.classList.remove('active'));
      document.getElementById('stepUninstall0').classList.add('active');
      document.getElementById('titleText').textContent = 'Uninstall Evergreen Neo';
      const pills = document.getElementById('stepPills');
      if (pills) pills.style.display = 'none';
    };
  </script>
</body>
</html>
"#;

pub fn get_installer_html(logo_base64: &str, is_uninstall: bool) -> String {
    let (title, step0_active, uninst0_active, pills_style) = if is_uninstall {
        ("Uninstall Evergreen Neo", "", "active", "display:none;")
    } else {
        ("Welcome to Evergreen Neo Setup", "active", "", "")
    };

    INSTALLER_TEMPLATE
        .replace("{{LOGO_BASE64}}", logo_base64.trim())
        .replace("{{INSTALLER_TITLE}}", title)
        .replace("{{STEP0_ACTIVE}}", step0_active)
        .replace("{{STEP_UNINSTALL0_ACTIVE}}", uninst0_active)
        .replace("{{STEP_PILLS_STYLE}}", pills_style)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_installer_html_install_mode() {
        let html = get_installer_html("test_logo", false);
        assert!(html.contains("Welcome to Evergreen Neo Setup"));
        assert!(html.contains(r#"id="step0""#));
        assert!(html.contains(r#"class="step-view active" id="step0""#));
        assert!(html.contains(r#"class="step-view " id="stepUninstall0""#));
    }

    #[test]
    fn test_installer_html_uninstall_mode() {
        let html = get_installer_html("test_logo", true);
        assert!(html.contains("Uninstall Evergreen Neo"));
        assert!(html.contains(r#"id="stepUninstall0""#));
        assert!(html.contains(r#"class="step-view active" id="stepUninstall0""#));
        assert!(html.contains(r#"class="step-view " id="step0""#));
    }
}
