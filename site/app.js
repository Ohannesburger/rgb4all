const I18N = {
  tr: {
    navDemo: 'Canlı Önizleme',
    navVision: 'Vizyon',
    navBench: 'Benchmark',
    navHw: 'Markalar & Plan',
    navArch: 'Mimari',
    navCrowd: 'Katkıda Bulun',
    heroBadge: 'Açık Kaynak · GPL-2.0-or-later · Windows 10/11 & macOS Beta',
    heroTitle: 'Tüm RGB donanımlar, fanlar ve eviniz için<br><span class="gradient-text">tek, ~6 MB saf Rust servisi.</span>',
    heroSub: 'Farklı markaların GB\'larca RAM yiyen yazılımlarını bırakın. USB HID, Logitech HID++ 2.0 (donanım içi efekt, DPI & pil), NVIDIA NVAPI I2C, Intel + AMD PawnIO SMBus, fan eğrileri ve Home Assistant REST + MQTT köprüsü — sıfır Electron, sıfır WebView2, sıfır telemetri.',
    ctaDownload: 'Güncel Main İndir (v0.8.5)',
    ctaBetaWin: 'Windows Beta (v0.8.5-beta.8 · Eski)',
    ctaBetaMac: 'macOS Beta (Universal .dmg)',
    macBetaNote: '🍎 <strong>macOS Beta Testi Başladı!</strong> Apple Silicon &amp; Intel Universal <code>.dmg</code> hazır — yerel IOKit HID desteğiyle topluluk geri bildirimi bekliyoruz.',
    ctaGithub: 'GitHub\'da İncele',
    statRam: 'Boşta RAM',
    statCpu: 'Boşta CPU',
    statSize: 'Tek Taşınabilir .exe',
    statLeak: 'Handle / Bellek Sızıntısı',
    demoEyebrow: 'v0.8.5 İnteraktif Motor',
    demoTitle: 'Arayüzü Şimdi Tarayıcıda Dene',
    demoSub: 'HeroUI tasarım diliyle yenilenen koyu arayüz — <strong>+ HA Integration</strong> ile salon ışıklarını da canlı senkronize et.',
    demoPcLabel: 'PC & Aksesuarlar',
    demoHaLabel: 'Salon · Home Assistant (Ambilight + Tavan + Govee)',
    dpCyan: 'Siber Mavi',
    dpWork: 'Çalışma',
    dpGaming: 'Oyun',
    dpRainbow: 'Rainbow',
    dpAmbience: 'Ekran Ambiyansı',
    dpCinema: 'Sinema',
    dpAiLoad: 'AI Yükü',
    dpRed: 'Tam Kırmızı',
    dpNight: 'Gece',
    dpOff: 'Kapalı',
    dpHaToggle: '+ HA Integration',
    demoBri: 'Parlaklık',
    demoSpeed: 'Hız',
    btnWebShot: 'Web UI Görseli (v0.8.0)',
    shotCaption: 'Tekil rgb4all.exe içinde çerçevesiz Native Windows UI ve görev çubuğundan tek tıkla açılan sıfır-RAM Web UI (:7878).',
    visionEyebrow: 'Vizyon',
    visionTitle: 'Masaüstünden Odaya ve Tüm Eve',
    visionSub: 'Hedefim yalnızca bir PC yardımcı aracı değil; minimum kaynakla çalışan sade, birleşik bir aydınlatma ekosistemi.',
    v1Title: 'Desktop & Laptop Uyumu',
    v1Desc: 'Masaüstü ve dizüstü PC\'lerdeki farklı markalara ait RGB donanımların mümkün olan en düşük RAM/CPU tüketimiyle tam ahenkte çalışması.',
    v2Title: 'Home Assistant Köprüsü',
    v2Desc: 'Dahili REST API ve WebSocket yayını sayesinde PC aydınlatmasını oda sensörlerine, sahnelere ve otomasyonlara bağlama.',
    v3Title: 'Tüm Ev Ekosistemi',
    v3Desc: 'Nanoleaf, Philips Hue, Govee ve diğer üreticilerin ışıklarını tek, basit ve yönetilebilir bir otomasyon çatısında buluşturma.',
    benchEyebrow: 'Kaynak Tüketimi',
    benchTitle: 'GB\'larca Bloatware Yerine ~5 MB Rust',
    benchSub: 'Windows 11 Pro x64 üzerinde 6 fiziksel RGB kontrolcünün tamamı aktifken ölçülen gerçek değerler.',
    bVendors: '4 Üretici RGB Yazılımı (Toplam)',
    bWinUi: 'rgb4all v0.8.5 Windows UI (yalnızca pencere açıkken)',
    bWinUiVal: '~55 – 65 MB RAM (kapalıyken 0 MB)',
    bIdle: 'rgb4all v0.8.5 (Boşta / HW Offload)',
    benchNote: '* Üretici yazılımı değeri 4 marka uygulamasının toplamıdır; 5. ve 6. RGB yazılımı yüklendiğinde RAM ve arka plan servis yükü daha da artacaktır. Tekil rgb4all.exe penceresi kapatıldığında arka planda 0 MB arayüz RAM\'i tüketir; 7/24 çalışan arka plan servisi (RGB + Pil + Fan + HA MQTT) yalnızca ~6–8 MB RAM kullanır.',
    hwEyebrow: 'Donanım & Yol Haritası',
    hwTitle: 'Desteklenen Markalar ve Gelecek Planı',
    tagActive: 'Aktif',
    tagProto: 'Protokol Hazır',
    bLogi: 'Dinamik HID++ 2.0 keşfi, 0x0005 cihaz adı okuma, G915 TKL & G903 doğrulandı.',
    bNzxt: 'Direct2024Plus (Kraken Elite/Plus) + Hue2 aile handler\'ları.',
    bColorful: '2F4C:* anakart ARGB keepalive + Subsys 0x7377 NVAPI I2C GPU.',
    bCorsair: 'Intel I801 SMBus (SmbusI801.bin · PawnIO) Vengeance RGB DDR4/DDR5 — AMD ile birlikte aktif.',
    bAmd: 'AMD PIIX4 SMBus (SmbusPIIX4.bin · PawnIO) DDR4/DDR5 — Intel ile birlikte aktif.',
    bMsi: 'Mystic Light VID 1462 USB HID 64/185-byte protokolü.',
    bRazer: 'Chroma VID 1532 90-byte HID raporu & XOR checksum.',
    bSteel: 'VID 1038 Apex / Rival / Aerox / Arctis USB HID kontrolü.',
    rm010: 'İlk sürüm: 4 marka (Logitech, NZXT, Colorful, Corsair), gömülü Web UI (:7878), System Tray & REST/WS API',
    rm011: 'Atomik <code>state.json</code> kalıcılığı, dinamik PawnIO keşfi & anonim HA şablonu',
    rm012: 'G915 TKL Rainbow düzeltmesi, Tray Exit, Single Instance, 5 MB log rotasyonu, 3 örnek senaryo & pasif Update Checker',
    rm013: '4 markada universal keşif & anonim <code>diag --export</code>',
    rm014: '<strong>AMD</strong> (SmbusPIIX4) &amp; <strong>MSI Mystic Light</strong> desteği',
    rm015: '<strong>Razer Chroma</strong> &amp; <strong>SteelSeries</strong> desteği',
    rm020: 'Glassmorphism Web UI (canlı önizleme), Son 5 İşlem, Force Refresh, Process Auto-Switch &amp; Global Hotkeys (varsayılan kapalı), Uyku/Kilit, JSON Export/Import, çakışma rozeti, opsiyonel LAN / API token',
    rm030: 'Donanım İçi Efektler (Logitech 0x8071 = %0 RF/CPU), Auto Setup CLI/Sihirbaz, çakışma durdurucu, winget manifesti &amp; v2 <code>diag --export</code>',
    rm040: 'Auto Updater (SHA256SUMS.txt + tek tık güncelleme &amp; .bak geri yükleme), DXGI Screen Ambience &amp; Intel/AMD doküman senkronizasyonu',
    rm050: 'Yerel Windows Masaüstü Arayüzü (<code>rgb4all-ui.exe</code>, sıfır Electron/WebView2), grafik Setup/Uninstaller &amp; Tray <code>preferred_ui</code> seçici',
    rm052: 'Güvenlik sertleştirmesi (CSP, loopback varsayılan, zip-bomb &amp; allowlist, poison-safe lock) &amp; ortak <code>rgb-smbus</code> refactor',
    rm053: 'Razer Bugfix — Cobra Pro (<code>0x00B0</code>) &amp; modern fareler için <code>tx=0x1F</code> ve yanıt doğrulama',
    rm060: 'Tekil <code>rgb4all.exe</code>, markalı <code>.msi</code> kurulum &amp; <code>uninstall.exe</code>, çerçevesiz UI, Kulaklık önizleme, tray auto-updater &amp; G915 uyku düzeltmesi',
    rm063: 'Tray çıkış senkronizasyonu, Windows ile Başlat, 15 efekt / 28 profil (Genel Kontrol açılır menüsü) + 16 global renk, donmayan <code>uninstall.exe</code>, <code>zip 9.10.1</code> &amp; SHA-sabitli CI',
    rm073: 'Kablosuz Pil Merkezi (Logitech PRO X &amp; DualSense HID dahil), Fan &amp; Pompa Eğrisi Kontrolü (RPM/% + tester + teşhis), kompakt başlık çubuğu, unified pill UI, eksik sürücü uyarıları &amp; Logitech mouse DPI/Polling Rate ayarı',
    rm080: '<strong>Home Assistant REST + MQTT Auto-Discovery:</strong> PC Online (LWT), CPU/GPU/Tahmini PC Watt &amp; yük/RAM sensörleri, küratörlü Favoriler/Işıklar/Anahtarlar panelleri, Philips Ambilight 2 aşamalı senkron + otomatik video moduna dönüş, tek tık <code>User Hardware Report</code>',
    rm084: '<strong>Modern UI (HeroUI) Varsayılan:</strong> Çerçevesiz Tauri v2 penceresi, 8 Porsche aksan paleti, 6 sekmeli sade gezinme, 5 sn Donanım telemetrisi (CPU/GPU/RAM/Disk), Bluetooth pil tekilleştirme, tam genişlik % PWM / RPM fan eğrisi editörü &amp; Classic UI eşitliği',
    rm085: '<strong>Güncel Main:</strong> Steam Survey bazlı v3 Donanım Raporu (Zero-PII), Logitech 0x8300 EQ &amp; Blue VO!CE LSC/HSC + WAV Mic Test, 24 komutluk Tuş Tepsisi + G-Shift 2, İzometrik Canlı Önizleme &amp; NPU/Ağ telemetrisi',
    rm09: '<strong>Planlandı:</strong> Bug Squash &amp; Kod İmzalı Uygulama (Code-Signed MSI &amp; .exe — SmartScreen uyarısız kurulum)',
    rm10: '<strong>Planlandı:</strong> Feature-Complete Major Release — tam kararlı genel sürüm',
    archEyebrow: 'Mimari',
    archTitle: 'Modüler ve Sıfır-Şişkinlik Rust Katmanları',
    aLayer1: 'İstemciler & Otomasyon',
    aLayer2: 'rgb4all v0.8.5 Çekirdek',
    aLayer3: 'Donanım Sürücüleri (17 Crate)',
    crowdEyebrow: 'Topluluk Desteği',
    crowdTitle: 'rgb4all\'ı Birlikte Evrensel Yapalım',
    crowdSub: 'Piyasadaki her RGB donanıma fiziksel erişimim yok. Kişisel veri içermeyen tek bir JSON raporuyla kendi cihazının desteklenmesine katkı sağlayabilirsin.',
    copyBtn: 'Kopyala',
    copiedBtn: 'Kopyalandı',
    cs1: '<strong>1.</strong> Ayarlar → <strong>User Hardware Report</strong> veya CLI ile <code>User Hardware Report.json</code> üret',
    cs2: '<strong>2.</strong> GitHub Issue\'da model adını yaz',
    cs3: '<strong>3.</strong> Yeni sürümde test et veya PR aç',
    crowdCta: 'Donanım Raporu Gönder (Issue)',
    trademarkDisclaimer: 'rgb4all içinde adı geçen tüm ürün adları, logolar ve ticari markalar ilgili sahiplerinin mülkiyetindedir ve yalnızca donanım tanımlama ve uyumluluk amacıyla kullanılmaktadır. rgb4all bağımsız bir açık kaynak projesidir; adı geçen üreticilerle herhangi bir bağlantısı, onayı veya sponsorluğu yoktur.',
  },
  en: {
    navDemo: 'Live Preview',
    navVision: 'Vision',
    navBench: 'Benchmark',
    navHw: 'Brands & Plan',
    navArch: 'Architecture',
    navCrowd: 'Contribute',
    heroBadge: 'Open Source · GPL-2.0-or-later · Windows 10/11 & macOS Beta',
    heroTitle: 'One ~6 MB native Rust daemon<br><span class="gradient-text">for your PC, fans &amp; whole home.</span>',
    heroSub: 'Replace gigabytes of vendor bloatware. Direct USB HID, Logitech HID++ 2.0 (HW offload, DPI & battery), NVIDIA NVAPI I2C, Intel + AMD PawnIO SMBus, fan curves, and Home Assistant REST + MQTT bridge — zero Electron, zero WebView2, zero telemetry.',
    ctaDownload: 'Download Latest Main (v0.8.5)',
    ctaBetaWin: 'Windows Beta (v0.8.5-beta.8 · Outdated)',
    ctaBetaMac: 'macOS Beta (Universal .dmg)',
    macBetaNote: '🍎 <strong>macOS Beta Testing Open!</strong> Universal Apple Silicon &amp; Intel <code>.dmg</code> is ready with native IOKit HID — community feedback welcome.',
    ctaGithub: 'View on GitHub',
    statRam: 'Idle RAM',
    statCpu: 'Idle CPU',
    statSize: 'Single Portable .exe',
    statLeak: 'Handle / Memory Leak',
    demoEyebrow: 'v0.8.5 Interactive Engine',
    demoTitle: 'Try the Interface Live in Your Browser',
    demoSub: 'Refreshed HeroUI dark design language — toggle <strong>+ HA Integration</strong> to sync living room lights live.',
    demoPcLabel: 'PC & Accessories',
    demoHaLabel: 'Living Room · Home Assistant (Ambilight + Ceiling + Govee)',
    dpCyan: 'Cyber Cyan',
    dpWork: 'Work',
    dpGaming: 'Gaming',
    dpRainbow: 'Rainbow',
    dpAmbience: 'Screen Ambience',
    dpCinema: 'Cinema',
    dpAiLoad: 'AI Load',
    dpRed: 'Full Red',
    dpNight: 'Night',
    dpOff: 'Off',
    dpHaToggle: '+ HA Integration',
    demoBri: 'Brightness',
    demoSpeed: 'Speed',
    btnWebShot: 'Web UI Screenshot (v0.8.0)',
    shotCaption: 'Frameless Native Windows UI inside a single rgb4all.exe plus a zero-RAM on-demand Web UI (:7878).',
    visionEyebrow: 'Vision',
    visionTitle: 'From Your Desk to Your Whole Home',
    visionSub: 'Not just a PC utility — a simple, minimal-resource lighting ecosystem spanning your desk, room, and entire home.',
    v1Title: 'Desktop & Laptop Harmony',
    v1Desc: 'Keep multi-brand RGB hardware on desktops and laptops synchronized with the lowest possible RAM and CPU footprint.',
    v2Title: 'Home Assistant Bridge',
    v2Desc: 'Built-in REST API and WebSocket broadcast let you tie PC lighting into room sensors, scenes, and automations.',
    v3Title: 'Whole-Home Ecosystem',
    v3Desc: 'Unify Nanoleaf, Philips Hue, Govee, and more into one simple, effortless automated lighting experience.',
    benchEyebrow: 'Resource Footprint',
    benchTitle: '~5 MB Native Rust vs. Gigabytes of Bloat',
    benchSub: 'Measured live on Windows 11 Pro x64 driving all 6 physical RGB controllers simultaneously.',
    bVendors: '4 Vendor RGB Suites (Combined)',
    bWinUi: 'rgb4all v0.8.5 Windows UI (only while window is open)',
    bWinUiVal: '~55 – 65 MB RAM (0 MB when closed)',
    bIdle: 'rgb4all v0.8.5 (Idle / HW Offload)',
    benchNote: '* Vendor footprint reflects 4 RGB suites combined; adding a 5th or 6th vendor app increases RAM and background service overhead even further. The unified rgb4all.exe window uses 0 MB UI RAM when closed; the 24/7 background daemon (RGB + Battery + Fan + HA MQTT) stays at ~6–8 MB RAM.',
    hwEyebrow: 'Hardware & Roadmap',
    hwTitle: 'Supported Brands & Future Plan',
    tagActive: 'Active',
    tagProto: 'Protocol Ready',
    bLogi: 'Dynamic HID++ 2.0 discovery, 0x0005 name probe, G915 TKL & G903 verified.',
    bNzxt: 'Direct2024Plus (Kraken Elite/Plus) + Hue2 family handlers.',
    bColorful: '2F4C:* motherboard ARGB keepalive + Subsys 0x7377 NVAPI I2C GPU.',
    bCorsair: 'Intel I801 SMBus (SmbusI801.bin · PawnIO) Vengeance RGB DDR4/DDR5 — active alongside AMD.',
    bAmd: 'AMD PIIX4 SMBus (SmbusPIIX4.bin · PawnIO) DDR4/DDR5 — active alongside Intel.',
    bMsi: 'Mystic Light VID 1462 USB HID 64/185-byte protocol.',
    bRazer: 'Chroma VID 1532 90-byte HID report & XOR checksum.',
    bSteel: 'VID 1038 Apex / Rival / Aerox / Arctis USB HID control.',
    rm010: 'Initial release: 4 brands (Logitech, NZXT, Colorful, Corsair), embedded Web UI (:7878), System Tray & REST/WS API',
    rm011: 'Atomic <code>state.json</code> persistence, dynamic PawnIO lookup & anonymized HA template',
    rm012: 'G915 TKL Rainbow fix, Tray Exit, Single Instance, 5 MB log rotation, 3 sample scenarios & passive Update Checker',
    rm013: 'Universal discovery for 4 brands & anonymized <code>diag --export</code>',
    rm014: '<strong>AMD</strong> (SmbusPIIX4) &amp; <strong>MSI Mystic Light</strong> drivers',
    rm015: '<strong>Razer Chroma</strong> &amp; <strong>SteelSeries</strong> drivers',
    rm020: 'Glassmorphism Web UI (live preview), Last 5 History, Force Refresh, Process Auto-Switch &amp; Global Hotkeys (default OFF), Sleep/Lock, JSON Export/Import, conflict badge, optional LAN / API token',
    rm030: 'Hardware Offload (Logitech 0x8071 = 0% RF/CPU), Auto Setup CLI/Wizard, conflict fixer, winget manifest &amp; v2 <code>diag --export</code>',
    rm040: 'Auto Updater (SHA256SUMS.txt + one-click update &amp; .bak swap), DXGI Screen Ambience &amp; Intel/AMD docs sync',
    rm050: 'Native Windows Desktop UI (<code>rgb4all-ui.exe</code>, zero Electron/WebView2), GUI Setup/Uninstaller &amp; Tray <code>preferred_ui</code> toggle',
    rm052: 'Security hardening (CSP, loopback default, zip-bomb &amp; allowlist, poison-safe locks) &amp; shared <code>rgb-smbus</code> refactor',
    rm053: 'Razer Bugfix — <code>tx=0x1F</code> &amp; response handshake for Cobra Pro (<code>0x00B0</code>) and modern mice',
    rm060: 'Unified <code>rgb4all.exe</code>, branded <code>.msi</code> installer &amp; <code>uninstall.exe</code>, frameless UI, Headset preview, tray auto-updater &amp; G915 sleep fix',
    rm063: 'Tray quit sync, Start with Windows, 15 effects / 28 presets (Master Control pull-down) + 16 global colors, non-freezing <code>uninstall.exe</code>, <code>zip 9.10.1</code> &amp; SHA-pinned CI',
    rm073: 'Wireless Power &amp; Battery (Logitech PRO X &amp; DualSense HID included), Fan &amp; Pump Curve Control (RPM/% + tester + diagnostics), compact titlebar, unified pill UI, missing driver warnings &amp; Logitech mouse DPI/Polling Rate',
    rm080: '<strong>Home Assistant REST + MQTT Auto-Discovery:</strong> PC Online (LWT), CPU/GPU/Estimated PC Watt &amp; load/RAM sensors, curated Favorites/Lights/Switches panels, Philips Ambilight 2-stage sync + auto video-mode restore, one-click <code>User Hardware Report</code>',
    rm084: '<strong>Modern UI (HeroUI) Default:</strong> Frameless Tauri v2 window, 8 Porsche accent palettes, 6-tab navigation, 5s Hardware telemetry (CPU/GPU/RAM/Disk), Bluetooth battery dedup, full-width % PWM / RPM fan curve editor &amp; Classic UI parity',
    rm085: '<strong>Current Main:</strong> Steam-style v3 Hardware Report (Zero-PII), Logitech 0x8300 EQ &amp; Blue VO!CE LSC/HSC + WAV Mic Test, 24-command Button Tray + G-Shift 2, Isometric Live Preview &amp; NPU/Network telemetry',
    rm09: '<strong>Planned:</strong> Bug Squash &amp; Code-Signed App (Signed MSI &amp; .exe — SmartScreen-free install)',
    rm10: '<strong>Planned:</strong> Feature-Complete Major Release',
    archEyebrow: 'Architecture',
    archTitle: 'Modular, Zero-Bloat Rust Layers',
    aLayer1: 'Clients & Automation',
    aLayer2: 'rgb4all v0.8.5 Core',
    aLayer3: 'Hardware Drivers (17 Crates)',
    crowdEyebrow: 'Community Support',
    crowdTitle: 'Help Make rgb4all Universal',
    crowdSub: 'I don\'t own every RGB device on the market. Share a single zero-PII JSON report to help bring support to your hardware.',
    copyBtn: 'Copy',
    copiedBtn: 'Copied',
    cs1: '<strong>1.</strong> Settings → <strong>User Hardware Report</strong> (or CLI) generates <code>User Hardware Report.json</code>',
    cs2: '<strong>2.</strong> Post your model in a GitHub Issue',
    cs3: '<strong>3.</strong> Test the build or open a PR',
    crowdCta: 'Submit Hardware Report (Issue)',
    trademarkDisclaimer: 'All product names, logos, and brands mentioned in rgb4all are the property of their respective owners and are used solely for hardware identification and compatibility purposes. rgb4all is an independent open-source project and is not affiliated with, endorsed by, or sponsored by any of the mentioned manufacturers.',
  },
};

const MotionAPI = window.Motion || null;
function motionAnim(el, keyframes, opts) {
  if (!el || !MotionAPI?.animate) return;
  try {
    MotionAPI.animate(el, keyframes, opts || { duration: 0.28, easing: [0.22, 1, 0.36, 1] });
  } catch {
    // No-op
  }
}

let lang = localStorage.getItem('rgb4all_site_lang') || 'tr';
function applyLang(next) {
  lang = I18N[next] ? next : 'tr';
  localStorage.setItem('rgb4all_site_lang', lang);
  document.documentElement.lang = lang;
  document.getElementById('btn-tr').classList.toggle('active', lang === 'tr');
  document.getElementById('btn-en').classList.toggle('active', lang === 'en');
  const shotSrc = lang === 'tr' ? 'assets/hero-v0.8.5-tr.png?v=0.8.5' : 'assets/hero-v0.8.5-en.png?v=0.8.5';
  document.getElementById('hero-shot').src = shotSrc;
  const webLink = document.getElementById('link-web-shot');
  if (webLink) webLink.href = lang === 'tr' ? 'assets/hero-v0.8.5-tr.png' : 'assets/hero-v0.8.5-en.png';
  document.querySelectorAll('[data-i18n]').forEach((el) => {
    const key = el.getAttribute('data-i18n');
    if (I18N[lang][key] != null) el.innerHTML = I18N[lang][key];
  });
}

document.getElementById('btn-tr').onclick = () => applyLang('tr');
document.getElementById('btn-en').onclick = () => applyLang('en');

document.getElementById('copy-cmd').onclick = async (e) => {
  const txt = document.getElementById('diag-cmd').textContent;
  await navigator.clipboard?.writeText(txt);
  motionAnim(e.target, { scale: [1, 0.93, 1] }, { duration: 0.2 });
  e.target.textContent = I18N[lang].copiedBtn;
  setTimeout(() => { e.target.textContent = I18N[lang].copyBtn; }, 1600);
};

/* Interactive Landing Page Rig Preview (ola + motion + two.js) */
const PRESETS = {
  cyan: { mode: 'static', r: 0, g: 180, b: 255 },
  work: { mode: 'static', r: 255, g: 240, b: 210 },
  gaming: { mode: 'breathing', r: 0, g: 255, b: 136 },
  rainbow: { mode: 'rainbow', r: 0, g: 180, b: 255 },
  ambience: { mode: 'ambience', r: 56, g: 189, b: 248 },
  cinema: { mode: 'static', r: 140, g: 40, b: 255 },
  aiload: { mode: 'breathing', r: 255, g: 120, b: 0 },
  red: { mode: 'static', r: 255, g: 0, b: 0 },
  night: { mode: 'breathing', r: 255, g: 90, b: 20 },
  off: { mode: 'off', r: 22, g: 30, b: 48 },
};
let activePreset = 'cyan';
let siteBrightness = 1;
let siteSpeed = 1.0;
let haOpen = false;
let haUpdateFn = null;

function hslToRgb(h, s, l) {
  h = ((h % 360) + 360) % 360;
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
  const m = l - c / 2;
  let r1 = 0, g1 = 0, b1 = 0;
  if (h < 60) [r1, g1, b1] = [c, x, 0];
  else if (h < 120) [r1, g1, b1] = [x, c, 0];
  else if (h < 180) [r1, g1, b1] = [0, c, x];
  else if (h < 240) [r1, g1, b1] = [0, x, c];
  else if (h < 300) [r1, g1, b1] = [x, 0, c];
  else [r1, g1, b1] = [c, 0, x];
  return { r: (r1 + m) * 255, g: (g1 + m) * 255, b: (b1 + m) * 255 };
}

function rgbCss(c, a = 1) {
  return `rgba(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)}, ${a})`;
}

function initSiteRig() {
  const stage = document.getElementById('site-rig-stage');
  if (!stage || !window.Two) return;
  const W = 540;
  const H = 290;
  const two = new window.Two({ type: window.Two.Types.svg, width: W, height: H, autostart: true }).appendTo(stage);
  const svg = stage.querySelector('svg');
  if (svg) {
    svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
    svg.setAttribute('preserveAspectRatio', 'xMidYMid meet');
    svg.style.width = '100%';
    svg.style.height = '100%';
  }

  const smooth = typeof window.Ola === 'function'
    ? window.Ola({ r: 0, g: 180, b: 255, a: 1 }, 360)
    : { r: 0, g: 180, b: 255, a: 1, set(v) { Object.assign(this, v); } };

  const cx = W * 0.5;
  const glow = two.makeCircle(cx, 118, 175);
  glow.noStroke();
  glow.fill = 'rgba(0,180,255,0.12)';

  // PC Case
  const caseBox = two.makeRoundedRectangle(cx - 115, 132, 232, 186, 15);
  caseBox.fill = 'rgba(13, 20, 34, 0.94)';
  caseBox.stroke = 'rgba(148, 163, 184, 0.28)';
  caseBox.linewidth = 1.6;
  const mbStrip = two.makeRoundedRectangle(cx - 115, 132, 208, 162, 11);
  mbStrip.fill = 'rgba(17, 25, 42, 0.55)';
  mbStrip.stroke = '#00b4ff';
  mbStrip.linewidth = 2.6;

  const fans = [0, 1, 2].map((i) => {
    const f = two.makeCircle(cx - 172 + i * 57, 72, 17);
    f.fill = 'rgba(8, 14, 26, 0.92)';
    f.stroke = '#00b4ff';
    f.linewidth = 3.2;
    return f;
  });
  const aioOuter = two.makeCircle(cx - 146, 128, 27);
  aioOuter.fill = 'rgba(6, 11, 20, 0.96)';
  aioOuter.stroke = '#00b4ff';
  aioOuter.linewidth = 4.6;
  const aioCore = two.makeCircle(cx - 146, 128, 12);
  aioCore.noStroke();
  const rams = [0, 1].map((i) => {
    const bar = two.makeRoundedRectangle(cx - 90 + i * 16, 128, 9, 54, 4);
    bar.noStroke();
    return bar;
  });
  const gpuLed = two.makeRoundedRectangle(cx - 122, 182, 148, 8, 4);
  gpuLed.noStroke();

  // Keyboard & Mouse side by side on desk
  const kbBody = two.makeRoundedRectangle(cx + 122, 148, 198, 52, 10);
  kbBody.fill = 'rgba(13, 20, 34, 0.95)';
  kbBody.stroke = '#00b4ff';
  kbBody.linewidth = 1.6;
  const kbKeys = [];
  for (let r = 0; r < 3; r++) {
    for (let c = 0; c < 11; c++) {
      const k = two.makeRoundedRectangle(cx + 42 + c * 16, 136 + r * 12, 12, 7, 2);
      k.noStroke();
      kbKeys.push(k);
    }
  }
  const mouseBody = two.makeRoundedRectangle(cx + 122, 222, 34, 48, 15);
  mouseBody.fill = 'rgba(13, 20, 34, 0.95)';
  mouseBody.stroke = '#00b4ff';
  mouseBody.linewidth = 1.6;
  const mouseLogo = two.makeCircle(cx + 122, 229, 5);
  mouseLogo.noStroke();
  const mouseWheel = two.makeRoundedRectangle(cx + 122, 208, 4, 10, 2);
  mouseWheel.noStroke();

  const barFill = document.getElementById('site-smooth-bar');
  const t0 = performance.now();
  two.bind('update', () => {
    const t = ((performance.now() - t0) / 1000) * siteSpeed;
    const p = PRESETS[activePreset] || PRESETS.cyan;
    let target = { r: p.r, g: p.g, b: p.b, a: 1 };
    if (p.mode === 'off') {
      target = { r: 22, g: 30, b: 48, a: 0.25 };
    } else if (p.mode === 'rainbow') {
      const c = hslToRgb(t * 70, 0.95, 0.56);
      target = { r: c.r * siteBrightness, g: c.g * siteBrightness, b: c.b * siteBrightness, a: siteBrightness };
    } else if (p.mode === 'ambience') {
      const c = hslToRgb(195 + Math.sin(t * 0.9) * 55 + Math.cos(t * 0.4) * 35, 0.85, 0.54);
      target = { r: c.r * siteBrightness, g: c.g * siteBrightness, b: c.b * siteBrightness, a: siteBrightness };
    } else if (p.mode === 'breathing') {
      const pulse = 0.25 + 0.75 * ((Math.sin(t * Math.PI) + 1) * 0.5);
      target = { r: p.r * pulse * siteBrightness, g: p.g * pulse * siteBrightness, b: p.b * pulse * siteBrightness, a: Math.max(0.2, pulse * siteBrightness) };
    } else {
      target = { r: p.r * siteBrightness, g: p.g * siteBrightness, b: p.b * siteBrightness, a: siteBrightness };
    }
    smooth.set(target);

    glow.fill = rgbCss(smooth, 0.14 * smooth.a);
    mbStrip.stroke = rgbCss(smooth, 0.85);
    fans.forEach((f) => { f.stroke = rgbCss(smooth, 0.88); });
    aioOuter.stroke = rgbCss(smooth, 0.98);
    aioCore.fill = rgbCss(smooth, 0.36);
    rams.forEach((b) => { b.fill = rgbCss(smooth, 0.95); });
    gpuLed.fill = rgbCss(smooth, 0.95);
    kbBody.stroke = rgbCss(smooth, 0.82);
    kbKeys.forEach((k, i) => {
      if (p.mode === 'rainbow') {
        const c = hslToRgb((t * 70 + (i % 11) * 20) % 360, 0.95, 0.56);
        k.fill = rgbCss({ r: c.r * siteBrightness, g: c.g * siteBrightness, b: c.b * siteBrightness }, 0.92);
      } else {
        k.fill = rgbCss(smooth, 0.9);
      }
    });
    mouseBody.stroke = rgbCss(smooth, 0.88);
    mouseLogo.fill = rgbCss(smooth, 0.95);
    mouseWheel.fill = rgbCss(smooth, 0.95);
    if (barFill) {
      barFill.style.width = `${p.mode === 'off' ? 4 : Math.round(siteBrightness * 100)}%`;
      barFill.style.background = p.mode === 'rainbow'
        ? 'linear-gradient(90deg,#ff595e,#ffca3a,#8ac926,#1982c4,#a78bfa)'
        : rgbCss(smooth, 0.95);
    }
    if (haOpen && haUpdateFn) haUpdateFn(smooth, p, t);
  });
}

function initHaStage() {
  const stage = document.getElementById('site-ha-stage');
  if (!stage || !window.Two || haUpdateFn) return;
  const W = 540;
  const H = 290;
  const two = new window.Two({ type: window.Two.Types.svg, width: W, height: H, autostart: true }).appendTo(stage);
  const svg = stage.querySelector('svg');
  if (svg) {
    svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
    svg.setAttribute('preserveAspectRatio', 'xMidYMid meet');
    svg.style.width = '100%';
    svg.style.height = '100%';
  }

  // Ceiling Light (Tavan Isigi)
  const ceilGlow = two.makeCircle(W * 0.5, 34, 92);
  ceilGlow.noStroke();
  const ceilFixture = two.makeRoundedRectangle(W * 0.5, 28, 128, 16, 8);
  ceilFixture.fill = '#0f172a';
  ceilFixture.stroke = '#00b4ff';
  ceilFixture.linewidth = 2.6;

  // Philips Ambilight TV
  const tvGlow = two.makeRoundedRectangle(W * 0.44, 152, 266, 156, 18);
  tvGlow.noStroke();
  const tvFrame = two.makeRoundedRectangle(W * 0.44, 152, 240, 134, 10);
  tvFrame.fill = 'rgba(10, 16, 28, 0.96)';
  tvFrame.stroke = '#00b4ff';
  tvFrame.linewidth = 3.2;
  const tvScreen = two.makeRoundedRectangle(W * 0.44, 152, 224, 118, 6);
  tvScreen.fill = 'rgba(17, 29, 52, 0.9)';
  tvScreen.noStroke();
  const tvStand = two.makeRoundedRectangle(W * 0.44, 229, 76, 8, 4);
  tvStand.fill = 'rgba(148, 163, 184, 0.35)';
  tvStand.noStroke();

  // Govee Floor Uplighter
  const goveeGlow = two.makeRoundedRectangle(430, 152, 54, 186, 24);
  goveeGlow.noStroke();
  const goveeBar = two.makeRoundedRectangle(430, 152, 12, 168, 6);
  goveeBar.noStroke();
  const goveeBase = two.makeRoundedRectangle(430, 238, 44, 10, 5);
  goveeBase.fill = 'rgba(148, 163, 184, 0.35)';
  goveeBase.noStroke();

  // Labels
  const mkLabel = (txt, x, y) => {
    const lbl = two.makeText(txt, x, y);
    lbl.fill = '#94a3b8';
    lbl.size = 11;
    lbl.weight = 600;
    lbl.family = 'Inter, Segoe UI, sans-serif';
  };
  mkLabel('Ceiling Light', W * 0.5, 56);
  mkLabel('Philips Ambilight TV', W * 0.44, 254);
  mkLabel('Govee Uplighter', 430, 260);

  haUpdateFn = (smooth, p, t) => {
    const c = p.mode === 'rainbow'
      ? hslToRgb((t * 70 + 120) % 360, 0.95, 0.56)
      : smooth;
    const col = p.mode === 'rainbow'
      ? { r: c.r * siteBrightness, g: c.g * siteBrightness, b: c.b * siteBrightness }
      : smooth;
    const alpha = p.mode === 'off' ? 0.14 : smooth.a;
    ceilGlow.fill = rgbCss(smooth, 0.22 * alpha);
    ceilFixture.stroke = rgbCss(smooth, 0.92);
    tvGlow.fill = rgbCss(smooth, 0.26 * alpha);
    tvFrame.stroke = rgbCss(smooth, 0.95);
    tvScreen.fill = p.mode === 'off' ? 'rgba(10, 14, 24, 0.96)' : rgbCss(col, 0.22 * alpha);
    goveeGlow.fill = rgbCss(col, 0.28 * alpha);
    goveeBar.fill = rgbCss(col, 0.95);
  };
}

document.querySelectorAll('.demo-pill[data-preset]').forEach((btn) => {
  btn.onclick = () => {
    activePreset = btn.dataset.preset;
    document.querySelectorAll('.demo-pill[data-preset]').forEach((b) => b.classList.toggle('active', b === btn));
    motionAnim(btn, { scale: [1, 0.92, 1.05, 1] }, { duration: 0.28 });
  };
});

const haBtn = document.getElementById('btn-ha-toggle');
if (haBtn) {
  haBtn.onclick = () => {
    haOpen = !haOpen;
    haBtn.classList.toggle('active', haOpen);
    const panel = document.getElementById('demo-ha-panel');
    const panels = document.getElementById('demo-panels');
    if (panel) panel.hidden = !haOpen;
    if (panels) panels.classList.toggle('ha-open', haOpen);
    if (haOpen) initHaStage();
    motionAnim(haBtn, { scale: [1, 0.92, 1.05, 1] }, { duration: 0.25 });
  };
}

document.getElementById('site-bri').oninput = (e) => {
  const v = parseInt(e.target.value, 10) || 100;
  siteBrightness = v / 100;
  document.getElementById('site-bri-val').textContent = `${v}%`;
};

const speedSlider = document.getElementById('site-speed');
if (speedSlider) {
  speedSlider.oninput = (e) => {
    const v = parseInt(e.target.value, 10) || 10;
    siteSpeed = v / 10;
    document.getElementById('site-speed-val').textContent = `${siteSpeed.toFixed(1)}x`;
  };
}

const observer = new IntersectionObserver((entries) => {
  entries.forEach((entry) => {
    if (entry.isIntersecting) {
      entry.target.classList.add('visible');
      motionAnim(entry.target, { opacity: [0.2, 1], y: [18, 0] }, { duration: 0.45 });
    }
  });
}, { threshold: 0.12 });
document.querySelectorAll('.reveal').forEach((el) => observer.observe(el));

applyLang(lang);
initSiteRig();
