use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    Tr,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Tr => "tr",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "tr" | "tr-tr" => Some(Lang::Tr),
            "en" | "en-us" | "en-gb" => Some(Lang::En),
            _ => None,
        }
    }
}

/// Detect the user's preferred OS/locale language (Turkish if Windows UI language or LANG starts with `tr`).
pub fn detect_default_lang() -> Lang {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // Primary language ID for Turkish (LANG_TURKISH = 0x1F)
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        if (lang_id & 0x03FF) == 0x1F {
            return Lang::Tr;
        }
    }

    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            if val.to_ascii_lowercase().starts_with("tr") {
                return Lang::Tr;
            }
        }
    }
    Lang::En
}

pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        (Lang::En, "subtitle") => "Unified Multi-Vendor Hardware Hub — RGB, Fan & Pump Control, Wireless Battery & Home Assistant",
        (Lang::Tr, "subtitle") => "Birleşik Çoklu Marka Donanım Merkezi — RGB, Fan & Pompa Kontrolü, Kablosuz Pil & Home Assistant",

        (Lang::En, "perf_pill") => "Service ~6 MB · UI ~60 MB",
        (Lang::Tr, "perf_pill") => "Servis ~6 MB · UI ~60 MB",

        (Lang::En, "perf_tooltip") => {
            "Background rgb4all service uses ~5-7 MB RAM (0% idle CPU). Native OpenGL desktop UI uses ~55-60 MB additional RAM only while open (0 MB when closed)."
        }
        (Lang::Tr, "perf_tooltip") => {
            "Arka plan rgb4all servisi ~5-7 MB RAM (%0 boşta CPU) harcar. Native OpenGL masaüstü arayüzü yalnızca açıkken ~55-60 MB ek RAM kullanır; pencere kapatıldığında 0 MB olur."
        }

        (Lang::En, "daemon_online") => "Service Active",
        (Lang::Tr, "daemon_online") => "Servis Aktif",

        (Lang::En, "daemon_offline") => "Service Offline",
        (Lang::Tr, "daemon_offline") => "Servis Kapalı",

        (Lang::En, "daemon_offline_hint") => {
            "Background rgb4all service (:7878) is not reachable. Start it locally or check the URL/token."
        }
        (Lang::Tr, "daemon_offline_hint") => {
            "Arka plandaki rgb4all servisine (:7878) ulaşılamıyor. Yerelden başlatın veya adres/token bilgisini kontrol edin."
        }

        (Lang::En, "btn_start_daemon") => "Start Service",
        (Lang::Tr, "btn_start_daemon") => "Servisi Başlat",

        (Lang::En, "chk_auto_start_daemon") => "Run rgb4all background service when opening UI",
        (Lang::Tr, "chk_auto_start_daemon") => "Arayüz açıldığında rgb4all arka plan servisini çalıştır",

        (Lang::En, "desc_auto_start_daemon") => "Automatically starts the local background service (:7878) whenever you open rgb4all",
        (Lang::Tr, "desc_auto_start_daemon") => "rgb4all penceresini açtığınızda arka plan servisi kapalıysa otomatik başlatır",

        (Lang::En, "chk_start_with_windows") => "Start rgb4all with Windows",
        (Lang::Tr, "chk_start_with_windows") => "Windows açılışında rgb4all'u otomatik başlat",

        (Lang::En, "desc_start_with_windows") => "Launches the ~6 MB background tray service automatically when you sign in to Windows",
        (Lang::Tr, "desc_start_with_windows") => "Windows açıldığında ~6 MB arka plan tepsi servisini otomatik çalıştırır",

        (Lang::En, "blackout") => "Blackout",
        (Lang::Tr, "blackout") => "Karart",

        (Lang::En, "power_on") => "Power: ON",
        (Lang::Tr, "power_on") => "Güç: Açık",

        (Lang::En, "power_off") => "Power: OFF",
        (Lang::Tr, "power_off") => "Güç: Kapalı",

        (Lang::En, "hdr_preview") => "Live Hardware Preview",
        (Lang::Tr, "hdr_preview") => "Canlı Donanım Önizlemesi",

        (Lang::En, "preview_active") => "Live",
        (Lang::Tr, "preview_active") => "Canlı",

        (Lang::En, "preview_off") => "Blackout",
        (Lang::Tr, "preview_off") => "Karartıldı",

        (Lang::En, "rig_hint") => "Hover or click a component to highlight it",
        (Lang::Tr, "rig_hint") => "Vurgulamak için bir bileşenin üzerine gel veya tıkla",

        (Lang::En, "hdr_profiles") => "Profiles",
        (Lang::Tr, "hdr_profiles") => "Profiller",

        (Lang::En, "btn_new_profile") => "+ New",
        (Lang::Tr, "btn_new_profile") => "+ Yeni",

        (Lang::En, "btn_export") => "Export",
        (Lang::Tr, "btn_export") => "Dışa Aktar",

        (Lang::En, "btn_import") => "Import",
        (Lang::Tr, "btn_import") => "İçe Aktar",

        (Lang::En, "btn_save") => "Save",
        (Lang::Tr, "btn_save") => "Kaydet",

        (Lang::En, "btn_cancel") => "Cancel",
        (Lang::Tr, "btn_cancel") => "İptal",

        (Lang::En, "btn_close") => "Close",
        (Lang::Tr, "btn_close") => "Kapat",

        (Lang::En, "browse_exe") => "Browse .exe...",
        (Lang::Tr, "browse_exe") => ".exe Seç...",

        (Lang::En, "add_rule") => "+ Add Rule",
        (Lang::Tr, "add_rule") => "+ Kural Ekle",

        (Lang::En, "add_hotkey") => "+ Add Hotkey",
        (Lang::Tr, "add_hotkey") => "+ Kısayol Ekle",

        (Lang::En, "set_web_ui_addr") => "Set Web UI Address",
        (Lang::Tr, "set_web_ui_addr") => "Web UI Adresini Ayarla",

        (Lang::En, "installed_idle") => "Installed (idle)",
        (Lang::Tr, "installed_idle") => "Kurulu (boşta)",

        (Lang::En, "prof_name_ph") => "Scenario name",
        (Lang::Tr, "prof_name_ph") => "Senaryo adı",

        (Lang::En, "hdr_master") => "Master Control (All Devices)",
        (Lang::Tr, "hdr_master") => "Genel Kontrol (Tüm Cihazlar)",

        (Lang::En, "lbl_color") => "Color",
        (Lang::Tr, "lbl_color") => "Renk",

        (Lang::En, "lbl_brightness") => "Brightness",
        (Lang::Tr, "lbl_brightness") => "Parlaklık",

        (Lang::En, "lbl_speed") => "Speed",
        (Lang::Tr, "lbl_speed") => "Geçiş Hızı",

        (Lang::En, "lbl_effect") => "Effect",
        (Lang::Tr, "lbl_effect") => "Efekt",

        (Lang::En, "apply_all") => "Apply to All",
        (Lang::Tr, "apply_all") => "Tümüne Uygula",

        (Lang::En, "hdr_automation") => "Smart Automation (Default: OFF)",
        (Lang::Tr, "hdr_automation") => "Akıllı Otomasyon (Varsayılan: KAPALI)",

        (Lang::En, "auto_cpu_note") => "0 extra threads when off",
        (Lang::Tr, "auto_cpu_note") => "Kapalıyken 0 ek thread",

        (Lang::En, "auto_active_note") => "Watcher active (low CPU)",
        (Lang::Tr, "auto_active_note") => "İzleyici aktif (düşük CPU)",

        (Lang::En, "lbl_auto_switch") => "Process Auto-Switch",
        (Lang::Tr, "lbl_auto_switch") => "Otomatik Süreç Geçişi",

        (Lang::En, "desc_auto_switch") => "DCS.exe, FlightSimulator.exe, vlc.exe",
        (Lang::Tr, "desc_auto_switch") => "DCS.exe, FlightSimulator.exe, vlc.exe",

        (Lang::En, "lbl_hotkeys") => "Global Hotkeys",
        (Lang::Tr, "lbl_hotkeys") => "Global Kısayollar",

        (Lang::En, "desc_hotkeys") => "Ctrl+Alt+Shift+0..4 (Power & Profiles)",
        (Lang::Tr, "desc_hotkeys") => "Ctrl+Alt+Shift+0..4 (Güç & Profiller)",

        (Lang::En, "lbl_lock_blackout") => "Lock / Sleep Auto-Blackout",
        (Lang::Tr, "lbl_lock_blackout") => "Kilit / Uyku Otomatik Karartma",

        (Lang::En, "desc_lock_blackout") => "Dim on Win+L / sleep, restore on wake",
        (Lang::Tr, "desc_lock_blackout") => "Win+L / uykuda karart, uyanınca aç",

        (Lang::En, "lbl_hw_offload") => "Hardware Offload (0% RF / CPU)",
        (Lang::Tr, "lbl_hw_offload") => "Donanım İçi Efektler (%0 RF / CPU)",

        (Lang::En, "desc_hw_offload") => "Upload Breathing & Rainbow to Logitech 0x8071 chip (may prevent multi-device RGB sync or cause slower response)",
        (Lang::Tr, "desc_hw_offload") => {
            "Breathing & Rainbow efektlerini çipe yükle (RGB cihazlar arası senkron çalışmayı engelleyebilir veya yavaş tepkimeye sebep olabilir)"
        }

        (Lang::En, "hw_offload_badge") => "HW Chip",
        (Lang::Tr, "hw_offload_badge") => "Donanım Çipi",

        (Lang::En, "on") => "ON",
        (Lang::Tr, "on") => "AÇIK",

        (Lang::En, "off") => "OFF",
        (Lang::Tr, "off") => "KAPALI",

        (Lang::En, "hdr_devices") => "Connected Hardware",
        (Lang::Tr, "hdr_devices") => "Bağlı Donanımlar",

        (Lang::En, "lbl_refresh") => "Force Refresh",
        (Lang::Tr, "lbl_refresh") => "Yeniden Tara",

        (Lang::En, "filter_all") => "All",
        (Lang::Tr, "filter_all") => "Tümü",

        (Lang::En, "zones") => "zone(s)",
        (Lang::Tr, "zones") => "bölge",

        (Lang::En, "dev_on") => "On",
        (Lang::Tr, "dev_on") => "Açık",

        (Lang::En, "dev_off") => "Off",
        (Lang::Tr, "dev_off") => "Kapalı",

        (Lang::En, "no_devices") => "No RGB devices detected yet.",
        (Lang::Tr, "no_devices") => "Henüz RGB cihazı algılanmadı.",

        (Lang::En, "hdr_history") => "Process History (Last 5)",
        (Lang::Tr, "hdr_history") => "İşlem Geçmişi (Son 5)",

        (Lang::En, "history_empty") => "No activity yet.",
        (Lang::Tr, "history_empty") => "Henüz işlem kaydı yok.",

        (Lang::En, "conflict_prefix") => "Conflict:",
        (Lang::Tr, "conflict_prefix") => "Çakışma:",

        (Lang::En, "sec_local") => "Local Only",
        (Lang::Tr, "sec_local") => "Yalnızca Yerel",

        (Lang::En, "sec_lan") => "LAN (No Token)",
        (Lang::Tr, "sec_lan") => "LAN (Token Yok)",

        (Lang::En, "sec_token") => "Token Auth",
        (Lang::Tr, "sec_token") => "Token Korumalı",

        (Lang::En, "eff_Static") => "Static",
        (Lang::Tr, "eff_Static") => "Sabit (Static)",

        (Lang::En, "eff_Breathing") => "Breathing",
        (Lang::Tr, "eff_Breathing") => "Nefes (Breathing)",

        (Lang::En, "eff_ColorPulse") => "Color Pulse",
        (Lang::Tr, "eff_ColorPulse") => "Çift Renk Nabız",

        (Lang::En, "eff_Rainbow") => "Rainbow",
        (Lang::Tr, "eff_Rainbow") => "Gökkuşağı (Rainbow)",

        (Lang::En, "eff_SpectrumCycle") => "Spectrum Cycle",
        (Lang::Tr, "eff_SpectrumCycle") => "Spektrum Döngü",

        (Lang::En, "eff_Wave") => "Wave",
        (Lang::Tr, "eff_Wave") => "Dalga (Wave)",

        (Lang::En, "eff_Cyberpunk") => "Cyberpunk",
        (Lang::Tr, "eff_Cyberpunk") => "Cyberpunk",

        (Lang::En, "eff_Aurora") => "Aurora",
        (Lang::Tr, "eff_Aurora") => "Kuzey Işıkları (Aurora)",

        (Lang::En, "eff_Sunset") => "Sunset",
        (Lang::Tr, "eff_Sunset") => "Gün Batımı (Sunset)",

        (Lang::En, "eff_Candle") => "Candle / Fire",
        (Lang::Tr, "eff_Candle") => "Mum / Ateş",

        (Lang::En, "eff_Strobe") => "Strobe",
        (Lang::Tr, "eff_Strobe") => "Flaş (Strobe)",

        (Lang::En, "eff_Police") => "Police Siren",
        (Lang::Tr, "eff_Police") => "Polis Sireni",

        (Lang::En, "eff_TempReactive") => "Temp Reactive (LHM)",
        (Lang::Tr, "eff_TempReactive") => "Sıcaklık Reaktif (LHM)",

        (Lang::En, "eff_ScreenAmbience") => "Screen Ambience (DXGI)",
        (Lang::Tr, "eff_ScreenAmbience") => "Ekran Ambiyansı (DXGI)",

        (Lang::En, "eff_Off") => "Off",
        (Lang::Tr, "eff_Off") => "Kapalı (Off)",

        (Lang::En, "lbl_more_presets") => "More Presets & Colors",
        (Lang::Tr, "lbl_more_presets") => "Diğer Hazır Profil & Renkler",

        (Lang::En, "preset_select_ph") => "Select preset...",
        (Lang::Tr, "preset_select_ph") => "Hazır profil seç...",

        (Lang::En, "lbl_quick_colors") => "Global Default Colors",
        (Lang::Tr, "lbl_quick_colors") => "Varsayılan Genel Renkler",

        (Lang::En, "sig_roadmap") => {
            "Open-source multi-vendor Rust RGB controller · v0.6.3 Unified Exe"
        }
        (Lang::Tr, "sig_roadmap") => {
            "Açık kaynak çok markalı Rust RGB kontrolcüsü · v0.6.3 Tek Exe"
        }

        (Lang::En, "daemon_card_title") => "Background Service & Interface",
        (Lang::Tr, "daemon_card_title") => "Arka Plan Servisi ve Arayüz",

        (Lang::En, "uninstall_msi_hint") => {
            "To uninstall rgb4all cleanly, run uninstall.exe inside the installation folder or remove it from Windows Settings > Apps."
        }
        (Lang::Tr, "uninstall_msi_hint") => {
            "rgb4all'u temiz kaldırmak için kurulum klasöründeki uninstall.exe dosyasını çalıştırın veya Windows Ayarlar > Uygulamalar'dan kaldırın."
        }

        (Lang::En, "nav_dashboard") => "RGB Studio",
        (Lang::Tr, "nav_dashboard") => "RGB Stüdyo",

        (Lang::En, "nav_battery") => "Battery",
        (Lang::Tr, "nav_battery") => "Pil",

        (Lang::En, "nav_fan") => "Fans & Cooling",
        (Lang::Tr, "nav_fan") => "Fan & Soğutma",

        (Lang::En, "nav_ha") => "Home Assistant",
        (Lang::Tr, "nav_ha") => "Home Assistant",

        (Lang::En, "refresh") => "Refresh",
        (Lang::Tr, "refresh") => "Yenile",

        (Lang::En, "plugin_needs_install") => "(Needs to be installed)",
        (Lang::Tr, "plugin_needs_install") => "(Kurulum gerekli)",

        (Lang::En, "plugin_installed") => "Installed",
        (Lang::Tr, "plugin_installed") => "Kurulu",

        (Lang::En, "plugin_not_installed") => "Not installed (0% background overhead)",
        (Lang::Tr, "plugin_not_installed") => "Kurulu değil (%0 arka plan yükü)",

        (Lang::En, "plugin_install_btn") => "Install Plugin",
        (Lang::Tr, "plugin_install_btn") => "Eklentiyi Kur",

        (Lang::En, "plugin_uninstall_btn") => "Uninstall",
        (Lang::Tr, "plugin_uninstall_btn") => "Kaldır",

        (Lang::En, "plugins_card_title") => "Add-on Plugins (Optional Modules)",
        (Lang::Tr, "plugins_card_title") => "Ek Modüller / Eklentiler (İsteğe Bağlı)",

        (Lang::En, "bat_title") => "Wireless Battery Dashboard",
        (Lang::Tr, "bat_title") => "Kablosuz Pil Takip Paneli",

        (Lang::En, "bat_desc") => "Wireless peripheral battery monitor: live %, mV voltage, Smart Sleep state, 24h drain history & tray tooltip summary.",
        (Lang::Tr, "bat_desc") => "Kablosuz çevre birimi pil takibi: canlı %, mV voltaj, akıllı uyku algılama, 24 saatlik tüketim grafiği ve tepsi özeti.",

        (Lang::En, "bat_settings_title") => "Power & Battery Settings",
        (Lang::Tr, "bat_settings_title") => "Güç & Pil Ayarları",

        (Lang::En, "bat_empty") => "No wireless peripherals detected yet. Click Refresh or wake your mouse/keyboard.",
        (Lang::Tr, "bat_empty") => "Henüz kablosuz cihaz algılanmadı. Yenile'ye basın veya farenizi/klavyenizi uyandırın.",

        (Lang::En, "fan_title") => "Fan & Pump Control",
        (Lang::Tr, "fan_title") => "Fan ve Pompa Kontrolü",

        (Lang::En, "fan_desc") => "Thermal curve & mix engine: NVIDIA NVAPI, NZXT Kraken HID, and PawnIO Super I/O with BIOS/Auto fail-safe.",
        (Lang::Tr, "fan_desc") => "Termal eğri ve mix motoru: NVIDIA NVAPI, NZXT Kraken HID ve BIOS/Auto korumalı PawnIO Super I/O.",

        (Lang::En, "fan_settings_title") => "Fan Control Settings & Fail-Safe",
        (Lang::Tr, "fan_settings_title") => "Fan Kontrol Ayarları ve Güvenlik",

        (Lang::En, "fan_readonly_badge") => "Read-Only Monitoring (Safe)",
        (Lang::Tr, "fan_readonly_badge") => "Salt Okunur İzleme (Güvenli)",

        (Lang::En, "fan_active_badge") => "Active Fan Control",
        (Lang::Tr, "fan_active_badge") => "Aktif Fan Kontrolü",

        (Lang::En, "fan_reset_auto") => "Reset All to BIOS / Auto",
        (Lang::Tr, "fan_reset_auto") => "Tümünü BIOS / Otomatiğe Döndür",

        (Lang::En, "fan_import_btn") => "Import FanControl (.json)",
        (Lang::Tr, "fan_import_btn") => "FanControl (.json) İçe Aktar",

        (Lang::En, "nav_devices") => "Hardware",
        (Lang::Tr, "nav_devices") => "Donanım",

        (Lang::En, "nav_profiles") => "Profiles",
        (Lang::Tr, "nav_profiles") => "Profiller",

        (Lang::En, "nav_automation") => "Automation",
        (Lang::Tr, "nav_automation") => "Otomasyon",

        (Lang::En, "nav_system") => "Settings",
        (Lang::Tr, "nav_system") => "Ayarlar",

        (Lang::En, "btn_browse") => "Browse...",
        (Lang::Tr, "btn_browse") => "Gözat...",

        (Lang::En, "done_title") => "All done",
        (Lang::Tr, "done_title") => "Kurulum Tamamlandı",

        (Lang::En, "done_show_details") => "Show details",
        (Lang::Tr, "done_show_details") => "Detayları göster",

        (Lang::En, "done_hide_details") => "Hide details",
        (Lang::Tr, "done_hide_details") => "Detayları gizle",

        (Lang::En, "done_open_log") => "Open log file",
        (Lang::Tr, "done_open_log") => "Günlük dosyasını aç",

        (Lang::En, "done_open_app") => "Open rgb4all",
        (Lang::Tr, "done_open_app") => "rgb4all'u Aç",

        (Lang::En, "updates_card_title") => "Software Updates",
        (Lang::Tr, "updates_card_title") => "Yazılım Güncellemeleri",

        (Lang::En, "updates_card_desc") => {
            "Checks GitHub Releases, verifies SHA-256 checksums, and updates the unified rgb4all.exe while preserving your settings."
        }
        (Lang::Tr, "updates_card_desc") => {
            "GitHub sürümlerini kontrol eder, SHA-256 doğrulaması yapar ve ayarlarınızı koruyarak tekil rgb4all.exe dosyasını günceller."
        }

        (Lang::En, "updates_download_msi") => "Download .msi Installer",
        (Lang::Tr, "updates_download_msi") => ".msi Kurulum Dosyasını İndir",

        (Lang::En, "check_updates") => "Check Updates",
        (Lang::Tr, "check_updates") => "Güncelleme Kontrol",

        (Lang::En, "up_to_date") => "Up to date",
        (Lang::Tr, "up_to_date") => "Güncel",

        (Lang::En, "update_available") => "New update available",
        (Lang::Tr, "update_available") => "Yeni güncelleme mevcut",

        (Lang::En, "update_now") => "Update Now",
        (Lang::Tr, "update_now") => "Şimdi Güncelle",

        (Lang::En, "updating") => "Updating...",
        (Lang::Tr, "updating") => "Güncelleniyor...",

        (Lang::En, "tok_title") => "API Token Required",
        (Lang::Tr, "tok_title") => "API Token Gerekli",

        (Lang::En, "tok_desc") => "Enter the configured rgb4all API token to unlock control.",
        (Lang::Tr, "tok_desc") => {
            "Kontrol panelini açmak için yapılandırılmış rgb4all API token değerini girin."
        }

        (Lang::En, "tok_unlock") => "Unlock",
        (Lang::Tr, "tok_unlock") => "Kilidi Aç",

        (Lang::En, "tok_btn") => "API Token",
        (Lang::Tr, "tok_btn") => "API Token",

        (Lang::En, "import_title") => "Import / Export Profiles (JSON)",
        (Lang::Tr, "import_title") => "Profilleri İçe / Dışa Aktar (JSON)",

        (Lang::En, "import_apply") => "Import JSON",
        (Lang::Tr, "import_apply") => "JSON İçe Aktar",

        (Lang::En, "export_save_file") => "Save rgb4all-profiles.json",
        (Lang::Tr, "export_save_file") => "rgb4all-profiles.json Kaydet",

        (Lang::En, "load_from_file") => "Load from rgb4all-profiles.json",
        (Lang::Tr, "load_from_file") => "rgb4all-profiles.json Yükle",

        (Lang::En, "btn_settings") => "Settings",
        (Lang::Tr, "btn_settings") => "Ayarlar",

        (Lang::En, "settings_title") => "rgb4all Settings & Setup",
        (Lang::Tr, "settings_title") => "rgb4all Ayarlar & Kurulum",

        (Lang::En, "settings_sec_general") => "GENERAL, LANGUAGE & CONNECTION",
        (Lang::Tr, "settings_sec_general") => "GENEL, DİL & BAĞLANTI",

        (Lang::En, "settings_sec_install") => "INSTALLATION, DRIVERS & UNINSTALLER",
        (Lang::Tr, "settings_sec_install") => "KURULUM, SÜRÜCÜLER & KALDIRMA",

        (Lang::En, "settings_lbl_lang") => "Interface Language:",
        (Lang::Tr, "settings_lbl_lang") => "Arayüz Dili:",

        (Lang::En, "settings_lbl_uimode") => "User Interface Style Selection:",
        (Lang::Tr, "settings_lbl_uimode") => "Kullanıcı Arayüzü Stili Seçimi:",

        (Lang::En, "settings_use_win_ui") => "Classic UI",
        (Lang::Tr, "settings_use_win_ui") => "Klasik UI",

        (Lang::En, "settings_use_modern_ui") => "Modern UI (HeroUI)",
        (Lang::Tr, "settings_use_modern_ui") => "Modern UI (HeroUI)",

        (Lang::En, "settings_use_web_ui") => "Web UI (:7878)",
        (Lang::Tr, "settings_use_web_ui") => "Web UI (:7878)",

        (Lang::En, "settings_uimode_hint") => {
            "Modern UI (HeroUI) opens by default. Select a different style and click Restart to Apply."
        }
        (Lang::Tr, "settings_uimode_hint") => {
            "Modern UI (HeroUI) varsayılan olarak açılır. Farklı bir stil seçip Uygulamak için Yeniden Başlat'a tıklayın."
        }

        (Lang::En, "settings_lbl_tray_icon") => "System Tray Icon:",
        (Lang::Tr, "settings_lbl_tray_icon") => "Sistem Tepsisi İkonu:",

        (Lang::En, "tray_style_white") => "Mono White",
        (Lang::Tr, "tray_style_white") => "Beyaz (Mono)",

        (Lang::En, "tray_style_cyan") => "Mono Cyan",
        (Lang::Tr, "tray_style_cyan") => "Camgöbeği (Mono)",

        (Lang::En, "tray_style_color") => "Color Mascot",
        (Lang::Tr, "tray_style_color") => "Renkli Maskot",

        (Lang::En, "hdr_non_rgb_devices") => "PERIPHERALS & NON-RGB DEVICES",
        (Lang::Tr, "hdr_non_rgb_devices") => "ÇEVRE BİRİMLERİ & NON-RGB CİHAZLAR",

        (Lang::En, "trademark_disclaimer") => {
            "All product names, logos, and brands mentioned in rgb4all are the property of their respective owners and are used solely for hardware identification and compatibility purposes. rgb4all is an independent open-source project and is not affiliated with, endorsed by, or sponsored by any of the mentioned manufacturers."
        }
        (Lang::Tr, "trademark_disclaimer") => {
            "rgb4all içinde adı geçen tüm ürün adları, logolar ve ticari markalar ilgili sahiplerinin mülkiyetindedir ve yalnızca donanım tanımlama ve uyumluluk amacıyla kullanılmaktadır. rgb4all bağımsız bir açık kaynak projesidir; adı geçen üreticilerle herhangi bir bağlantısı, onayı veya sponsorluğu yoktur."
        }

        (Lang::En, "settings_lbl_net") => "Network & Auth:",
        (Lang::Tr, "settings_lbl_net") => "Ağ & Kimlik Doğrulama:",

        (Lang::En, "settings_lbl_ram") => "Resource Usage:",
        (Lang::Tr, "settings_lbl_ram") => "Kaynak Kullanımı:",

        (Lang::En, "btn_setup") => "Setup",
        (Lang::Tr, "btn_setup") => "Kurulum",

        (Lang::En, "setup_title") => "rgb4all Setup & Uninstaller",
        (Lang::Tr, "setup_title") => "rgb4all Kurulum & Kaldırma Merkezi",

        (Lang::En, "setup_subtitle") => {
            "Install rgb4all + native UI to Windows, register Installed Apps uninstaller, and manage startup."
        }
        (Lang::Tr, "setup_subtitle") => {
            "rgb4all servisini ve masaüstü arayüzünü Windows'a kurun, Yüklü Uygulamalar kaydını ve başlangıç görevini yönetin."
        }

        (Lang::En, "setup_status_installed") => "Installed",
        (Lang::Tr, "setup_status_installed") => "Kurulu",

        (Lang::En, "setup_status_portable") => "Portable (Not Installed)",
        (Lang::Tr, "setup_status_portable") => "Taşınabilir (Kurulu Değil)",

        (Lang::En, "setup_startup_on") => "Startup: Active",
        (Lang::Tr, "setup_startup_on") => "Başlangıç: Aktif",

        (Lang::En, "setup_startup_off") => "Startup: Off",
        (Lang::Tr, "setup_startup_off") => "Başlangıç: Kapalı",

        (Lang::En, "setup_reg_ok") => "Windows Apps: Registered",
        (Lang::Tr, "setup_reg_ok") => "Windows Uygulamalar: Kayıtlı",

        (Lang::En, "setup_reg_no") => "Windows Apps: Unregistered",
        (Lang::Tr, "setup_reg_no") => "Windows Uygulamalar: Kayıtsız",

        (Lang::En, "setup_dir_lbl") => "Install Directory:",
        (Lang::Tr, "setup_dir_lbl") => "Kurulum Dizini:",

        (Lang::En, "setup_user_dir") => "User (%LOCALAPPDATA%)",
        (Lang::Tr, "setup_user_dir") => "Kullanıcı (%LOCALAPPDATA%)",

        (Lang::En, "setup_sys_dir") => "System (%ProgramFiles%)",
        (Lang::Tr, "setup_sys_dir") => "Sistem (%ProgramFiles%)",

        (Lang::En, "setup_opt_startup") => "Run rgb4all background service on Windows logon",
        (Lang::Tr, "setup_opt_startup") => "Windows açılışında rgb4all arka plan servisini otomatik başlat",

        (Lang::En, "setup_opt_startmenu") => "Create Start Menu shortcuts (rgb4all & Uninstall)",
        (Lang::Tr, "setup_opt_startmenu") => "Başlat Menüsü kısayollarını oluştur (rgb4all & Kaldır)",

        (Lang::En, "setup_opt_desktop") => "Create Desktop shortcut",
        (Lang::Tr, "setup_opt_desktop") => "Masaüstü kısayolu oluştur",

        (Lang::En, "setup_opt_conflicts") => "Stop conflicting vendor RGB lighting services",
        (Lang::Tr, "setup_opt_conflicts") => "Çakışan üretici RGB aydınlatma servislerini durdur",

        (Lang::En, "setup_opt_keep_cfg") => "Keep config.toml & state.json when uninstalling",
        (Lang::Tr, "setup_opt_keep_cfg") => "Kaldırırken config.toml ve state.json ayarlarını koru",

        (Lang::En, "setup_btn_install") => "Install / Update Now",
        (Lang::Tr, "setup_btn_install") => "Şimdi Kur / Güncelle",

        (Lang::En, "setup_btn_uninstall") => "Uninstall rgb4all",
        (Lang::Tr, "setup_btn_uninstall") => "rgb4all'u Kaldır",

        (Lang::En, "setup_btn_fix_conflicts") => "Stop Vendor Conflicts",
        (Lang::Tr, "setup_btn_fix_conflicts") => "Çakışmaları Durdur",

        (Lang::En, "setup_btn_close") => "Close",
        (Lang::Tr, "setup_btn_close") => "Kapat",

        (Lang::En, "setup_admin_ok") => "Admin: Active",
        (Lang::Tr, "setup_admin_ok") => "Yönetici: Aktif",

        (Lang::En, "setup_admin_no") => "Admin: Standard User",
        (Lang::Tr, "setup_admin_no") => "Yönetici: Standart Kullanıcı",

        (Lang::En, "setup_admin_note") => {
            "Administrator privileges are recommended (and required for Program Files, elevated PawnIO startup task, and stopping vendor services). Please open the UI as Administrator before installing."
        }
        (Lang::Tr, "setup_admin_note") => {
            "Kurulum işleminin (özellikle Program Files, yüksek yetkili PawnIO başlangıç görevi ve üretici servislerini durdurma) sorunsuz yapılabilmesi için UI Yönetici Olarak açılmalıdır."
        }

        (Lang::En, "setup_btn_relaunch_admin") => "Restart UI as Administrator",
        (Lang::Tr, "setup_btn_relaunch_admin") => "UI'ı Yönetici Olarak Yeniden Başlat",

        (Lang::En, "setup_ram_note") => {
            "Memory note: Background service idles at ~5-7 MB RAM; opening the native desktop UI uses ~55-60 MB extra GPU/window RAM and drops back to 0 MB when closed."
        }
        (Lang::Tr, "setup_ram_note") => {
            "Bellek notu: Arka plan servisi ~5-7 MB RAM harcar; masaüstü UI penceresi açıkken ~55-60 MB ek RAM kullanır, kapatıldığında 0 MB'a düşer."
        }

        _ => "?",
    }
}

pub fn localize_profile_name(lang: Lang, name: &str) -> &str {
    match (lang, name) {
        (Lang::Tr, "Work") => "Çalışma (Work)",
        (Lang::Tr, "Gaming") => "Oyun (Gaming)",
        (Lang::Tr, "Cinema") => "Sinema (Cinema)",
        (Lang::Tr, "AI Load") => "AI Yükü (AI Load)",
        (Lang::Tr, "Night") => "Gece (Night)",
        (Lang::Tr, "Off") => "Kapalı (Off)",
        (Lang::Tr, "Rainbow") => "Gökkuşağı (Rainbow)",
        (Lang::Tr, "Cyan") => "Camgöbeği (Cyan)",
        (Lang::Tr, "Full Green") => "Tam Yeşil",
        (Lang::Tr, "Full Blue") => "Tam Mavi",
        (Lang::Tr, "Purple") => "Mor",
        (Lang::Tr, "Orange") => "Turuncu",
        (Lang::Tr, "Yellow") => "Sarı",
        (Lang::Tr, "Magenta") => "Magenta",
        (Lang::Tr, "Turquoise") => "Turkuaz",
        (Lang::Tr, "Emerald") => "Zümrüt Yeşili",
        (Lang::Tr, "Gold") => "Altın Sarısı",
        (Lang::Tr, "Crimson") => "Kızıl",
        (Lang::Tr, "Sakura Pink") => "Sakura Pembe",
        (Lang::Tr, "Warm White") => "Sıcak Beyaz",
        (Lang::Tr, "Aurora") => "Kuzey Işıkları",
        (Lang::Tr, "Sunset") => "Gün Batımı",
        (Lang::Tr, "Fire") => "Ateş",
        (Lang::Tr, "Spectrum") => "Spektrum",
        (Lang::Tr, "Police") => "Polis Sireni",
        (Lang::En, "Tam Kırmızı") => "Full Red",
        (Lang::En, "Tam Beyaz") => "Full White",
        _ => name,
    }
}

pub fn localize_history_kind(lang: Lang, kind: &str) -> String {
    match (lang, kind.to_ascii_lowercase().as_str()) {
        (Lang::Tr, "device") => "CİHAZ".into(),
        (Lang::Tr, "profile") => "PROFİL".into(),
        (Lang::Tr, "effect") => "EFEKT".into(),
        (Lang::Tr, "power") => "GÜÇ".into(),
        (Lang::Tr, "refresh") => "YENİLE".into(),
        (Lang::Tr, "automation") => "OTOM.".into(),
        (Lang::Tr, "system") => "SİSTEM".into(),
        (_, other) => other.to_ascii_uppercase(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tr_and_en_keys_resolve_cleanly() {
        let keys = [
            "subtitle",
            "daemon_online",
            "daemon_offline",
            "btn_start_daemon",
            "hdr_preview",
            "hdr_profiles",
            "hdr_master",
            "hdr_automation",
            "hdr_devices",
            "hdr_history",
            "eff_ScreenAmbience",
            "update_now",
            "tok_title",
            "nav_dashboard",
            "nav_battery",
            "nav_fan",
            "plugin_needs_install",
            "bat_title",
            "fan_title",
            "nav_devices",
            "nav_profiles",
            "nav_automation",
            "nav_system",
            "done_title",
            "done_show_details",
            "done_open_log",
            "done_open_app",
            "btn_browse",
            "btn_close",
            "browse_exe",
            "add_rule",
            "add_hotkey",
            "set_web_ui_addr",
            "installed_idle",
        ];
        for k in keys {
            assert_ne!(tr(Lang::En, k), "?", "missing EN key {k}");
            assert_ne!(tr(Lang::Tr, k), "?", "missing TR key {k}");
        }
    }

    #[test]
    fn lang_from_code_parses_variants() {
        assert_eq!(Lang::from_code("tr"), Some(Lang::Tr));
        assert_eq!(Lang::from_code("TR-tr"), Some(Lang::Tr));
        assert_eq!(Lang::from_code("en"), Some(Lang::En));
        assert_eq!(Lang::from_code("fr"), None);
    }

    #[test]
    fn turkish_builtin_profiles_translate_to_english() {
        assert_eq!(localize_profile_name(Lang::En, "Tam Kırmızı"), "Full Red");
        assert_eq!(localize_profile_name(Lang::En, "Tam Beyaz"), "Full White");
        assert_eq!(localize_profile_name(Lang::Tr, "Tam Kırmızı"), "Tam Kırmızı");
    }
}
