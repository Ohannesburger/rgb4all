import React from "react";
import { BatteryCharging, RefreshCw, Download, Trash2 } from "lucide-react";
import { BatteryChargeState, BatteryDashboardSnapshot, daemonRequest } from "../lib/api";
import { Lang, strings } from "../lib/i18n";

interface BatteryPageProps {
  lang: Lang;
  snapshot: BatteryDashboardSnapshot | null;
  onRefresh: () => void;
}

export const BatteryPage: React.FC<BatteryPageProps> = ({ lang, snapshot, onRefresh }) => {
  const t = strings[lang];

  async function install() {
    await daemonRequest("POST", "/api/plugins/battery/install");
    onRefresh();
  }

  async function uninstall() {
    await daemonRequest("POST", "/api/plugins/battery/uninstall");
    onRefresh();
  }

  async function refreshNow() {
    await daemonRequest("POST", "/api/plugins/battery/refresh");
    onRefresh();
  }

  async function updateConfig(patch: Record<string, unknown>) {
    await daemonRequest("POST", "/api/plugins/battery/config", patch);
    onRefresh();
  }

  function stateLabel(st: BatteryChargeState): string {
    switch (st) {
      case "Charging":
        return t.charging;
      case "Sleeping":
        return t.sleeping;
      case "Full":
        return t.full;
      case "Wired":
        return t.wired;
      case "Offline":
        return t.disconnected;
      default:
        return t.active;
    }
  }

  if (!snapshot?.config.installed) {
    return (
      <div className="max-w-xl mx-auto p-10">
        <div
          className="rounded-xl p-8 border text-center space-y-4"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <BatteryCharging size={36} className="mx-auto" style={{ color: "var(--accent)" }} />
          <h2 className="text-lg font-semibold">{t.batteryHub}</h2>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {t.pluginBatteryDesc}
          </p>
          <button
            onClick={() => void install()}
            className="px-4 py-2 rounded-lg text-xs font-medium text-white inline-flex items-center gap-2 cursor-pointer"
            style={{ backgroundColor: "var(--accent)" }}
          >
            <Download size={14} />
            <span>{t.installPlugin}</span>
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-5">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-semibold">{t.batteryHub}</h1>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {snapshot.devices.length} {t.devicesCount}
          </p>
        </div>
        <div className="flex gap-2">
          <button
            onClick={() => void refreshNow()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer hover:bg-[var(--bg-hover)]"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
          >
            <RefreshCw size={13} />
            <span>{t.refresh}</span>
          </button>
          <button
            onClick={() => void uninstall()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer hover:bg-[var(--bg-hover)]"
            style={{
              backgroundColor: "var(--bg-surface)",
              borderColor: "var(--border-hairline)",
              color: "var(--danger)",
            }}
          >
            <Trash2 size={13} />
            <span>{t.uninstallPlugin}</span>
          </button>
        </div>
      </div>

      {/* Config Strip */}
      <div
        className="rounded-xl p-4 border grid grid-cols-1 sm:grid-cols-2 gap-4"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
      >
        <div>
          <div className="flex justify-between text-xs mb-2">
            <span style={{ color: "var(--text-secondary)" }}>{t.lowBatteryThreshold}</span>
            <span>{snapshot.config.low_battery_threshold}%</span>
          </div>
          <input
            type="range"
            min={5}
            max={50}
            value={snapshot.config.low_battery_threshold}
            onChange={(e) => void updateConfig({ low_battery_threshold: Number(e.target.value) })}
            className="w-full rgb-slider"
          />
        </div>
        <div>
          <div className="flex justify-between text-xs mb-2">
            <span style={{ color: "var(--text-secondary)" }}>{t.pollInterval}</span>
            <span>{snapshot.config.poll_interval_sec}s</span>
          </div>
          <input
            type="range"
            min={15}
            max={300}
            step={15}
            value={snapshot.config.poll_interval_sec}
            onChange={(e) => void updateConfig({ poll_interval_sec: Number(e.target.value) })}
            className="w-full rgb-slider"
          />
        </div>
      </div>

      {/* Battery Cards */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
        {snapshot.devices.map((dev) => {
          const pct = dev.percent ?? 0;
          const barColor = dev.low_battery_alert
            ? "var(--danger)"
            : dev.state === "Charging"
              ? "var(--accent)"
              : dev.state === "Sleeping"
                ? "var(--warning)"
                : "var(--success)";

          const pts = dev.history ?? [];
          const spark =
            pts.length >= 2
              ? pts
                  .map(([, v], idx) => {
                    const x = (idx / (pts.length - 1)) * 120;
                    const y = 24 - (Math.max(0, Math.min(100, v)) / 100) * 20;
                    return `${x.toFixed(1)},${y.toFixed(1)}`;
                  })
                  .join(" ")
              : null;

          return (
            <div
              key={dev.id}
              className="rounded-xl p-4 border space-y-3"
              style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
            >
              <div className="flex items-start justify-between gap-2">
                <div className="min-w-0">
                  <div className="text-sm font-semibold truncate">{dev.name}</div>
                  <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                    {dev.brand} · {dev.connection}
                  </div>
                </div>
                <span className="text-sm font-bold shrink-0">
                  {dev.percent != null ? `${dev.percent}%` : "--"}
                </span>
              </div>

              <div className="h-2 rounded-full overflow-hidden" style={{ backgroundColor: "var(--bg-elevated)" }}>
                <div
                  className="h-full rounded-full transition-all"
                  style={{ width: `${pct}%`, backgroundColor: barColor }}
                />
              </div>

              <div className="flex items-center justify-between text-[11px]" style={{ color: "var(--text-secondary)" }}>
                <span>
                  {stateLabel(dev.state)}
                  {dev.est_hours_left != null ? ` · ~${Math.round(dev.est_hours_left)}h` : ""}
                </span>
                <span className="flex items-center gap-2">
                  {spark && (
                    <svg width="60" height="16" viewBox="0 0 120 26">
                      <polyline fill="none" stroke={barColor} strokeWidth="2.5" points={spark} />
                    </svg>
                  )}
                  {dev.voltage_mv != null && <span>{dev.voltage_mv} mV</span>}
                </span>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};
