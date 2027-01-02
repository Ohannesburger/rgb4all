import React, { useEffect, useState } from "react";
import {
  Check,
  FileDown,
  FolderOpen,
  Plus,
  RefreshCw,
  ShieldAlert,
  Trash2,
  Upload,
} from "lucide-react";
import {
  AccentPalette,
  BootstrapInfo,
  HotkeyBinding,
  PORSCHE_ACCENTS,
  ProcessRule,
  SetupStatus,
  StatusResponse,
  UiMode,
  UpdateCheckResponse,
  daemonRequest,
  exportAllSettingsJson,
  getUpdateStatus,
  importAllSettingsJson,
  pickFile,
  probeSetupStatus,
  relaunchAsAdmin,
  restartUi,
  runInstall,
  runUninstall,
  saveDownloadFile,
  setAutostart,
  setDaemonConnection,
  setRunAsAdmin,
  setSmbusSafeMode,
  setTrayIconStyle,
  startLocalDaemon,
  stopLocalDaemon,
  stopVendorConflicts,
  updateAutomation,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";
import { ThemeMode } from "../components/TopBar";
import { PreviewStyle } from "../components/RigPreviewStage";

interface SettingsPageProps {
  lang: Lang;
  onSetLang: (l: Lang) => void;
  theme: ThemeMode;
  onSetTheme: (t: ThemeMode) => void;
  accent: AccentPalette;
  onSetAccent: (a: AccentPalette) => void;
  previewStyle: PreviewStyle;
  onSetPreviewStyle: (s: PreviewStyle) => void;
  serviceLive: boolean;
  bootstrap: BootstrapInfo | null;
  status: StatusResponse | null;
  onReloadBootstrap: () => void;
  onRefreshStatus: () => void;
}

export const SettingsPage: React.FC<SettingsPageProps> = ({
  lang,
  onSetLang,
  theme,
  onSetTheme,
  accent,
  onSetAccent,
  previewStyle,
  onSetPreviewStyle,
  serviceLive,
  bootstrap,
  status,
  onReloadBootstrap,
  onRefreshStatus,
}) => {
  const t = strings[lang];
  const [includeBeta, setIncludeBeta] = useState(true);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResponse | null>(null);
  const [updating, setUpdating] = useState(false);
  const [updateProgress, setUpdateProgress] = useState(0);
  const [updateStepText, setUpdateStepText] = useState("");
  const [reportSavedPath, setReportSavedPath] = useState<string | null>(null);
  const [generatingReport, setGeneratingReport] = useState(false);
  const [noticeObj, setNoticeObj] = useState<{ id: number; text: string } | null>(null);
  const notice = noticeObj?.text ?? null;
  const setNotice = (msg: string | null) =>
    setNoticeObj(msg ? { id: Date.now(), text: msg } : null);

  useEffect(() => {
    if (!noticeObj) return;
    const id = setTimeout(() => setNoticeObj(null), 5000);
    return () => clearTimeout(id);
  }, [noticeObj]);

  const [daemonUrlInput, setDaemonUrlInput] = useState(
    bootstrap?.daemon_url || "http://127.0.0.1:7878",
  );
  const [apiTokenInput, setApiTokenInput] = useState("");
  const [setupStatus, setSetupStatus] = useState<SetupStatus | null>(null);
  const [keepConfigOnUninstall, setKeepConfigOnUninstall] = useState(true);

  // Automation controls
  const [newProc, setNewProc] = useState("");
  const [newProcProfile, setNewProcProfile] = useState("Gaming");
  const [newHkMods, setNewHkMods] = useState("Ctrl+Alt");
  const [newHkKey, setNewHkKey] = useState("F9");
  const [newHkAction, setNewHkAction] = useState("TOGGLE_POWER");

  const activeTray = status?.tray_icon_style ?? bootstrap?.tray_icon_style ?? "mono_white";
  const initialUiMode: UiMode = status?.preferred_ui ?? "modern";
  const [selectedUiMode, setSelectedUiMode] = useState<UiMode>(initialUiMode);
  useEffect(() => {
    if (status?.preferred_ui) setSelectedUiMode(status.preferred_ui);
  }, [status?.preferred_ui]);
  const profileNames = Array.from(
    new Set([
      "Gaming",
      "Rainbow",
      "Spectrum",
      "Cinema",
      "Work",
      "Red",
      ...(status?.profiles.map((p) => p.name) ?? []),
    ]),
  );

  useEffect(() => {
    void probeSetupStatus().then((st) => {
      if (st) setSetupStatus(st);
    });
  }, []);

  async function patchAuto(patch: Parameters<typeof updateAutomation>[0]) {
    await updateAutomation(patch);
    onRefreshStatus();
  }

  async function checkUpdates() {
    const res = await daemonRequest<UpdateCheckResponse>(
      "GET",
      `/api/update/check?include_beta=${includeBeta ? "true" : "false"}`,
    );
    setUpdateInfo(res);
  }

  async function applyUpdate(forceStable = false) {
    setUpdating(true);
    setUpdateProgress(10);
    setUpdateStepText(lang === "tr" ? "Güncelleme kontrol ediliyor..." : "Checking release...");
    const pollId = setInterval(() => {
      void getUpdateStatus()
        .then((st) => {
          if (st.pct > 0) setUpdateProgress(st.pct);
          if (st.status) setUpdateStepText(st.status);
        })
        .catch(() => {});
    }, 450);
    try {
      await daemonRequest("POST", "/api/update/apply", {
        include_beta: forceStable ? false : includeBeta,
        force_stable: forceStable,
      });
      setUpdateProgress(100);
      setUpdateStepText(lang === "tr" ? "Tamamlandı, yeniden başlatılıyor..." : "Completed, restarting...");
    } catch (e) {
      setNotice(String(e));
    } finally {
      clearInterval(pollId);
      setUpdating(false);
    }
  }

  async function generateReport() {
    setGeneratingReport(true);
    try {
      const res = await daemonRequest<{ path?: string }>("POST", "/api/hardware/report", {});
      const msg = res.path
        ? lang === "tr"
          ? `Donanım raporu oluşturuldu: ${res.path}`
          : `Hardware report saved: ${res.path}`
        : lang === "tr"
          ? "Donanım raporu oluşturuldu."
          : "Hardware report generated.";
      setReportSavedPath(msg);
      setNotice(msg);
    } catch (e) {
      setNotice(String(e));
    } finally {
      setGeneratingReport(false);
    }
  }

  async function handleSaveConnection() {
    try {
      await setDaemonConnection(daemonUrlInput, apiTokenInput || null);
      setNotice(`Web UI Address set to ${daemonUrlInput}`);
      onReloadBootstrap();
      onRefreshStatus();
    } catch (e) {
      setNotice(String(e));
    }
  }

  async function handleBrowseExe() {
    const picked = await pickFile("Select Application (.exe)", ["exe"]);
    if (picked?.path) {
      const base = picked.path.split(/[\\/]/).pop() ?? picked.path;
      setNewProc(base);
    }
  }

  async function handleAddProcessRule() {
    const proc = newProc.trim();
    if (!proc) return;
    const next: ProcessRule[] = [...(status?.process_rules ?? []), { process: proc, profile: newProcProfile }];
    await patchAuto({ process_rules: next });
    setNewProc("");
  }

  async function handleAddHotkey() {
    const next: HotkeyBinding[] = [
      ...(status?.hotkeys ?? []),
      { mods: newHkMods, key: newHkKey, action: newHkAction },
    ];
    await patchAuto({ hotkeys: next });
  }

  async function handleExportSettings() {
    try {
      const data = await exportAllSettingsJson();
      const out = await saveDownloadFile("rgb4all-settings.json", JSON.stringify(data, null, 2));
      setNotice(`Exported settings: ${out}`);
    } catch (e) {
      setNotice(String(e));
    }
  }

  async function handleImportSettings() {
    try {
      const picked = await pickFile("Import Settings JSON", ["json"]);
      if (picked?.content) {
        const parsed = JSON.parse(picked.content) as Record<string, unknown>;
        await importAllSettingsJson(parsed);
        setNotice("Imported settings successfully.");
        onRefreshStatus();
      }
    } catch (e) {
      setNotice(String(e));
    }
  }

  async function handleRunInstall() {
    if (!setupStatus) return;
    try {
      const rep = await runInstall({
        target_dir: setupStatus.target_dir,
        enable_startup: true,
        create_start_menu: true,
        create_desktop_shortcut: true,
        stop_conflicts: false,
      });
      setNotice(rep.summary);
      const next = await probeSetupStatus();
      if (next) setSetupStatus(next);
    } catch (e) {
      setNotice(String(e));
    }
  }

  async function handleRunUninstall() {
    if (!setupStatus) return;
    try {
      const msg = await runUninstall({
        target_dir: setupStatus.target_dir,
        keep_config: keepConfigOnUninstall,
      });
      setNotice(msg);
    } catch (e) {
      setNotice(String(e));
    }
  }

  const versionStr = status?.version || bootstrap?.version || "0.8.6-beta.6";

  return (
    <div className="page-fluid space-y-3.5">
      {notice && (
        <div
          className="fixed top-16 right-5 z-50 max-w-md hero-card px-4 py-2.5 text-xs flex items-center justify-between gap-3 shadow-xl"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--accent)", borderWidth: "1.5px" }}
        >
          <span className="break-all">{notice}</span>
          <button type="button" onClick={() => setNotice(null)} className="ui-target-44 cursor-pointer font-bold shrink-0">
            ✕
          </button>
        </div>
      )}

      {/* 1. Appearance & Porsche Iconic Accent Palettes (ONLY here) */}
      <section className="hero-card p-4 space-y-3">
        <h2 className="text-sm font-bold">{t.appearanceTitle}</h2>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <div className="text-xs mb-2" style={{ color: "var(--text-secondary)" }}>
              {t.themeLabel}
            </div>
            <div className="flex gap-2">
              {(["system", "dark", "light"] as const).map((mode) => (
                <button
                  key={mode}
                  type="button"
                  onClick={() => onSetTheme(mode)}
                  className="flex-1 min-h-[44px] rounded-xl text-xs font-semibold border cursor-pointer"
                  style={{
                    backgroundColor: theme === mode ? "var(--accent)" : "var(--bg-elevated)",
                    color: theme === mode ? "var(--accent-fg)" : "var(--text-primary)",
                    borderColor: "var(--border-hairline)",
                  }}
                >
                  {mode === "system" ? t.themeSystem : mode === "dark" ? t.themeDark : t.themeLight}
                </button>
              ))}
            </div>
          </div>

          <div>
            <div className="text-xs mb-2" style={{ color: "var(--text-secondary)" }}>
              {t.languageLabel}
            </div>
            <div className="flex gap-2">
              {(["en", "tr"] as const).map((l) => (
                <button
                  key={l}
                  type="button"
                  onClick={() => onSetLang(l)}
                  className="flex-1 min-h-[44px] rounded-xl text-xs font-semibold border cursor-pointer"
                  style={{
                    backgroundColor: lang === l ? "var(--accent)" : "var(--bg-elevated)",
                    color: lang === l ? "var(--accent-fg)" : "var(--text-primary)",
                    borderColor: "var(--border-hairline)",
                  }}
                >
                  {l === "en" ? "English" : "Türkçe"}
                </button>
              ))}
            </div>
          </div>
        </div>

        {/* 8 Porsche Iconic Colours */}
        <div className="pt-3 border-t" style={{ borderColor: "var(--border-hairline)" }}>
          <div className="text-xs mb-2" style={{ color: "var(--text-secondary)" }}>
            {t.accentPalette}
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
            {PORSCHE_ACCENTS.map((p) => {
              const active = accent === p.id;
              return (
                <button
                  key={p.id}
                  type="button"
                  onClick={() => onSetAccent(p.id)}
                  className="min-h-[44px] px-3 rounded-xl border text-xs font-semibold flex items-center gap-2.5 cursor-pointer transition-colors"
                  style={{
                    backgroundColor: active ? "var(--accent-soft)" : "var(--bg-elevated)",
                    borderColor: active ? "var(--accent)" : "var(--border-hairline)",
                  }}
                >
                  <span
                    className="w-5 h-5 rounded-full border shrink-0 flex items-center justify-center"
                    style={{ backgroundColor: p.swatch, borderColor: "rgba(128,128,128,0.4)" }}
                  >
                    {active && (
                      <Check
                        size={12}
                        strokeWidth={3}
                        color={p.id === "carrara-white" || p.id === "chalk" || p.id === "racing-yellow" ? "#111827" : "#ffffff"}
                      />
                    )}
                  </span>
                  <span className="truncate">{p.label}</span>
                </button>
              );
            })}
          </div>
        </div>

        {/* Tray Icon Style */}
        <div className="pt-3 border-t" style={{ borderColor: "var(--border-hairline)" }}>
          <div className="text-xs mb-2" style={{ color: "var(--text-secondary)" }}>
            {t.trayIconStyle}
          </div>
          <div className="flex flex-wrap gap-2">
            {(
              [
                { id: "mono_white", label: t.trayWhite },
                { id: "mono_cyan", label: t.trayCyan },
                { id: "color_mascot", label: t.trayColor },
              ] as const
            ).map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() =>
                  void setTrayIconStyle(item.id).then(() => {
                    onReloadBootstrap();
                    onRefreshStatus();
                  })
                }
                className="flex-1 min-w-[120px] min-h-[44px] rounded-xl text-xs font-semibold border cursor-pointer"
                style={{
                  backgroundColor: activeTray === item.id ? "var(--accent)" : "var(--bg-elevated)",
                  color: activeTray === item.id ? "var(--accent-fg)" : "var(--text-primary)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                {item.label}
              </button>
            ))}
          </div>
        </div>

        {/* User Interface Style Selection (moved inside Appearance & Theme, directly below System Tray Icon) */}
        <div className="pt-3 border-t" style={{ borderColor: "var(--border-hairline)" }}>
          <div className="text-xs mb-2" style={{ color: "var(--text-secondary)" }}>
            {t.defaultTrayUi}
          </div>
          <div className="flex flex-wrap items-center gap-2">
            {(
              [
                { id: "windows", label: t.uiWindows },
                { id: "modern", label: t.uiModern },
                { id: "web", label: t.uiWeb },
              ] as const
            ).map((m) => (
              <button
                key={m.id}
                type="button"
                onClick={() => setSelectedUiMode(m.id)}
                className="flex-1 min-w-[120px] min-h-[44px] rounded-xl text-xs font-semibold border cursor-pointer"
                style={{
                  backgroundColor: selectedUiMode === m.id ? "var(--accent)" : "var(--bg-elevated)",
                  color: selectedUiMode === m.id ? "var(--accent-fg)" : "var(--text-primary)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                {m.label}
              </button>
            ))}
            {selectedUiMode !== initialUiMode && (
              <button
                type="button"
                onClick={() => void restartUi(selectedUiMode)}
                className="min-h-[44px] px-4 rounded-xl text-xs font-bold border cursor-pointer whitespace-nowrap"
                style={{
                  backgroundColor: "var(--warning-soft)",
                  borderColor: "var(--warning)",
                  color: "var(--warning)",
                }}
              >
                {t.restartToApply}
              </button>
            )}
          </div>
        </div>

        {/* Live Hardware Preview Style */}
        <div className="pt-3 border-t" style={{ borderColor: "var(--border-hairline)" }}>
          <div className="text-xs mb-2" style={{ color: "var(--text-secondary)" }}>
            {lang === "tr" ? "Donanım Önizleme Stili" : "Hardware Preview Style"}
          </div>
          <div className="flex flex-wrap gap-2">
            {(
              [
                {
                  id: "isometric",
                  label: lang === "tr" ? "Detaylı İzometrik" : "Detailed Isometric",
                },
                {
                  id: "minimal",
                  label: lang === "tr" ? "Minimal Düz" : "Minimal Flat",
                },
              ] as const
            ).map((opt) => (
              <button
                key={opt.id}
                type="button"
                onClick={() => onSetPreviewStyle(opt.id)}
                className="flex-1 min-w-[140px] min-h-[44px] rounded-xl text-xs font-semibold border cursor-pointer"
                style={{
                  backgroundColor: previewStyle === opt.id ? "var(--accent)" : "var(--bg-elevated)",
                  color: previewStyle === opt.id ? "var(--accent-fg)" : "var(--text-primary)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>
      </section>

      {/* 5. Unified Service, Updates & Diagnostics */}
      <section className="hero-card p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-sm font-bold">
            {lang === "tr" ? "Servis, Güncellemeler & Tanılama" : "Service, Updates & Diagnostics"}
          </h2>
          {setupStatus && (
            <div className="flex flex-wrap gap-1.5 font-mono text-[11px]">
              <span className="px-2 py-0.5 rounded-full border" style={{ borderColor: "var(--border-hairline)" }}>
                {setupStatus.installed ? "Installed" : "Portable"}
              </span>
              <span className="px-2 py-0.5 rounded-full border" style={{ borderColor: "var(--border-hairline)" }}>
                PawnIO: {setupStatus.pawnio_found ? "OK" : "No"}
              </span>
              <span className="px-2 py-0.5 rounded-full border" style={{ borderColor: "var(--border-hairline)" }}>
                LHM: {setupStatus.lhm_found ? "OK" : "No"}
              </span>
            </div>
          )}
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-3 gap-2.5 text-xs">
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <span>{t.startWithWindows}</span>
            <button
              type="button"
              className="pill-toggle shrink-0"
              data-on={bootstrap?.autostart ? "true" : "false"}
              onClick={() => void setAutostart(!bootstrap?.autostart).then(onReloadBootstrap)}
            />
          </div>
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <span>{t.alwaysRunAsAdmin}</span>
            <button
              type="button"
              className="pill-toggle shrink-0"
              data-on={setupStatus?.run_as_admin_compat ? "true" : "false"}
              onClick={() =>
                void setRunAsAdmin(!setupStatus?.run_as_admin_compat)
                  .then(() => probeSetupStatus().then((s) => s && setSetupStatus(s)))
                  .catch((e) => setNotice(String(e)))
              }
            />
          </div>
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <span>{t.includeBeta}</span>
            <button
              type="button"
              className="pill-toggle shrink-0"
              data-on={includeBeta ? "true" : "false"}
              onClick={() => setIncludeBeta((v) => !v)}
            />
          </div>
        </div>

        <div className="flex flex-wrap gap-2 pt-3 border-t" style={{ borderColor: "var(--border-hairline)" }}>
          {serviceLive ? (
            <button
              type="button"
              onClick={() =>
                void stopLocalDaemon()
                  .then(() => {
                    setNotice(lang === "tr" ? "Arka plan servisi durduruldu." : "Background service stopped.");
                    onRefreshStatus();
                  })
                  .catch((e) => setNotice(String(e)))
              }
              className="min-h-[44px] px-3.5 rounded-xl text-xs font-bold cursor-pointer"
              style={{ backgroundColor: "var(--accent-neg, var(--danger))", color: "#ffffff" }}
            >
              {lang === "tr" ? "Servisi Durdur" : "Stop Service"}
            </button>
          ) : (
            <button
              type="button"
              onClick={() =>
                void startLocalDaemon()
                  .then(() => {
                    setNotice(lang === "tr" ? "Arka plan servisi başlatıldı." : "Background service started.");
                    onRefreshStatus();
                  })
                  .catch((e) => setNotice(String(e)))
              }
              className="min-h-[44px] px-3.5 rounded-xl text-xs font-bold cursor-pointer"
              style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
            >
              {t.startService}
            </button>
          )}
          <button
            type="button"
            onClick={() =>
              void stopVendorConflicts()
                .then((m) => {
                  setNotice(m);
                  onRefreshStatus();
                })
                .catch((e) => setNotice(String(e)))
            }
            className="hero-ctrl px-3.5 text-xs font-semibold cursor-pointer"
          >
            {t.stopConflicts}
          </button>
          {setupStatus && !setupStatus.is_elevated && (
            <button
              type="button"
              onClick={() => void relaunchAsAdmin("--modern-ui").catch((e) => setNotice(String(e)))}
              className="hero-ctrl px-3.5 text-xs font-semibold cursor-pointer"
            >
              {t.relaunchAdmin}
            </button>
          )}
          <button
            type="button"
            onClick={() => void handleExportSettings()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
          >
            <FileDown size={14} strokeWidth={1.75} />
            <span>{t.exportAllSettings}</span>
          </button>
          <button
            type="button"
            onClick={() => void handleImportSettings()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
          >
            <Upload size={14} strokeWidth={1.75} />
            <span>{t.importAllSettings}</span>
          </button>
          <button
            type="button"
            onClick={() => void checkUpdates()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
          >
            <RefreshCw size={14} strokeWidth={1.75} />
            <span>{t.checkUpdates}</span>
          </button>
          {updateInfo?.update_available && (
            <button
              type="button"
              onClick={() => void applyUpdate(false)}
              className="min-h-[44px] px-4 rounded-xl text-xs font-bold cursor-pointer"
              style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
            >
              {t.applyUpdate}
            </button>
          )}
          {updateInfo?.is_beta_ahead_of_stable && (
            <button
              type="button"
              onClick={() => void applyUpdate(true)}
              className="hero-ctrl px-3.5 text-xs font-semibold cursor-pointer"
            >
              {t.rollbackStable}
            </button>
          )}
          <button
            type="button"
            disabled={generatingReport}
            onClick={() => void generateReport()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-60"
          >
            <FileDown size={14} strokeWidth={1.75} />
            <span>{generatingReport ? (lang === "tr" ? "Rapor hazırlanıyor..." : "Generating report...") : t.exportReport}</span>
          </button>
        </div>

        {(updateInfo || updating || reportSavedPath) && (
          <div className="space-y-2">
            {updateInfo && (
              <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
                {updateInfo.update_available
                  ? `${updateInfo.latest_version} available`
                  : `${t.upToDate} (${updateInfo.current_version})`}
              </p>
            )}
            {updating && (
              <div className="space-y-1.5">
                <div className="flex items-center justify-between text-[11px] font-mono" style={{ color: "var(--text-secondary)" }}>
                  <span className="truncate">{updateStepText || (lang === "tr" ? "Güncelleniyor..." : "Updating...")}</span>
                  <span className="font-bold shrink-0">{updateProgress}%</span>
                </div>
                <div className="h-2 rounded-full overflow-hidden" style={{ backgroundColor: "var(--bg-elevated)" }}>
                  <div
                    className="h-full transition-all"
                    style={{ width: `${updateProgress}%`, backgroundColor: "var(--accent)" }}
                  />
                </div>
              </div>
            )}
            {reportSavedPath && (
              <div
                className="p-2.5 rounded-lg text-[11px] font-mono break-all border"
                style={{ backgroundColor: "var(--accent-soft)", borderColor: "var(--accent)", color: "var(--text-primary)" }}
              >
                {reportSavedPath}
              </div>
            )}
          </div>
        )}

        {setupStatus && (
          <div className="pt-3 border-t flex flex-wrap items-center justify-between gap-3 text-xs" style={{ borderColor: "var(--border-hairline)" }}>
            <label className="flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={keepConfigOnUninstall}
                onChange={(e) => setKeepConfigOnUninstall(e.target.checked)}
              />
              <span>{t.keepConfig}</span>
            </label>
            <div className="flex flex-wrap gap-2">
              {!setupStatus.installed && (
                <button
                  type="button"
                  onClick={() => void handleRunInstall()}
                  className="hero-ctrl px-3 text-xs font-semibold cursor-pointer"
                >
                  {t.installOrUpdate}
                </button>
              )}
              <button
                type="button"
                onClick={() => void handleRunUninstall()}
                className="hero-ctrl px-3 text-xs font-semibold cursor-pointer"
                style={{ color: "var(--accent-neg, var(--danger))" }}
              >
                {t.uninstallApp}
              </button>
            </div>
          </div>
        )}
      </section>

      {/* 2. Consolidated Automation (replaces Automation tab) */}
      <section className="hero-card p-4 space-y-3">
        <h2 className="text-sm font-bold">{t.automationTitle}</h2>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5 text-xs">
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <span>{t.processAutoSwitch}</span>
            <button
              type="button"
              className="pill-toggle shrink-0"
              data-on={status?.process_auto_switch_enabled ? "true" : "false"}
              onClick={() =>
                void patchAuto({ process_auto_switch_enabled: !status?.process_auto_switch_enabled })
              }
            />
          </div>
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <span>{t.globalHotkeys}</span>
            <button
              type="button"
              className="pill-toggle shrink-0"
              data-on={status?.global_hotkeys_enabled ? "true" : "false"}
              onClick={() =>
                void patchAuto({ global_hotkeys_enabled: !status?.global_hotkeys_enabled })
              }
            />
          </div>
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <span>{t.lockBlackout}</span>
            <button
              type="button"
              className="pill-toggle shrink-0"
              data-on={status?.lock_screen_blackout_enabled ? "true" : "false"}
              onClick={() =>
                void patchAuto({ lock_screen_blackout_enabled: !status?.lock_screen_blackout_enabled })
              }
            />
          </div>
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <div className="space-y-0.5 pr-2">
              <div>{t.hardwareOffload}</div>
              <div className="text-[11px] leading-snug" style={{ color: "var(--text-muted)" }}>
                {lang === "tr"
                  ? "Bunu aktif etmeniz RGB cihazlar arası senkron çalışmayı engelleyebilir veya yavaş tepkimeye sebep olabilir."
                  : "Enabling this may prevent synchronized effects across RGB devices or cause slower response."}
              </div>
            </div>
            <button
              type="button"
              className="pill-toggle shrink-0"
              data-on={status?.hardware_offload ? "true" : "false"}
              onClick={() => void patchAuto({ hardware_offload: !status?.hardware_offload })}
            />
          </div>
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] sm:col-span-2 rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <div className="space-y-0.5 pr-2">
              <div>
                {lang === "tr"
                  ? "RAM SMBus Doğrudan RGB Kontrolü (Corsair / AMD)"
                  : "RAM SMBus Direct RGB Control (Corsair / AMD)"}
              </div>
              <div className="text-[11px] leading-snug" style={{ color: "var(--text-muted)" }}>
                {lang === "tr"
                  ? "Kapalıyken (Safe Mode) bellek modüllerine SMBus yazılmaz. RAM RGB ışıklarının yanması için açık olmalıdır."
                  : "When off (Safe Mode), SMBus writes to RAM DIMMs are skipped. Enable to control RAM RGB lighting."}
              </div>
            </div>
            <button
              type="button"
              className="pill-toggle shrink-0"
              data-on={!(status?.corsair_safe_mode ?? false) ? "true" : "false"}
              onClick={() => {
                const nextSafe = !(status?.corsair_safe_mode ?? false);
                void setSmbusSafeMode({
                  corsair_safe_mode: nextSafe,
                  amd_safe_mode: nextSafe,
                }).then(onRefreshStatus);
              }}
            />
          </div>
          <div
            className="flex items-center justify-between gap-3 min-h-[44px] sm:col-span-2 rounded-xl border px-3.5 py-2"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <span>{t.fullscreenPollingBoost}</span>
            <div className="flex items-center gap-3">
              <select
                value={status?.desktop_polling_hz ?? 250}
                onChange={(e) => void patchAuto({ desktop_polling_hz: Number(e.target.value) })}
                className="hero-ctrl px-2.5 text-xs font-mono outline-none"
              >
                {[125, 250, 500].map((hz) => (
                  <option key={hz} value={hz}>
                    {hz} Hz
                  </option>
                ))}
              </select>
              <span style={{ color: "var(--text-muted)" }}>→</span>
              <select
                value={status?.fullscreen_polling_hz ?? 1000}
                onChange={(e) => void patchAuto({ fullscreen_polling_hz: Number(e.target.value) })}
                className="hero-ctrl px-2.5 text-xs font-mono outline-none"
              >
                {[500, 1000].map((hz) => (
                  <option key={hz} value={hz}>
                    {hz} Hz
                  </option>
                ))}
              </select>
              <button
                type="button"
                className="pill-toggle shrink-0"
                data-on={status?.fullscreen_polling_boost ? "true" : "false"}
                onClick={() =>
                  void patchAuto({ fullscreen_polling_boost: !status?.fullscreen_polling_boost })
                }
              />
            </div>
          </div>
        </div>

        {/* Process Auto-Switch Rule Builder */}
        <div className="pt-3 border-t space-y-2.5" style={{ borderColor: "var(--border-hairline)" }}>
          <div className="text-xs font-semibold" style={{ color: "var(--text-secondary)" }}>
            {t.processAutoSwitch}
          </div>
          <div className="flex flex-wrap gap-2">
            <input
              type="text"
              placeholder="game.exe"
              value={newProc}
              onChange={(e) => setNewProc(e.target.value)}
              className="hero-ctrl flex-1 min-w-[160px] px-3 font-mono text-xs outline-none"
            />
            <button
              type="button"
              onClick={() => void handleBrowseExe()}
              className="hero-ctrl px-3 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
            >
              <FolderOpen size={14} strokeWidth={1.75} />
              <span>{t.browseExe}</span>
            </button>
            <select
              value={newProcProfile}
              onChange={(e) => setNewProcProfile(e.target.value)}
              className="hero-ctrl px-3 text-xs outline-none"
            >
              {profileNames.map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
            <button
              type="button"
              onClick={() => void handleAddProcessRule()}
              className="min-h-[44px] px-3.5 rounded-xl text-xs font-bold inline-flex items-center gap-1 cursor-pointer"
              style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
            >
              <Plus size={14} />
              <span>{t.addRule}</span>
            </button>
          </div>
          {(status?.process_rules ?? []).map((r, i) => (
            <div
              key={`${r.process}-${i}`}
              className="px-3 py-2 rounded-xl border flex items-center justify-between text-xs"
              style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
            >
              <span className="font-mono">
                {r.process} → <strong>{r.profile}</strong>
              </span>
              <button
                type="button"
                onClick={() =>
                  void patchAuto({
                    process_rules: (status?.process_rules ?? []).filter((_, idx) => idx !== i),
                  })
                }
                className="ui-target-44 cursor-pointer"
                style={{ color: "var(--danger)" }}
              >
                <Trash2 size={14} />
              </button>
            </div>
          ))}
        </div>

        {/* Global Hotkeys Builder */}
        <div className="pt-3 border-t space-y-2.5" style={{ borderColor: "var(--border-hairline)" }}>
          <div className="text-xs font-semibold" style={{ color: "var(--text-secondary)" }}>
            {t.globalHotkeys}
          </div>
          <div className="flex flex-wrap gap-2">
            <select
              value={newHkMods}
              onChange={(e) => setNewHkMods(e.target.value)}
              className="hero-ctrl px-3 text-xs font-mono outline-none"
            >
              {["Ctrl+Alt+Shift", "Ctrl+Alt", "Ctrl+Shift", "Alt+Shift"].map((m) => (
                <option key={m} value={m}>
                  {m}
                </option>
              ))}
            </select>
            <select
              value={newHkKey}
              onChange={(e) => setNewHkKey(e.target.value)}
              className="hero-ctrl px-3 text-xs font-mono outline-none"
            >
              {["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "R", "G", "B"].map(
                (k) => (
                  <option key={k} value={k}>
                    {k}
                  </option>
                ),
              )}
            </select>
            <select
              value={newHkAction}
              onChange={(e) => setNewHkAction(e.target.value)}
              className="hero-ctrl px-3 text-xs outline-none"
            >
              <option value="TOGGLE_POWER">Power Toggle</option>
              {profileNames.map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
            <button
              type="button"
              onClick={() => void handleAddHotkey()}
              className="min-h-[44px] px-3.5 rounded-xl text-xs font-bold inline-flex items-center gap-1 cursor-pointer"
              style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
            >
              <Plus size={14} />
              <span>{t.addHotkey}</span>
            </button>
          </div>
          {(status?.hotkeys ?? []).map((hk, i) => (
            <div
              key={`${hk.mods}-${hk.key}-${i}`}
              className="px-3 py-2 rounded-xl border flex items-center justify-between text-xs"
              style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
            >
              <span className="font-mono">
                {hk.mods}+{hk.key} → <strong>{hk.action}</strong>
              </span>
              <button
                type="button"
                onClick={() =>
                  void patchAuto({
                    hotkeys: (status?.hotkeys ?? []).filter((_, idx) => idx !== i),
                  })
                }
                className="ui-target-44 cursor-pointer"
                style={{ color: "var(--danger)" }}
              >
                <Trash2 size={14} />
              </button>
            </div>
          ))}
        </div>
      </section>

      {/* 3. OpenRGB SDK Server (ONLY here) */}
      <section className="hero-card p-5 space-y-3">
        <div className="flex items-center justify-between gap-3">
          <div>
            <h2 className="text-sm font-bold">{t.openrgbSdkTitle}</h2>
            <p className="text-xs mt-0.5" style={{ color: "var(--text-secondary)" }}>
              {t.openrgbSdkDesc}
            </p>
          </div>
          <button
            type="button"
            className="pill-toggle"
            data-on={status?.openrgb_sdk_enabled ? "true" : "false"}
            onClick={() => void patchAuto({ openrgb_sdk_enabled: !status?.openrgb_sdk_enabled })}
          />
        </div>
        <div className="text-xs font-mono" style={{ color: "var(--text-muted)" }}>
          {t.connectedClients}: {status?.openrgb_sdk_clients.length ?? 0}
        </div>
      </section>

      {/* 4. Network & Web UI Address */}
      <section className="hero-card p-5 space-y-3">
        <h2 className="text-sm font-bold">{t.networkTitle}</h2>
        <div className="flex flex-wrap gap-2">
          <input
            type="text"
            value={daemonUrlInput}
            onChange={(e) => setDaemonUrlInput(e.target.value)}
            placeholder="http://127.0.0.1:7878"
            className="hero-ctrl flex-1 min-w-[200px] px-3 font-mono text-xs outline-none"
          />
          <input
            type="password"
            value={apiTokenInput}
            onChange={(e) => setApiTokenInput(e.target.value)}
            placeholder={`${t.apiTokenLabel} (optional)`}
            className="hero-ctrl flex-1 min-w-[160px] px-3 font-mono text-xs outline-none"
          />
          <button
            type="button"
            onClick={() => void handleSaveConnection()}
            className="min-h-[44px] px-4 rounded-xl text-xs font-bold cursor-pointer"
            style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
          >
            {t.setWebUiAddr}
          </button>
        </div>
      </section>

      {/* 7. About / Version (moved subtitle here) + Trademark Disclaimer */}
      <section className="hero-card p-5 space-y-2.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2 text-xs font-bold">
            <ShieldAlert size={15} strokeWidth={1.75} style={{ color: "var(--text-secondary)" }} />
            <span>{t.aboutTitle}</span>
          </div>
          <span className="text-xs font-mono" style={{ color: "var(--text-muted)" }}>
            rgb4all v{versionStr.replace(/^v/i, "")} · x64
          </span>
        </div>
        <div className="text-xs font-semibold" style={{ color: "var(--text-primary)" }}>
          {t.appSubtitle}
        </div>
        <div className="text-[11px] font-semibold pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
          {t.trademarkTitle}
        </div>
        <p className="text-[11px] leading-relaxed" style={{ color: "var(--text-secondary)" }}>
          {t.trademarkBody}
        </p>
        <div className="text-[11px] pt-1 font-mono" style={{ color: "var(--text-muted)" }}>
          {t.authorLine}
        </div>
      </section>
    </div>
  );
};
