<p align="center"><img src="../assets/logo-animated.gif" width="240" alt="rgb4all animasyonlu logo"></p>

<h1 align="center">rgb4all</h1>

<p align="center">
  <a href="../README.md">English</a> ·
  <b>Türkçe</b>
</p>

<p align="center"><b>Farklı markalara ait tüm PC RGB donanımlarını ~5 MB'lık tek bir saf Rust servisiyle yönetin.</b><br>
Doğrudan USB HID, Logitech HID++ 2.0, NVIDIA NVAPI I2C ve imzalı PawnIO SMBus sürücüleri.<br>
Windows 10 &amp; 11 · Sıfır şişkinlik (bloatware) · Sıfır telemetri · Electron veya WebView2 yok.</p>

<p align="center">
  <a href="#hızlı-başlangıç"><b>Hızlı başlangıç</b></a> ·
  <a href="#kaynak-tüketimi--sızıntı-leak-testi"><b>Kaynak Tüketimi (~5 MB RAM)</b></a> ·
  <a href="#desteklenen-markalar--referans-test-sistemi-v01"><b>Desteklenen donanımlar</b></a> ·
  <a href="#yol-haritası-v01x--v050"><b>Yol Haritası</b></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/s%C3%BCr%C3%BCm-v0.2.0-00b4ff" alt="Sürüm v0.2.0">
  <img src="https://img.shields.io/badge/Windows%2010%20%C2%B7%2011-Native%20Rust-dea584" alt="Windows 10/11 Native Rust">
  <img src="https://img.shields.io/badge/Bo%C5%9Fta%20RAM-4.85%20MB%20%C2%B7%20%250%20CPU-22c55e" alt="4.85 MB Boşta RAM, %0 CPU">
  <a href="../LICENSE"><img src="https://img.shields.io/badge/lisans-GPL--2.0--or--later-blue" alt="GPL-2.0-or-later"></a>
  <img src="https://img.shields.io/badge/geli%C5%9Ftirici-Berkan%20%C3%96zkan-8b5cf6" alt="Berkan Özkan">
</p>

<p align="center"><img src="hero-v0.2-tr.png" width="920" alt="rgb4all v0.2.0 Türkçe Web Kontrol Paneli"><br>
<sub>Windows 11 üzerinde çevrimdışı <code>ola</code>, <code>motion</code> ve <code>two.js</code> önizlemesiyle Logitech, NZXT, Colorful ve Corsair donanımlarını yöneten <code>rgb4all v0.2.0</code>.</sub></p>

---

## Neden `rgb4all`? *(Kişisel Bir İhtiyaç Projesi)*

`rgb4all`, **Berkan Özkan** ([berkanozkan@ymail.com](mailto:berkanozkan@ymail.com)) tarafından tamamen **kişisel bir masaüstü ihtiyacından** doğup açık kaynak olarak yayınlanmış bir mühendislik projesidir: Kasada ve masada 4 farklı markanın donanımı bulunduğunda yalnızca ışık rengini ayarlamak için **Logitech G HUB**, **Corsair iCUE 5**, **NZXT CAM** ve **Colorful iGameCenter** uygulamalarını aynı anda çalıştırmak **1.5 – 2.5 GB RAM** tüketiyor ve arka planda 15'ten fazla servis bırakıyordu.

`rgb4all v0.1`, tüm bu yazılımların yerini **`2.89 MB` boyutunda tek bir native Rust çalıştırılabilir dosyası** (`rgb4all.exe`) ile alır. Boşta yalnızca **`4.85 MB` RAM** ve **`%0.0` CPU** harcar; Windows görev çubuğunda (System Tray) sessizce çalışır ve tıklandığında çift dilli (**TR / EN**) kontrol panelini tarayıcıda açar (sekme kapatıldığında arayüz RAM tüketimi **0 MB** olur).

---

## Vizyon: Masaüstünden Odaya ve Tüm Eve

**`rgb4all`** ile temel hedefim, **masaüstü ve dizüstü (laptop) bilgisayarlarda** kullanılan farklı markalara ait RGB donanımların **mümkün olan en düşük kaynak tüketimiyle** (sıfır bloatware, sıfır telemetri) tam bir ahenk içinde çalışmasını sağlamaktır.

Gelecek vizyonumda ise bu uyumu **Home Assistant** üzerinden tüm odaya ve eve yaymak yer alıyor: PC aydınlatmasını **Nanoleaf**, **Philips Hue**, **Govee** gibi farklı üreticilerin akıllı ışık ekosistemleriyle olabildiğince basit bir arayüzde buluşturup tek tıkla ve otomasyonlarla yönetebilmek.

---

## Neler Yapabilirsiniz? (`v0.2.0`)

- **Çoklu marka tek panel** — Klavye, fare, sıvı soğutucu, anakart/kasa ARGB fanları, ekran kartı ve DDR5 RAM aydınlatmasını marka filtreleri ve cihaz bazlı parlaklık kaydırıcılarıyla yönetin.
- **Çevrimdışı glassmorphism arayüz (`ola` + `motion` + `two.js`)** — Canlı interaktif kasa/ekipman önizleme sahnesi, 60 FPS yumuşak RGB/parlaklık geçişleri ve akıcı animasyonlar (sıfır CDN).
- **İşlem Geçmişi (Son 5)** — Bağlı Donanımlar altında tarih/saat damgalı son 5 işlem kaydı (TR / EN).
- **İsteğe Bağlı Akıllı Otomasyon (Varsayılan: KAPALI)** — Ana sayfada **Otomatik Süreç Geçişi** (`DCS.exe`, `FlightSimulator.exe`, `FlightSimulator2024.exe`, `vlc.exe`), **Global Kısayollar** (`Ctrl+Alt+Shift+0..4`) ve **Kilit / Uyku (`Win+L`) Otomatik Karartma** kutucukları; kapalıyken 0 ek thread/CPU harcar.
- **Yeniden Tara, Çakışma Rozeti & Profiller** — Tek tıkla donanım yenileme (`POST /api/devices/refresh`), çalışan üretici RGB yazılımı çakışma uyarısı (`G HUB`, `iCUE`, `CAM`, `iGameCenter` vb.), senaryo ekleme/silme ve JSON `Dışa/İçe Aktar`.
- **Opsiyonel LAN / API Token** — `config.toml` içinde `lan_enabled = false` ile yalnızca `127.0.0.1` dinleme veya `api_token` ile Bearer/`X-API-Token` doğrulaması.
- **Sıfır arayüz RAM yükü** — Görev çubuğundaki özel `rgb4all` simgesine sol tıkladığınızda `http://127.0.0.1:7878` açılır; kapattığınızda arka planda hiçbir tarayıcı/WebView motoru çalışmaz.
- **Çift dil desteği (`TR | EN`)** — Kalıcı Türkçe / İngilizce geçişi (`/?lang=tr`, `/?lang=en`).
- **Kablosuz pil dostu uyku yönetimi** — Kablosuz klavye ve fare uyurken RF paketi gönderip pili tüketmez; cihaz uyandığında HID++ `0x1D4B` olayını pasif yakalayıp rengi ~50 ms içinde otomatik geri yükler.
- **Hazır efektler & sıcaklık reaktif mod** — `Sabit`, `Nefes`, `Gökkuşağı`, `Dalga`, `Kapalı` (*Karartma / Blackout*) ve LibreHardwareMonitor (`:8085`) üzerinden canlı CPU/GPU sıcaklığına göre renk değiştiren `TempReactive` modu.
- **Home Assistant & Deskpanel entegrasyonu** — Dahili JSON REST API ve `/ws` WebSocket yayını ([ha-integration-example.yaml](../ha-integration-example.yaml) şablonu dahil).

---

## Kaynak Tüketimi & Sızıntı (Leak) Testi

6 fiziksel RGB kontrolcünün tamamı bağlıyken Windows 11 Pro x64 üzerinde yapılan canlı ölçüm sonuçları:

| Metrik | 4 Üretici RGB Yazılımı *(Toplam)* | `rgb4all v0.1` *(Saf Rust)* |
| :--- | :--- | :--- |
| **Arka Plan Süreç / Servis Sayısı** | 15+ süreç ve servis | **Tek sessiz `.exe`** (`windows_subsystem`) |
| **Disk / Dosya Boyutu** | ~3.5+ GB kurulum | **`2.89 MB`** tek taşınabilir dosya |
| **Boşta (Idle) RAM Tüketimi** | ~1.5 – 2.5 GB | **`4.85 MB`** Working Set *(Private: `6.45 MB`)* |
| **Yoğun Kullanım Tepe RAM (HTTP + WS + 20 FPS)** | ~1.8 – 2.8 GB | **`17.34 MB`** Working Set |
| **Boşta CPU Kullanımı (Sabit / Kapalı)** | %1.5 – %6.0 sürekli | **`%0.0`** (`tokio::Notify` sıfır döngü uyku) |
| **75 Döngülük Stres & Sızıntı (Leak) Testi** | — | **`238 → 238` handle (`Δ = 0`, sıfır sızıntı)** |

<sub>*Not: Yukarıdaki üretici yazılımı tüketimi 4 marka uygulamasının toplamıdır; 5. ve 6. RGB yazılımı yüklendiğinde RAM ve arka plan servis yükü daha da artacaktır.*</sub>

---

## Desteklenen Markalar & Referans Test Sistemi (`v0.1`)

> [!IMPORTANT]
> **`v0.1` Donanım Kapsamı:** `rgb4all v0.1` şu an **Intel, NVIDIA, Logitech, NZXT, Colorful ve Corsair** marka cihazları desteklemektedir (aşağıdaki referans sistem üzerinde doğrulanmıştır). Sonraki sürümlerde (`v0.2+`) yeni marka/model desteği ve sıfırdan tasarlanan arayüz eklenmesi planlanmaktadır.

### Test Edilen Referans Sistem
- **İşlemci (CPU):** Intel Core i9-14900KF
- **Anakart:** Colorful BATTLE-AX Z790M-PLUS D5
- **Ekran Kartı (GPU):** Colorful iGame GeForce RTX 4080 (16 GB)
- **Bellek (RAM):** 64 GB (2×32 GB) Corsair Vengeance RGB DDR5-6400 (`CMH64GX5M2Y6400C32`)
- **Sıvı Soğutucu (AIO):** NZXT Kraken Elite V2
- **Klavye & Fare:** Logitech G915 TKL Lightspeed & Logitech G903 Lightspeed
- **İşletim Sistemi:** Windows 11 Pro x64

### `v0.1` Desteklenen RGB Kontrolcüleri

| Marka | Model | Veri Yolu / Protokol | Kimlik (VID:PID / Adres) | Özellikler |
| :--- | :--- | :--- | :--- | :--- |
| **Logitech** | **G915 TKL** *(Lightspeed & Kablolu)* | USB HID++ 2.0 (`UP=0xFF00 U=0x0002`, 20B) | `046D:C545`, `046D:C343` | Otomatik `0x8100` Host-Mode kilidi açma, `0x8040` parlaklık, `0x4522` + `0x8071` çift bölge, pasif `0x1D4B` uyanma geri yüklemesi |
| **Logitech** | **G903 Lightspeed** *(Kablosuz & Kablolu)* | USB HID++ 2.0 (`0x8070` / `0x8071`, 20B) | `046D:C539`, `046D:C086` | Sıfır RF uyku koruması, uyanmada otomatik renk geri yükleme, dahili DPI/tuş hafızasını koruma |
| **NZXT** | **Kraken Elite V2** | USB HID (`2024+` 512B Doğrudan `0x26 0x14`) | `1E71:3012` | Pompa halkası ve fan kanallarında doğrudan GRB kontrolü |
| **Colorful** | **BATTLE-AX Z790M-PLUS D5** *(Anakart & Kasa ARGB)* | USB HID (`UP=0xFF01`, `0x88` Pencereli + `0xFF` Commit) | `2F4C:1000` | 140 LED doğrudan ARGB akışı ve 150 ms MCU watchdog keepalive koruması |
| **Colorful** | **iGame GeForce RTX 4080** | NVIDIA NVAPI I2C (`NvAPI_I2CWriteEx`) | PCI Subsys `*7377`, I2C `0x61` | 11 bayt CRC'li V1 paketi; yalnızca Colorful PCI Subsys `0x7377` doğrulamalı |
| **Corsair** | **Vengeance RGB DDR5** | İmzalı `PawnIO` üzerinden Intel I801 SMBus | SMBus `0x18..0x1F` / `0x58..0x5F` | `0x43`/`0x44` kimlik doğrulaması, CRC-8 korumalı 32B blok yazma (`0x31`) + `0x90/0xA0` word fallback |
| **AMD** | **AM4 / AM5 SMBus DRAM** *(Protokol Hazır)* | İmzalı `PawnIO` (`SmbusPIIX4.bin`) üzerinden AMD PIIX4 SMBus | SMBus `0x58..0x5F` (DDR4) / `0x18..0x1F` (DDR5) | Dinamik modül arama, CRC-8 32B blok yazma + `0x90/0xA0` fallback (varsayılan `safe_mode = true`) |
| **MSI** | **Mystic Light Anakartlar** *(Protokol Hazır)* | USB HID (`Report ID 0x52`, 64B / 185B) | `1462:*` | Flash yazımı olmadan çok bölgeli sabit/kapalı kontrol (`save_data = 0x00`) |
| **Razer** | **Chroma Çevre Birimleri** *(Protokol Hazır)* | USB HID (90B / 91B Win Feature Report + XOR CRC) | `1532:*` | Flash yazımı olmadan Extended Matrix (`0x0F/0x02`) ve Standard LED (`0x03/0x03`) |
| **SteelSeries** | **Apex / Rival / Aerox / Arctis** *(Protokol Hazır)* | USB HID (64B Output / Feature Report) | `1038:*` | Klavye, fare ve kulaklıklar için temel sabit/kapalı renk kontrolü |

---

## Hızlı Başlangıç

1. [**Releases**](../../releases) sayfasından en güncel `rgb4all-v0.1.x-windows-x86_64.zip` arşivini indirin ve çıkartın (özel ayar için `config.example.toml` dosyasını `config.toml` olarak kopyalayabilirsiniz).
2. *(İsteğe Bağlı — yalnızca Corsair DDR5 SMBus için)* Resmi imzalı [**PawnIO**](https://pawnio.eu) sürücüsünü kurun, `SmbusI801.bin` modülünü `rgb4all.exe` yanına (veya `C:\Program Files\PawnIO\` içine) koyup `config.toml` içinde `safe_mode = false` yapın ve uygulamayı Yönetici olarak çalıştırın.
3. `rgb4all.exe` dosyasını çalıştırın; pencere açmadan görev çubuğuna yerleşir. Görev çubuğundaki **rgb4all** simgesine sol tıklayarak `http://127.0.0.1:7878` kontrol panelini açın.

> [!NOTE]
> **Windows SmartScreen Uyarısı (İmzasız İkili Dosya):** Sürümler, SignPath Foundation açık kaynak imzalama başvurusu yenilenene kadar şimdilik imzasız yayınlanmaktadır (detaylar: [Issues](https://github.com/Ohannesburger/rgb4all/issues)). Tüm derlemeler GitHub Actions üzerinde şeffaf olarak üretilir; `SHA256SUMS.txt` ile doğrulayıp (`Get-FileHash .\rgb4all.exe -Algorithm SHA256`), uyarıda **Ek bilgi → Yine de çalıştır** seçebilir (veya `Unblock-File .\rgb4all.exe` çalıştırabilirsiniz).

---

## Yol Haritası (`v0.1.x` → `v0.5.0`)

- **`v0.1.0` *(İlk Sürüm)*:** Çekirdek servis, 4 marka (Logitech, NZXT, Colorful, Corsair), gömülü Web UI (`:7878`), System Tray, REST/WS API ve LHM `TempReactive`.
- **`v0.1.1` *(Minor)*:** Atomik `state.json` kalıcılığı, dinamik `PawnIO` keşfi ve anonim HA şablonu.
- **`v0.1.2` *(Minor)*:** G915 TKL Rainbow ve Tray Exit düzeltmesi, 3 örnek senaryo, GitHub ikonu (`Ohannesburger`), pasif **Update Checker**, **Single Instance** kilidi ve `5 MB` **log rotasyonu**.
- **`v0.1.3` *(Minor)*:** Mevcut 4 marka için universal keşif ve kişisel verisiz **`rgb4all diag --export`** JSON raporu.
- **`v0.1.4` *(Minor)*:** **AMD** AM4/AM5 SMBus (`SmbusPIIX4.bin`) ve **MSI Mystic Light** (`VID 1462` USB HID 64/185B) desteği.
- **`v0.1.5` *(Minor)*:** **Razer Chroma** (`VID 1532` 90B HID + XOR CRC) ve **SteelSeries** (`VID 1038` Apex/Rival/Arctis USB HID) desteği.
- **`v0.2.0` *(UI & Akıllı Otomasyon — Güncel)*:** Ortak glassmorphism **Web UI & `rgb4all.com`** — yerel gömülü **`ola`**, **`motion`** ve **`two.js`** (canlı kasa/ekipman önizleme sahnesi) — **İşlem Geçmişi (Son 5)**, **Force Device Refresh**, marka filtreleri, cihaz bazlı parlaklık, profil oluşturma/silme + JSON `Export/Import`, kalıcı `TR/EN` dil tercihi, üretici yazılımı çakışma uyarısı, **Otomatik Süreç Geçişi**, **Global Kısayollar** ve **Kilit / Uyku (`Win+L`) Karartma** (varsayılan **KAPALI**, kapalıyken 0 ek thread), opsiyonel **LAN / API token**, GitHub ikonu ve pasif SemVer Update Checker.
- **`v0.3.0` *(Auto Setup)*:** Kurulum sihirbazı, Windows başlangıç ayarı, isteğe bağlı PawnIO ve çakışan servis tespiti, temiz kaldırıcı (uninstaller), anonim teşhis raporu dışa aktarma ve `winget` hazırlığı (SignPath Foundation imzasıyla birlikte).
- **`v0.4.0` *(Auto Updater)*:** Yeni sürümü indirme, `SHA256SUMS.txt` ve imza doğrulama, yedekli güncelleme ve otomatik yeniden başlatma.
- **`v0.5.0` *(Yerel Windows UI)*:** Arka plan servisiyle entegre, hafif ve yerel Windows masaüstü uygulaması.
- **Düşük Öncelikli:** Gelişmiş Home Assistant MQTT Auto-Discovery & HACS eklentisi *(mevcut REST + WebSocket API zaten aktiftir)*.

---

## Topluluk Desteği: `rgb4all`'ı Birlikte Evrensel Yapalım

`rgb4all` bireysel olarak geliştirilen açık kaynak bir projedir ve piyasadaki tüm RGB donanımlara fiziksel erişimim yok — **paylaşacağınız donanım raporları desteği herkes için büyütmemizi sağlar.**

1. **Cihazlarınızı tarayın (kişisel veri içermez):** PowerShell'de `.\rgb4all.exe scan --probe` veya anonim `rgb4all-diag.json` raporu için `.\rgb4all.exe diag --export` komutunu çalıştırın.
2. **GitHub Issue açın:** [**Issues → New Issue**](https://github.com/Ohannesburger/rgb4all/issues/new) üzerinden cihazın **tam marka/modelini**, `scan --probe` çıktısını (VID/PID & UsagePage) ve kablolu/kablosuz bilgisini paylaşın.
3. **Test edin veya PR gönderin:** Rust geliştiricisiyseniz doğrudan Pull Request açabilir, ya da yeni sürümlerin kendi cihazınızda çalışıp çalışmadığını bildirebilirsiniz.

---

## Marka, Lisans ve Yasal Bildirimler

<p align="center"><img src="../assets/logo-animated.gif" width="320" alt="rgb4all animasyonlu logo"></p>

- **Özgün Eser & Marka Aidiyeti:** `rgb4all` projesi, özgün Rust kaynak kodları, mimarisi ve özel logo/maskot tasarımları **Berkan Özkan** ([berkanozkan@ymail.com](mailto:berkanozkan@ymail.com)) tarafından geliştirilmiş ve markalanmıştır. Kaynak kodu [**GPL-2.0-or-later**](../LICENSE) lisansıyla açıktır; kullanılan açık kaynaklı üçüncü parti kütüphanelerin lisansları [**THIRD_PARTY_NOTICES.md**](../THIRD_PARTY_NOTICES.md) içinde belirtilmiştir. Bu lisanslı üçüncü parti bileşenler haricindeki tüm özgün kod, tasarım ve `rgb4all` markası **© 2026 Berkan Özkan**'a aittir.
- **Donanım Sorumluluk Reddi:** Düşük seviyeli USB HID, GPU I2C ve anakart SMBus erişimi nedeniyle yazılım **"OLDUĞU GİBİ" (AS IS), hiçbir garanti verilmeksizin** sunulur.
