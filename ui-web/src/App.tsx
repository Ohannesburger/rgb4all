import React, { useCallback, useEffect, useState } from "react";
import {
  BatteryDashboardSnapshot,
  BootstrapInfo,
  FanDashboardSnapshot,
  HaDashboardSnapshot,
  StatusResponse,
  daemonRequest,
  getBootstrap,
} from "./lib/api";
import { Lang } from "./lib/i18n";
import { NavTab, ThemeMode, TopBar } from "./components/TopBar";
import { RgbPage } from "./pages/RgbPage";
import { DevicesPage } from "./pages/DevicesPage";
import { DeviceDetailPage } from "./pages/DeviceDetailPage";
import { BatteryPage } from "./pages/BatteryPage";
import { FanPage } from "./pages/FanPage";
import { HomePage } from "./pages/HomePage";
import { SettingsPage } from "./pages/SettingsPage";

export const App: React.FC = () => {
  const [activeTab, setActiveTab] = useState<NavTab>("rgb");
  const [selectedDeviceId, setSelectedDeviceId] = useState<string | null>(null);
  const [updatedBanner, setUpdatedBanner] = useState<string | null>(null);
  const [lang, setLang] = useState<Lang>(
    () => (localStorage.getItem("rgb4all_lang") as Lang) || "en",
  );
  const [theme, setTheme] = useState<ThemeMode>(
    () => (localStorage.getItem("rgb4all_theme") as ThemeMode) || "system",
  );

  const [bootstrap, setBootstrap] = useState<BootstrapInfo | null>(null);
  const [status, setStatus] = useState<StatusResponse | null>(null);
  const [battery, setBattery] = useState<BatteryDashboardSnapshot | null>(null);
  const [fan, setFan] = useState<FanDashboardSnapshot | null>(null);
  const [ha, setHa] = useState<HaDashboardSnapshot | null>(null);
  const [serviceLive, setServiceLive] = useState(false);

  useEffect(() => {
    localStorage.setItem("rgb4all_theme", theme);
    const apply = () => {
      const resolved =
        theme === "system"
          ? window.matchMedia("(prefers-color-scheme: dark)").matches
            ? "dark"
            : "light"
          : theme;
      document.documentElement.setAttribute("data-theme", resolved);
    };
    apply();
    if (theme === "system") {
      const mq = window.matchMedia("(prefers-color-scheme: dark)");
      mq.addEventListener("change", apply);
      return () => mq.removeEventListener("change", apply);
    }
  }, [theme]);

  useEffect(() => {
    localStorage.setItem("rgb4all_lang", lang);
  }, [lang]);

  const loadBootstrap = useCallback(async () => {
    try {
      const info = await getBootstrap();
      setBootstrap(info);
      if (info.launch_mode === "setup") {
        setActiveTab("settings");
      } else if (info.launch_mode.startsWith("updated:")) {
        setUpdatedBanner(info.launch_mode.slice("updated:".length));
      }
    } catch {
      // Ignore outside Tauri
    }
  }, []);

  const refreshAll = useCallback(async () => {
    try {
      const st = await daemonRequest<StatusResponse>("GET", "/api/status");
      setStatus(st);
      setServiceLive(true);
    } catch {
      setServiceLive(false);
    }

    const [b, f, h] = await Promise.allSettled([
      daemonRequest<BatteryDashboardSnapshot>("GET", "/api/plugins/battery"),
      daemonRequest<FanDashboardSnapshot>("GET", "/api/plugins/fan"),
      daemonRequest<HaDashboardSnapshot>("GET", "/api/plugins/ha"),
    ]);
    if (b.status === "fulfilled") setBattery(b.value);
    if (h.status === "fulfilled") setHa(h.value);
    if (f.status === "fulfilled") setFan(f.value);
  }, []);

  useEffect(() => {
    void loadBootstrap();
    void refreshAll();
    const timer = setInterval(() => void refreshAll(), 3000);
    return () => clearInterval(timer);
  }, [loadBootstrap, refreshAll]);

  async function togglePower() {
    const next = !(status?.master_power ?? true);
    await daemonRequest("POST", "/api/power", { on: next });
    void refreshAll();
  }

  async function blackout() {
    await daemonRequest("POST", "/api/power", { on: false });
    void refreshAll();
  }

  const selectedDevice = status?.devices.find((d) => d.info.id === selectedDeviceId) ?? null;

  return (
    <div className="h-screen flex flex-col overflow-hidden">
      <TopBar
        activeTab={activeTab}
        onSelectTab={(tab) => {
          setActiveTab(tab);
          setSelectedDeviceId(null);
        }}
        lang={lang}
        onToggleLang={() => setLang((l) => (l === "en" ? "tr" : "en"))}
        theme={theme}
        onCycleTheme={() =>
          setTheme((m) => (m === "system" ? "dark" : m === "dark" ? "light" : "system"))
        }
        masterPower={status?.master_power ?? true}
        onTogglePower={() => void togglePower()}
        onBlackout={() => void blackout()}
        serviceLive={serviceLive}
        batteryInstalled={Boolean(battery?.config.installed)}
        fanInstalled={Boolean(fan?.config.installed)}
        haInstalled={Boolean(ha?.config.installed)}
        version={status?.version || bootstrap?.version || "0.8.4-beta.2"}
      />

      {updatedBanner && (
        <div
          className="px-4 py-2 text-xs border-b flex items-center justify-between"
          style={{
            backgroundColor: "var(--accent-soft)",
            borderColor: "var(--accent)",
          }}
        >
          <span>
            {lang === "tr"
              ? `rgb4all ${updatedBanner} sürümüne başarıyla güncellendi.`
              : `rgb4all updated to ${updatedBanner}.`}
          </span>
          <button onClick={() => setUpdatedBanner(null)} className="font-semibold cursor-pointer">
            ✕
          </button>
        </div>
      )}

      <main className="flex-1 overflow-y-auto">
        {activeTab === "rgb" && (
          <RgbPage
            lang={lang}
            devices={status?.devices ?? []}
            profiles={status?.profiles ?? []}
            activeProfile={status?.active_profile}
            lhm={status?.lhm}
            onRefresh={() => void refreshAll()}
            onSelectDevice={(id) => {
              setSelectedDeviceId(id);
              setActiveTab("devices");
            }}
          />
        )}

        {activeTab === "devices" &&
          (selectedDevice ? (
            <DeviceDetailPage
              lang={lang}
              device={selectedDevice}
              onBack={() => setSelectedDeviceId(null)}
              onRefresh={() => void refreshAll()}
            />
          ) : (
            <DevicesPage
              lang={lang}
              devices={status?.devices ?? []}
              batteries={battery?.devices ?? []}
              onRefresh={() => void daemonRequest("POST", "/api/devices/refresh").then(refreshAll)}
              onSelectDevice={(id) => setSelectedDeviceId(id)}
            />
          ))}

        {activeTab === "battery" && (
          <BatteryPage lang={lang} snapshot={battery} onRefresh={() => void refreshAll()} />
        )}

        {activeTab === "fan" && (
          <FanPage lang={lang} snapshot={fan} onRefresh={() => void refreshAll()} />
        )}

        {activeTab === "home" && (
          <HomePage lang={lang} snapshot={ha} onRefresh={() => void refreshAll()} />
        )}

        {activeTab === "settings" && (
          <SettingsPage
            lang={lang}
            onSetLang={setLang}
            theme={theme}
            onSetTheme={setTheme}
            bootstrap={bootstrap}
            liveTrayStyle={status?.tray_icon_style}
            onReloadBootstrap={() => void loadBootstrap()}
            onRefreshStatus={() => void refreshAll()}
          />
        )}
      </main>
    </div>
  );
};

export default App;
