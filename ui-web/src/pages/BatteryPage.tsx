import React, { useEffect, useState } from "react";
import { BatteryCharging, ChevronDown, ChevronRight, Download, RefreshCw, Trash2 } from "lucide-react";
import { BatteryChargeState, BatteryDashboardSnapshot, BatteryDeviceCard, daemonRequest } from "../lib/api";
import { Lang, strings } from "../lib/i18n";

interface BatteryPageProps {
  lang: Lang;
  snapshot: BatteryDashboardSnapshot | null;
  onRefresh: () => void;
}

const DAY_SEC = 86400;

export const BatteryPage: React.FC<BatteryPageProps> = ({ lang, snapshot, onRefresh }) => {
  const t = strings[lang];
  const [passiveOpen, setPassiveOpen] = useState(false);
  const [lowDraft, setLowDraft] = useState<number>(snapshot?.config.low_battery_threshold ?? 15);
  const [pollDraft, setPollDraft] = useState<number>(snapshot?.config.poll_interval_sec ?? 60);

  useEffect(() => {
    if (snapshot?.config) {
      setLowDraft(snapshot.config.low_battery_threshold);
      setPollDraft(snapshot.config.poll_interval_sec);
    }
  }, [snapshot?.config.low_battery_threshold, snapshot?.config.poll_interval_sec]);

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
        <div className="hero-card p-8 text-center space-y-4">
          <BatteryCharging size={36} strokeWidth={1.75} className="mx-auto" style={{ color: "var(--accent)" }} />
          <h2 className="text-lg font-bold">{t.batteryHub}</h2>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {t.pluginBatteryDesc}
          </p>
          <button
            type="button"
            onClick={() => void install()}
            className="min-h-[44px] px-5 rounded-xl text-xs font-bold inline-flex items-center gap-2 cursor-pointer"
            style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
          >
            <Download size={15} strokeWidth={1.75} />
            <span>{t.installPlugin}</span>
          </button>
        </div>
      </div>
    );
  }

  const nowSec = Math.floor(Date.now() / 1000);
  const activeDevices: BatteryDeviceCard[] = [];
  const passiveDevices: BatteryDeviceCard[] = [];

  const isUsbReceiverCard = (dev: BatteryDeviceCard) => {
    const low = `${dev.name} ${dev.id}`.toLowerCase();
    return (
      low.includes("receiver") ||
      low.includes("dongle") ||
      low.includes("unifying")
    );
  };

  for (const dev of snapshot.devices) {
    if (isUsbReceiverCard(dev)) continue;
    const isRecent = dev.last_seen_epoch_sec > 0 && nowSec - dev.last_seen_epoch_sec <= DAY_SEC;
    const isLiveState = dev.state === "Charging" || dev.state === "Full" || dev.state === "Discharging" || dev.state === "Wired";
    if (isRecent || (isLiveState && dev.state !== "Offline")) {
      activeDevices.push(dev);
    } else {
      passiveDevices.push(dev);
    }
  }

  function renderCard(dev: BatteryDeviceCard) {
    const pct = Math.max(0, Math.min(100, dev.percent ?? 0));
    const barColor = dev.low_battery_alert
      ? "var(--danger)"
      : dev.state === "Charging"
        ? "var(--accent)"
        : dev.state === "Sleeping" || dev.state === "Offline"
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
      <div key={dev.id} className="hero-card p-4 space-y-3">
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <div className="flex items-center gap-2 min-w-0">
              <div className="text-sm font-semibold truncate">{dev.name}</div>
              {dev.state === "Charging" && (
                <span
                  className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10px] font-bold shrink-0 border"
                  style={{ backgroundColor: "var(--success-soft)", color: "var(--success)", borderColor: "var(--success)" }}
                >
                  <span className="w-2 h-2 rounded-full charge-pulse" style={{ backgroundColor: "var(--success)" }} />
                  {t.charging}
                </span>
              )}
            </div>
            <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
              {dev.brand} · {dev.connection}
            </div>
          </div>
          <span
            className="text-2xl font-mono font-bold tracking-tight leading-none shrink-0"
            style={{ color: dev.low_battery_alert ? "var(--danger)" : "var(--text-primary)" }}
          >
            {dev.percent != null ? `${dev.percent}%` : "--"}
          </span>
        </div>

        <div className="h-2.5 rounded-full overflow-hidden" style={{ backgroundColor: "var(--bg-elevated)" }}>
          <div
            className="h-full rounded-full transition-all"
            style={{ width: `${pct}%`, backgroundColor: barColor }}
          />
        </div>

        <div className="flex items-center justify-between text-[11px]" style={{ color: "var(--text-secondary)" }}>
          <span>
            {stateLabel(dev.state)}
            {dev.est_hours_left != null ? ` · ~${Math.round(dev.est_hours_left)}h` : ""}
            {dev.drain_pct_per_hr != null ? ` (${dev.drain_pct_per_hr.toFixed(1)}%/h)` : ""}
          </span>
          <span className="flex items-center gap-2 font-mono">
            {spark && (
              <svg width="60" height="16" viewBox="0 0 120 26" aria-hidden="true">
                <polyline fill="none" stroke={barColor} strokeWidth="2.5" points={spark} />
              </svg>
            )}
            {dev.voltage_mv != null && <span>{dev.voltage_mv} mV</span>}
          </span>
        </div>
      </div>
    );
  }

  return (
    <div className="page-fluid space-y-5">
      {/* KPI summary strip + Actions */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="hero-card px-4 py-2.5 flex flex-wrap items-center gap-6">
          <div>
            <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>{t.active}</div>
            <div className="text-xl font-mono font-bold leading-tight">{activeDevices.length}</div>
          </div>
          {snapshot.lowest_percent != null && (
            <div className="pl-5 border-l" style={{ borderColor: "var(--border-hairline)" }}>
              <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>{t.lowestBattery}</div>
              <div
                className="text-xl font-mono font-bold leading-tight"
                style={{
                  color: snapshot.lowest_percent <= snapshot.config.low_battery_threshold ? "var(--danger)" : "var(--text-primary)",
                }}
              >
                {snapshot.lowest_percent}%
              </div>
            </div>
          )}
          <div className="pl-5 border-l" style={{ borderColor: "var(--border-hairline)" }}>
            <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>{t.chargingCount}</div>
            <div className="text-xl font-mono font-bold leading-tight" style={{ color: "var(--accent-hover)" }}>
              {snapshot.charging_count}
            </div>
          </div>
        </div>

        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => void refreshNow()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
          >
            <RefreshCw size={14} strokeWidth={1.75} />
            <span>{t.refresh}</span>
          </button>
          <button
            type="button"
            onClick={() => void uninstall()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
            style={{ color: "var(--danger)" }}
          >
            <Trash2 size={14} strokeWidth={1.75} />
            <span>{t.uninstallPlugin}</span>
          </button>
        </div>
      </div>

      {/* Active Devices (<24h) */}
      <section className="space-y-3">
        <h2 className="text-xs font-bold uppercase tracking-wider" style={{ color: "var(--text-secondary)" }}>
          {t.activeDevices24h} ({activeDevices.length})
        </h2>
        <div className="fluid-card-grid">
          {activeDevices.map(renderCard)}
        </div>
      </section>

      {/* Collapsible Passive Devices (>24h / Offline) */}
      {passiveDevices.length > 0 && (
        <section className="space-y-3">
          <button
            type="button"
            onClick={() => setPassiveOpen((v) => !v)}
            className="hero-ctrl w-full px-4 flex items-center justify-between text-xs font-bold uppercase tracking-wider cursor-pointer"
            style={{ color: "var(--text-secondary)" }}
          >
            <span>
              {t.passiveDevices24h} ({passiveDevices.length})
            </span>
            {passiveOpen ? <ChevronDown size={16} /> : <ChevronRight size={16} />}
          </button>
          {passiveOpen && (
            <div className="fluid-card-grid opacity-80">
              {passiveDevices.map(renderCard)}
            </div>
          )}
        </section>
      )}

      {/* Full 6-Field Battery Settings Card */}
      <section className="hero-card p-5 space-y-4">
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <div className="flex justify-between text-xs mb-2">
              <span style={{ color: "var(--text-secondary)" }}>{t.lowBatteryThreshold}</span>
              <span className="font-mono font-semibold tabular-nums">{lowDraft}%</span>
            </div>
            <div className="min-h-[44px] flex items-center">
              <input
                type="range"
                min={5}
                max={50}
                value={lowDraft}
                onChange={(e) => setLowDraft(Number(e.target.value))}
                onPointerUp={() => void updateConfig({ low_battery_threshold: lowDraft })}
                onKeyUp={() => void updateConfig({ low_battery_threshold: lowDraft })}
                className="w-full rgb-slider"
              />
            </div>
          </div>

          <div>
            <div className="flex justify-between text-xs mb-2">
              <span style={{ color: "var(--text-secondary)" }}>{t.pollInterval}</span>
              <span className="font-mono font-semibold tabular-nums">{pollDraft}s</span>
            </div>
            <div className="min-h-[44px] flex items-center">
              <input
                type="range"
                min={15}
                max={300}
                step={15}
                value={pollDraft}
                onChange={(e) => setPollDraft(Number(e.target.value))}
                onPointerUp={() => void updateConfig({ poll_interval_sec: pollDraft })}
                onKeyUp={() => void updateConfig({ poll_interval_sec: pollDraft })}
                className="w-full rgb-slider"
              />
            </div>
          </div>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5 pt-3 border-t" style={{ borderColor: "var(--border-hairline)" }}>
          {(
            [
              { key: "notify_low_battery", label: t.notifyLowBattery, val: snapshot.config.notify_low_battery },
              { key: "show_in_tray_tooltip", label: t.showInTrayTooltip, val: snapshot.config.show_in_tray_tooltip },
              { key: "hide_wired_devices", label: t.hideWiredDevices, val: snapshot.config.hide_wired_devices },
              { key: "smart_sleep_detection", label: t.smartSleepDetection, val: snapshot.config.smart_sleep_detection },
            ] as const
          ).map((item) => (
            <div
              key={item.key}
              className="flex items-center justify-between gap-3 text-xs min-h-[44px] rounded-xl border px-3.5 py-2"
              style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
            >
              <span>{item.label}</span>
              <button
                type="button"
                className="pill-toggle shrink-0"
                data-on={item.val ? "true" : "false"}
                onClick={() => void updateConfig({ [item.key]: !item.val })}
              />
            </div>
          ))}
        </div>
      </section>
    </div>
  );
};
