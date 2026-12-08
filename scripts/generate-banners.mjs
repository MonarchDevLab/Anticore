import fs from 'fs';
import path from 'path';
import { spawnSync } from 'child_process';
import { fileURLToPath, pathToFileURL } from 'url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const rootDir = path.resolve(__dirname, '..');

const logoPath = path.join(rootDir, 'assets', 'anticore-3d-logo-transparent.png');
if (!fs.existsSync(logoPath)) {
  console.error('Logo file not found:', logoPath);
  process.exit(1);
}

const logoBase64 = fs.readFileSync(logoPath).toString('base64');
const logoDataUri = `data:image/png;base64,${logoBase64}`;

const fontsDir = path.join(rootDir, 'desktop', 'src', 'assets', 'fonts');

function loadFontDataUri(fileName) {
  const fullPath = path.join(fontsDir, fileName);
  if (!fs.existsSync(fullPath)) return null;
  return `data:font/woff2;base64,${fs.readFileSync(fullPath).toString('base64')}`;
}

function buildFontFaceCss() {
  const specs = [
    { family: 'Fira Sans', weight: 400, file: 'fira-sans-400-latin-ext.woff2', range: 'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C0, U+2113, U+2C60-2C7F, U+A720-A7FF' },
    { family: 'Fira Sans', weight: 400, file: 'fira-sans-400-latin.woff2', range: 'U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2212, U+FEFF, U+FFFD' },
    { family: 'Fira Sans', weight: 500, file: 'fira-sans-500-latin-ext.woff2', range: 'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C0, U+2113, U+2C60-2C7F, U+A720-A7FF' },
    { family: 'Fira Sans', weight: 500, file: 'fira-sans-500-latin.woff2', range: 'U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2212, U+FEFF, U+FFFD' },
    { family: 'Fira Sans', weight: 600, file: 'fira-sans-600-latin-ext.woff2', range: 'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C0, U+2113, U+2C60-2C7F, U+A720-A7FF' },
    { family: 'Fira Sans', weight: 600, file: 'fira-sans-600-latin.woff2', range: 'U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2212, U+FEFF, U+FFFD' },
    { family: 'Fira Sans', weight: 700, file: 'fira-sans-700-latin-ext.woff2', range: 'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C0, U+2113, U+2C60-2C7F, U+A720-A7FF' },
    { family: 'Fira Sans', weight: 700, file: 'fira-sans-700-latin.woff2', range: 'U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2212, U+FEFF, U+FFFD' },
    { family: 'Fira Sans', weight: 800, file: 'fira-sans-800-latin-ext.woff2', range: 'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C0, U+2113, U+2C60-2C7F, U+A720-A7FF' },
    { family: 'Fira Sans', weight: 800, file: 'fira-sans-800-latin.woff2', range: 'U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2212, U+FEFF, U+FFFD' },
    { family: 'Fira Code', weight: 400, file: 'fira-code-400-latin-ext.woff2', range: 'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C0, U+2113, U+2C60-2C7F, U+A720-A7FF' },
    { family: 'Fira Code', weight: 400, file: 'fira-code-400-latin.woff2', range: 'U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2212, U+FEFF, U+FFFD' },
    { family: 'Fira Code', weight: 600, file: 'fira-code-400-latin-ext.woff2', range: 'U+0100-02BA, U+02BD-02C5, U+02C7-02CC, U+02CE-02D7, U+02DD-02FF, U+0304, U+0308, U+0329, U+1D00-1DBF, U+1E00-1E9F, U+1EF2-1EFF, U+2020, U+20A0-20AB, U+20AD-20C0, U+2113, U+2C60-2C7F, U+A720-A7FF' },
    { family: 'Fira Code', weight: 600, file: 'fira-code-400-latin.woff2', range: 'U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+2000-206F, U+20AC, U+2122, U+2212, U+FEFF, U+FFFD' },
  ];
  return specs
    .map((s) => {
      const uri = loadFontDataUri(s.file);
      if (!uri) return '';
      return `@font-face { font-family: '${s.family}'; font-style: normal; font-weight: ${s.weight}; font-display: block; src: url("${uri}") format("woff2"); unicode-range: ${s.range}; }`;
    })
    .filter(Boolean)
    .join('\n');
}

const fontFaceCss = buildFontFaceCss();

const tempDir = path.join(rootDir, 'temp_design');
if (!fs.existsSync(tempDir)) {
  fs.mkdirSync(tempDir, { recursive: true });
}

function escapeXml(str) {
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;');
}

function renderBannerHtml(locale) {
  const isTr = locale === 'tr';
  const copy = isTr
    ? {
        lang: 'tr',
        eyebrow: 'MONOLITH WORKS // DPI ATLATMA & PAKET MOTORU · v0.4.1',
        subtitle:
          'Trafiği uzak VPN sunucularına yönlendirmeden, yalnızca ilk TCP paketini cerrahi olarak parçalayan; Windows, macOS ve Android için sıfır hız kayıplı, yerel öncelikli açık kaynak DPI aşma motoru.',
        cards: [
          {
            tone: 'emerald',
            title: 'Cerrahi 3 Kesimli TLS Bölme',
            desc: 'ClientHello kaydını 2, sni-9 ve SNI ortasından parçalar; 8 KB Post-Quantum el sıkışmalarıyla uyumludur.',
          },
          {
            tone: 'cyan',
            title: 'Çapraz Platform Çekirdek Motoru',
            desc: 'Windows (WinDivert), macOS (utun + pfctl) ve rootsuz Android (VpnService, MTU 1500) tek Rust çekirdeğinde.',
          },
          {
            tone: 'cyan',
            title: 'Yarışlı DoH & Akıllı Muafiyet',
            desc: 'RFC 8484 DoH (1.1.1.1 / 8.8.8.8), 120 sn DNS önbelleği, .gov.tr/banka muafiyeti ve otomatik passthrough.',
          },
          {
            tone: 'emerald',
            title: '%100 Yerel & Minisign İmzalı',
            desc: 'Uzak VPN veya proxy yok; ilk paket kararı ~0,74 µs, Ed25519 Minisign doğrulamalı OTA.',
          },
        ],
        chips: [
          'Rust 2021',
          'Tauri 2.0',
          'React 18.3',
          'WinDivert',
          'macOS utun',
          'Android VPN',
          'RFC 8484 DoH',
          'Minisign',
        ],
        passChip: '132/132 Test PASS',
      }
    : {
        lang: 'en',
        eyebrow: 'MONOLITH WORKS // DPI CIRCUMVENTION & PACKET ENGINE · v0.4.1',
        subtitle:
          'Local-first, open-source DPI circumvention suite for Windows, macOS, and Android. Splits only the initial TCP handshake packet on-device without remote VPN relays or bandwidth loss.',
        cards: [
          {
            tone: 'emerald',
            title: 'Surgical 3-Cut TLS Multi-Split',
            desc: 'Splits ClientHello at 2, sni-9, and SNI midpoint; coalesces 8 KB Post-Quantum handshakes natively.',
          },
          {
            tone: 'cyan',
            title: 'Cross-Platform Native Engine',
            desc: 'Windows (WinDivert), macOS (utun + pfctl), and rootless Android (VpnService, MTU 1500) on one Rust core.',
          },
          {
            tone: 'cyan',
            title: 'Raced DoH & Smart Exemptions',
            desc: 'RFC 8484 DoH (1.1.1.1 / 8.8.8.8), 120 s DNS cache, .gov.tr/banking safelist, and automatic passthrough.',
          },
          {
            tone: 'emerald',
            title: '100% Local & Minisign Verified',
            desc: 'Zero remote VPN relays; ~0.74 us first-packet decision latency with Ed25519 Minisign verified OTA.',
          },
        ],
        chips: [
          'Rust 2021',
          'Tauri 2.0',
          'React 18.3',
          'WinDivert',
          'macOS utun',
          'Android VPN',
          'RFC 8484 DoH',
          'Minisign',
        ],
        passChip: '132/132 Tests PASS',
      };

  const cardsHtml = copy.cards
    .map(
      (c) => `
      <div class="feature-card ${c.tone}">
        <div class="card-bar"></div>
        <div class="card-title">${escapeXml(c.title)}</div>
        <div class="card-desc">${escapeXml(c.desc)}</div>
      </div>`,
    )
    .join('\n');

  const chipsHtml = [
    ...copy.chips.map((label) => `<span class="tech-chip">${escapeXml(label)}</span>`),
    `<span class="tech-chip status-pass">${escapeXml(copy.passChip)}</span>`,
  ].join('\n');

  return `<!DOCTYPE html>
<html lang="${copy.lang}">
<head>
  <meta charset="UTF-8">
  <style>
    ${fontFaceCss}
    * { margin: 0; padding: 0; box-sizing: border-box; }
    html, body {
      width: 1920px;
      height: 840px;
      overflow: hidden;
      background: #05070A;
      color: #F8FAFC;
      font-family: 'Fira Sans', 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif;
      -webkit-font-smoothing: antialiased;
    }
    .canvas {
      position: relative;
      width: 1920px;
      height: 840px;
      background:
        radial-gradient(ellipse 680px 580px at 315px 425px, rgba(0, 245, 160, 0.16) 0%, rgba(0, 237, 255, 0.06) 44%, transparent 72%),
        radial-gradient(ellipse 720px 460px at 1660px 110px, rgba(0, 237, 255, 0.08) 0%, transparent 66%),
        linear-gradient(135deg, #040609 0%, #060910 55%, #05080D 100%);
      display: grid;
      grid-template-columns: 600px 1fr;
      gap: 52px;
      align-items: center;
      padding: 52px 78px 52px 48px;
    }
    .grid-overlay {
      position: absolute;
      inset: 0;
      background-image:
        linear-gradient(to right, rgba(255, 255, 255, 0.028) 1px, transparent 1px),
        linear-gradient(to bottom, rgba(255, 255, 255, 0.028) 1px, transparent 1px);
      background-size: 48px 48px;
      pointer-events: none;
    }
    .top-rail {
      position: absolute;
      top: 0;
      left: 0;
      right: 0;
      height: 3px;
      background: linear-gradient(90deg, #00F5A0 0%, #00EDFF 55%, rgba(0, 237, 255, 0.2) 100%);
      z-index: 20;
    }
    .bottom-rail {
      position: absolute;
      bottom: 0;
      left: 0;
      right: 0;
      height: 2px;
      background: linear-gradient(90deg, rgba(0, 245, 160, 0.45) 0%, rgba(0, 237, 255, 0.45) 55%, rgba(255, 255, 255, 0.06) 100%);
      z-index: 20;
    }
    .left-stage {
      position: relative;
      width: 600px;
      height: 680px;
      display: flex;
      align-items: center;
      justify-content: center;
      overflow: visible;
      z-index: 10;
    }
    .halo-outer {
      position: absolute;
      width: 564px;
      height: 564px;
      border-radius: 50%;
      border: 1.5px dashed rgba(0, 237, 255, 0.09);
      pointer-events: none;
    }
    .halo-inner {
      position: absolute;
      width: 500px;
      height: 500px;
      border-radius: 50%;
      border: 1px solid rgba(255, 255, 255, 0.05);
      background: radial-gradient(circle, rgba(0, 245, 160, 0.07) 0%, rgba(0, 237, 255, 0.025) 52%, transparent 72%);
      pointer-events: none;
    }
    .contact-shadow {
      position: absolute;
      bottom: 42px;
      width: 340px;
      height: 34px;
      border-radius: 50%;
      background: radial-gradient(ellipse at center, rgba(0, 0, 0, 0.86) 0%, rgba(0, 0, 0, 0.35) 50%, transparent 78%);
      filter: blur(8px);
      pointer-events: none;
    }
    .shield-img {
      position: relative;
      width: 720px;
      height: 720px;
      margin: -20px -60px;
      object-fit: contain;
      z-index: 5;
      filter:
        drop-shadow(0 28px 52px rgba(0, 0, 0, 0.92))
        drop-shadow(0 0 36px rgba(0, 245, 160, 0.20));
    }
    .right-stage {
      position: relative;
      z-index: 10;
      display: flex;
      flex-direction: column;
      align-items: flex-start;
      gap: 20px;
      min-width: 0;
    }
    .eyebrow-pill {
      display: inline-flex;
      align-items: center;
      gap: 11px;
      padding: 8px 20px;
      border-radius: 999px;
      background: rgba(8, 15, 24, 0.88);
      border: 1px solid rgba(0, 237, 255, 0.28);
      box-shadow: 0 4px 18px rgba(0, 0, 0, 0.45);
    }
    .eyebrow-dot {
      width: 8px;
      height: 8px;
      border-radius: 50%;
      background: #00F5A0;
      box-shadow: 0 0 10px rgba(0, 245, 160, 0.85);
      flex-shrink: 0;
    }
    .eyebrow-text {
      font-family: 'Fira Code', 'Cascadia Mono', Consolas, monospace;
      font-size: 13.5px;
      font-weight: 600;
      letter-spacing: 0.1em;
      color: #CBD5E1;
      white-space: nowrap;
    }
    .wordmark {
      font-family: 'Geist', 'Fira Sans', 'Segoe UI', sans-serif;
      font-size: 96px;
      font-weight: 800;
      line-height: 0.98;
      letter-spacing: -0.035em;
      margin-top: -2px;
    }
    .wordmark .base {
      color: #F8FAFC;
    }
    .wordmark .accent {
      color: #00EDFF;
      text-shadow: 0 0 34px rgba(0, 237, 255, 0.22);
    }
    .lead-subtitle {
      font-size: 20.5px;
      font-weight: 400;
      line-height: 1.46;
      color: #94A3B8;
      max-width: 1080px;
    }
    .cards-grid {
      width: 100%;
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 16px;
      margin-top: 2px;
    }
    .feature-card {
      position: relative;
      background: linear-gradient(180deg, rgba(14, 20, 31, 0.92) 0%, rgba(9, 13, 21, 0.94) 100%);
      border: 1px solid rgba(255, 255, 255, 0.085);
      border-radius: 12px;
      padding: 20px 22px 20px 26px;
      box-shadow: 0 10px 26px rgba(0, 0, 0, 0.45);
      overflow: hidden;
    }
    .card-bar {
      position: absolute;
      top: 15px;
      bottom: 15px;
      left: 0;
      width: 4px;
      border-radius: 0 4px 4px 0;
    }
    .feature-card.emerald .card-bar {
      background: #00F5A0;
      box-shadow: 0 0 14px rgba(0, 245, 160, 0.45);
    }
    .feature-card.cyan .card-bar {
      background: #00EDFF;
      box-shadow: 0 0 14px rgba(0, 237, 255, 0.45);
    }
    .card-title {
      font-size: 18px;
      font-weight: 700;
      color: #F1F5F9;
      margin-bottom: 6px;
      letter-spacing: -0.01em;
    }
    .card-desc {
      font-size: 14.5px;
      font-weight: 400;
      line-height: 1.45;
      color: #94A3B8;
    }
    .chips-row {
      display: flex;
      flex-wrap: nowrap;
      align-items: center;
      gap: 9px;
      width: 100%;
      margin-top: 2px;
    }
    .tech-chip {
      font-family: 'Fira Code', 'Cascadia Mono', Consolas, monospace;
      font-size: 12.2px;
      font-weight: 500;
      color: #CBD5E1;
      background: rgba(12, 18, 28, 0.92);
      border: 1px solid rgba(255, 255, 255, 0.09);
      border-radius: 8px;
      padding: 7px 12px;
      white-space: nowrap;
    }
    .tech-chip.status-pass {
      color: #00F5A0;
      background: rgba(0, 245, 160, 0.08);
      border-color: rgba(0, 245, 160, 0.36);
      font-weight: 600;
    }
  </style>
</head>
<body>
  <div class="canvas">
    <div class="grid-overlay"></div>
    <div class="top-rail"></div>
    <div class="bottom-rail"></div>

    <div class="left-stage">
      <div class="halo-outer"></div>
      <div class="halo-inner"></div>
      <div class="contact-shadow"></div>
      <img src="${logoDataUri}" class="shield-img" alt="Anticore 3D Shield" />
    </div>

    <div class="right-stage">
      <div class="eyebrow-pill">
        <span class="eyebrow-dot"></span>
        <span class="eyebrow-text">${escapeXml(copy.eyebrow)}</span>
      </div>

      <h1 class="wordmark"><span class="base">ANTI</span><span class="accent">CORE</span></h1>

      <p class="lead-subtitle">${escapeXml(copy.subtitle)}</p>

      <div class="cards-grid">
        ${cardsHtml}
      </div>

      <div class="chips-row">
        ${chipsHtml}
      </div>
    </div>
  </div>
</body>
</html>`;
}

function renderSocialPreviewHtml() {
  const cards = [
    { tone: 'emerald', title: 'Surgical TLS Split', desc: '3-cut handshake split + 8 KB PQ coalescing' },
    { tone: 'cyan', title: '3 Native Platforms', desc: 'WinDivert, macOS utun, Android VPN (MTU 1500)' },
    { tone: 'cyan', title: 'Raced RFC 8484 DoH', desc: '120 s DNS cache + .gov.tr/bank safelist' },
    { tone: 'emerald', title: 'Zero Remote Relay', desc: '~0.74 us local decision + Minisign OTA' },
  ];
  const chips = ['Rust 2021', 'Tauri 2.0', 'All-Sites Mode', '132/132 PASS', 'MIT'];

  return `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <style>
    ${fontFaceCss}
    * { margin: 0; padding: 0; box-sizing: border-box; }
    html, body {
      width: 1280px;
      height: 640px;
      overflow: hidden;
      background: #05070A;
      color: #F8FAFC;
      font-family: 'Fira Sans', 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif;
      -webkit-font-smoothing: antialiased;
    }
    .canvas {
      position: relative;
      width: 1280px;
      height: 640px;
      background:
        radial-gradient(ellipse 460px 420px at 245px 320px, rgba(0, 245, 160, 0.16) 0%, rgba(0, 237, 255, 0.06) 46%, transparent 72%),
        radial-gradient(ellipse 480px 340px at 1120px 90px, rgba(0, 237, 255, 0.08) 0%, transparent 66%),
        linear-gradient(135deg, #040609 0%, #060910 55%, #05080D 100%);
      display: grid;
      grid-template-columns: 420px 1fr;
      gap: 36px;
      align-items: center;
      padding: 36px 54px 36px 34px;
    }
    .grid-overlay {
      position: absolute;
      inset: 0;
      background-image:
        linear-gradient(to right, rgba(255, 255, 255, 0.028) 1px, transparent 1px),
        linear-gradient(to bottom, rgba(255, 255, 255, 0.028) 1px, transparent 1px);
      background-size: 40px 40px;
      pointer-events: none;
    }
    .top-rail {
      position: absolute;
      top: 0;
      left: 0;
      right: 0;
      height: 3px;
      background: linear-gradient(90deg, #00F5A0 0%, #00EDFF 55%, rgba(0, 237, 255, 0.2) 100%);
      z-index: 20;
    }
    .bottom-rail {
      position: absolute;
      bottom: 0;
      left: 0;
      right: 0;
      height: 2px;
      background: linear-gradient(90deg, rgba(0, 245, 160, 0.45) 0%, rgba(0, 237, 255, 0.45) 55%, rgba(255, 255, 255, 0.06) 100%);
      z-index: 20;
    }
    .left-stage {
      position: relative;
      width: 420px;
      height: 500px;
      display: flex;
      align-items: center;
      justify-content: center;
      overflow: visible;
      z-index: 10;
    }
    .halo-outer {
      position: absolute;
      width: 392px;
      height: 392px;
      border-radius: 50%;
      border: 1px dashed rgba(0, 237, 255, 0.1);
      pointer-events: none;
    }
    .halo-inner {
      position: absolute;
      width: 344px;
      height: 344px;
      border-radius: 50%;
      border: 1px solid rgba(255, 255, 255, 0.05);
      background: radial-gradient(circle, rgba(0, 245, 160, 0.07) 0%, transparent 70%);
      pointer-events: none;
    }
    .shield-img {
      position: relative;
      width: 480px;
      height: 480px;
      margin: -20px -30px;
      object-fit: contain;
      z-index: 5;
      filter:
        drop-shadow(0 22px 40px rgba(0, 0, 0, 0.92))
        drop-shadow(0 0 28px rgba(0, 245, 160, 0.20));
    }
    .right-stage {
      position: relative;
      z-index: 10;
      display: flex;
      flex-direction: column;
      align-items: flex-start;
      gap: 15px;
      min-width: 0;
    }
    .eyebrow-pill {
      display: inline-flex;
      align-items: center;
      gap: 9px;
      padding: 6px 16px;
      border-radius: 999px;
      background: rgba(8, 15, 24, 0.88);
      border: 1px solid rgba(0, 237, 255, 0.28);
    }
    .eyebrow-dot {
      width: 7px;
      height: 7px;
      border-radius: 50%;
      background: #00F5A0;
      box-shadow: 0 0 8px rgba(0, 245, 160, 0.85);
    }
    .eyebrow-text {
      font-family: 'Fira Code', 'Cascadia Mono', Consolas, monospace;
      font-size: 12px;
      font-weight: 600;
      letter-spacing: 0.09em;
      color: #CBD5E1;
    }
    .wordmark {
      font-family: 'Geist', 'Fira Sans', 'Segoe UI', sans-serif;
      font-size: 74px;
      font-weight: 800;
      line-height: 0.98;
      letter-spacing: -0.035em;
    }
    .wordmark .base { color: #F8FAFC; }
    .wordmark .accent { color: #00EDFF; text-shadow: 0 0 28px rgba(0, 237, 255, 0.22); }
    .lead-subtitle {
      font-size: 18px;
      font-weight: 400;
      line-height: 1.44;
      color: #94A3B8;
      max-width: 700px;
    }
    .cards-grid {
      width: 100%;
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 12px;
    }
    .feature-card {
      position: relative;
      background: linear-gradient(180deg, rgba(14, 20, 31, 0.92) 0%, rgba(9, 13, 21, 0.94) 100%);
      border: 1px solid rgba(255, 255, 255, 0.085);
      border-radius: 10px;
      padding: 14px 16px 14px 20px;
      overflow: hidden;
    }
    .card-bar {
      position: absolute;
      top: 12px;
      bottom: 12px;
      left: 0;
      width: 3.5px;
      border-radius: 0 3px 3px 0;
    }
    .feature-card.emerald .card-bar { background: #00F5A0; }
    .feature-card.cyan .card-bar { background: #00EDFF; }
    .card-title {
      font-size: 15.5px;
      font-weight: 700;
      color: #F1F5F9;
      margin-bottom: 4px;
    }
    .card-desc {
      font-size: 13px;
      line-height: 1.38;
      color: #94A3B8;
    }
    .chips-row {
      display: flex;
      flex-wrap: nowrap;
      align-items: center;
      gap: 9px;
      margin-top: 2px;
    }
    .tech-chip {
      font-family: 'Fira Code', 'Cascadia Mono', Consolas, monospace;
      font-size: 12px;
      font-weight: 500;
      color: #CBD5E1;
      background: rgba(12, 18, 28, 0.92);
      border: 1px solid rgba(255, 255, 255, 0.09);
      border-radius: 7px;
      padding: 6px 12px;
      white-space: nowrap;
    }
    .tech-chip.pass {
      color: #00F5A0;
      background: rgba(0, 245, 160, 0.08);
      border-color: rgba(0, 245, 160, 0.36);
      font-weight: 600;
    }
  </style>
</head>
<body>
  <div class="canvas">
    <div class="grid-overlay"></div>
    <div class="top-rail"></div>
    <div class="bottom-rail"></div>

    <div class="left-stage">
      <div class="halo-outer"></div>
      <div class="halo-inner"></div>
      <img src="${logoDataUri}" class="shield-img" alt="Anticore 3D Shield" />
    </div>

    <div class="right-stage">
      <div class="eyebrow-pill">
        <span class="eyebrow-dot"></span>
        <span class="eyebrow-text">MONOLITH WORKS · OPEN SOURCE · v0.4.1</span>
      </div>

      <h1 class="wordmark"><span class="base">ANTI</span><span class="accent">CORE</span></h1>

      <p class="lead-subtitle">Local-first DPI circumvention and packet manipulation engine for Windows, macOS, and Android without speed loss.</p>

      <div class="cards-grid">
        ${cards
          .map(
            (c) => `
        <div class="feature-card ${c.tone}">
          <div class="card-bar"></div>
          <div class="card-title">${escapeXml(c.title)}</div>
          <div class="card-desc">${escapeXml(c.desc)}</div>
        </div>`,
          )
          .join('\n')}
      </div>

      <div class="chips-row">
        ${chips
          .map((chip) => {
            const cls = chip.includes('PASS') ? 'tech-chip pass' : 'tech-chip';
            return `<span class="${cls}">${escapeXml(chip)}</span>`;
          })
          .join('\n')}
      </div>
    </div>
  </div>
</body>
</html>`;
}

function resolveBrowserExecutable() {
  const programFiles = process.env.PROGRAMFILES || 'C:\\Program Files';
  const programFilesX86 = process.env['PROGRAMFILES(X86)'] || 'C:\\Program Files (x86)';
  const candidates = [
    process.env.CHROME_PATH,
    path.join(programFiles, 'Google', 'Chrome', 'Application', 'chrome.exe'),
    path.join(programFilesX86, 'Microsoft', 'Edge', 'Application', 'msedge.exe'),
    path.join(programFiles, 'Microsoft', 'Edge', 'Application', 'msedge.exe'),
  ].filter(Boolean);

  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }
  return null;
}

function capturePng(browserPath, htmlPath, outPngPath, width, height) {
  const args = [
    '--headless=new',
    '--disable-gpu',
    '--hide-scrollbars',
    '--force-device-scale-factor=1',
    `--window-size=${width},${height}`,
    `--screenshot=${outPngPath}`,
    pathToFileURL(htmlPath).href,
  ];
  const res = spawnSync(browserPath, args, { stdio: 'inherit' });
  if (res.error || res.status !== 0) {
    throw new Error(`Browser render failed (${res.status}): ${res.error ? res.error.message : outPngPath}`);
  }
}

function buildBannerSvg() {
  const trCards = [
    { x: 700, y: 364, color: '#00F5A0', title: 'Cerrahi 3 Kesimli TLS Bölme', line1: 'ClientHello kaydını 2, sni-9 ve SNI ortasından parçalar;', line2: '8 KB Post-Quantum el sıkışmalarıyla uyumludur.' },
    { x: 1280, y: 364, color: '#00EDFF', title: 'Çapraz Platform Çekirdek Motoru', line1: 'Windows (WinDivert), macOS (utun + pfctl) ve', line2: 'rootsuz Android (VpnService, MTU 1500) tek çekirdekte.' },
    { x: 700, y: 534, color: '#00EDFF', title: 'Yarışlı DoH & Akıllı Muafiyet', line1: 'RFC 8484 DoH (1.1.1.1 / 8.8.8.8), 120 sn DNS önbelleği,', line2: '.gov.tr/banka muafiyeti ve otomatik passthrough.' },
    { x: 1280, y: 534, color: '#00F5A0', title: '%100 Yerel & Minisign İmzalı', line1: 'Uzak VPN veya proxy yok; ilk paket', line2: 'kararı ~0,74 µs, Ed25519 Minisign doğrulamalı OTA.' },
  ];

  const chips = [
    { label: 'Rust 2021', w: 108, pass: false },
    { label: 'Tauri 2.0', w: 106, pass: false },
    { label: 'React 18.3', w: 112, pass: false },
    { label: 'WinDivert', w: 108, pass: false },
    { label: 'macOS utun', w: 118, pass: false },
    { label: 'Android VPN', w: 126, pass: false },
    { label: 'RFC 8484 DoH', w: 134, pass: false },
    { label: 'Minisign', w: 102, pass: false },
    { label: '132/132 Test PASS', w: 168, pass: true },
  ];

  let chipX = 700;
  const chipsSvg = chips
    .map((ch) => {
      const fill = ch.pass ? 'rgba(0, 245, 160, 0.08)' : '#0C121C';
      const stroke = ch.pass ? 'rgba(0, 245, 160, 0.42)' : 'rgba(255, 255, 255, 0.1)';
      const textFill = ch.pass ? '#00F5A0' : '#CBD5E1';
      const weight = ch.pass ? '600' : '500';
      const x = chipX;
      chipX += ch.w + 9;
      return `
  <g transform="translate(${x}, 706)">
    <rect width="${ch.w}" height="34" rx="8" fill="${fill}" stroke="${stroke}" stroke-width="1"/>
    <text x="${ch.w / 2}" y="21.5" text-anchor="middle" fill="${textFill}" font-family="'Fira Code', Consolas, monospace" font-size="12.5" font-weight="${weight}">${escapeXml(ch.label)}</text>
  </g>`;
    })
    .join('');

  const cardsSvg = trCards
    .map(
      (c) => `
  <g transform="translate(${c.x}, ${c.y})">
    <rect width="562" height="152" rx="12" fill="url(#cardBg)" stroke="rgba(255,255,255,0.09)" stroke-width="1"/>
    <path d="M 0 15 H 3 A 4 4 0 0 1 4 19 V 133 A 4 4 0 0 1 3 137 H 0 Z" fill="${c.color}"/>
    <text x="26" y="42" fill="#F1F5F9" font-family="'Fira Sans', 'Segoe UI', sans-serif" font-size="18.5" font-weight="700">${escapeXml(c.title)}</text>
    <text x="26" y="75" fill="#94A3B8" font-family="'Fira Sans', 'Segoe UI', sans-serif" font-size="14.5">${escapeXml(c.line1)}</text>
    <text x="26" y="99" fill="#94A3B8" font-family="'Fira Sans', 'Segoe UI', sans-serif" font-size="14.5">${escapeXml(c.line2)}</text>
  </g>`,
    )
    .join('');

  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 840" width="100%" height="100%" fill="none">
  <defs>
    <linearGradient id="bgGrad" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#040609"/>
      <stop offset="55%" stop-color="#060910"/>
      <stop offset="100%" stop-color="#05080D"/>
    </linearGradient>
    <linearGradient id="railTop" x1="0%" y1="0%" x2="100%" y2="0%">
      <stop offset="0%" stop-color="#00F5A0"/>
      <stop offset="55%" stop-color="#00EDFF"/>
      <stop offset="100%" stop-color="#00EDFF" stop-opacity="0.2"/>
    </linearGradient>
    <linearGradient id="cardBg" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%" stop-color="#0E141F"/>
      <stop offset="100%" stop-color="#090D15"/>
    </linearGradient>
    <radialGradient id="shieldGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#00F5A0" stop-opacity="0.18"/>
      <stop offset="45%" stop-color="#00EDFF" stop-opacity="0.06"/>
      <stop offset="100%" stop-color="#05070A" stop-opacity="0"/>
    </radialGradient>
    <pattern id="gridPattern" width="48" height="48" patternUnits="userSpaceOnUse">
      <path d="M 48 0 L 0 0 0 48" fill="none" stroke="#FFFFFF" stroke-width="1" stroke-opacity="0.03"/>
    </pattern>
  </defs>

  <rect width="1920" height="840" fill="url(#bgGrad)"/>
  <rect width="1920" height="840" fill="url(#gridPattern)"/>
  <circle cx="348" cy="420" r="340" fill="url(#shieldGlow)"/>

  <rect x="0" y="0" width="1920" height="3" fill="url(#railTop)"/>
  <rect x="0" y="838" width="1920" height="2" fill="url(#railTop)" opacity="0.5"/>

  <circle cx="348" cy="420" r="282" stroke="#00EDFF" stroke-opacity="0.1" stroke-width="1.5" stroke-dasharray="6 6"/>
  <circle cx="348" cy="420" r="250" stroke="#FFFFFF" stroke-opacity="0.05" stroke-width="1"/>
  <image x="-12" y="60" width="720" height="720" href="${logoDataUri}"/>

  <g transform="translate(700, 96)">
    <rect width="585" height="34" rx="17" fill="#080F18" stroke="#00EDFF" stroke-opacity="0.28" stroke-width="1"/>
    <circle cx="22" cy="17" r="4" fill="#00F5A0"/>
    <text x="36" y="21.5" fill="#CBD5E1" font-family="'Fira Code', Consolas, monospace" font-size="13.5" font-weight="600" letter-spacing="1.2">MONOLITH WORKS // DPI ATLATMA &amp; PAKET MOTORU · v0.4.1</text>
  </g>

  <text x="700" y="232" font-family="'Fira Sans', 'Segoe UI', sans-serif" font-size="96" font-weight="800" letter-spacing="-3">
    <tspan fill="#F8FAFC">ANTI</tspan><tspan fill="#00EDFF">CORE</tspan>
  </text>

  <text x="700" y="284" fill="#94A3B8" font-family="'Fira Sans', 'Segoe UI', sans-serif" font-size="21.5">
    Trafiği uzak VPN sunucularına yönlendirmeden, yalnızca ilk TCP paketini cerrahi olarak parçalayan;
  </text>
  <text x="700" y="316" fill="#94A3B8" font-family="'Fira Sans', 'Segoe UI', sans-serif" font-size="21.5">
    Windows, macOS ve Android için sıfır hız kayıplı, yerel öncelikli açık kaynak DPI aşma motoru.
  </text>

  ${cardsSvg}
  ${chipsSvg}
</svg>`;
}

const bannerTrHtmlPath = path.join(tempDir, 'banner.html');
const bannerEnHtmlPath = path.join(tempDir, 'banner-en.html');
const socialHtmlPath = path.join(tempDir, 'social-preview.html');

fs.writeFileSync(bannerTrHtmlPath, renderBannerHtml('tr'), 'utf8');
fs.writeFileSync(bannerEnHtmlPath, renderBannerHtml('en'), 'utf8');
fs.writeFileSync(socialHtmlPath, renderSocialPreviewHtml(), 'utf8');

const browserPath = resolveBrowserExecutable();
if (!browserPath) {
  console.error('Chrome/Edge executable not found (set CHROME_PATH env var).');
  process.exit(1);
}

console.log('Rendering assets/banner.png (1920x840)...');
capturePng(browserPath, bannerTrHtmlPath, path.join(rootDir, 'assets', 'banner.png'), 1920, 840);

console.log('Rendering assets/banner-en.png (1920x840)...');
capturePng(browserPath, bannerEnHtmlPath, path.join(rootDir, 'assets', 'banner-en.png'), 1920, 840);

console.log('Rendering assets/social-preview.png (1280x640)...');
capturePng(browserPath, socialHtmlPath, path.join(rootDir, 'assets', 'social-preview.png'), 1280, 640);

const bannerSvgPath = path.join(rootDir, 'assets', 'banner.svg');
fs.writeFileSync(bannerSvgPath, buildBannerSvg(), 'utf8');

console.log('Generated banner.png, banner-en.png, social-preview.png, and banner.svg successfully.');
