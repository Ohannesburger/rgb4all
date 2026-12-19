const I18N = {
  tr: {
    navVision: 'Vizyon',
    navBench: 'Benchmark',
    navHw: 'Markalar & Plan',
    navArch: 'Mimari',
    navCrowd: 'Katkıda Bulun',
    heroBadge: 'Açık Kaynak · GPL-2.0-or-later · Windows 10 & 11',
    heroTitle: 'Tüm RGB donanımlar için<br><span class="gradient-text">tek, ~3 MB saf Rust servisi.</span>',
    heroSub: 'Farklı markaların GB\'larca RAM yiyen yazılımlarını bırakın. USB HID, Logitech HID++ 2.0, NVIDIA NVAPI I2C ve imzalı PawnIO SMBus ile doğrudan donanım kontrolü — sıfır Electron, sıfır WebView2, sıfır telemetri.',
    ctaDownload: 'Son Sürümü İndir (v0.1.5)',
    ctaGithub: 'GitHub\'da İncele',
    statRam: 'Boşta RAM',
    statCpu: 'Boşta CPU',
    statSize: 'Tek Taşınabilir .exe',
    statLeak: 'Handle / Bellek Sızıntısı',
    shotCaption: 'Görev çubuğundan tek tıkla açılan çift dilli (TR / EN) kontrol paneli — sekme kapandığında UI RAM yükü 0 MB\'dır.',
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
    bIdle: 'rgb4all v0.1.5 (Boşta / Statik)',
    benchNote: '* Üretici yazılımı değeri 4 marka uygulamasının toplamıdır; 5. ve 6. RGB yazılımı yüklendiğinde RAM ve arka plan servis yükü daha da artacaktır.',
    hwEyebrow: 'Donanım & Yol Haritası',
    hwTitle: 'Desteklenen Markalar ve Gelecek Planı',
    tagActive: 'Aktif',
    tagProto: 'Protokol Hazır',
    bLogi: 'Dinamik HID++ 2.0 keşfi, 0x0005 cihaz adı okuma, G915 TKL & G903 doğrulandı.',
    bNzxt: 'Direct2024Plus (Kraken Elite/Plus) + Hue2 aile handler\'ları.',
    bColorful: '2F4C:* anakart ARGB keepalive + Subsys 0x7377 NVAPI I2C GPU.',
    bCorsair: 'Intel SMBus (PawnIO) Vengeance RGB DDR4/DDR5 adres tarama.',
    bAmd: 'AM4/AM5 PIIX4 SMBus (PawnIO) DDR4/DDR5 adres tarama & CRC-8.',
    bMsi: 'Mystic Light VID 1462 USB HID 64/185-byte protokolü.',
    bRazer: 'Chroma VID 1532 90-byte HID raporu & XOR checksum.',
    bSteel: 'VID 1038 Apex / Rival / Aerox / Arctis USB HID kontrolü.',
    rm013: '4 markada universal keşif & anonim <code>diag --export</code>',
    rm014: '<strong>AMD</strong> (SmbusPIIX4) &amp; <strong>MSI Mystic Light</strong> desteği',
    rm015: '<strong>Razer Chroma</strong> &amp; <strong>SteelSeries</strong> desteği',
    rm020: 'Sıfırdan yeni Web UI (<code>ola</code> + <code>motion</code> + <code>two.js</code>), Force Refresh, Hot-Plug, Uyku/Kilit, Process Auto-Switch',
    rm030: 'Auto Setup (kurulum sihirbazı, başlangıç ayarı, kaldırma)',
    rm040: 'Auto Updater (SHA256 + imza doğrulamalı güncelleme)',
    rm050: 'Yerel Windows Masaüstü Arayüzü (Native Windows UI)',
    archEyebrow: 'Mimari',
    archTitle: 'Modüler ve Sıfır-Şişkinlik Rust Katmanları',
    aLayer1: 'İstemciler & Otomasyon',
    aLayer2: 'rgb4all Çekirdek',
    aLayer3: 'Donanım Sürücüleri',
    crowdEyebrow: 'Topluluk Desteği',
    crowdTitle: 'rgb4all\'ı Birlikte Evrensel Yapalım',
    crowdSub: 'Piyasadaki her RGB donanıma fiziksel erişimim yok. Kişisel veri içermeyen tek bir JSON raporuyla kendi cihazının desteklenmesine katkı sağlayabilirsin.',
    copyBtn: 'Kopyala',
    copiedBtn: 'Kopyalandı',
    cs1: '<strong>1.</strong> <code>rgb4all-diag.json</code> üret',
    cs2: '<strong>2.</strong> GitHub Issue\'da model adını yaz',
    cs3: '<strong>3.</strong> Yeni sürümde test et veya PR aç',
    crowdCta: 'Donanım Raporu Gönder (Issue)',
  },
  en: {
    navVision: 'Vision',
    navBench: 'Benchmark',
    navHw: 'Brands & Plan',
    navArch: 'Architecture',
    navCrowd: 'Contribute',
    heroBadge: 'Open Source · GPL-2.0-or-later · Windows 10 & 11',
    heroTitle: 'One ~3 MB native Rust daemon<br><span class="gradient-text">for all your RGB hardware.</span>',
    heroSub: 'Replace gigabytes of vendor RGB bloatware. Direct USB HID, Logitech HID++ 2.0, NVIDIA NVAPI I2C, and signed PawnIO SMBus control — zero Electron, zero WebView2, zero telemetry.',
    ctaDownload: 'Download Latest (v0.1.5)',
    ctaGithub: 'View on GitHub',
    statRam: 'Idle RAM',
    statCpu: 'Idle CPU',
    statSize: 'Single Portable .exe',
    statLeak: 'Handle / Memory Leak',
    shotCaption: 'Bilingual (EN / TR) control panel opened on demand from the tray — 0 MB UI RAM when the tab is closed.',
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
    bIdle: 'rgb4all v0.1.5 (Idle / Static)',
    benchNote: '* Vendor footprint reflects 4 RGB suites combined; adding a 5th or 6th vendor app increases RAM and background service overhead even further.',
    hwEyebrow: 'Hardware & Roadmap',
    hwTitle: 'Supported Brands & Future Plan',
    tagActive: 'Active',
    tagProto: 'Protocol Ready',
    bLogi: 'Dynamic HID++ 2.0 discovery, 0x0005 name probe, G915 TKL & G903 verified.',
    bNzxt: 'Direct2024Plus (Kraken Elite/Plus) + Hue2 family handlers.',
    bColorful: '2F4C:* motherboard ARGB keepalive + Subsys 0x7377 NVAPI I2C GPU.',
    bCorsair: 'Intel SMBus (PawnIO) Vengeance RGB DDR4/DDR5 address scan.',
    bAmd: 'AM4/AM5 PIIX4 SMBus (PawnIO) DDR4/DDR5 scan & CRC-8.',
    bMsi: 'Mystic Light VID 1462 USB HID 64/185-byte protocol.',
    bRazer: 'Chroma VID 1532 90-byte HID report & XOR checksum.',
    bSteel: 'VID 1038 Apex / Rival / Aerox / Arctis USB HID control.',
    rm013: 'Universal discovery for 4 brands & anonymized <code>diag --export</code>',
    rm014: '<strong>AMD</strong> (SmbusPIIX4) &amp; <strong>MSI Mystic Light</strong> drivers',
    rm015: '<strong>Razer Chroma</strong> &amp; <strong>SteelSeries</strong> drivers',
    rm020: 'Ground-up Web UI (<code>ola</code> + <code>motion</code> + <code>two.js</code>), Force Refresh, Hot-Plug, Sleep/Lock, Process Auto-Switch',
    rm030: 'Auto Setup (installer wizard, startup toggle, clean uninstall)',
    rm040: 'Auto Updater (SHA256 + signature verification)',
    rm050: 'Dedicated Native Windows Desktop UI',
    archEyebrow: 'Architecture',
    archTitle: 'Modular, Zero-Bloat Rust Layers',
    aLayer1: 'Clients & Automation',
    aLayer2: 'rgb4all Core',
    aLayer3: 'Hardware Drivers',
    crowdEyebrow: 'Community Support',
    crowdTitle: 'Help Make rgb4all Universal',
    crowdSub: 'I don\'t own every RGB device on the market. Share a single zero-PII JSON report to help bring support to your hardware.',
    copyBtn: 'Copy',
    copiedBtn: 'Copied',
    cs1: '<strong>1.</strong> Generate <code>rgb4all-diag.json</code>',
    cs2: '<strong>2.</strong> Post your model in a GitHub Issue',
    cs3: '<strong>3.</strong> Test the build or open a PR',
    crowdCta: 'Submit Hardware Report (Issue)',
  },
};

let lang = localStorage.getItem('rgb4all_site_lang') || 'tr';
function applyLang(next) {
  lang = I18N[next] ? next : 'tr';
  localStorage.setItem('rgb4all_site_lang', lang);
  document.documentElement.lang = lang;
  document.getElementById('btn-tr').classList.toggle('active', lang === 'tr');
  document.getElementById('btn-en').classList.toggle('active', lang === 'en');
  document.getElementById('hero-shot').src = lang === 'tr' ? 'assets/hero-v0.1-tr.png' : 'assets/hero-v0.1-en.png';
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
  e.target.textContent = I18N[lang].copiedBtn;
  setTimeout(() => { e.target.textContent = I18N[lang].copyBtn; }, 1600);
};

const observer = new IntersectionObserver((entries) => {
  entries.forEach((entry) => {
    if (entry.isIntersecting) entry.target.classList.add('visible');
  });
}, { threshold: 0.12 });
document.querySelectorAll('.reveal').forEach((el) => observer.observe(el));

applyLang(lang);
