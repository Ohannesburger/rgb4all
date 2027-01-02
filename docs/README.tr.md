<p align="center"><img src="../assets/logo-full.png" width="520" alt="rgb4all marka başlığı"></p>

<h1 align="center">rgb4all</h1>

<p align="center">
  <a href="../README.md">English</a> ·
  <b>Türkçe</b>
</p>

<p align="center"><b>Farklı markalara ait tüm PC RGB donanımlarını ~5 MB'lık tek bir saf Rust servisiyle yönetin.</b><br>
Doğrudan USB HID, Logitech HID++ 2.0, NVIDIA NVAPI I2C, imzalı PawnIO SMBus ve yerel macOS IOKit HID.<br>
Windows 10 &amp; 11 · macOS Beta (Universal) · Sıfır şişkinlik · Sıfır telemetri · Electron yok.</p>

<p align="center">
  <a href="https://github.com/Ohannesburger/rgb4all/releases/latest"><b>En Güncel Main (Windows)</b></a> ·
  <a href="https://github.com/Ohannesburger/rgb4all/releases/tag/v0.8.5-beta.8"><b>En Güncel Beta (Windows)</b></a> ·
  <a href="https://github.com/Ohannesburger/rgb4all/releases/tag/v0.8.5-macos-beta.1"><b>macOS için Beta (Yeni!)</b></a>
</p>

| Kanal | Platform | Sürüm | İndir | Notlar |
| :--- | :--- | :--- | :--- | :--- |
| **Güncel Kararlı (Main)** | Windows 10/11 (x64) | **`v0.8.5`** | [**Installer / Portable İndir**](https://github.com/Ohannesburger/rgb4all/releases/latest) | **En Güncel · Önerilen** — Blue VO!CE & EQ, 24 komutluk Tuş Tepsisi, Steam tarzı v3 Rapor |
| **Windows Beta** | Windows 10/11 (x64) | `v0.8.5-beta.8` | [Arşiv Beta](https://github.com/Ohannesburger/rgb4all/releases/tag/v0.8.5-beta.8) | *Eski — `Main v0.8.5` şu an daha günceldir; yeni beta açılana kadar Main sürümü kullanın* |
| **macOS için Beta** | macOS (Apple Silicon & Intel) | `v0.8.5-macos-beta.1` | [**Universal `.dmg` İndir**](https://github.com/Ohannesburger/rgb4all/releases/tag/v0.8.5-macos-beta.1) | **Beta Testi Başladı!** Yerel `IOKit` HID backend (imzasız ad-hoc derleme) |

> **İlk Açılış Notları:** **Windows'ta** imzasız sürümlerde SmartScreen çıkabilir (*Ek bilgi → Yine de çalıştır*). **macOS'ta** uygulamaya sağ tıklayıp *Aç* deyin (veya `xattr -cr /Applications/rgb4all.app` çalıştırın) ve HID erişimi için **Sistem Ayarları → Gizlilik ve Güvenlik → Giriş İzleme (Input Monitoring)** iznini açın.  
> [Gizlilik Politikası](../PRIVACY.md) · [Katkı Rehberi](../CONTRIBUTING.md) · [Güvenlik](../SECURITY.md)

<p align="center">
  <a href="#hızlı-başlangıç"><b>Hızlı başlangıç</b></a> ·
  <a href="#kaynak-tüketimi--sızıntı-leak-testi"><b>Kaynak Tüketimi (~5 MB RAM)</b></a> ·
  <a href="#desteklenen-markalar--referans-test-sistemi-v050"><b>Desteklenen donanımlar</b></a> ·
  <a href="#yol-haritası-v01x--v050"><b>Yol Haritası</b></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/s%C3%BCr%C3%BCm-v0.8.5-00b4ff" alt="Sürüm v0.8.5">
  <img src="https://img.shields.io/badge/macOS%20beta-v0.8.5--macos--beta.1-a855f7" alt="macOS Beta v0.8.5-macos-beta.1">
  <img src="https://img.shields.io/badge/Bo%C5%9Fta%20RAM-~6%20MB%20%C2%B7%20%250%20CPU-22c55e" alt="~6 MB Boşta RAM, %0 CPU">
  <a href="../LICENSE"><img src="https://img.shields.io/badge/lisans-GPL--2.0--or--later-blue" alt="GPL-2.0-or-later"></a>
</p>

<p align="center"><img src="hero-v0.8.5-tr.png" width="880" alt="rgb4all v0.8.5 Modern UI canlı kontrol paneli"><br>
<sub><a href="../site/assets/rgb4all-v0.8.5-showcase-30s.mp4"><b>30s Tam Tanıtım Videosunu İzle (1080p MP4)</b></a> &nbsp;|&nbsp; <a href="v0.8.5-brand-kit.png"><b>v0.8.5 Marka Kiti</b></a> &nbsp;|&nbsp; <a href="https://rgb4all.com"><b>rgb4all.com</b></a></sub></p>

---

## Neden `rgb4all`? *(Kişisel Bir İhtiyaç Projesi)*

`rgb4all`, **Berkan Özkan** ([berkanozkan@ymail.com](mailto:berkanozkan@ymail.com)) tarafından tamamen **kişisel bir masaüstü ihtiyacından** doğup açık kaynak olarak yayınlanmış bir mühendislik projesidir: Kasada ve masada 4 farklı markanın donanımı bulunduğunda yalnızca ışık rengini ayarlamak için **Logitech G HUB**, **Corsair iCUE 5**, **NZXT CAM** ve **Colorful iGameCenter** uygulamalarını aynı anda çalıştırmak **1.5 – 2.5 GB RAM** tüketiyor ve arka planda 15'ten fazla servis bırakıyordu.

`rgb4all`, tüm bu yazılımların yerini **~4 MB boyutunda tek bir native Rust çalıştırılabilir dosyası** (`rgb4all.exe`) ile alır. Boşta yalnızca **`4.85 MB` RAM** ve **`%0.0` CPU** harcar; Windows görev çubuğunda (System Tray) sessizce çalışır ve tıklandığında çift dilli (**TR / EN**) kontrol panelini tarayıcıda açar (sekme kapatıldığında arayüz RAM tüketimi **0 MB** olur).

---

## Vizyon: Masaüstünden Odaya ve Tüm Eve

**`rgb4all`** ile temel hedefim, **masaüstü ve dizüstü (laptop) bilgisayarlarda** kullanılan farklı markalara ait RGB donanımların **mümkün olan en düşük kaynak tüketimiyle** (sıfır bloatware, sıfır telemetri) tam bir ahenk içinde çalışmasını sağlamaktır.

Gelecek vizyonumda ise bu uyumu **Home Assistant** üzerinden tüm odaya ve eve yaymak yer alıyor: PC aydınlatmasını **Nanoleaf**, **Philips Hue**, **Govee** gibi farklı üreticilerin akıllı ışık ekosistemleriyle olabildiğince basit bir arayüzde buluşturup tek tıkla ve otomasyonlarla yönetebilmek.

---

## Neler Yapabilirsiniz? (`v0.8.5`)

- **Modüler Ek Modüller (Kurulana kadar %0 CPU/RAM yükü):**
  - **Home Assistant (`plugin-ha`):** REST API + `rumqttc` MQTT Auto-Discovery köprüsü ile **`PC Online` (LWT)**, **CPU / GPU / Tahmini PC Gücü (W)**, **CPU / GPU Yükü (%)**, **RAM Kullanımı (%)**, sıcaklıklar, fan/pompa RPM, RGB profil & fan preset kontrolü ve kablosuz pil % sensörleri. Küratörlü **Favoriler (vektör kalp ikonu)**, **RGB Lights**, **Switches & Fans**, **Scenes**, aranabilir **+ Add Device** seçici, **Philips TV Ambilight 2 aşamalı senkron** (`Mode: manual` + 150 ms + `hs_color`) ve PC senkronu kapatıldığında otomatik `FOLLOW_VIDEO: STANDARD` dönüşü.
  - **Pil Durumu (`plugin-battery`):** **Logitech HID++** (G915 TKL, G903, MX Master 3S, **PRO X Kablosuz Kulaklık**), **Razer** ve **Sony DualSense / DualSense Edge** (USB & Bluetooth) için canlı %, mV voltaj, akıllı uyku algılama, 24s tüketim grafiği ve tepsi özeti.
  - **Fan & Soğutma (`plugin-fan`):** **NVIDIA NVAPI**, **NZXT Kraken USB HID** ve **PawnIO Super I/O & Intel MSR** destekli 2D eğri editörü, 3 yöntemli **FanControl `.json` içe aktarma**, 4 **Zero-RPM hazır profil**, **Pompa Güvenlik Kilidi (`≥%40`)**, **`% PWM` / `RPM` kontrol geçişi**, **Global & Bireysel Fan Tester**, **Fan Bul / Identifier (Δ RPM)** ve BIOS/Auto koruması.
- **Tek Tık `User Hardware Report`:** **Ayarlar** sekmesinden kişisel veri içermeyen `User Hardware Report.json` raporunu doğrudan kurulum klasörüne kaydedin.
- **Kesintisiz Sıcaklık, Güç & Yük Telemetrisi:** LHM arka plan okuması + yerel **NVAPI / NVML / Win32 / PawnIO** fallback (LHM kapalıyken bile çalışır).
- **Modern UI (HeroUI) Varsayılan + Classic UI Eşitliği + Web UI (`:7878`):** Entegre pencere kontrollü çerçevesiz Tauri v2 masaüstü arayüzü, varsayılan kapalı hamburger menü, 8 Porsche aksan paleti, Açık/Koyu/Sistem temaları ve 6 birleştirilmiş sekme (**RGB Stüdyo · Donanım · Pil · Fan & Soğutma · Home Assistant · Ayarlar**). Ayarlar'dan tek tıkla **Modern UI (HeroUI)**, **Classic UI** ve **Web UI** arasında geçiş yapın.

- **Tekil `rgb4all.exe` + Özel `uninstall.exe` + Web UI (`:7878`)** — `rgb4all.exe` çalıştırıldığında çerçevesiz native Windows UI açılır ve arka plan servisini otomatik başlatır; ~5 MB RAM isteyenler Ayarlar'dan Web UI'a geçebilir (`Windows UI Kullan` / `Web UI Kullan`). Markalı WiX `.msi` kurulumu (`rgb4all-v0.8.2-installer-x64.msi`) ve donmayan `uninstall.exe` dahildir.

- **Çoklu marka tek panel** — Klavye, fare, sıvı soğutucu, anakart/kasa ARGB fanları, ekran kartı ve DDR4/DDR5 RAM aydınlatmasını marka filtreleri ve cihaz bazlı parlaklık kaydırıcılarıyla yönetin.
- **Donanım İçi Efektler (%0 RF / CPU)** — Destekleyen Logitech HID++ `0x8071` cihazlarda (`hardware_offload = true` varsayılan) `Breathing` (`0x02`) ve `Rainbow` (`0x03`) efektlerini doğrudan donanım çipine yükler; daemon loop sıfır RF/CPU trafiği üretir.
- **Ekran Ambiyansı (`ScreenAmbience` — DXGI Desktop Duplication)** — Windows'ta `DXGI_OUTDUPL` (ve hafif Win32 GDI 32×18 downscale fallback) ile ekranın kenar/ortalama rengini ~%0.5 CPU ile örnekleyip tüm RGB cihazlara yumuşakça yansıtır.
- **Otomatik Kurulum & Güncelleyici** — İnteraktif `rgb4all setup` sihirbazı (`--install`, `--uninstall`, `--startup-on`, `--fix-conflicts`, `winget` manifesti) ve Web UI tek tık **Şimdi Güncelle** / `rgb4all update --apply` (`SHA256SUMS.txt` doğrulamalı `.bak` değişimi + temiz yeniden başlatma).
- **Çevrimdışı glassmorphism arayüz (`ola` + `motion` + `two.js`)** — Canlı interaktif kasa/ekipman önizleme sahnesi, 60 FPS yumuşak RGB/parlaklık geçişleri ve akıcı animasyonlar (sıfır CDN).
- **İşlem Geçmişi (Son 5)** — Bağlı Donanımlar altında tarih/saat damgalı son 5 işlem kaydı (TR / EN).
- **İsteğe Bağlı Akıllı Otomasyon (Varsayılan: KAPALI)** — Ana sayfada **Otomatik Süreç Geçişi** (`DCS.exe`, `FlightSimulator.exe`, `FlightSimulator2024.exe`, `vlc.exe`), **Global Kısayollar** (`Ctrl+Alt+Shift+0..4`) ve **Kilit / Uyku (`Win+L`) Otomatik Karartma** kutucukları; kapalıyken 0 ek thread/CPU harcar.
- **Yeniden Tara, Çakışma Rozeti & Profiller** — Tek tıkla donanım yenileme (`POST /api/devices/refresh`), çalışan üretici RGB yazılımı çakışma uyarısı (`G HUB`, `iCUE`, `CAM`, `iGameCenter` vb.), senaryo ekleme/silme ve JSON `Dışa/İçe Aktar`.
- **Opsiyonel LAN / API Token** — `config.toml` içinde `lan_enabled = false` ile yalnızca `127.0.0.1` dinleme veya `api_token` ile Bearer/`X-API-Token` doğrulaması.
- **Sıfır arayüz RAM yükü** — Görev çubuğundaki özel `rgb4all` simgesine sol tıkladığınızda `http://127.0.0.1:7878` açılır; kapattığınızda arka planda hiçbir tarayıcı/WebView motoru çalışmaz.
- **Çift dil desteği (`TR | EN`)** — Kalıcı Türkçe / İngilizce geçişi (`/?lang=tr`, `/?lang=en`).
- **Kablosuz pil dostu uyku yönetimi** — Kablosuz klavye ve fare uyurken RF paketi gönderip pili tüketmez; cihaz uyandığında HID++ `0x1D4B` olayını pasif yakalayıp statik rengi veya donanım içi efekti ~50 ms içinde otomatik geri yükler.
- **15 hazır efekt, 16 Global Renk & 28 profil** — `Sabit`, `Nefes`, `Çift Renk Nabız`, `Gökkuşağı`, `Spektrum Döngü`, `Dalga`, `Cyberpunk`, `Kuzey Işıkları`, `Gün Batımı`, `Mum / Ateş`, `Flaş`, `Polis Sireni`, `Ekran Ambiyansı` (*DXGI*), `Kapalı` (*Karartma*) ve `TempReactive` (LHM `:8085`). Üst barda maks. 10 Hızlı Profil, Genel Kontrol'de 16 tek-tık renk ve 18+ profil açılır menüsü bulunur.
- **Home Assistant & Deskpanel entegrasyonu** — Dahili JSON REST API ve `/ws` WebSocket yayını ([ha-integration-example.yaml](../ha-integration-example.yaml) şablonu dahil).

---

## Kaynak Tüketimi & Sızıntı (Leak) Testi

6 fiziksel RGB kontrolcünün tamamı bağlıyken Windows 11 Pro x64 üzerinde yapılan canlı ölçüm sonuçları:

| Metrik | 4 Üretici RGB Yazılımı *(Toplam)* | `rgb4all v0.8.2` *(Saf Rust)* |
| :--- | :--- | :--- |
| **Arka Plan Süreç / Servis Sayısı** | 15+ süreç ve servis | **Tek sessiz `.exe`** (`windows_subsystem`) |
| **Disk / Dosya Boyutu** | ~3.5+ GB kurulum | **~8 MB** birleşik dosya (`.msi` veya `.zip`) |
| **Boşta (Idle) RAM Tüketimi** | ~1.5 – 2.5 GB | **`4.85 MB`** Working Set *(Private: `6.45 MB`)* |
| **Yoğun Kullanım Tepe RAM (HTTP + WS + 20 FPS)** | ~1.8 – 2.8 GB | **`17.34 MB`** Working Set |
| **Native Masaüstü Penceresi (açıkken)** | Sürekli arka planda (yüzlerce MB) | **`~55–60 MB`** *yalnızca pencere açıkken* (kapatıldığında **`0 MB`**) |
| **Boşta CPU Kullanımı (Sabit / Kapalı)** | %1.5 – %6.0 sürekli | **`%0.0`** (`tokio::Notify` sıfır döngü uyku) |
| **75 Döngülük Stres & Sızıntı (Leak) Testi** | — | **`238 → 238` handle (`Δ = 0`, sıfır sızıntı)** |

<sub>*Not: Yukarıdaki üretici yazılımı tüketimi 4 marka uygulamasının toplamıdır; 5. ve 6. RGB yazılımı yüklendiğinde RAM ve arka plan servis yükü daha da artacaktır. `v0.8.2` sürümünde arka plan servisi (`rgb4all.exe serve`) boşta ~5–7 MB RAM tüketir; birleşik `eframe`/`glow` penceresi yalnızca açıkken ~55–60 MB ek bellek kullanır, kapatıldığında (`0 MB`) tamamen serbest bırakır.*</sub>

---

## Desteklenen Markalar & Referans Test Sistemi (`v0.8.2`)

> [!IMPORTANT]
> **`v0.8.2` Donanım Kapsamı (Intel + AMD Birlikte Aktif):** `rgb4all v0.8.2` toplam **8 büyük RGB markasını** (ve canlı önizlemede **Kulaklık (`Headset`)** cihazlarını) destekler: **Logitech, NZXT, Colorful (NVIDIA NVAPI + Anakart ARGB), Corsair, AMD, MSI, Razer ve SteelSeries**. İmzalı `PawnIO` üzerinden **hem Intel I801 (`SmbusI801.bin`) hem de AMD AM4/AM5 PIIX4 (`SmbusPIIX4.bin`) SMBus DRAM sürücüleri ortak `crates/rgb-smbus` crate'i ile birlikte aktif** çalışır! Corsair DDR5 / AMD SMBus RAM kontrolü için `rgb4all.exe` **Yönetici olarak** çalıştırılmalıdır.

### Test Edilen Referans Sistem
- **İşlemci (CPU):** Intel Core i9-14900KF
- **Anakart:** Colorful BATTLE-AX Z790M-PLUS D5
- **Ekran Kartı (GPU):** Colorful iGame GeForce RTX 4080 (16 GB)
- **Bellek (RAM):** 64 GB (2×32 GB) Corsair Vengeance RGB DDR5-6400 (`CMH64GX5M2Y6400C32`)
- **Sıvı Soğutucu (AIO):** NZXT Kraken Elite V2
- **Klavye & Fare:** Logitech G915 TKL Lightspeed & Logitech G903 Lightspeed
- **İşletim Sistemi:** Windows 11 Pro x64

### `v0.8.2` Desteklenen RGB Kontrolcüleri

| Marka | Model | Veri Yolu / Protokol | Kimlik (VID:PID / Adres) | Özellikler |
| :--- | :--- | :--- | :--- | :--- |
| **Logitech** | **G915 TKL, G903 & HID++ 2.0** *(Lightspeed & Kablolu)* | USB HID++ 2.0 (`UP=0xFF00 U=0x0002`, 20B) | `046D:*` (`C545`, `C343`, `C539`, `C086`, oto-keşif) | `0x8100`/`0x8040`/`0x8071` kontrol, **donanım içi efekt yükleme** (`0x02` Breathing / `0x03` Rainbow = %0 RF/CPU), pasif `0x1D4B` uyanma geri yüklemesi |
| **NZXT** | **Kraken Elite / Plus / Z / X3 & Smart Device V2** | USB HID (`2024+` 512B Doğrudan `0x26 0x14` + `Hue2` 64B) | `1E71:*` (`3012` vb.) | Pompa halkası ve fan kanallarında doğrudan GRB/RGB kontrolü |
| **Colorful** | **BATTLE-AX Z790M-PLUS D5 & 2F4C Anakartlar** | USB HID (`UP=0xFF01`, `0x88` Pencereli + `0xFF` Commit) | `2F4C:1000..1003` | 140 LED doğrudan ARGB akışı ve 150 ms MCU watchdog keepalive koruması |
| **Colorful** | **iGame GeForce RTX 4080 & iGame GPU'lar** | NVIDIA NVAPI I2C (`NvAPI_I2CWriteEx`) | PCI Subsys `*7377`, I2C `0x61` | 11 bayt CRC'li V1 paketi; yalnızca Colorful PCI Subsys `0x7377` doğrulamalı |
| **Corsair (Intel)** | **Vengeance RGB DDR4 / DDR5** | İmzalı `PawnIO` üzerinden **Intel I801 SMBus** (`SmbusI801.bin`) | SMBus `0x18..0x1F` / `0x58..0x5F` | `0x43`/`0x44` kimlik doğrulaması, CRC-8 korumalı 32B blok yazma (`0x31`) + `0x90/0xA0` word fallback |
| **AMD (AM4 / AM5)** | **AM4 / AM5 SMBus DDR4 / DDR5 DRAM** *(Intel ile Birlikte Aktif)* | İmzalı `PawnIO` üzerinden **AMD PIIX4 SMBus** (`SmbusPIIX4.bin`) | SMBus `0x58..0x5F` (DDR4) / `0x18..0x1F` (DDR5) | Dinamik modül arama, CRC-8 32B blok yazma + `0x90/0xA0` fallback (varsayılan `safe_mode = true`) |
| **MSI** | **Mystic Light Anakartlar** | USB HID (`Report ID 0x52`, 64B / 185B) | `1462:*` | Flash yazımı olmadan çok bölgeli sabit/kapalı kontrol (`save_data = 0x00`) |
| **Razer** | **Chroma Çevre Birimleri** | USB HID (90B / 91B Win Feature Report + XOR CRC) | `1532:*` | Flash yazımı olmadan Extended Matrix (`0x0F/0x02`) ve Standard LED (`0x03/0x03`) |
| **SteelSeries** | **Apex / Rival / Aerox / Arctis** | USB HID (64B Output / Feature Report) | `1038:*` | Klavye, fare ve kulaklıklar için sabit/kapalı renk kontrolü |

---

## Hızlı Başlangıç

1. [**En Güncel Kararlı Sürüm (v0.8.5)**](https://github.com/Ohannesburger/rgb4all/releases/latest) sayfasından **`rgb4all-v0.8.5-installer-x64.msi`** (önerilen) veya **`rgb4all-v0.8.5-portable-windows-x86_64.zip`** paketini indirin.
2. *(İsteğe Bağlı — Intel Corsair & AMD AM4/AM5 SMBus DRAM için)* Resmi imzalı [**PawnIO**](https://pawnio.eu) sürücüsünü kurun, **Intel** için `SmbusI801.bin` ve/veya **AMD** için `SmbusPIIX4.bin` modülünü `rgb4all.exe` yanına (veya `C:\Program Files\PawnIO\` içine) koyup `config.toml` içinde ilgili `safe_mode = false` yapın ve uygulamayı Yönetici olarak çalıştırın. Her iki platform birlikte aktiftir.
3. `rgb4all.exe` dosyasını çalıştırdığınızda çerçevesiz Windows arayüzü açılır ve arka plan servisi otomatik başlar. **Sistem & Güncelleme** sekmesinden **"Windows açılışında rgb4all'u otomatik başlat"** seçeneğini açabilir, güncellemeler için tray veya UI üzerinden **Güncelleme Kontrol** kullanabilirsiniz.

> [!NOTE]
> **Windows SmartScreen Uyarısı (İmzasız İkili Dosya):** Sürümler, SignPath Foundation açık kaynak imzalama başvurusu yenilenene kadar şimdilik imzasız yayınlanmaktadır (detaylar: [Issues](https://github.com/Ohannesburger/rgb4all/issues)). Tüm derlemeler GitHub Actions üzerinde şeffaf olarak üretilir; `SHA256SUMS.txt` ile doğrulayıp (`Get-FileHash .\rgb4all.exe -Algorithm SHA256`), uyarıda **Ek bilgi → Yine de çalıştır** seçebilir (veya `Unblock-File .\rgb4all.exe` çalıştırabilirsiniz).

---

## Yol Haritası (`v0.1.x` → `v1.0`)

- **`v0.1.0` *(İlk Sürüm)*:** Çekirdek servis, 4 marka (Logitech, NZXT, Colorful, Corsair), gömülü Web UI (`:7878`), System Tray, REST/WS API ve LHM `TempReactive`.
- **`v0.1.1` *(Minor)*:** Atomik `state.json` kalıcılığı, dinamik `PawnIO` keşfi ve anonim HA şablonu.
- **`v0.1.2` *(Minor)*:** G915 TKL Rainbow ve Tray Exit düzeltmesi, 3 örnek senaryo, GitHub ikonu (`Ohannesburger`), pasif **Update Checker**, **Single Instance** kilidi ve `5 MB` **log rotasyonu**.
- **`v0.1.3` *(Minor)*:** Mevcut 4 marka için universal keşif ve kişisel verisiz **`rgb4all diag --export`** JSON raporu.
- **`v0.1.4` *(Minor)*:** **AMD** AM4/AM5 SMBus (`SmbusPIIX4.bin`) ve **MSI Mystic Light** (`VID 1462` USB HID 64/185B) desteği.
- **`v0.1.5` *(Minor)*:** **Razer Chroma** (`VID 1532` 90B HID + XOR CRC) ve **SteelSeries** (`VID 1038` Apex/Rival/Arctis USB HID) desteği.
- **`v0.2.0` *(UI & Akıllı Otomasyon)*:** Ortak glassmorphism **Web UI & `rgb4all.com`** — yerel gömülü **`ola`**, **`motion`** ve **`two.js`** (canlı kasa/ekipman önizleme sahnesi) — **İşlem Geçmişi (Son 5)**, **Force Device Refresh**, marka filtreleri, cihaz bazlı parlaklık, profil oluşturma/silme + JSON `Export/Import`, kalıcı `TR/EN` dil tercihi, üretici yazılımı çakışma uyarısı, **Otomatik Süreç Geçişi**, **Global Kısayollar** ve **Kilit / Uyku (`Win+L`) Karartma** (varsayılan **KAPALI**, kapalıyken 0 ek thread), opsiyonel **LAN / API token**, GitHub ikonu ve pasif SemVer Update Checker.
- **`v0.3.0` *(Auto Setup & Donanım İçi Efektler)*:** **Donanım İçi Efekt Yükleme** (`RgbDevice::offload_effect`, Logitech `0x8071` Breathing/Rainbow çip yükleme = %0 RF/CPU), **`rgb4all setup`** CLI + interaktif sihirbaz (`--install`, `--uninstall`, `--startup-on`, `--fix-conflicts`, `packaging/setup.ps1`), **`winget` manifesti** (`packaging/winget/`) ve **v2 `diag --export`**.
- **`v0.4.0` *(Auto Updater & Ekran Ambiyansı)*:** **DXGI Desktop Duplication** `ScreenAmbience` efekti (ve 32×18 Win32 GDI fallback), **`rgb4all update --check/--apply`** + Web UI tek tık **Şimdi Güncelle** (`SHA256SUMS.txt` doğrulamalı `.bak` değişimi + temiz yeniden başlatma), Intel + AMD SMBus birlikteliği ve tam doküman/site senkronizasyonu.
- **`v0.5.0` *(Yerel Windows UI)*:** `eframe`/`egui` tabanlı (sıfır Electron/WebView2) hafif native Rust masaüstü uygulaması (`rgb4all-ui.exe`, `~6.04 MB`), interaktif `Painter` önizleme, TR/EN, grafik arayüzlü Setup/Uninstaller (`--setup` / `--uninstall`) ve Web UI / Windows UI arasında senkronize görev çubuğu seçici (`preferred_ui`).
- **`v0.5.1` *(Güvenlik & Sağlamlık)*:** Varsayılan loopback (`lan_enabled = false`), CSP/`nosniff`/`X-Frame-Options`, `constant_time_eq` token doğrulama, updater `https` host allowlist + `50 MB` zip-bomb sınırı, poison-safe `lock_unpoisoned()`, `safeHex()`/`escapeHtml()` ve `http(s)` URL doğrulaması.
- **`v0.5.2` *(Kod Kompaktlığı & Refactor)*:** Ortak **`crates/rgb-smbus`** crate'i (ProgramFiles öncelikli `PawnIOLib.dll` yükleme; `driver-corsair` ve `driver-amd` toplam `-650+` satır sadeleşme) ve boşta `1000 ms` `rgb-ui` çizim döngüsü.
- **`v0.5.3` *(Razer Bugfix)*:** **Razer Cobra Pro (`1532:00B0`/`0x00AF`)** ve modern Razer fareler (`0x0078..=0x00FF`) için `tx_id = 0x1F` düzeltmesi, `HidD_GetFeature` yanıt doğrulaması ve otomatik `0x1F ↔ 0xFF` fallback.
- **`v0.6.0` *(MSI & Otomatik Güncelleyici)*:** Klasör seçilebilir resmi WiX v5 `.msi` kurulum sihirbazı, sıfır `powershell.exe`/`cmd.exe`, tray **"Güncellemeleri Kontrol Et..."**, **`All done`** ekranı, sol kenar çubuğu UI ve **Logitech G915 TKL uyku düzeltmesi**.
- **`v0.6.1` *(Tek Exe, Çerçevesiz UI, Kulaklık Önizleme & Markalı Installer)*:** Masaüstü UI ve servis **tek `rgb4all.exe`** içinde birleştirildi (Windows UI varsayılan, ~5 MB RAM isteyenlere Web UI opsiyonel), tekil instance odaklama kilidi, entegre pencere kontrolleri + tam kutu ampullü kedi logosu, özel **`uninstall.exe`**, **Kulaklık (`Headset`)** desteği ve canlı önizlemesi, markalı `.msi` görselleri ve **`installer` / `portable`** paket isimlendirmesi.
- **`v0.6.2` *(Tray Çıkış Senkronizasyonu, Başlangıç Anahtarı, 15 Global Efekt / 28 Profil & Donmayan Kaldırıcı)*:** Görev çubuğundan çıkışta UI'ın açık kalıp servisi yeniden başlatması düzeltildi, `pill_toggle_switch` tıklama hatası giderilip **"Windows ile Başlat"** anahtarı eklendi, `uninstall.exe` `%TEMP%`'e kopyalanıp arka planda çalışacak şekilde güncellendi (*"Ayarlarımı koru"* seçiliyken kilitlenme giderildi), üst Hızlı Profiller **10** adetle sınırlandırılıp **16 Global Renk + 15 Efekt + 18 ekstra hazır profil** Genel Kontrol açılır menüsüne eklendi.
- **`v0.7.0–v0.8.2` *(Pil, Fan & Kompakt UI)*:** Modüler **Pil Durumu** (`plugin-battery`, PRO X Kablosuz Kulaklık & DualSense dahil) ve **Fan & Soğutma** (`plugin-fan`, 2D eğri editörü, FanControl `.json` içe aktarma, RPM/% geçiş, Pompa Güvenlik Kilidi, Global/Bireysel Tester & Fan Bul), kompakt başlık çubuğu, unified pill UI, eksik sürücü bağlantıları ve Logitech HID++ 2.0 **mouse DPI & Polling Rate** ayarı.
- **`v0.8.0–v0.8.3` *(Home Assistant Entegrasyonu, Güç Telemetrisi, DXGI & Kopyala/Yapıştır)*:** İsteğe bağlı `plugin-ha` (16. workspace crate) — **REST + MQTT Auto-Discovery (`rumqttc 0.24`)**, **LWT `PC Online`**, **CPU / GPU / Tahmini PC Gücü (W)**, **CPU / GPU Yükü (%)**, **RAM Kullanımı (%)**, küratörlü **Favoriler (vektör kalp ikonu)** / **RGB Lights** / **Switches & Fans** / **Scenes** + aranabilir **+ Add Device** seçici, **Philips TV Ambilight 2 aşamalı senkron** (`Mode: manual` + otomatik `FOLLOW_VIDEO: STANDARD` dönüşü), **DXGI monitör/HDR geçiş çökme düzeltmesi**, global Win32 **`Ctrl+C`/`Ctrl+X`/`Ctrl+V`**, ve Ayarlar'da tek tık **`User Hardware Report`** butonu.
- **`v0.8.4` *(Modern UI (HeroUI) Varsayılan, 6 Sekme, Fan RPM Editörü & Classic UI Eşitliği)*:** Çerçevesiz **Modern UI (HeroUI)** varsayılan masaüstü deneyimi (`rgb-ui-tauri` 17. crate), 8 Porsche aksan paleti, varsayılan kapalı hamburger menü, 5 sn Donanım CPU/GPU/RAM/Disk telemetrisi + PawnIO/LHM uyarıları, Aktif/Pasif Pil ayrımı + Bluetooth/BLE tekilleştirme, tam genişlik `% PWM` / `RPM` fan eğrisi editörü (`+ Özel Eğri Ekle`, düzenlenebilir nokta kartları), küçültülmüş pencerenin tray çift tıklamasıyla geri yüklenmesi, sadeleştirilmiş 12 yerleşik profil (`Off`, `Sunset` ve 14 tek renk kaldırıldı) ve tam Classic UI eşitliği.
- **`v0.8.5` *(Güncel — Steam Tarzı v3 Rapor, Pro Kulaklık Ses & Blue VO!CE, 24 Komutluk Tuş Tepsisi & İzometrik Önizleme)*:** Secure Boot/TPM 2.0, CPU ISA, GPU VendorID/Hz, Ses cihazları & disk özetli **Steam Survey bazlı `User Hardware Report` (`v3`, Zero-PII)**; **Logitech `0x8300` donanım EQ**, **Blue VO!CE `LSC`/`PK`/`HSC`**, özelleştirilebilir Kulaklık EQ + Surround Genişliği + canlı WAV **Mic Test & Örnek İndir**; **24 komutluk Tuş Tepsisi + G-Shift 2 + Makro Kaydedici**, **İzometrik Canlı Önizleme**, **NPU/Ağ** 5 sn telemetrisi ve tarih/PC damgalı dışa aktarımlar eklendi.
- **`v0.9` *(Planlandı)*:** **Bug Squash & Kod İmzalı Uygulama** — kararlılık temizliği ve SmartScreen uyarısız imzalı MSI / `.exe` sürümü.
- **`v1.0` *(Planlandı)*:** **Feature-Complete Major Release** — tam kararlı genel sürüm.

---

## Topluluk Desteği: `rgb4all`'ı Birlikte Evrensel Yapalım

`rgb4all` bireysel olarak geliştirilen açık kaynak bir projedir ve piyasadaki tüm RGB donanımlara fiziksel erişimim yok — **paylaşacağınız donanım raporları desteği herkes için büyütmemizi sağlar.**

1. **Donanım raporu oluşturun (kişisel veri içermez):** Uygulamada **Ayarlar → User Hardware Report** butonuna tıklayarak (`User Hardware Report.json` kurulum klasörüne kaydedilir) veya PowerShell'de `.\rgb4all.exe diag --export` çalıştırarak anonim rapor üretin.
2. **GitHub Issue açın:** [**Issues → New Issue**](https://github.com/Ohannesburger/rgb4all/issues/new) üzerinden cihazın **tam marka/modelini**, `scan --probe` çıktısını (VID/PID & UsagePage) ve kablolu/kablosuz bilgisini paylaşın.
3. **Test edin veya PR gönderin:** Rust geliştiricisiyseniz doğrudan Pull Request açabilir, ya da yeni sürümlerin kendi cihazınızda çalışıp çalışmadığını bildirebilirsiniz.

---

## Açık Kaynak Ekosistemi ve Aktif Yardımcı Git Projeleri

`rgb4all` kod tabanında aktif olarak kullanılan veya entegre edilen açık kaynaklı sürücü, kütüphane ve araçlar:

| Kategori | Proje / Git Deposu | `rgb4all` İçindeki Görevi |
| :--- | :--- | :--- |
| **Donanım & Kernel** | [namazso/PawnIO](https://github.com/namazso/PawnIO) & [PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) *(LGPL-2.1)* | Intel/AMD SMBus ve Super I/O üzerinden RAM RGB ve fan kontrolü |
| **Telemetri** | [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) *(MPL-2.0)* | Opsiyonel `:8085` CPU/GPU/anakart sıcaklık ve fan sensörü verisi |
| **Ses DSP** | [Equalizer APO](https://github.com/jthedering/equalizerapo) *(GPL-2.0)* | Gerçek zamanlı Windows mikrofon/kulaklık DSP ve Blue VO!CE EQ köprüsü |
| **Protokol & Eğri** | [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB) *(GPL-2.0)* · [FanControl](https://github.com/Rem0o/FanControl.Releases) | Donanım RGB protokol uyumu, OpenRGB SDK (`:6742`) ve `.json` fan eğrisi içe aktarma |
| **Masaüstü & Web UI** | [Tauri](https://github.com/tauri-apps/tauri) · [egui / eframe](https://github.com/emilk/egui) · [React](https://github.com/facebook/react) · [Vite](https://github.com/vitejs/vite) · [Tailwind CSS](https://github.com/tailwindlabs/tailwindcss) · [Lucide](https://github.com/lucide-icons/lucide) | Modern HeroUI arayüzü, Classic native Rust arayüzü ve vektör ikonlar |
| **Çekirdek Rust Crate'leri** | [tokio](https://github.com/tokio-rs/tokio) · [axum](https://github.com/tokio-rs/axum) · [windows-rs](https://github.com/microsoft/windows-rs) · [tray-icon](https://github.com/tauri-apps/tray-icon) · [rumqttc](https://github.com/bytebeamio/rumqtt) · [reqwest](https://github.com/seanmonstar/reqwest) · [serde](https://github.com/serde-rs/serde) · [libloading](https://github.com/nagisa/rust_libloading) · [sha2](https://github.com/RustCrypto/hashes) · [zip](https://github.com/zip-rs/zip2) · [tracing](https://github.com/tokio-rs/tracing) · [anyhow](https://github.com/dtolnay/anyhow) | Asenkron servis, REST/WS sunucusu, Win32/COM FFI, Home Assistant MQTT & güncelleyici |
| **Gömülü Web UI** | [ola](https://github.com/franciscop/ola) · [motion](https://github.com/motiondivision/motion) · [two.js](https://github.com/jonobr1/two.js) *(MIT)* | CDN olmadan yerel çalışan 2D animasyon ve canlı kasa önizlemesi |
| **Arayüz Denetimi** | [yasirnoori/unslop-dashboard](https://github.com/yasirnoori/unslop-dashboard) | Boşluk ritmi, kontrast (4.5:1) ve tipografi hiyerarşisi denetim rehberi |

---

## Marka, Lisans ve Yasal Bildirimler

<p align="center"><img src="../assets/logo-animated.gif" width="320" alt="rgb4all animasyonlu logo"></p>

- **Özgün Eser & Marka Aidiyeti:** `rgb4all` projesi, özgün Rust kaynak kodları, mimarisi ve özel logo/maskot tasarımları **Berkan Özkan** ([berkanozkan@ymail.com](mailto:berkanozkan@ymail.com)) tarafından geliştirilmiş ve markalanmıştır. Kaynak kodu [**GPL-2.0-or-later**](../LICENSE) lisansıyla açıktır; kullanılan açık kaynaklı üçüncü parti kütüphanelerin lisansları [**THIRD_PARTY_NOTICES.md**](../THIRD_PARTY_NOTICES.md) içinde belirtilmiştir. Bu lisanslı üçüncü parti bileşenler haricindeki tüm özgün kod, tasarım ve `rgb4all` markası **© 2026 Berkan Özkan**'a aittir.
- **Donanım Sorumluluk Reddi:** Düşük seviyeli USB HID, GPU I2C ve anakart SMBus erişimi nedeniyle yazılım **"OLDUĞU GİBİ" (AS IS), hiçbir garanti verilmeksizin** sunulur.
- **Ticari Marka ve Bağımsızlık Bildirimi:** `rgb4all` içinde adı geçen tüm ürün adları, logolar ve ticari markalar ilgili sahiplerinin mülkiyetindedir ve yalnızca donanım tanımlama ve uyumluluk amacıyla kullanılmaktadır. `rgb4all` bağımsız bir açık kaynak projesidir; adı geçen üreticilerle herhangi bir bağlantısı, onayı veya sponsorluğu yoktur.
