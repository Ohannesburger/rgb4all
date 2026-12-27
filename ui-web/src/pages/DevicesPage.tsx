import React, { useState } from "react";
import { LayoutGrid, List, RefreshCw, Usb, Wifi, Bluetooth, Cpu } from "lucide-react";
import { BatteryDeviceCard, DeviceSnapshot } from "../lib/api";
import { Lang, strings } from "../lib/i18n";
import { DeviceSvg } from "../components/DeviceSvg";

interface DevicesPageProps {
  lang: Lang;
  devices: DeviceSnapshot[];
  batteries: BatteryDeviceCard[];
  onRefresh: () => void;
  onSelectDevice: (id: string) => void;
}

const MODEL_TOKENS = [
  "g903",
  "g915",
  "mx master",
  "pro x",
  "prox",
  "g733",
  "dualsense",
  "dualshock",
  "f710",
  "xbox",
];

export const DevicesPage: React.FC<DevicesPageProps> = ({
  lang,
  devices,
  batteries,
  onRefresh,
  onSelectDevice,
}) => {
  const t = strings[lang];
  const [viewMode, setViewMode] = useState<"grid" | "list">("grid");
  const [refreshing, setRefreshing] = useState(false);

  async function handleRefresh() {
    setRefreshing(true);
    try {
      await onRefresh();
    } finally {
      setRefreshing(false);
    }
  }

  function findBattery(dev: DeviceSnapshot): BatteryDeviceCard | undefined {
    const exact = batteries.find((b) => b.id === dev.info.id);
    if (exact) return exact;
    const devLow = dev.info.name.toLowerCase();
    const token = MODEL_TOKENS.find((tok) => devLow.includes(tok));
    if (!token) return undefined;
    return batteries.find((b) => b.name.toLowerCase().includes(token));
  }

  function connIcon(dev: DeviceSnapshot) {
    const note = (dev.info.note ?? "").toLowerCase();
    if (note.includes("bluetooth")) return <Bluetooth size={13} />;
    if (note.includes("wireless") || note.includes("bolt") || note.includes("lightspeed")) {
      return <Wifi size={13} />;
    }
    if (dev.info.kind === "Gpu" || dev.info.kind === "Memory" || dev.info.kind === "Motherboard") {
      return <Cpu size={13} />;
    }
    return <Usb size={13} />;
  }

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-5">
      {/* Devices header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">{t.navDevices}</h1>
          <p className="text-xs mt-0.5" style={{ color: "var(--text-secondary)" }}>
            {devices.length} {t.devicesCount}
          </p>
        </div>

        <div className="flex items-center gap-2">
          <div
            className="flex rounded-lg p-0.5 border"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
          >
            <button
              onClick={() => setViewMode("grid")}
              className="p-1.5 rounded-md cursor-pointer"
              style={{
                backgroundColor: viewMode === "grid" ? "var(--bg-elevated)" : "transparent",
                color: viewMode === "grid" ? "var(--text-primary)" : "var(--text-secondary)",
              }}
            >
              <LayoutGrid size={14} />
            </button>
            <button
              onClick={() => setViewMode("list")}
              className="p-1.5 rounded-md cursor-pointer"
              style={{
                backgroundColor: viewMode === "list" ? "var(--bg-elevated)" : "transparent",
                color: viewMode === "list" ? "var(--text-primary)" : "var(--text-secondary)",
              }}
            >
              <List size={14} />
            </button>
          </div>

          <button
            onClick={() => void handleRefresh()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 border cursor-pointer hover:bg-[var(--bg-hover)]"
            style={{
              backgroundColor: "var(--bg-surface)",
              borderColor: "var(--border-hairline)",
              color: "var(--text-primary)",
            }}
          >
            <RefreshCw size={13} className={refreshing ? "animate-spin" : ""} />
            <span>{t.refresh}</span>
          </button>
        </div>
      </div>

      {devices.length === 0 ? (
        <div
          className="rounded-xl p-10 text-center border text-xs"
          style={{
            backgroundColor: "var(--bg-surface)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-secondary)",
          }}
        >
          {t.noDevices}
        </div>
      ) : viewMode === "grid" ? (
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          {devices.map((dev) => {
            const bat = findBattery(dev);
            const hasRgb = dev.info.zones.length > 0;
            return (
              <button
                key={dev.info.id}
                onClick={() => onSelectDevice(dev.info.id)}
                className="group rounded-xl p-4 border text-left flex flex-col justify-between h-60 cursor-pointer transition-all hover:border-[var(--accent)]"
                style={{
                  backgroundColor: "var(--bg-surface)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                <div className="flex items-center justify-between text-xs" style={{ color: "var(--text-secondary)" }}>
                  <span className="inline-flex items-center gap-1.5">
                    {connIcon(dev)}
                    <span>{dev.info.brand}</span>
                  </span>
                  {bat?.percent != null && (
                    <span className="px-2 py-0.5 rounded-full text-[11px] font-medium border" style={{ borderColor: "var(--border-hairline)" }}>
                      {bat.percent}%{bat.state === "Charging" ? " ⚡" : ""}
                    </span>
                  )}
                </div>

                <div className="flex-1 flex items-center justify-center py-2 overflow-hidden">
                  <DeviceSvg
                    kind={dev.info.kind}
                    color={dev.current_color}
                    enabled={hasRgb && dev.state.enabled}
                    deviceName={dev.info.name}
                    zoneCount={dev.info.zones.length}
                    className="w-44 h-36 transition-transform group-hover:scale-105"
                  />
                </div>

                <div className="flex items-center justify-between gap-2 pt-2">
                  <span className="text-sm font-semibold truncate">{dev.info.name}</span>
                  <span
                    className="px-2 py-0.5 rounded-md text-[11px] shrink-0"
                    style={{
                      backgroundColor: "var(--bg-elevated)",
                      color: "var(--text-secondary)",
                    }}
                  >
                    {dev.info.kind}
                  </span>
                </div>
              </button>
            );
          })}
        </div>
      ) : (
        <div
          className="rounded-xl border divide-y"
          style={{
            backgroundColor: "var(--bg-surface)",
            borderColor: "var(--border-hairline)",
          }}
        >
          {devices.map((dev) => {
            const bat = findBattery(dev);
            const hasRgb = dev.info.zones.length > 0;
            return (
              <button
                key={dev.info.id}
                onClick={() => onSelectDevice(dev.info.id)}
                className="w-full px-4 py-3 flex items-center justify-between text-left cursor-pointer hover:bg-[var(--bg-elevated)] transition-colors"
                style={{ borderColor: "var(--border-hairline)" }}
              >
                <div className="flex items-center gap-3 min-w-0">
                  <span style={{ color: "var(--text-secondary)" }}>{connIcon(dev)}</span>
                  <div className="min-w-0">
                    <div className="text-sm font-medium truncate">{dev.info.name}</div>
                    <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                      {dev.info.brand} · {dev.info.kind}
                    </div>
                  </div>
                </div>
                <div className="flex items-center gap-3 text-xs" style={{ color: "var(--text-secondary)" }}>
                  {bat?.percent != null && <span>{bat.percent}%</span>}
                  <span>{hasRgb ? (dev.state.enabled ? `${dev.state.brightness}%` : "Off") : "Non-RGB"}</span>
                </div>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
};
