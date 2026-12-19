const $ = (id) => document.getElementById(id);

const I18N = {
  en: {
    subtitle: 'Unified Multi-Vendor Rust RGB Controller',
    perfPill: '~5 MB RAM · 0% Idle CPU',
    blackout: 'Blackout',
    powerOn: 'Power: ON',
    powerOff: 'Power: OFF',
    hdrProfiles: 'Profiles',
    hdrMaster: 'Master Control (All Devices)',
    lblColor: 'Color',
    lblBrightness: 'Brightness',
    lblEffect: 'Effect',
    applyAll: 'Apply to All',
    hdrDevices: 'Connected Hardware',
    devOn: 'On',
    devOff: 'Off',
    eff_Static: 'Static',
    eff_Breathing: 'Breathing',
    eff_Rainbow: 'Rainbow',
    eff_Wave: 'Wave',
    eff_TempReactive: 'Temp Reactive (LHM)',
    eff_Off: 'Off',
    prof_Work: 'Work',
    prof_Gaming: 'Gaming',
    prof_Cinema: 'Cinema',
    'prof_AI Load': 'AI Load',
    prof_Night: 'Night',
    prof_Off: 'Off',
    sigRoadmap: 'Open-source multi-vendor Rust RGB controller · v0.2 roadmap: expanded brand support & redesigned Web UI',
    updateAvailable: 'New update available',
  },
  tr: {
    subtitle: 'Çok Markalı Yerel Rust RGB Kontrolcüsü',
    perfPill: '~5 MB RAM · %0 Boşta CPU',
    blackout: 'Karart',
    powerOn: 'Güç: Açık',
    powerOff: 'Güç: Kapalı',
    hdrProfiles: 'Profiller',
    hdrMaster: 'Genel Kontrol (Tüm Cihazlar)',
    lblColor: 'Renk',
    lblBrightness: 'Parlaklık',
    lblEffect: 'Efekt',
    applyAll: 'Tümüne Uygula',
    hdrDevices: 'Bağlı Donanımlar',
    devOn: 'Açık',
    devOff: 'Kapalı',
    eff_Static: 'Sabit (Static)',
    eff_Breathing: 'Nefes (Breathing)',
    eff_Rainbow: 'Gökkuşağı (Rainbow)',
    eff_Wave: 'Dalga (Wave)',
    eff_TempReactive: 'Sıcaklık Reaktif (LHM)',
    eff_Off: 'Kapalı (Off)',
    prof_Work: 'Çalışma (Work)',
    prof_Gaming: 'Oyun (Gaming)',
    prof_Cinema: 'Sinema (Cinema)',
    'prof_AI Load': 'AI Yükü (AI Load)',
    prof_Night: 'Gece (Night)',
    prof_Off: 'Kapalı (Off)',
    sigRoadmap: 'Açık kaynak çok markalı Rust RGB kontrolcüsü · v0.2 yol haritası: daha fazla marka desteği ve yeni Web UI',
    updateAvailable: 'Yeni güncelleme mevcut',
  },
};

const urlLang = new URLSearchParams(location.search).get('lang');
let currentLang = (urlLang && I18N[urlLang] ? urlLang : null)
  || localStorage.getItem('rgb4all_lang')
  || ((navigator.language || '').toLowerCase().startsWith('tr') ? 'tr' : 'en');
if (!I18N[currentLang]) currentLang = 'en';

function t(key) {
  return I18N[currentLang]?.[key] ?? I18N.en[key] ?? key;
}

function setLang(lang) {
  if (!I18N[lang]) return;
  currentLang = lang;
  localStorage.setItem('rgb4all_lang', lang);
  document.documentElement.lang = lang;
  $('lang-en').classList.toggle('active', lang === 'en');
  $('lang-tr').classList.toggle('active', lang === 'tr');

  $('subtitle').textContent = t('subtitle');
  $('perf-pill').textContent = t('perfPill');
  $('btn-blackout').textContent = t('blackout');
  $('hdr-profiles').textContent = t('hdrProfiles');
  $('hdr-master').textContent = t('hdrMaster');
  $('lbl-color').textContent = t('lblColor');
  $('lbl-brightness').textContent = t('lblBrightness');
  $('lbl-effect').textContent = t('lblEffect');
  $('btn-apply-all').textContent = t('applyAll');
  $('hdr-devices').textContent = t('hdrDevices');
  $('sig-roadmap').textContent = t('sigRoadmap');
  if (latestUpdateTag) {
    $('update-pill').textContent = `${t('updateAvailable')} (${latestUpdateTag})`;
  }

  document.querySelectorAll('#global-effect option[data-i18n]').forEach((opt) => {
    opt.textContent = t(opt.getAttribute('data-i18n'));
  });

  if (stateCache) render(stateCache);
}

function hexToRgb(hex) {
  const h = hex.replace('#', '');
  return {
    r: parseInt(h.slice(0, 2), 16) || 0,
    g: parseInt(h.slice(2, 4), 16) || 0,
    b: parseInt(h.slice(4, 6), 16) || 0,
  };
}

function rgbToHex(c) {
  const h = (n) => Math.max(0, Math.min(255, n)).toString(16).padStart(2, '0');
  return `#${h(c.r)}${h(c.g)}${h(c.b)}`.toUpperCase();
}

function buildEffect(type, color) {
  switch (type) {
    case 'Off': return { type: 'Off' };
    case 'Breathing': return { type: 'Breathing', color, speed: 1.0 };
    case 'Rainbow': return { type: 'Rainbow', speed: 1.0 };
    case 'Wave': return { type: 'Wave', colors: [color, { r: 160, g: 40, b: 255 }, { r: 0, g: 255, b: 180 }], speed: 0.8 };
    case 'TempReactive': return {
      type: 'TempReactive',
      source: 'GPU',
      low_c: 40,
      high_c: 80,
      cold_color: { r: 0, g: 200, b: 255 },
      hot_color: { r: 255, g: 40, b: 20 },
    };
    default: return { type: 'Static', color };
  }
}

async function api(path, method = 'GET', body = null) {
  const opts = { method, headers: { 'Content-Type': 'application/json' } };
  if (body) opts.body = JSON.stringify(body);
  const res = await fetch(path, opts);
  return res.json();
}

let stateCache = null;
let latestUpdateTag = null;
const CURRENT_VERSION = 'v0.1.2';

function normVer(v) {
  return String(v || '').trim().replace(/^v/i, '');
}

function isNewerVersion(remote, local) {
  const r = normVer(remote).split('-')[0].split('.').map((n) => parseInt(n, 10) || 0);
  const l = normVer(local).split('-')[0].split('.').map((n) => parseInt(n, 10) || 0);
  const len = Math.max(r.length, l.length);
  for (let i = 0; i < len; i++) {
    const rv = r[i] || 0;
    const lv = l[i] || 0;
    if (rv > lv) return true;
    if (rv < lv) return false;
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
    } else {
      latestUpdateTag = null;
      $('update-pill').hidden = true;
    }
  } catch {
    // Passive check: stay silent when offline or rate-limited
  }
}

function render(data) {
  stateCache = data;
  const powerBtn = $('btn-power');
  powerBtn.textContent = data.master_power ? t('powerOn') : t('powerOff');
  powerBtn.className = data.master_power ? 'btn btn-primary' : 'btn';

  const gpu = data.lhm?.gpu_temp_c != null ? `${data.lhm.gpu_temp_c.toFixed(0)}°C` : '--°C';
  const cpu = data.lhm?.cpu_temp_c != null ? `${data.lhm.cpu_temp_c.toFixed(0)}°C` : '--°C';
  $('temp-pill').textContent = `GPU ${gpu} · CPU ${cpu}`;

  const pGrid = $('profiles-grid');
  pGrid.innerHTML = '';
  (data.profiles || []).forEach((p) => {
    const btn = document.createElement('button');
    btn.className = 'profile-btn' + (data.active_profile === p.name ? ' active' : '');
    btn.textContent = t(`prof_${p.name}`) || p.name;
    btn.onclick = () => api(`/api/profiles/${encodeURIComponent(p.name)}/apply`, 'POST').then(refresh);
    pGrid.appendChild(btn);
  });

  const devs = data.devices || [];
  $('dev-count').textContent = devs.length;
  const dGrid = $('devices-grid');
  dGrid.innerHTML = '';
  devs.forEach((d) => {
    const card = document.createElement('div');
    card.className = 'dev-card';
    const rawColor = d.current_color || d.state?.effect?.color || { r: 0, g: 180, b: 255 };
    const curHex = rgbToHex(rawColor);
    const pickerHex = curHex === '#000000' ? '#00B4FF' : curHex;
    const effType = d.state?.effect?.type || 'Static';
    const accentBg = d.state.enabled && data.master_power && effType !== 'Off'
      ? (effType === 'Rainbow' ? 'linear-gradient(90deg,#ff595e,#ffca3a,#8ac926,#1982c4,#6a4c93)' : curHex)
      : '#263147';

    card.innerHTML = `
      <div class="dev-accent-bar" style="background:${accentBg}"></div>
      <div class="dev-head">
        <div>
          <div class="dev-title">
            <span class="swatch" style="background:${curHex};box-shadow:0 0 8px ${curHex}88"></span>
            <span>${d.info.name}</span>
          </div>
          <div class="dev-note">${d.info.note || ''}</div>
        </div>
        <span class="badge">${d.info.brand}</span>
      </div>
      <div class="dev-controls">
        <input type="color" class="dev-color" value="${pickerHex}" />
        <select class="dev-eff">
          <option value="Static" ${effType === 'Static' ? 'selected' : ''}>${t('eff_Static')}</option>
          <option value="Breathing" ${effType === 'Breathing' ? 'selected' : ''}>${t('eff_Breathing')}</option>
          <option value="Rainbow" ${effType === 'Rainbow' ? 'selected' : ''}>${t('eff_Rainbow')}</option>
          <option value="Wave" ${effType === 'Wave' ? 'selected' : ''}>${t('eff_Wave')}</option>
          <option value="TempReactive" ${effType === 'TempReactive' ? 'selected' : ''}>${t('eff_TempReactive')}</option>
          <option value="Off" ${effType === 'Off' ? 'selected' : ''}>${t('eff_Off')}</option>
        </select>
        <button class="btn dev-toggle">${d.state.enabled ? t('devOn') : t('devOff')}</button>
      </div>
    `;

    const colorInput = card.querySelector('.dev-color');
    const effSelect = card.querySelector('.dev-eff');
    const toggleBtn = card.querySelector('.dev-toggle');

    const pushDevice = () => {
      const color = hexToRgb(colorInput.value);
      const next = {
        enabled: d.state.enabled,
        brightness: d.state.brightness ?? 100,
        effect: buildEffect(effSelect.value, color),
      };
      api(`/api/devices/${encodeURIComponent(d.info.id)}/state`, 'POST', next).then(refresh);
    };

    colorInput.onchange = pushDevice;
    effSelect.onchange = pushDevice;
    toggleBtn.onclick = () => {
      const next = {
        ...d.state,
        enabled: !d.state.enabled,
      };
      api(`/api/devices/${encodeURIComponent(d.info.id)}/state`, 'POST', next).then(refresh);
    };

    dGrid.appendChild(card);
  });
}

async function refresh() {
  try {
    const data = await api('/api/status');
    render(data);
  } catch (e) {
    console.error(e);
  }
}

function connectWs() {
  const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
  const ws = new WebSocket(`${proto}//${location.host}/ws`);
  ws.onopen = () => $('ws-dot').classList.add('ok');
  ws.onclose = () => {
    $('ws-dot').classList.remove('ok');
    setTimeout(connectWs, 2500);
  };
  ws.onmessage = () => refresh();
}

$('lang-en').onclick = () => setLang('en');
$('lang-tr').onclick = () => setLang('tr');

$('global-color').oninput = (e) => {
  $('global-hex').textContent = e.target.value.toUpperCase();
};
$('global-brightness').oninput = (e) => {
  $('brightness-val').textContent = `${e.target.value}%`;
};
$('btn-apply-all').onclick = () => {
  const color = hexToRgb($('global-color').value);
  const brightness = parseInt($('global-brightness').value, 10);
  const effType = $('global-effect').value;
  api('/api/all/effect', 'POST', {
    effect: buildEffect(effType, color),
    brightness,
  }).then(refresh);
};
$('btn-blackout').onclick = () => api('/api/power', 'POST', { on: false }).then(refresh);
$('btn-power').onclick = () => {
  const next = !(stateCache?.master_power ?? true);
  api('/api/power', 'POST', { on: next }).then(refresh);
};

setLang(currentLang);
refresh().then(checkForUpdates);
connectWs();
