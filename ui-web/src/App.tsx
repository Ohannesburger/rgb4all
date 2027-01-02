import React, { useCallback, useEffect, useRef, useState } from "react";
import {
  AccentPalette,
  BatteryDashboardSnapshot,
  BootstrapInfo,
  DeviceKind,
  FanDashboardSnapshot,
  HaDashboardSnapshot,
  RgbDeviceGroup,
  StatusResponse,
  connectDaemonWs,
  daemonRequest,
  getBootstrap,
  getCachedToken,
  getDeviceGroups,
  saveDeviceGroups,
  stopVendorConflicts,
  updateAutomation,
} from "./lib/api";
import { Lang } from "./lib/i18n";
import { NavTab, SidebarNav, ThemeMode, TopBar } from "./components/TopBar";
import { PreviewStyle } from "./components/RigPreviewStage";
import { RgbPage } from "./pages/RgbPage";
import { DevicesPage } from "./pages/DevicesPage";
import { DeviceDetailPage } from "./pages/DeviceDetailPage";
import { BatteryPage } from "./pages/BatteryPage";
import { FanPage } from "./pages/FanPage";
import { HomePage } from "./pages/HomePage";
import { SettingsPage } from "./pages/SettingsPage";

export const App: React.FC = () => {
  const [activeTab, setActiveTab] = useState<NavTab>("rgb");
  const [sidebarCollapsed, setSidebarCollapsed] = useState<boolean>(() => {
    if (typeof window !== "undefined" && window.innerWidth < 860) return true;
    const saved = localStorage.getItem("rgb4all_sidebar_collapsed");
    return saved === null ? true : saved === "true";
  });
  const [selectedDeviceId, setSelectedDeviceId] = useState<string | null>(null);
  const [deviceKindFilter, setDeviceKindFilter] = useState<DeviceKind | null>(null);
  const [updatedBanner, setUpdatedBanner] = useState<string | null>(null);
  const dismissedUpdatedRef = useRef(false);

  useEffect(() => {
    if (!updatedBanner) return;
    const id = setTimeout(() => {
      dismissedUpdatedRef.current = true;
      setUpdatedBanner(null);
    }, 5000);
    return () => clearTimeout(id);
  }, [updatedBanner]);
  const [lang, setLang] = useState<Lang>(
    () => (localStorage.getItem("rgb4all_lang") as Lang) || "en",
  );
  const [theme, setTheme] = useState<ThemeMode>(
    () => (localStorage.getItem("rgb4all_mode") as ThemeMode) || "dark",
  );
  const [accent, setAccent] = useState<AccentPalette>(
    () => (localStorage.getItem("rgb4all_accent") as AccentPalette) || "irish-green",
  );
  const [previewStyle, setPreviewStyle] = useState<PreviewStyle>(
    () => (localStorage.getItem("rgb4all_preview_style") as PreviewStyle) || "minimal",
  );

  const [bootstrap, setBootstrap] = useState<BootstrapInfo | null>(null);
  const [status, setStatus] = useState<StatusResponse | null>(null);
  const [battery, setBattery] = useState<BatteryDashboardSnapshot | null>(null);
  const [fan, setFan] = useState<FanDashboardSnapshot | null>(null);
  const [ha, setHa] = useState<HaDashboardSnapshot | null>(null);
  const [deviceGroups, setDeviceGroups] = useState<RgbDeviceGroup[]>([]);
  const [serviceLive, setServiceLive] = useState(false);
  const [initialReady, setInitialReady] = useState(false);

  // Sync theme mode + Porsche accent palette on <html>
  useEffect(() => {
    localStorage.setItem("rgb4all_mode", theme);
    localStorage.setItem("rgb4all_accent", accent);
    const apply = () => {
      const resolved =
        theme === "system"
          ? window.matchMedia("(prefers-color-scheme: dark)").matches
            ? "dark"
            : "light"
          : theme;
      document.documentElement.setAttribute("data-mode", resolved);
      document.documentElement.setAttribute("data-accent", accent);
    };
    apply();
    if (theme === "system") {
      const mq = window.matchMedia("(prefers-color-scheme: dark)");
      mq.addEventListener("change", apply);
      return () => mq.removeEventListener("change", apply);
    }
  }, [theme, accent]);

  useEffect(() => {
    localStorage.setItem("rgb4all_lang", lang);
    document.documentElement.lang = lang;
  }, [lang]);

  useEffect(() => {
    localStorage.setItem("rgb4all_sidebar_collapsed", String(sidebarCollapsed));
  }, [sidebarCollapsed]);

  useEffect(() => {
    localStorage.setItem("rgb4all_preview_style", previewStyle);
  }, [previewStyle]);

  // Harden WebView2: disable default browser context menu & accidental refresh/print/zoom shortcuts
  useEffect(() => {
    const onContextMenu = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable)
      ) {
        return;
      }
      e.preventDefault();
    };
    const onKeyDown = (e: KeyboardEvent) => {
      const key = e.key.toLowerCase();
      if (
        e.key === "F5" ||
        ((e.ctrlKey || e.metaKey) && (key === "r" || key === "p" || key === "f")) ||
        (e.altKey && (e.key === "ArrowLeft" || e.key === "ArrowRight"))
      ) {
        e.preventDefault();
      }
    };
    const onWheel = (e: WheelEvent) => {
      if (e.ctrlKey) e.preventDefault();
    };
    window.addEventListener("contextmenu", onContextMenu);
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("wheel", onWheel, { passive: false });
    return () => {
      window.removeEventListener("contextmenu", onContextMenu);
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("wheel", onWheel);
    };
  }, []);

  // Auto-collapse sidebar below 860px
  useEffect(() => {
    const onResize = () => {
      if (window.innerWidth < 860) setSidebarCollapsed(true);
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  const loadBootstrap = useCallback(async () => {
    try {
      const info = await getBootstrap();
      setBootstrap(info);
      if (info.launch_mode === "setup") {
        setActiveTab("settings");
      } else if (info.launch_mode.startsWith("updated:") && !dismissedUpdatedRef.current) {
        setUpdatedBanner(info.launch_mode.slice("updated:".length));
      }
    } catch {
      // Ignore outside Tauri
    }
    const groups = await getDeviceGroups();
    setDeviceGroups(groups);
  }, []);

  const refreshAll = useCallback(async () => {
    let st: StatusResponse;
    try {
      st = await daemonRequest<StatusResponse>("GET", "/api/status");
      setStatus(st);
      setServiceLive(true);
    } catch {
      setServiceLive(false);
      return;
    }

    const batteryReq = st.plugins?.battery_installed
      ? daemonRequest<BatteryDashboardSnapshot>("GET", "/api/plugins/battery")
      : Promise.resolve(null);
    const fanReq = st.plugins?.fan_installed
      ? daemonRequest<FanDashboardSnapshot>("GET", "/api/plugins/fan")
      : Promise.resolve(null);
    const haReq = st.plugins?.ha_installed
      ? daemonRequest<HaDashboardSnapshot>("GET", "/api/plugins/ha")
      : Promise.resolve(null);

    const [b, f, h] = await Promise.allSettled([batteryReq, fanReq, haReq]);
    if (b.status === "fulfilled") setBattery(b.value);
    if (f.status === "fulfilled") setFan(f.value);
    if (h.status === "fulfilled") setHa(h.value);
  }, []);

  useEffect(() => {
    let cancelled = false;
    void Promise.allSettled([loadBootstrap(), refreshAll()]).then(() => {
      if (!cancelled) setInitialReady(true);
    });
    const timer = setInterval(() => void refreshAll(), 6000);
    return () => {
      cancelled = true;
      clearInterval(timer);
    };
  }, [loadBootstrap, refreshAll]);

  // WebSocket real-time updates with automatic polling fallback
  const wsToken = getCachedToken();
  useEffect(() => {
    if (!initialReady) return;
    const daemonUrl = bootstrap?.daemon_url || "http://127.0.0.1:7878";
    const disconnect = connectDaemonWs(daemonUrl, wsToken, () => {
      void refreshAll();
    });
    return disconnect;
  }, [initialReady, bootstrap?.daemon_url, wsToken, refreshAll]);

  async function togglePower() {
    const next = !(status?.master_power ?? true);
    await daemonRequest("POST", "/api/power", { on: next });
    void refreshAll();
  }

  async function blackout() {
    await daemonRequest("POST", "/api/power", { on: false });
    void refreshAll();
  }

  async function handleSaveGroups(next: RgbDeviceGroup[]) {
    const saved = await saveDeviceGroups(next);
    setDeviceGroups(saved);
  }

  async function handleStopConflicts() {
    try {
      await stopVendorConflicts();
      await daemonRequest("POST", "/api/devices/refresh");
      void refreshAll();
    } catch {
      // Fallback: ignore outside Tauri
    }
  }

  function handleSetLang(next: Lang) {
    setLang(next);
    void updateAutomation({ language: next }).catch(() => {});
  }

  const selectedDevice = status?.devices.find((d) => d.info.id === selectedDeviceId) ?? null;
  const version = status?.version || bootstrap?.version || "0.8.6-beta.7";

  return (
    <div className="h-screen flex flex-col overflow-hidden" style={{ backgroundColor: "var(--bg-canvas)" }}>
      {/* Unified full-width frameless TopBar */}
      <TopBar
        activeTab={activeTab}
        onSelectTab={(tab) => {
          setActiveTab(tab);
          setSelectedDeviceId(null);
        }}
        lang={lang}
        serviceLive={serviceLive}
        sidebarCollapsed={sidebarCollapsed}
        onToggleSidebar={() => setSidebarCollapsed((c) => !c)}
        batteryInstalled={Boolean(battery?.config.installed)}
        fanInstalled={Boolean(fan?.config.installed)}
        haInstalled={Boolean(ha?.config.installed)}
        conflicts={status?.conflicts ?? []}
        onStopConflicts={() => void handleStopConflicts()}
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
          <button
            type="button"
            onClick={() => {
              dismissedUpdatedRef.current = true;
              setUpdatedBanner(null);
            }}
            className="ui-target-44 font-semibold cursor-pointer"
          >
            ✕
          </button>
        </div>
      )}

      {/* Fluid Sidebar + Animated Main Page below TopBar */}
      <div className="flex-1 flex min-h-0 overflow-hidden">
        <SidebarNav
          activeTab={activeTab}
          onSelectTab={(tab) => {
            setActiveTab(tab);
            setSelectedDeviceId(null);
          }}
          lang={lang}
          collapsed={sidebarCollapsed}
          batteryInstalled={Boolean(battery?.config.installed)}
          fanInstalled={Boolean(fan?.config.installed)}
          haInstalled={Boolean(ha?.config.installed)}
          version={version}
        />

        <main key={activeTab} className="flex-1 overflow-y-auto min-w-0 page-enter">
          {activeTab === "rgb" && (
            <RgbPage
              lang={lang}
              devices={status?.devices ?? []}
              profiles={status?.profiles ?? []}
              activeProfile={status?.active_profile}
              masterPower={status?.master_power ?? true}
              history={status?.history ?? []}
              deviceGroups={deviceGroups}
              haEntities={ha?.entities ?? []}
              previewStyle={previewStyle}
              onSaveGroups={handleSaveGroups}
              onTogglePower={() => void togglePower()}
              onBlackout={() => void blackout()}
              onRefresh={() => void refreshAll()}
              onSelectDevice={(id) => {
                setSelectedDeviceId(id);
                setActiveTab("devices");
              }}
              onSelectKind={(kind) => {
                setDeviceKindFilter(kind);
                setSelectedDeviceId(null);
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
                initialKindFilter={deviceKindFilter}
                onClearKindFilter={() => setDeviceKindFilter(null)}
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
            <HomePage
              lang={lang}
              snapshot={ha}
              profiles={status?.profiles ?? []}
              onRefresh={() => void refreshAll()}
            />
          )}

          {activeTab === "settings" && (
            <SettingsPage
              lang={lang}
              onSetLang={handleSetLang}
              theme={theme}
              onSetTheme={setTheme}
              accent={accent}
              onSetAccent={setAccent}
              previewStyle={previewStyle}
              onSetPreviewStyle={setPreviewStyle}
              serviceLive={serviceLive}
              bootstrap={bootstrap}
              status={status}
              onReloadBootstrap={() => void loadBootstrap()}
              onRefreshStatus={() => void refreshAll()}
            />
          )}
        </main>
      </div>
    </div>
  );
};

export default App;
