const $ = (id) => document.getElementById(id);

const I18N = {
  en: {
    subtitle: 'Unified Multi-Vendor Rust RGB Controller',
    perfPill: '~5 MB RAM · 0% Idle CPU',
    blackout: 'Blackout',
    powerOn: 'Power: ON',
    powerOff: 'Power: OFF',
    hdrPreview: 'Live Hardware Preview',
    previewActive: 'Live',
    previewOff: 'Blackout',
    rigHint: 'Hover or click a component to highlight it',
    hdrProfiles: 'Profiles',
    btnNewProfile: '+ New',
    btnExport: 'Export',
    btnImport: 'Import',
    btnSave: 'Save',
    btnCancel: 'Cancel',
    profNamePlaceholder: 'Scenario name',
    hdrMaster: 'Master Control (All Devices)',
    lblColor: 'Color',
    lblBrightness: 'Brightness',
    lblSpeed: 'Speed',
    lblEffect: 'Effect',
    applyAll: 'Apply to All',
    hdrAutomation: 'Smart Automation (Default: OFF)',
    autoCpuNote: '0 extra threads when off',
    autoActiveNote: 'Watcher active (low CPU)',
    lblAutoSwitch: 'Process Auto-Switch',
    descAutoSwitch: 'DCS.exe, FlightSimulator.exe, vlc.exe',
    lblHotkeys: 'Global Hotkeys',
    descHotkeys: 'Ctrl+Alt+Shift+0..4 (Power & Profiles)',
    lblLockBlackout: 'Lock / Sleep Auto-Blackout',
    descLockBlackout: 'Dim on Win+L / sleep, restore on wake',
    lblHwOffload: 'Hardware Offload (0% RF / CPU)',
    descHwOffload: 'Upload Breathing & Rainbow to Logitech 0x8071 chip',
    lblUiMode: 'Default Tray Interface',
    descUiMode: 'Left-clicking the Windows tray icon opens the selected UI (right-click offers both).',
    useWindowsUi: 'Use Windows UI',
    useWebUi: 'Use Web UI',
    hwOffloadBadge: 'HW Chip',
    on: 'ON',
    off: 'OFF',
    hdrDevices: 'Connected Hardware',
    lblRefresh: 'Force Refresh',
    filterAll: 'All',
    zones: 'zone(s)',
    devOn: 'On',
    devOff: 'Off',
    hdrHistory: 'Process History (Last 5)',
    historyEmpty: 'No activity yet.',
    conflictPrefix: 'Conflict:',
    conflictTooltip: 'Running vendor RGB software may compete with rgb4all for hardware control:',
    secLocal: 'Local Only',
    secLan: 'LAN (No Token)',
    secToken: 'Token Auth',
    eff_Static: 'Static',
    eff_Breathing: 'Breathing',
    eff_ColorPulse: 'Color Pulse',
    eff_Rainbow: 'Rainbow',
    eff_SpectrumCycle: 'Spectrum Cycle',
    eff_Wave: 'Wave',
    eff_Cyberpunk: 'Cyberpunk',
    eff_Aurora: 'Aurora',
    eff_Sunset: 'Sunset',
    eff_Candle: 'Candle / Fire',
    eff_Strobe: 'Strobe',
    eff_Police: 'Police Siren',
    eff_TempReactive: 'Temp Reactive (LHM)',
    eff_ScreenAmbience: 'Screen Ambience (DXGI)',
    eff_Off: 'Off',
    prof_Work: 'Work',
    prof_Gaming: 'Gaming',
    prof_Cinema: 'Cinema',
    'prof_AI Load': 'AI Load',
    prof_Night: 'Night',
    prof_Off: 'Off',
    'prof_Tam Kırmızı': 'Full Red',
    'prof_Tam Beyaz': 'Full White',
    prof_Rainbow: 'Rainbow',
    sigRoadmap: 'Open-source multi-vendor Rust RGB controller · v0.6.3 Unified Exe',
    updateAvailable: 'New update available',
    updateNow: 'Update Now',
    updating: 'Updating...',
    updateRestarting: 'Updated! Restarting daemon...',
    updateErr: 'Update failed:',
    tokTitle: 'API Token Required',
    tokDesc: 'Enter the configured rgb4all API token to unlock control.',
    tokUnlock: 'Unlock',
    importOk: 'Profiles imported',
    importErr: 'Invalid JSON profile file',
  },
  tr: {
    subtitle: 'Çok Markalı Yerel Rust RGB Kontrolcüsü',
    perfPill: '~5 MB RAM · %0 Boşta CPU',
    blackout: 'Karart',
    powerOn: 'Güç: Açık',
    powerOff: 'Güç: Kapalı',
    hdrPreview: 'Canlı Donanım Önizlemesi',
    previewActive: 'Canlı',
    previewOff: 'Karartıldı',
    rigHint: 'Vurgulamak için bir bileşenin üzerine gel veya tıkla',
    hdrProfiles: 'Profiller',
    btnNewProfile: '+ Yeni',
    btnExport: 'Dışa Aktar',
    btnImport: 'İçe Aktar',
    btnSave: 'Kaydet',
    btnCancel: 'İptal',
    profNamePlaceholder: 'Senaryo adı',
    hdrMaster: 'Genel Kontrol (Tüm Cihazlar)',
    lblColor: 'Renk',
    lblBrightness: 'Parlaklık',
    lblSpeed: 'Geçiş Hızı',
    lblEffect: 'Efekt',
    applyAll: 'Tümüne Uygula',
    hdrAutomation: 'Akıllı Otomasyon (Varsayılan: KAPALI)',
    autoCpuNote: 'Kapalıyken 0 ek thread',
    autoActiveNote: 'İzleyici aktif (düşük CPU)',
    lblAutoSwitch: 'Otomatik Süreç Geçişi',
    descAutoSwitch: 'DCS.exe, FlightSimulator.exe, vlc.exe',
    lblHotkeys: 'Global Kısayollar',
    descHotkeys: 'Ctrl+Alt+Shift+0..4 (Güç & Profiller)',
    lblLockBlackout: 'Kilit / Uyku Otomatik Karartma',
    descLockBlackout: 'Win+L / uykuda karart, uyanınca aç',
    lblHwOffload: 'Donanım İçi Efektler (%0 RF / CPU)',
    descHwOffload: 'Breathing & Rainbow efektlerini Logitech 0x8071 çipine yükle',
    lblUiMode: 'Varsayılan Görev Çubuğu Arayüzü',
    descUiMode: 'Sistem tepsisi simgesine sol tıklayınca seçili arayüz açılır (sağ tıkta her ikisi de bulunur).',
    useWindowsUi: 'Windows UI Kullan',
    useWebUi: 'Web UI Kullan',
    hwOffloadBadge: 'Donanım Çipi',
    on: 'AÇIK',
    off: 'KAPALI',
    hdrDevices: 'Bağlı Donanımlar',
    lblRefresh: 'Yeniden Tara',
    filterAll: 'Tümü',
    zones: 'bölge',
    devOn: 'Açık',
    devOff: 'Kapalı',
    hdrHistory: 'İşlem Geçmişi (Son 5)',
    historyEmpty: 'Henüz işlem kaydı yok.',
    conflictPrefix: 'Çakışma:',
    conflictTooltip: 'Çalışan üretici RGB yazılımları donanım kontrolünde rgb4all ile çakışabilir:',
    secLocal: 'Yalnızca Yerel',
    secLan: 'LAN (Token Yok)',
    secToken: 'Token Korumalı',
    eff_Static: 'Sabit (Static)',
    eff_Breathing: 'Nefes (Breathing)',
    eff_ColorPulse: 'Çift Renk Nabız',
    eff_Rainbow: 'Gökkuşağı (Rainbow)',
    eff_SpectrumCycle: 'Spektrum Döngü',
    eff_Wave: 'Dalga (Wave)',
    eff_Cyberpunk: 'Cyberpunk',
    eff_Aurora: 'Kuzey Işıkları (Aurora)',
    eff_Sunset: 'Gün Batımı (Sunset)',
    eff_Candle: 'Mum / Ateş',
    eff_Strobe: 'Flaş (Strobe)',
    eff_Police: 'Polis Sireni',
    eff_TempReactive: 'Sıcaklık Reaktif (LHM)',
    eff_ScreenAmbience: 'Ekran Ambiyansı (DXGI)',
    eff_Off: 'Kapalı (Off)',
    prof_Work: 'Çalışma (Work)',
    prof_Gaming: 'Oyun (Gaming)',
    prof_Cinema: 'Sinema (Cinema)',
    'prof_AI Load': 'AI Yükü (AI Load)',
    prof_Night: 'Gece (Night)',
    prof_Off: 'Kapalı (Off)',
    'prof_Tam Kırmızı': 'Tam Kırmızı',
    'prof_Tam Beyaz': 'Tam Beyaz',
    prof_Rainbow: 'Gökkuşağı (Rainbow)',
    sigRoadmap: 'Açık kaynak çok markalı Rust RGB kontrolcüsü · v0.6.3 Tek Exe',
    updateAvailable: 'Yeni güncelleme mevcut',
    updateNow: 'Şimdi Güncelle',
    updating: 'Güncelleniyor...',
    updateRestarting: 'Güncellendi! Servis yeniden başlatılıyor...',
    updateErr: 'Güncelleme başarısız:',
    tokTitle: 'API Token Gerekli',
    tokDesc: 'Kontrol panelini açmak için yapılandırılmış rgb4all API token değerini girin.',
    tokUnlock: 'Kilidi Aç',
    importOk: 'Profiller içe aktarıldı',
    importErr: 'Geçersiz JSON profil dosyası',
  },
};

const CURRENT_VERSION = 'v0.6.3';
const BUILTIN_PROFILES = new Set([
  'Work', 'Gaming', 'Cinema', 'AI Load', 'Night', 'Tam Kırmızı', 'Tam Beyaz', 'Cyan', 'Cyberpunk', 'Off',
  'Full Green', 'Full Blue', 'Purple', 'Orange', 'Yellow', 'Magenta', 'Turquoise', 'Emerald',
  'Gold', 'Crimson', 'Sakura Pink', 'Warm White', 'Aurora', 'Sunset', 'Fire', 'Spectrum', 'Police', 'Rainbow',
]);

const urlLang = new URLSearchParams(location.search).get('lang');
let currentLang = (urlLang && I18N[urlLang] ? urlLang : null)
  || localStorage.getItem('rgb4all_lang')
  || ((navigator.language || '').toLowerCase().startsWith('tr') ? 'tr' : 'en');
if (!I18N[currentLang]) currentLang = 'en';

let stateCache = null;
let latestUpdateTag = null;
let activeBrandFilter = 'ALL';
let highlightedKind = null;
let langSyncedFromServer = false;
let initialColorSynced = false;

const KIND_LABELS = {
  en: { device: 'DEVICE', profile: 'PROFILE', effect: 'EFFECT', power: 'POWER', refresh: 'REFRESH', automation: 'AUTO', system: 'SYSTEM' },
  tr: { device: 'CİHAZ', profile: 'PROFİL', effect: 'EFEKT', power: 'GÜÇ', refresh: 'YENİLE', automation: 'OTOM.', system: 'SİSTEM' },
};

const MotionAPI = window.Motion || null;
function motionAnim(el, keyframes, opts) {
  if (!el || !MotionAPI?.animate) return;
  try {
    MotionAPI.animate(el, keyframes, opts || { duration: 0.25, easing: [0.22, 1, 0.36, 1] });
  } catch {
    // Graceful no-op
  }
}

function t(key) {
  return I18N[currentLang]?.[key] ?? I18N.en[key] ?? key;
}

function escapeHtml(s) {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function safeHex(s, fallback = '#00B4FF') {
  const v = String(s ?? '').trim();
  return /^#[0-9a-fA-F]{6}$/.test(v) ? v.toUpperCase() : fallback;
}

function setLang(lang, persistRemote = false) {
  if (!I18N[lang]) return;
  currentLang = lang;
  localStorage.setItem('rgb4all_lang', lang);
  document.documentElement.lang = lang;
  $('lang-en').classList.toggle('active', lang === 'en');
  $('lang-tr').classList.toggle('active', lang === 'tr');

  $('subtitle').textContent = t('subtitle');
  $('perf-pill').textContent = t('perfPill');
  const bo = $('btn-blackout');
  if (bo) bo.textContent = t('blackout');
  $('hdr-preview').textContent = t('hdrPreview');
  $('rig-hint').textContent = t('rigHint');
  $('hdr-profiles').textContent = t('hdrProfiles');
  $('btn-new-profile').textContent = t('btnNewProfile');
  $('btn-export-profiles').textContent = t('btnExport');
  $('btn-import-profiles').textContent = t('btnImport');
  $('btn-save-profile').textContent = t('btnSave');
  $('btn-cancel-profile').textContent = t('btnCancel');
  $('prof-name-in').placeholder = t('profNamePlaceholder');
  $('hdr-master').textContent = t('hdrMaster');
  $('lbl-color').textContent = t('lblColor');
  $('lbl-brightness').textContent = t('lblBrightness');
  if ($('lbl-speed')) $('lbl-speed').textContent = t('lblSpeed');
  $('lbl-effect').textContent = t('lblEffect');
  $('btn-apply-all').textContent = t('applyAll');
  $('hdr-automation').textContent = t('hdrAutomation');
  $('lbl-auto-switch').textContent = t('lblAutoSwitch');
  $('desc-auto-switch').textContent = t('descAutoSwitch');
  $('lbl-hotkeys').textContent = t('lblHotkeys');
  $('desc-hotkeys').textContent = t('descHotkeys');
  $('lbl-lock-blackout').textContent = t('lblLockBlackout');
  $('desc-lock-blackout').textContent = t('descLockBlackout');
  $('lbl-hw-offload').textContent = t('lblHwOffload');
  $('desc-hw-offload').textContent = t('descHwOffload');
  $('lbl-ui-mode').textContent = t('lblUiMode');
  $('desc-ui-mode').textContent = t('descUiMode');
  $('btn-ui-windows').textContent = t('useWindowsUi');
  $('btn-ui-web').textContent = t('useWebUi');
  $('hdr-devices').textContent = t('hdrDevices');
  $('lbl-refresh').textContent = t('lblRefresh');
  $('hdr-history').textContent = t('hdrHistory');
  $('sig-roadmap').textContent = t('sigRoadmap');
  $('tok-title').textContent = t('tokTitle');
  $('tok-desc').textContent = t('tokDesc');
  $('tok-submit').textContent = t('tokUnlock');

  if (latestUpdateTag) {
    $('update-pill').textContent = `${t('updateAvailable')} (${latestUpdateTag})`;
  }
  const updBtn = $('btn-update-now');
  if (updBtn && !updBtn.disabled) {
    updBtn.textContent = t('updateNow');
  }

  document.querySelectorAll('#global-effect option[data-i18n], #prof-eff-in option[data-i18n]').forEach((opt) => {
    opt.textContent = t(opt.getAttribute('data-i18n'));
  });

  if (stateCache) render(stateCache);
  if (persistRemote) {
    api('/api/automation', 'POST', { language: lang }).catch(() => {});
  }
}

function hexToRgb(hex) {
  const h = String(hex || '#00B4FF').replace('#', '');
  return {
    r: parseInt(h.slice(0, 2), 16) || 0,
    g: parseInt(h.slice(2, 4), 16) || 0,
    b: parseInt(h.slice(4, 6), 16) || 0,
  };
}

function rgbToHex(c) {
  const h = (n) => Math.max(0, Math.min(255, Math.round(n || 0))).toString(16).padStart(2, '0');
  return `#${h(c.r)}${h(c.g)}${h(c.b)}`.toUpperCase();
}

function rgbCss(c, alpha = 1) {
  return `rgba(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)}, ${alpha})`;
}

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

function buildEffect(type, color, speed = 1.0) {
  const s = Math.max(0.1, Math.min(5.0, Number(speed) || 1.0));
  switch (type) {
    case 'Off': return { type: 'Off' };
    case 'Breathing': return { type: 'Breathing', color, speed: s };
    case 'ColorPulse': return { type: 'ColorPulse', color, secondary: { r: 157, g: 0, b: 255 }, speed: s };
    case 'Rainbow': return { type: 'Rainbow', speed: s };
    case 'SpectrumCycle': return { type: 'SpectrumCycle', speed: s };
    case 'Wave': return { type: 'Wave', colors: [color, { r: 160, g: 40, b: 255 }, { r: 0, g: 255, b: 180 }], speed: 0.8 * s };
    case 'Cyberpunk': return { type: 'Cyberpunk', speed: s };
    case 'Aurora': return { type: 'Aurora', speed: 0.8 * s };
    case 'Sunset': return { type: 'Sunset', speed: 0.8 * s };
    case 'Candle': return { type: 'Candle', color, speed: s };
    case 'Strobe': return { type: 'Strobe', color, speed: s };
    case 'Police': return { type: 'Police', speed: s };
    case 'TempReactive': return {
      type: 'TempReactive',
      source: 'GPU',
      low_c: 40,
      high_c: 80,
      cold_color: { r: 0, g: 200, b: 255 },
      hot_color: { r: 255, g: 40, b: 20 },
    };
    case 'ScreenAmbience': return { type: 'ScreenAmbience', speed: s };
    default: return { type: 'Static', color };
  }
}

function getApiToken() {
  return localStorage.getItem('rgb4all_api_token') || '';
}

async function api(path, method = 'GET', body = null) {
  const headers = { 'Content-Type': 'application/json' };
  const tok = getApiToken();
  if (tok) headers['Authorization'] = `Bearer ${tok}`;
  const opts = { method, headers };
  if (body !== null) opts.body = JSON.stringify(body);
  const res = await fetch(path, opts);
  if (res.status === 401) {
    $('token-overlay').hidden = false;
    throw new Error('Unauthorized');
  }
  $('token-overlay').hidden = true;
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();
}

function normVer(v) {
  return String(v || '').trim().replace(/^v/i, '');
}

function isNewerVersion(remote, local) {
  const r = normVer(remote).split('-')[0].split('.').map((n) => parseInt(n, 10) || 0);
  const l = normVer(local).split('-')[0].split('.').map((n) => parseInt(n, 10) || 0);
  const len = Math.max(r.length, l.length);
  for (let i = 0; i < len; i++) {
    if ((r[i] || 0) > (l[i] || 0)) return true;
    if ((r[i] || 0) < (l[i] || 0)) return false;
  }
  return false;
}

async function checkForUpdates() {
  try {
    const res = await fetch('https://api.github.com/repos/Ohannesburger/rgb4all/releases/latest', {
      headers: { Accept: 'application/vnd.github+json' },
    });
    if (!res.ok) return;
    const rel = await res.json();
    if (!rel?.tag_name) return;
    const localVer = stateCache?.version || CURRENT_VERSION;
    if (isNewerVersion(rel.tag_name, localVer)) {
      latestUpdateTag = rel.tag_name;
      const pill = $('update-pill');
      pill.textContent = `${t('updateAvailable')} (${rel.tag_name})`;
      pill.href = rel.html_url || 'https://github.com/Ohannesburger/rgb4all/releases/latest';
      pill.hidden = false;
      const updBtn = $('btn-update-now');
      if (updBtn) {
        updBtn.textContent = t('updateNow');
        updBtn.hidden = false;
      }
    } else {
      latestUpdateTag = null;
      $('update-pill').hidden = true;
      const updBtn = $('btn-update-now');
      if (updBtn) updBtn.hidden = true;
    }
  } catch {
    // Offline or rate-limited: remain silent
  }
}

/* ============================================================================
   Live Interactive Rig Preview powered by ola (60 FPS smooth lerp) + two.js
   ============================================================================ */
const makeOlaColor = (r = 0, g = 180, b = 255, a = 1) => {
  if (typeof window.Ola === 'function') {
    return window.Ola({ r, g, b, a }, 360);
  }
  return { r, g, b, a, set(v) { Object.assign(this, v); } };
};

const smoothMaster = makeOlaColor(0, 180, 255, 1);
const smoothZones = {
  Motherboard: makeOlaColor(0, 180, 255, 1),
  Cooler: makeOlaColor(0, 180, 255, 1),
  Memory: makeOlaColor(0, 180, 255, 1),
  Gpu: makeOlaColor(0, 180, 255, 1),
  Headset: makeOlaColor(0, 180, 255, 1),
  Keyboard: makeOlaColor(0, 180, 255, 1),
  Mouse: makeOlaColor(0, 180, 255, 1),
};

let twoInstance = null;
let rigShapes = null;
let rigStartTs = performance.now();

function computeTargetForDevice(d, masterOn, tSec, lhm) {
  if (!masterOn || !d || !d.state?.enabled || d.state?.effect?.type === 'Off') {
    return { r: 22, g: 30, b: 48, a: 0.25 };
  }
  const bri = Math.max(0, Math.min(100, d.state.brightness ?? 100)) / 100;
  const eff = d.state.effect || { type: 'Static', color: d.current_color || { r: 0, g: 180, b: 255 } };
  let base = d.current_color || eff.color || { r: 0, g: 180, b: 255 };
  if (eff.type === 'Rainbow') {
    base = hslToRgb(tSec * (eff.speed || 1) * 65, 0.96, 0.56);
  } else if (eff.type === 'Breathing') {
    const p = 0.2 + 0.8 * ((Math.sin(tSec * (eff.speed || 1) * Math.PI) + 1) * 0.5);
    base = { r: eff.color.r * p, g: eff.color.g * p, b: eff.color.b * p };
  } else if (eff.type === 'Wave' && Array.isArray(eff.colors) && eff.colors.length) {
    const pos = (tSec * (eff.speed || 0.8)) % eff.colors.length;
    const i = Math.floor(pos);
    const f = pos - i;
    const c1 = eff.colors[i % eff.colors.length];
    const c2 = eff.colors[(i + 1) % eff.colors.length];
    base = { r: c1.r + (c2.r - c1.r) * f, g: c1.g + (c2.g - c1.g) * f, b: c1.b + (c2.b - c1.b) * f };
  } else if (eff.type === 'TempReactive') {
    const temp = lhm?.gpu_temp_c ?? lhm?.cpu_temp_c ?? 52;
    const ratio = Math.max(0, Math.min(1, (temp - (eff.low_c ?? 40)) / Math.max(1, (eff.high_c ?? 80) - (eff.low_c ?? 40))));
    const c1 = eff.cold_color || { r: 0, g: 200, b: 255 };
    const c2 = eff.hot_color || { r: 255, g: 40, b: 20 };
    base = { r: c1.r + (c2.r - c1.r) * ratio, g: c1.g + (c2.g - c1.g) * ratio, b: c1.b + (c2.b - c1.b) * ratio };
  } else if (eff.type === 'ScreenAmbience') {
    base = d.current_color || { r: 0, g: 160, b: 255 };
  } else if (eff.type === 'Static' && eff.color) {
    base = eff.color;
  }
  return { r: base.r * bri, g: base.g * bri, b: base.b * bri, a: Math.max(0.18, bri) };
}

function initRigPreview() {
  const stage = $('rig-stage');
  if (!stage || !window.Two) return;
  const W = Math.max(320, stage.clientWidth || 440);
  const H = 290;
  twoInstance = new window.Two({ type: window.Two.Types.canvas, width: W, height: H, autostart: true }).appendTo(stage);
  const canvas = stage.querySelector('canvas');
  if (canvas) {
    canvas.style.width = `${W}px`;
    canvas.style.height = `${H}px`;
  }

  // Subtle floor grid glow
  const chassisGlow = twoInstance.makeCircle(W * 0.5, 118, 128);
  chassisGlow.noStroke();
  chassisGlow.fill = 'rgba(0,180,255,0.08)';

  // PC Case Chassis
  const caseBody = twoInstance.makeRoundedRectangle(W * 0.5, 112, 236, 178, 14);
  caseBody.fill = 'rgba(13, 20, 34, 0.94)';
  caseBody.stroke = 'rgba(148, 163, 184, 0.28)';
  caseBody.linewidth = 1.6;

  // Motherboard perimeter ARGB strip
  const mbStrip = twoInstance.makeRoundedRectangle(W * 0.5, 112, 212, 154, 10);
  mbStrip.fill = 'rgba(17, 25, 42, 0.55)';
  mbStrip.stroke = '#00b4ff';
  mbStrip.linewidth = 2.5;

  // Top AIO fan accents
  const fans = [];
  for (let i = 0; i < 3; i++) {
    const f = twoInstance.makeCircle(W * 0.5 - 58 + i * 58, 52, 17);
    f.fill = 'rgba(8, 14, 26, 0.9)';
    f.stroke = '#00b4ff';
    f.linewidth = 3.2;
    fans.push(f);
  }

  // NZXT Kraken AIO Pump Ring
  const aioOuter = twoInstance.makeCircle(W * 0.5 - 32, 104, 26);
  aioOuter.fill = 'rgba(6, 11, 20, 0.96)';
  aioOuter.stroke = '#00b4ff';
  aioOuter.linewidth = 4.5;
  const aioCore = twoInstance.makeCircle(W * 0.5 - 32, 104, 12);
  aioCore.fill = 'rgba(0, 180, 255, 0.35)';
  aioCore.noStroke();

  // Corsair DDR5 Sticks (2 vertical bars)
  const ramBars = [];
  for (let i = 0; i < 2; i++) {
    const bar = twoInstance.makeRoundedRectangle(W * 0.5 + 22 + i * 16, 104, 9, 52, 4);
    bar.fill = '#00b4ff';
    bar.noStroke();
    ramBars.push(bar);
  }

  // Front Case Strip (Motherboard ARGB)
  const frontStrip = twoInstance.makeRoundedRectangle(W * 0.5 + 94, 112, 6, 134, 3);
  frontStrip.fill = '#00b4ff';
  frontStrip.noStroke();

  // GPU Shroud Bar
  const gpuBox = twoInstance.makeRoundedRectangle(W * 0.5 - 6, 158, 170, 28, 7);
  gpuBox.fill = 'rgba(18, 25, 42, 0.96)';
  gpuBox.stroke = 'rgba(148, 163, 184, 0.25)';
  gpuBox.linewidth = 1.2;
  const gpuLed = twoInstance.makeRoundedRectangle(W * 0.5 - 6, 158, 146, 7, 3.5);
  gpuLed.fill = '#00b4ff';
  gpuLed.noStroke();

  // Headset (RGB headband + left/right earcups)
  const hsBand = twoInstance.makeRoundedRectangle(W * 0.5 - 114, 224, 34, 18, 9);
  hsBand.fill = 'rgba(0,0,0,0)';
  hsBand.stroke = '#00b4ff';
  hsBand.linewidth = 2.6;
  const hsCupL = twoInstance.makeRoundedRectangle(W * 0.5 - 131, 240, 10, 20, 4);
  hsCupL.fill = '#00b4ff';
  hsCupL.noStroke();
  const hsCupR = twoInstance.makeRoundedRectangle(W * 0.5 - 97, 240, 10, 20, 4);
  hsCupR.fill = '#00b4ff';
  hsCupR.noStroke();

  // Keyboard (G915 TKL)
  const kbBody = twoInstance.makeRoundedRectangle(W * 0.5 + 4, 238, 162, 42, 9);
  kbBody.fill = 'rgba(13, 20, 34, 0.95)';
  kbBody.stroke = '#00b4ff';
  kbBody.linewidth = 1.6;
  const kbKeys = [];
  for (let r = 0; r < 3; r++) {
    for (let c = 0; c < 10; c++) {
      const k = twoInstance.makeRoundedRectangle(W * 0.5 - 63.5 + c * 15, 228 + r * 10, 11, 6, 2);
      k.fill = '#00b4ff';
      k.noStroke();
      kbKeys.push(k);
    }
  }

  // Mouse (G903)
  const mouseBody = twoInstance.makeRoundedRectangle(W * 0.5 + 114, 238, 30, 44, 13);
  mouseBody.fill = 'rgba(13, 20, 34, 0.95)';
  mouseBody.stroke = '#00b4ff';
  mouseBody.linewidth = 1.6;
  const mouseLogo = twoInstance.makeCircle(W * 0.5 + 114, 244, 5);
  mouseLogo.fill = '#00b4ff';
  mouseLogo.noStroke();
  const mouseWheel = twoInstance.makeRoundedRectangle(W * 0.5 + 114, 226, 4, 9, 2);
  mouseWheel.fill = '#00b4ff';
  mouseWheel.noStroke();

  // Small crisp labels
  const makeLabel = (txt, x, y) => {
    const label = twoInstance.makeText(txt, x, y);
    label.fill = 'rgba(148, 163, 184, 0.72)';
    label.size = 9;
    label.family = 'monospace';
    return label;
  };
  makeLabel('AIO', W * 0.5 - 32, 104);
  makeLabel('RAM', W * 0.5 + 30, 139);
  makeLabel('GPU', W * 0.5 - 6, 179);
  makeLabel('HEADSET', W * 0.5 - 114, 270);
  makeLabel('KB', W * 0.5 + 4, 270);
  makeLabel('MOUSE', W * 0.5 + 114, 270);

  rigShapes = {
    chassisGlow, mbStrip, fans, aioOuter, aioCore, ramBars, frontStrip,
    gpuLed, hsBand, hsCupL, hsCupR, kbBody, kbKeys, mouseBody, mouseLogo, mouseWheel,
  };

  // Interactive hover/click hit-zones (exact logical coords matching rendered SVG shapes)
  const hitZones = [
    { kind: 'Cooler', x: W * 0.5 - 32, y: 104, w: 62, h: 62 },
    { kind: 'Memory', x: W * 0.5 + 30, y: 108, w: 48, h: 72 },
    { kind: 'Gpu', x: W * 0.5 - 6, y: 162, w: 178, h: 42 },
    { kind: 'Headset', x: W * 0.5 - 114, y: 242, w: 54, h: 64 },
    { kind: 'Keyboard', x: W * 0.5 + 4, y: 244, w: 168, h: 64 },
    { kind: 'Mouse', x: W * 0.5 + 114, y: 244, w: 44, h: 64 },
    { kind: 'Motherboard', x: W * 0.5, y: 112, w: 236, h: 178 },
  ];

  const getHit = (evt) => {
    const svg = stage.querySelector('svg');
    let x;
    let y;
    if (svg && typeof svg.createSVGPoint === 'function' && svg.getScreenCTM()) {
      const pt = svg.createSVGPoint();
      pt.x = evt.clientX;
      pt.y = evt.clientY;
      const loc = pt.matrixTransform(svg.getScreenCTM().inverse());
      x = loc.x;
      y = loc.y;
    } else {
      const rect = stage.getBoundingClientRect();
      x = ((evt.clientX - rect.left) / (rect.width || 1)) * W;
      y = ((evt.clientY - rect.top) / (rect.height || 1)) * H;
    }
    return hitZones.find((z) => Math.abs(x - z.x) <= z.w / 2 && Math.abs(y - z.y) <= z.h / 2) || null;
  };

  stage.addEventListener('mousemove', (evt) => {
    const hit = getHit(evt);
    stage.style.cursor = hit ? 'pointer' : 'default';
    highlightedKind = hit ? hit.kind : null;
    if (hit) {
      $('rig-hint').textContent = `${hit.kind} — ${t('rigHint')}`;
    } else {
      $('rig-hint').textContent = t('rigHint');
    }
  });
  stage.addEventListener('mouseleave', () => {
    highlightedKind = null;
    $('rig-hint').textContent = t('rigHint');
  });
  stage.addEventListener('click', (evt) => {
    const hit = getHit(evt);
    if (!hit) return;
    document.querySelectorAll('.dev-card').forEach((card) => {
      const match = card.dataset.kind === hit.kind;
      card.classList.toggle('highlighted', match);
      if (match) {
        card.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
        motionAnim(card, { scale: [1, 1.025, 1] }, { duration: 0.35 });
      }
    });
  });

  twoInstance.bind('update', () => {
    const tSec = (performance.now() - rigStartTs) / 1000;
    const masterOn = stateCache ? !!stateCache.master_power : true;
    const devs = stateCache?.devices || [];
    const lhm = stateCache?.lhm || {};
    const byKind = {};
    devs.forEach((d) => {
      if (!byKind[d.info.kind]) byKind[d.info.kind] = d;
    });

    const fallback = devs[0] || {
      state: { enabled: masterOn, brightness: 100, effect: { type: 'Static', color: hexToRgb($('global-color').value) } },
      current_color: hexToRgb($('global-color').value),
    };

    Object.keys(smoothZones).forEach((k) => {
      const target = computeTargetForDevice(byKind[k] || fallback, masterOn, tSec, lhm);
      smoothZones[k].set(target);
    });

    const mb = smoothZones.Motherboard;
    const aio = smoothZones.Cooler;
    const ram = smoothZones.Memory;
    const gpu = smoothZones.Gpu;
    const hs = smoothZones.Headset;
    const kb = smoothZones.Keyboard;
    const ms = smoothZones.Mouse;

    smoothMaster.set(computeTargetForDevice(fallback, masterOn, tSec, lhm));

    // Smooth master bar powered by ola
    const fill = $('smooth-bar-fill');
    if (fill) {
      fill.style.background = `linear-gradient(90deg, ${rgbCss(mb, 0.95)}, ${rgbCss(aio, 0.95)}, ${rgbCss(gpu, 0.95)})`;
    }

    rigShapes.chassisGlow.fill = rgbCss(mb, 0.14);
    rigShapes.mbStrip.stroke = rgbCss(mb, highlightedKind === 'Motherboard' ? 1 : 0.78);
    rigShapes.frontStrip.fill = rgbCss(mb, 0.92);
    rigShapes.fans.forEach((f, idx) => {
      f.stroke = rgbCss(idx === 1 ? aio : mb, 0.85);
    });
    rigShapes.aioOuter.stroke = rgbCss(aio, 0.98);
    rigShapes.aioCore.fill = rgbCss(aio, 0.36);
    rigShapes.ramBars.forEach((b) => { b.fill = rgbCss(ram, 0.95); });
    rigShapes.gpuLed.fill = rgbCss(gpu, 0.95);
    rigShapes.hsBand.stroke = rgbCss(hs, 0.9);
    rigShapes.hsCupL.fill = rgbCss(hs, 0.95);
    rigShapes.hsCupR.fill = rgbCss(hs, 0.95);
    rigShapes.kbBody.stroke = rgbCss(kb, 0.8);
    rigShapes.kbKeys.forEach((k, idx) => {
      const waveShift = (idx % 11) * 0.04;
      const isRainbow = (byKind.Keyboard || fallback)?.state?.effect?.type === 'Rainbow' && masterOn;
      if (isRainbow) {
        const c = hslToRgb((tSec * 70 + waveShift * 500) % 360, 0.95, 0.56);
        k.fill = rgbCss(c, 0.92);
      } else {
        k.fill = rgbCss(kb, 0.88);
      }
    });
    rigShapes.mouseBody.stroke = rgbCss(ms, 0.85);
    rigShapes.mouseLogo.fill = rgbCss(ms, 0.95);
    rigShapes.mouseWheel.fill = rgbCss(ms, 0.95);
  });
}

function render(data) {
  stateCache = data;

  // Sync saved backend language preference once (only if URL did not override)
  if (!urlLang && !langSyncedFromServer && data.language && I18N[data.language] && !localStorage.getItem('rgb4all_lang')) {
    langSyncedFromServer = true;
    setLang(data.language, false);
    return;
  }
  langSyncedFromServer = true;

  $('ver-badge').textContent = data.version || CURRENT_VERSION;
  $('footer-ver').textContent = data.version || CURRENT_VERSION;

  const powerBtn = $('btn-power');
  powerBtn.textContent = data.master_power ? t('powerOn') : t('powerOff');
  powerBtn.className = data.master_power ? 'btn btn-primary' : 'btn';

  $('preview-status').textContent = data.master_power ? t('previewActive') : t('previewOff');

  const gpu = data.lhm?.gpu_temp_c != null ? `${data.lhm.gpu_temp_c.toFixed(0)}°C` : '--°C';
  const cpu = data.lhm?.cpu_temp_c != null ? `${data.lhm.cpu_temp_c.toFixed(0)}°C` : '--°C';
  $('temp-pill').textContent = `GPU ${gpu} · CPU ${cpu}`;

  // Conflict warning badge
  const conflictPill = $('conflict-pill');
  const conflicts = data.conflicts || [];
  if (conflicts.length > 0) {
    conflictPill.hidden = false;
    conflictPill.textContent = `⚠ ${t('conflictPrefix')} ${conflicts.join(', ')}`;
    conflictPill.title = `${t('conflictTooltip')} ${conflicts.join(', ')}`;
  } else {
    conflictPill.hidden = true;
  }

  // LAN / Auth status pill
  const secPill = $('sec-pill');
  if (data.auth_required) secPill.textContent = t('secToken');
  else if (data.lan_enabled) secPill.textContent = t('secLan');
  else secPill.textContent = t('secLocal');

  // Automation checkboxes (strictly reflect server state; default false)
  const autoSw = !!data.process_auto_switch_enabled;
  const hotkeys = !!data.global_hotkeys_enabled;
  const lockBl = !!data.lock_screen_blackout_enabled;
  const hwOffload = data.hardware_offload !== false;

  $('chk-auto-switch').checked = autoSw;
  $('chk-hotkeys').checked = hotkeys;
  $('chk-lock-blackout').checked = lockBl;
  $('chk-hw-offload').checked = hwOffload;
  $('chip-auto-switch').textContent = autoSw ? t('on') : t('off');
  $('chip-auto-switch').classList.toggle('on', autoSw);
  $('chip-hotkeys').textContent = hotkeys ? t('on') : t('off');
  $('chip-hotkeys').classList.toggle('on', hotkeys);
  $('chip-lock-blackout').textContent = lockBl ? t('on') : t('off');
  $('chip-lock-blackout').classList.toggle('on', lockBl);
  $('chip-hw-offload').textContent = hwOffload ? t('on') : t('off');
  $('chip-hw-offload').classList.toggle('on', hwOffload);
  $('auto-cpu-note').textContent = (autoSw || hotkeys || lockBl) ? t('autoActiveNote') : t('autoCpuNote');

  const preferredUi = data.preferred_ui === 'web' ? 'web' : 'windows';
  $('btn-ui-windows')?.classList.toggle('active', preferredUi === 'windows');
  $('btn-ui-web')?.classList.toggle('active', preferredUi === 'web');

  // Profiles (max 10 in top quick bar; remaining in Master Control pull-down)
  const allProfs = data.profiles || [];
  const pGrid = $('profiles-grid');
  pGrid.replaceChildren();
  allProfs.slice(0, 10).forEach((p) => {
    const chip = document.createElement('div');
    const isActive = data.active_profile === p.name;
    chip.className = 'profile-chip' + (isActive ? ' active' : '');

    const btn = document.createElement('button');
    btn.className = 'profile-btn';
    btn.textContent = I18N[currentLang][`prof_${p.name}`] || p.name;
    btn.onclick = () => {
      motionAnim(chip, { scale: [1, 0.94, 1.03, 1] }, { duration: 0.28 });
      api(`/api/profiles/${encodeURIComponent(p.name)}/apply`, 'POST').then(render).catch(() => {});
    };
    chip.appendChild(btn);

    if (!BUILTIN_PROFILES.has(p.name)) {
      const del = document.createElement('button');
      del.className = 'profile-del';
      del.title = `Delete ${p.name}`;
      del.textContent = '×';
      del.onclick = (e) => {
        e.stopPropagation();
        api(`/api/profiles/${encodeURIComponent(p.name)}`, 'DELETE').then(render).catch(() => {});
      };
      chip.appendChild(del);
    }

    pGrid.appendChild(chip);
  });

  const presetSel = $('master-preset-select');
  if (presetSel) {
    const overflow = allProfs.slice(10);
    presetSel.replaceChildren();
    const defOpt = document.createElement('option');
    defOpt.value = '';
    defOpt.textContent = currentLang === 'tr' ? 'Hazır profil seç...' : 'Select preset...';
    presetSel.appendChild(defOpt);
    overflow.forEach((p) => {
      const opt = document.createElement('option');
      opt.value = p.name;
      opt.textContent = I18N[currentLang][`prof_${p.name}`] || p.name;
      if (data.active_profile === p.name) opt.selected = true;
      presetSel.appendChild(opt);
    });
  }

  // Brand Filters
  const devs = data.devices || [];
  if (!initialColorSynced && devs.length > 0 && devs[0].current_color) {
    const syncHex = rgbToHex(devs[0].current_color);
    if (syncHex !== '#000000') {
      $('global-color').value = syncHex.toLowerCase();
      $('global-hex').textContent = syncHex;
    }
    initialColorSynced = true;
  }
  $('dev-count').textContent = devs.length;
  const brands = ['ALL', ...Array.from(new Set(devs.map((d) => d.info.brand)))];
  if (!brands.includes(activeBrandFilter)) activeBrandFilter = 'ALL';

  const fBar = $('brand-filters');
  fBar.replaceChildren();
  brands.forEach((b) => {
    const pill = document.createElement('button');
    pill.className = 'filter-pill' + (activeBrandFilter === b ? ' active' : '');
    const count = b === 'ALL' ? devs.length : devs.filter((d) => d.info.brand === b).length;
    pill.textContent = `${b === 'ALL' ? t('filterAll') : b} (${count})`;
    pill.onclick = () => {
      activeBrandFilter = b;
      render(stateCache);
    };
    fBar.appendChild(pill);
  });

  // Connected Hardware Cards
  const filteredDevs = activeBrandFilter === 'ALL'
    ? devs
    : devs.filter((d) => d.info.brand === activeBrandFilter);
  const dGrid = $('devices-grid');
  dGrid.replaceChildren();
  filteredDevs.forEach((d, idx) => {
    const card = document.createElement('div');
    card.className = 'dev-card';
    card.dataset.kind = d.info.kind;
    if (highlightedKind && highlightedKind === d.info.kind) card.classList.add('highlighted');

    const rawColor = d.current_color || d.state?.effect?.color || { r: 0, g: 180, b: 255 };
    const curHex = rgbToHex(rawColor);
    const pickerHex = curHex === '#000000' ? '#00B4FF' : curHex;
    const effType = d.state?.effect?.type || 'Static';
    const bri = d.state?.brightness ?? 100;
    const zoneCount = (d.info.zones || []).length || 1;
    const safeCurHex = safeHex(curHex, '#000000');
    const safePickerHex = safeHex(pickerHex, '#00B4FF');
    const safeAccentBg = d.state.enabled && data.master_power && effType !== 'Off'
      ? (effType === 'Rainbow' ? 'linear-gradient(90deg,#ff595e,#ffca3a,#8ac926,#1982c4,#6a4c93)' : safeCurHex)
      : 'rgba(148,163,184,0.22)';

    const accentBar = document.createElement('div');
    accentBar.className = 'dev-accent-bar';
    accentBar.style.background = safeAccentBg;

    const head = document.createElement('div');
    head.className = 'dev-head';
    const headLeft = document.createElement('div');
    const devTitle = document.createElement('div');
    devTitle.className = 'dev-title';
    const swatch = document.createElement('span');
    swatch.className = 'swatch';
    swatch.style.background = safeCurHex;
    swatch.style.boxShadow = `0 0 9px ${safeCurHex}99`;
    const titleText = document.createElement('span');
    titleText.textContent = d.info.name || '';
    devTitle.append(swatch, titleText);
    const devNote = document.createElement('div');
    devNote.className = 'dev-note';
    devNote.textContent = d.info.note || '';
    headLeft.append(devTitle, devNote);

    const badges = document.createElement('div');
    badges.className = 'dev-badges';
    if (d.offloaded) {
      const offloadBadge = document.createElement('span');
      offloadBadge.className = 'badge badge-offload';
      offloadBadge.textContent = t('hwOffloadBadge');
      badges.appendChild(offloadBadge);
    }
    const zoneBadge = document.createElement('span');
    zoneBadge.className = 'badge badge-zone';
    zoneBadge.textContent = `${zoneCount} ${t('zones')}`;
    const brandBadge = document.createElement('span');
    brandBadge.className = 'badge';
    brandBadge.textContent = d.info.brand || '';
    badges.append(zoneBadge, brandBadge);
    head.append(headLeft, badges);

    const controls = document.createElement('div');
    controls.className = 'dev-controls';
    const colorInput = document.createElement('input');
    colorInput.type = 'color';
    colorInput.className = 'dev-color';
    colorInput.value = safePickerHex;

    const effSelect = document.createElement('select');
    effSelect.className = 'dev-eff';
    [
      'Static', 'Breathing', 'ColorPulse', 'Rainbow', 'SpectrumCycle',
      'Wave', 'Cyberpunk', 'Aurora', 'Sunset', 'Candle', 'Strobe',
      'Police', 'TempReactive', 'ScreenAmbience', 'Off',
    ].forEach((eff) => {
      const opt = document.createElement('option');
      opt.value = eff;
      opt.textContent = t(`eff_${eff}`);
      if (effType === eff) opt.selected = true;
      effSelect.appendChild(opt);
    });

    const toggleBtn = document.createElement('button');
    toggleBtn.className = 'btn btn-sm dev-toggle';
    toggleBtn.textContent = d.state.enabled ? t('devOn') : t('devOff');
    controls.append(colorInput, effSelect, toggleBtn);

    const briRow = document.createElement('div');
    briRow.className = 'dev-bri-row';
    const briTitle = document.createElement('span');
    briTitle.textContent = t('lblBrightness');
    const briSlider = document.createElement('input');
    briSlider.type = 'range';
    briSlider.className = 'dev-bri';
    briSlider.min = '0';
    briSlider.max = '100';
    briSlider.value = String(bri);
    const briLabel = document.createElement('strong');
    briLabel.className = 'dev-bri-val';
    briLabel.textContent = `${bri}%`;
    briRow.append(briTitle, briSlider, briLabel);

    card.append(accentBar, head, controls, briRow);

    const pushDevice = () => {
      const color = hexToRgb(colorInput.value);
      const next = {
        enabled: d.state.enabled,
        brightness: parseInt(briSlider.value, 10) || 0,
        effect: buildEffect(effSelect.value, color),
      };
      api(`/api/devices/${encodeURIComponent(d.info.id)}/state`, 'POST', next).then(render).catch(() => {});
    };

    colorInput.onchange = pushDevice;
    effSelect.onchange = pushDevice;
    briSlider.oninput = () => { briLabel.textContent = `${briSlider.value}%`; };
    briSlider.onchange = pushDevice;
    toggleBtn.onclick = () => {
      api(`/api/devices/${encodeURIComponent(d.info.id)}/state`, 'POST', {
        ...d.state,
        enabled: !d.state.enabled,
      }).then(render).catch(() => {});
    };

    dGrid.appendChild(card);
    motionAnim(card, { opacity: [0.82, 1], y: [8, 0] }, { duration: 0.24, delay: Math.min(idx * 0.03, 0.18) });
  });

  // Compact Process History (last 5 entries)
  const hist = (data.history || []).slice(0, 5);
  $('history-count').textContent = `${hist.length}/5`;
  const hList = $('history-list');
  hList.replaceChildren();
  if (!hist.length) {
    const li = document.createElement('li');
    li.className = 'history-empty';
    li.textContent = t('historyEmpty');
    hList.appendChild(li);
  } else {
    hist.forEach((h) => {
      const li = document.createElement('li');
      li.className = 'history-item';
      const dt = new Date(h.ts);
      const timeStr = isNaN(dt.getTime()) ? h.ts : dt.toLocaleTimeString(currentLang === 'tr' ? 'tr-TR' : 'en-GB', { hour12: false });
      const dateStr = isNaN(dt.getTime()) ? h.ts : dt.toLocaleString(currentLang === 'tr' ? 'tr-TR' : 'en-GB');
      const msg = currentLang === 'tr' ? (h.message_tr || h.message_en) : (h.message_en || h.message_tr);
      const kindKey = String(h.kind || 'info').toLowerCase();
      const kindLabel = KIND_LABELS[currentLang]?.[kindKey] || kindKey.toUpperCase();
      const tsSpan = document.createElement('span');
      tsSpan.className = 'hist-ts';
      tsSpan.title = dateStr;
      tsSpan.textContent = timeStr;
      const kindSpan = document.createElement('span');
      kindSpan.className = `hist-kind ${kindKey.replace(/[^a-z0-9_-]/g, '')}`;
      kindSpan.textContent = kindLabel;
      const msgSpan = document.createElement('span');
      msgSpan.className = 'hist-msg';
      msgSpan.textContent = msg;
      li.append(tsSpan, kindSpan, msgSpan);
      hList.appendChild(li);
    });
  }
}

async function refresh() {
  try {
    const data = await api('/api/status');
    render(data);
  } catch (e) {
    console.warn('refresh:', e.message || e);
  }
}

function connectWs() {
  const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
  const tok = getApiToken();
  const qs = tok ? `?token=${encodeURIComponent(tok)}` : '';
  const ws = new WebSocket(`${proto}//${location.host}/ws${qs}`);
  ws.onopen = () => $('ws-dot').classList.add('ok');
  ws.onclose = () => {
    $('ws-dot').classList.remove('ok');
    setTimeout(connectWs, 2500);
  };
  ws.onmessage = () => refresh();
}

/* Event Bindings */
$('lang-en').onclick = () => setLang('en', true);
$('lang-tr').onclick = () => setLang('tr', true);

$('global-color').oninput = (e) => {
  $('global-hex').textContent = e.target.value.toUpperCase();
  smoothMaster.set(hexToRgb(e.target.value));
};
$('global-brightness').oninput = (e) => {
  $('brightness-val').textContent = `${e.target.value}%`;
  const fill = $('smooth-bar-fill');
  if (fill) fill.style.width = `${e.target.value}%`;
};
if ($('global-speed')) {
  $('global-speed').oninput = (e) => {
    $('speed-val').textContent = `${parseFloat(e.target.value).toFixed(2)}x`;
  };
}
$('master-preset-select')?.addEventListener('change', (e) => {
  const name = e.target.value;
  if (!name) return;
  api(`/api/profiles/${encodeURIComponent(name)}/apply`, 'POST').then(render).catch(() => {});
});
$('btn-apply-all').onclick = (e) => {
  motionAnim(e.currentTarget, { scale: [1, 0.94, 1] }, { duration: 0.22 });
  const color = hexToRgb($('global-color').value);
  const brightness = parseInt($('global-brightness').value, 10);
  const speed = parseFloat($('global-speed')?.value || '1.0');
  const effType = $('global-effect').value;
  api('/api/all/effect', 'POST', {
    effect: buildEffect(effType, color, speed),
    brightness,
  }).then(render).catch(() => {});
};
const _btnBo = $('btn-blackout');
if (_btnBo) _btnBo.onclick = (e) => {
  motionAnim(e.currentTarget, { scale: [1, 0.94, 1] }, { duration: 0.2 });
  api('/api/power', 'POST', { on: false }).then(render).catch(() => {});
};
$('btn-power').onclick = (e) => {
  motionAnim(e.currentTarget, { scale: [1, 0.94, 1] }, { duration: 0.2 });
  const next = !(stateCache?.master_power ?? true);
  api('/api/power', 'POST', { on: next }).then(render).catch(() => {});
};

// Automation Checkboxes (persisted in state.json via POST /api/automation)
$('chk-auto-switch').onchange = (e) => {
  api('/api/automation', 'POST', { process_auto_switch_enabled: e.target.checked }).then(render).catch(() => {});
};
$('chk-hotkeys').onchange = (e) => {
  api('/api/automation', 'POST', { global_hotkeys_enabled: e.target.checked }).then(render).catch(() => {});
};
$('chk-lock-blackout').onchange = (e) => {
  api('/api/automation', 'POST', { lock_screen_blackout_enabled: e.target.checked }).then(render).catch(() => {});
};
$('chk-hw-offload').onchange = (e) => {
  api('/api/automation', 'POST', { hardware_offload: e.target.checked }).then(render).catch(() => {});
};
$('btn-ui-windows').onclick = () => {
  api('/api/automation', 'POST', { preferred_ui: 'windows' }).then(render).catch(() => {});
};
$('btn-ui-web').onclick = () => {
  api('/api/automation', 'POST', { preferred_ui: 'web' }).then(render).catch(() => {});
};

// Force Device Refresh
$('btn-refresh-devices').onclick = async () => {
  const btn = $('btn-refresh-devices');
  btn.classList.add('refreshing');
  btn.disabled = true;
  try {
    const data = await api('/api/devices/refresh', 'POST');
    render(data);
  } finally {
    btn.classList.remove('refreshing');
    btn.disabled = false;
  }
};

// Profile Create / Export / Import
$('btn-new-profile').onclick = () => {
  const f = $('profile-form');
  f.hidden = !f.hidden;
  if (!f.hidden) {
    motionAnim(f, { opacity: [0, 1], y: [-6, 0] }, { duration: 0.2 });
    $('prof-name-in').focus();
  }
};
$('btn-cancel-profile').onclick = () => { $('profile-form').hidden = true; };
$('profile-form').onsubmit = async (e) => {
  e.preventDefault();
  const name = $('prof-name-in').value.trim();
  if (!name) return;
  const color = hexToRgb($('prof-color-in').value);
  const brightness = Math.max(0, Math.min(100, parseInt($('prof-bri-in').value, 10) || 0));
  const effType = $('prof-eff-in').value;
  await api('/api/profiles', 'POST', {
    name,
    brightness,
    effect: buildEffect(effType, color),
    overrides: {},
  });
  $('prof-name-in').value = '';
  $('profile-form').hidden = true;
  refresh();
};
$('btn-export-profiles').onclick = () => {
  const tok = getApiToken();
  const qs = tok ? `?token=${encodeURIComponent(tok)}` : '';
  window.location.href = `/api/profiles/export${qs}`;
};
$('btn-import-profiles').onclick = () => $('import-file').click();
$('import-file').onchange = async (e) => {
  const file = e.target.files?.[0];
  if (!file) return;
  try {
    const parsed = JSON.parse(await file.text());
    const data = await api('/api/profiles/import', 'POST', parsed);
    render(data);
  } catch {
    alert(t('importErr'));
  } finally {
    e.target.value = '';
  }
};

// Optional API Token Unlock
$('token-form').onsubmit = (e) => {
  e.preventDefault();
  localStorage.setItem('rgb4all_api_token', $('tok-input').value.trim());
  $('token-overlay').hidden = true;
  refresh().then(connectWs);
};

// One-click Auto Updater
const btnUpdateNow = $('btn-update-now');
if (btnUpdateNow) {
  btnUpdateNow.onclick = async () => {
    btnUpdateNow.disabled = true;
    btnUpdateNow.textContent = t('updating');
    try {
      const res = await api('/api/update/apply', 'POST');
      btnUpdateNow.textContent = t('updateRestarting');
      if (res?.updated_to) {
        $('update-pill').textContent = `${res.updated_to}`;
      }
      setTimeout(() => location.reload(), 3500);
    } catch (e) {
      alert(`${t('updateErr')} ${e.message || e}`);
      btnUpdateNow.disabled = false;
      btnUpdateNow.textContent = t('updateNow');
    }
  };
}

// Entrance animations via motion
if (MotionAPI?.animate) {
  document.querySelectorAll('.panel, .topbar, .signature').forEach((el, idx) => {
    motionAnim(el, { opacity: [0.85, 1], y: [10, 0] }, { duration: 0.34, delay: Math.min(idx * 0.04, 0.24) });
  });
}

setLang(currentLang, false);
initRigPreview();
refresh().then(checkForUpdates);
connectWs();

// v0.7.0 Plugin Views (Battery Dashboard & Fan Control)
function syncPluginBadges(st) {
  const p = st?.plugins;
  if (!p) return;
  if ($('tab-bat-badge')) $('tab-bat-badge').hidden = !!p.battery_installed;
  if ($('tab-fan-badge')) $('tab-fan-badge').hidden = !!p.fan_installed;
}

async function renderWebBattery() {
  const snap = await api('/api/plugins/battery');
  const inst = !!snap?.config?.installed;
  $('btn-web-bat-install').hidden = inst;
  $('btn-web-bat-refresh').hidden = !inst;
  $('btn-web-bat-uninstall').hidden = !inst;
  const host = $('web-battery-content');
  host.replaceChildren();
  if (!inst) {
    const p = document.createElement('p');
    p.textContent = 'Battery Dashboard is not installed (0% overhead). Click Install Plugin to enable wireless battery tracking.';
    host.appendChild(p);
    return;
  }
  for (const d of snap.devices || []) {
    const card = document.createElement('div');
    card.className = 'plugin-card';
    const title = document.createElement('strong');
    title.textContent = d.name;
    const val = document.createElement('div');
    val.textContent = `${d.percent ?? '--'}% · ${d.state}${d.voltage_mv ? ` (${d.voltage_mv} mV)` : ''}`;
    card.append(title, val);
    host.appendChild(card);
  }
}

async function renderWebFan() {
  const snap = await api('/api/plugins/fan');
  const inst = !!snap?.config?.installed;
  $('btn-web-fan-install').hidden = inst;
  $('btn-web-fan-toggle').hidden = !inst;
  $('btn-web-fan-reset').hidden = !inst;
  $('btn-web-fan-uninstall').hidden = !inst;
  if ($('web-fan-presets')) $('web-fan-presets').hidden = !inst;
  document.querySelectorAll('[data-fan-preset]').forEach((b) => {
    b.classList.toggle('btn-primary', b.dataset.fanPreset === snap?.config?.active_preset);
    b.classList.toggle('btn-ghost', b.dataset.fanPreset !== snap?.config?.active_preset);
  });
  const host = $('web-fan-content');
  host.replaceChildren();
  if (!inst) {
    const p = document.createElement('p');
    p.textContent = 'Fan Control is not installed (0% overhead). Click Install Plugin to enable Read-Only thermal monitoring & curves.';
    host.appendChild(p);
    return;
  }
  $('btn-web-fan-toggle').textContent = snap.config.active_control ? 'Switch to Read-Only' : 'Enable Active Control';
  for (const c of snap.control_cards || []) {
    const card = document.createElement('div');
    card.className = 'plugin-card';
    const title = document.createElement('strong');
    title.textContent = `${c.nickname} (${c.backend})`;
    const val = document.createElement('div');
    const pct = Math.round(c.measured_pct ?? c.target_pct ?? 0);
    val.textContent = `${pct}%${c.rpm != null ? ` · ${Math.round(c.rpm)} RPM` : ''}`;
    card.append(title, val);
    host.appendChild(card);
  }
}

function switchWebTab(tab) {
  $('rgb-hero-grid').hidden = tab !== 'rgb';
  $('battery-plugin-panel').hidden = tab !== 'battery';
  $('fan-plugin-panel').hidden = tab !== 'fan';
  if (tab === 'battery') renderWebBattery().catch(() => {});
  if (tab === 'fan') renderWebFan().catch(() => {});
}

$('nav-tab-rgb')?.addEventListener('click', () => switchWebTab('rgb'));
$('nav-tab-battery')?.addEventListener('click', () => switchWebTab('battery'));
$('nav-tab-fan')?.addEventListener('click', () => switchWebTab('fan'));
$('btn-web-bat-install')?.addEventListener('click', () => api('/api/plugins/battery/install', 'POST').then(() => { renderWebBattery(); refresh(); }));
$('btn-web-bat-refresh')?.addEventListener('click', () => api('/api/plugins/battery/refresh', 'POST').then(renderWebBattery));
$('btn-web-bat-uninstall')?.addEventListener('click', () => api('/api/plugins/battery/uninstall', 'POST').then(() => { renderWebBattery(); refresh(); }));
$('btn-web-fan-install')?.addEventListener('click', () => api('/api/plugins/fan/install', 'POST').then(() => { renderWebFan(); refresh(); }));
$('btn-web-fan-toggle')?.addEventListener('click', async () => {
  const s = await api('/api/plugins/fan');
  await api('/api/plugins/fan/config', 'POST', { active_control: !s?.config?.active_control });
  renderWebFan();
});
$('btn-web-fan-reset')?.addEventListener('click', () => api('/api/plugins/fan/reset-auto', 'POST').then(renderWebFan));
$('btn-web-fan-uninstall')?.addEventListener('click', () => api('/api/plugins/fan/uninstall', 'POST').then(() => { renderWebFan(); refresh(); }));
document.querySelectorAll('[data-fan-preset]').forEach((b) => {
  b.addEventListener('click', () => {
    api('/api/plugins/fan/preset', 'POST', { preset: b.dataset.fanPreset }).then(renderWebFan);
  });
});
const _origRender = typeof render === 'function' ? render : null;
if (_origRender) {
  window.addEventListener('load', () => {
    setInterval(() => { if (stateCache) syncPluginBadges(stateCache); }, 1500);
  });
}
