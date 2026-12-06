/**
 * scripts/generate-neo-logos.js
 * Deterministically renders Evergreen Neo SVG logos into high-DPI PNGs and base64 assets.
 */
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const REPO_ROOT = path.resolve(__dirname, '..');
const UI_DIR = path.join(REPO_ROOT, 'crates', 'app', 'ui');
const DOCS_ASSETS_DIR = path.join(REPO_ROOT, 'docs', 'assets');
const PREVIEW_DIR = path.join(REPO_ROOT, '.artifacts', 'playwright');

const LOGO_ORB_SVG = `
<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">
  <defs>
    <linearGradient id="neoOrbGrad" x1="15%" y1="15%" x2="85%" y2="85%">
      <stop offset="0%" stop-color="#a3e635"/>
      <stop offset="52%" stop-color="#4d7c0f"/>
      <stop offset="100%" stop-color="#18181b"/>
    </linearGradient>
  </defs>
  <circle cx="256" cy="256" r="214" fill="url(#neoOrbGrad)" stroke="rgba(163, 230, 53, 0.18)" stroke-width="2"/>
</svg>
`;

const LOGO_FULL_HTML = `<!DOCTYPE html>
<html>
<head>
  <meta charset="UTF-8">
  <style>
    * { box-sizing: border-box; margin: 0; padding: 0; }
    html, body {
      width: 840px;
      height: 300px;
      background: transparent;
      display: flex;
      align-items: center;
      justify-content: center;
      font-family: "Liberation Sans", "FreeSans", system-ui, sans-serif;
    }
    .lockup {
      display: inline-flex;
      align-items: flex-start;
      gap: 10px;
    }
    .word-stack {
      display: flex;
      flex-direction: column;
      align-items: flex-start;
      line-height: 1;
    }
    .evergreen-top {
      font-size: 27px;
      font-weight: 600;
      letter-spacing: 0.17em;
      color: rgba(244, 244, 246, 0.82);
      margin-left: 6px;
      margin-bottom: 2px;
      text-transform: lowercase;
    }
    .neo-main {
      font-size: 168px;
      font-weight: 700;
      letter-spacing: -0.04em;
      color: #ffffff;
      line-height: 0.90;
    }
    .orb {
      width: 52px;
      height: 52px;
      margin-top: 20px;
      flex-shrink: 0;
    }
  </style>
</head>
<body>
  <div class="lockup">
    <div class="word-stack">
      <span class="evergreen-top">evergreen</span>
      <span class="neo-main">Neo</span>
    </div>
    <svg class="orb" viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="neoDotGrad" x1="15%" y1="15%" x2="85%" y2="85%">
          <stop offset="0%" stop-color="#a3e635"/>
          <stop offset="52%" stop-color="#4d7c0f"/>
          <stop offset="100%" stop-color="#18181b"/>
        </linearGradient>
      </defs>
      <circle cx="50" cy="50" r="46" fill="url(#neoDotGrad)" stroke="rgba(163, 230, 53, 0.18)" stroke-width="1.5"/>
    </svg>
  </div>
</body>
</html>`;

async function main() {
  fs.mkdirSync(PREVIEW_DIR, { recursive: true });
  const browser = await chromium.launch({ headless: true });

  // 1. Render 512x512 orb logo.png
  const orbCtx = await browser.newContext({ viewport: { width: 512, height: 512 }, deviceScaleFactor: 1 });
  const orbPage = await orbCtx.newPage();
  await orbPage.setContent(
    `<!DOCTYPE html><html><body style="margin:0;background:transparent;width:512px;height:512px;">${LOGO_ORB_SVG}</body></html>`,
    { waitUntil: 'load' }
  );
  const logoPngPath = path.join(UI_DIR, 'logo.png');
  await orbPage.screenshot({ path: logoPngPath, omitBackground: true });
  await orbCtx.close();

  // 2. Render 840x300 stacked wordmark logo_full.png
  const fullCtx = await browser.newContext({ viewport: { width: 840, height: 300 }, deviceScaleFactor: 1 });
  const fullPage = await fullCtx.newPage();
  await fullPage.setContent(LOGO_FULL_HTML, { waitUntil: 'load' });
  const logoFullPngPath = path.join(UI_DIR, 'logo_full.png');
  await fullPage.screenshot({ path: logoFullPngPath, omitBackground: true });

  // Also save dark-canvas preview so human/agent inspection sees exact white text clearly
  await fullPage.evaluate(() => {
    document.body.style.background = '#111114';
  });
  await fullPage.screenshot({ path: path.join(PREVIEW_DIR, 'neo-logo-preview-dark.png') });
  await fullCtx.close();

  await browser.close();

  // 3. Export base64 & docs/assets mirrors
  const logoB64 = fs.readFileSync(logoPngPath).toString('base64');
  const logoFullB64 = fs.readFileSync(logoFullPngPath).toString('base64');

  fs.writeFileSync(path.join(UI_DIR, 'logo.b64'), logoB64 + '\n');
  fs.writeFileSync(path.join(UI_DIR, 'logo_full.b64'), logoFullB64 + '\n');

  if (fs.existsSync(DOCS_ASSETS_DIR)) {
    fs.writeFileSync(path.join(DOCS_ASSETS_DIR, 'logo.png'), fs.readFileSync(logoPngPath));
    fs.writeFileSync(path.join(DOCS_ASSETS_DIR, 'logo_full.png'), fs.readFileSync(logoFullPngPath));
  }

  console.log(`Generated ${logoPngPath} (${fs.statSync(logoPngPath).size} bytes)`);
  console.log(`Generated ${logoFullPngPath} (${fs.statSync(logoFullPngPath).size} bytes)`);
  console.log('Updated logo.b64, logo_full.b64, and docs/assets mirrors.');
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
