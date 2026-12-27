import React, { useState } from "react";
import { FileDown, RefreshCw, ShieldAlert } from "lucide-react";
import {
  BootstrapInfo,
  UpdateCheckResponse,
  daemonRequest,
  setAutostart,
  setTrayIconStyle,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";
import { ThemeMode } from "../components/TopBar";

interface SettingsPageProps {
  lang: Lang;
  onSetLang: (l: Lang) => void;
  theme: ThemeMode;
  onSetTheme: (t: ThemeMode) => void;
  bootstrap: BootstrapInfo | null;
  onReloadBootstrap: () => void;
}

export const SettingsPage: React.FC<SettingsPageProps> = ({
  lang,
  onSetLang,
  theme,
  onSetTheme,
  bootstrap,
  onReloadBootstrap,
}) => {
  const t = strings[lang];
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResponse | null>(null);
  const [updating, setUpdating] = useState(false);
  const [updateProgress, setUpdateProgress] = useState(0);
  const [reportMsg, setReportMsg] = useState<string | null>(null);

  async function checkUpdates() {
    const res = await daemonRequest<UpdateCheckResponse>("GET", "/api/update/check");
    setUpdateInfo(res);
  }

  async function applyUpdate() {
    setUpdating(true);
    setUpdateProgress(25);
    try {
      await daemonRequest("POST", "/api/update/apply");
      setUpdateProgress(100);
    } finally {
      setUpdating(false);
    }
  }

  async function generateReport() {
    const res = await daemonRequest<{ path?: string }>("POST", "/api/hardware/report", {});
    setReportMsg(res.path ? `Saved: ${res.path}` : "Report generated.");
  }

  return (
    <div className="max-w-4xl mx-auto p-6 space-y-5">
      <h1 className="text-xl font-semibold">{t.settingsTitle}</h1>

      {/* Appearance & Language */}
      <section
        className="rounded-xl p-5 border space-y-4"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
      >
        <h2 className="text-sm font-semibold">{t.appearance}</h2>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <div className="text-xs mb-1.5" style={{ color: "var(--text-secondary)" }}>
              {t.themeLabel}
            </div>
            <div className="flex gap-1.5">
              {(["system", "dark", "light"] as const).map((mode) => (
                <button
                  key={mode}
                  onClick={() => onSetTheme(mode)}
                  className="flex-1 py-1.5 rounded-lg text-xs font-medium border cursor-pointer"
                  style={{
                    backgroundColor: theme === mode ? "var(--accent)" : "var(--bg-elevated)",
                    color: theme === mode ? "#ffffff" : "var(--text-primary)",
                    borderColor: "var(--border-hairline)",
                  }}
                >
                  {mode === "system" ? t.themeSystem : mode === "dark" ? t.themeDark : t.themeLight}
                </button>
              ))}
            </div>
          </div>

          <div>
            <div className="text-xs mb-1.5" style={{ color: "var(--text-secondary)" }}>
              {t.languageLabel}
            </div>
            <div className="flex gap-1.5">
              {(["en", "tr"] as const).map((l) => (
                <button
                  key={l}
                  onClick={() => onSetLang(l)}
                  className="flex-1 py-1.5 rounded-lg text-xs font-medium border cursor-pointer"
                  style={{
                    backgroundColor: lang === l ? "var(--accent)" : "var(--bg-elevated)",
                    color: lang === l ? "#ffffff" : "var(--text-primary)",
                    borderColor: "var(--border-hairline)",
                  }}
                >
                  {l === "en" ? "English" : "Türkçe"}
                </button>
              ))}
            </div>
          </div>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
          <div>
            <div className="text-xs mb-1.5" style={{ color: "var(--text-secondary)" }}>
              {t.trayIconStyle}
            </div>
            <div className="flex gap-1.5">
              {(
                [
                  { id: "white", label: t.trayWhite },
                  { id: "cyan", label: t.trayCyan },
                  { id: "color", label: t.trayColor },
                ] as const
              ).map((item) => (
                <button
                  key={item.id}
                  onClick={() => void setTrayIconStyle(item.id).then(onReloadBootstrap)}
                  className="flex-1 py-1.5 rounded-lg text-xs font-medium border cursor-pointer"
                  style={{
                    backgroundColor:
                      bootstrap?.tray_icon_style === item.id ? "var(--accent)" : "var(--bg-elevated)",
                    color: bootstrap?.tray_icon_style === item.id ? "#ffffff" : "var(--text-primary)",
                    borderColor: "var(--border-hairline)",
                  }}
                >
                  {item.label}
                </button>
              ))}
            </div>
          </div>

          <label className="flex items-center justify-between text-xs pt-5 cursor-pointer">
            <span>{t.startWithWindows}</span>
            <input
              type="checkbox"
              checked={Boolean(bootstrap?.autostart)}
              onChange={(e) => void setAutostart(e.target.checked).then(onReloadBootstrap)}
            />
          </label>
        </div>
      </section>

      {/* Updates & Diagnostics */}
      <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <section
          className="rounded-xl p-5 border space-y-3"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <h2 className="text-sm font-semibold">{t.updatesTitle}</h2>
          <div className="flex gap-2">
            <button
              onClick={() => void checkUpdates()}
              className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer"
              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-hairline)" }}
            >
              <RefreshCw size={13} />
              <span>{t.checkUpdates}</span>
            </button>
            {updateInfo?.update_available && (
              <button
                onClick={() => void applyUpdate()}
                className="px-3 py-1.5 rounded-lg text-xs font-medium text-white cursor-pointer"
                style={{ backgroundColor: "var(--accent)" }}
              >
                {t.applyUpdate}
              </button>
            )}
          </div>
          {updateInfo && (
            <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
              {updateInfo.update_available
                ? `v${updateInfo.latest_version} available`
                : t.upToDate}
            </p>
          )}
          {updating && (
            <div className="h-2 rounded-full overflow-hidden" style={{ backgroundColor: "var(--bg-elevated)" }}>
              <div
                className="h-full transition-all"
                style={{ width: `${updateProgress}%`, backgroundColor: "var(--accent)" }}
              />
            </div>
          )}
        </section>

        <section
          className="rounded-xl p-5 border space-y-3"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <h2 className="text-sm font-semibold">{t.diagnosticsTitle}</h2>
          <button
            onClick={() => void generateReport()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer"
            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-hairline)" }}
          >
            <FileDown size={13} />
            <span>{t.exportReport}</span>
          </button>
          {reportMsg && (
            <p className="text-xs truncate" style={{ color: "var(--text-secondary)" }}>
              {reportMsg}
            </p>
          )}
        </section>
      </div>

      {/* Trademark & Author Signature */}
      <section
        className="rounded-xl p-5 border space-y-2"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
      >
        <div className="flex items-center gap-2 text-xs font-semibold">
          <ShieldAlert size={14} style={{ color: "var(--text-secondary)" }} />
          <span>{t.trademarkTitle}</span>
        </div>
        <p className="text-[11px] leading-relaxed" style={{ color: "var(--text-secondary)" }}>
          {t.trademarkBody}
        </p>
        <div className="text-[11px] pt-1" style={{ color: "var(--text-muted)" }}>
          {t.authorLine}
        </div>
      </section>
    </div>
  );
};
