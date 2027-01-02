import React, { useEffect, useMemo, useState } from "react";
import {
  Activity,
  AlertTriangle,
  Bluetooth,
  ChevronDown,
  ChevronRight,
  Cpu,
  Flame,
  HardDrive,
  LayoutGrid,
  List,
  MemoryStick,
  Network,
  RefreshCw,
  Usb,
  Wifi,
} from "lucide-react";
import {
  DeviceKind,
  DeviceSnapshot,
  PcTelemetrySnapshot,
  daemonRequest,
  probeSetupStatus,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";
import { DeviceSvg } from "../components/DeviceSvg";

interface DevicesPageProps {
  lang: Lang;
  devices: DeviceSnapshot[];
  initialKindFilter?: DeviceKind | null;
  onClearKindFilter?: () => void;
  onRefresh: () => void;
  onSelectDevice: (id: string) => void;
}

type CategoryFilter = "all" | "rgb" | "peripherals";

/**
 * Hardware Page (NO battery/charging badges here — battery lives solely in Battery tab).
 * Top: 5-second polling CPU / GPU / RAM / DISK telemetry bar with PawnIO & LHM install warnings.
 * Filter Bar: Category tabs + Brand pills + Force Refresh on ONE horizontal row.
 */
export const DevicesPage: React.FC<DevicesPageProps> = ({
  lang,
  devices,
  initialKindFilter,
  onClearKindFilter,
  onRefresh,
  onSelectDevice,
}) => {
  const t = strings[lang];
  const [viewMode, setViewMode] = useState<"grid" | "list">("grid");
  const [category, setCategory] = useState<CategoryFilter>("all");
  const [brandFilter, setBrandFilter] = useState<string>("All");
  const [refreshing, setRefreshing] = useState(false);
  const [telemetry, setTelemetry] = useState<PcTelemetrySnapshot | null>(null);
  const [pawnioFound, setPawnioFound] = useState<boolean | null>(null);
  const [lhmFound, setLhmFound] = useState<boolean | null>(null);
  const [receiversOpen, setReceiversOpen] = useState(false);

  useEffect(() => {
    let active = true;
    const fetchTelemetry = async () => {
      try {
        const snap = await daemonRequest<PcTelemetrySnapshot>("GET", "/api/telemetry");
        if (active) setTelemetry(snap);
      } catch {
        // Ignore when offline
      }
    };
    void fetchTelemetry();
    void probeSetupStatus().then((st) => {
      if (active && st) {
        setPawnioFound(Boolean(st.pawnio_found));
        setLhmFound(Boolean(st.lhm_found));
      }
    });
    const timer = setInterval(() => void fetchTelemetry(), 5000);
    return () => {
      active = false;
      clearInterval(timer);
    };
  }, []);

  const pawnioOk = telemetry?.pawnioActive ?? pawnioFound ?? true;
  const lhmOk = telemetry?.lhmActive ?? lhmFound ?? true;

  const brands = useMemo(() => {
    const set = new Set<string>();
    devices.forEach((d) => {
      if (d.info.brand) set.add(d.info.brand);
    });
    return ["All", ...Array.from(set).sort()];
  }, [devices]);

  const filtered = useMemo(() => {
    return devices.filter((d) => {
      if (initialKindFilter && d.info.kind !== initialKindFilter) return false;
      const isRgb = d.info.zones.length > 0;
      if (category === "rgb" && !isRgb) return false;
      if (category === "peripherals" && isRgb) return false;
      if (brandFilter !== "All" && d.info.brand !== brandFilter) return false;
      return true;
    });
  }, [devices, category, brandFilter, initialKindFilter]);

  const rgbList = filtered.filter((d) => d.info.zones.length > 0);
  const isUsbReceiver = (d: DeviceSnapshot) => {
    const low = `${d.info.name} ${d.info.id} ${d.info.note ?? ""}`.toLowerCase();
    return low.includes("receiver") || low.includes("dongle") || low.includes("unifying");
  };
  const nonRgbList = filtered.filter((d) => d.info.zones.length === 0 && !isUsbReceiver(d));
  const receiverList = filtered.filter((d) => d.info.zones.length === 0 && isUsbReceiver(d));

  async function handleRefresh() {
    setRefreshing(true);
    try {
      await onRefresh();
    } finally {
      setRefreshing(false);
    }
  }

  function connIcon(dev: DeviceSnapshot) {
    const note = (dev.info.note ?? "").toLowerCase();
    if (note.includes("bluetooth")) return <Bluetooth size={15} strokeWidth={1.75} />;
    if (note.includes("wireless") || note.includes("bolt") || note.includes("lightspeed")) {
      return <Wifi size={15} strokeWidth={1.75} />;
    }
    if (dev.info.kind === "Gpu" || dev.info.kind === "Memory" || dev.info.kind === "Motherboard") {
      return <Cpu size={15} strokeWidth={1.75} />;
    }
    return <Usb size={15} strokeWidth={1.75} />;
  }

  function renderSection(title: string, items: DeviceSnapshot[]) {
    if (items.length === 0) return null;
    return (
      <section className="space-y-3">
        <h2 className="text-xs font-bold uppercase tracking-wider" style={{ color: "var(--text-secondary)" }}>
          {title} ({items.length})
        </h2>
        {viewMode === "grid" ? (
          <div className="fluid-card-grid">
            {items.map((dev) => {
              const hasRgb = dev.info.zones.length > 0;
              return (
                <button
                  key={dev.info.id}
                  type="button"
                  onClick={() => onSelectDevice(dev.info.id)}
                  className="hero-card group p-4 text-left flex flex-col justify-between min-h-[172px] cursor-pointer transition-colors hover:border-[var(--accent)]"
                >
                  <div className="flex items-center justify-between text-xs" style={{ color: "var(--text-secondary)" }}>
                    <span className="inline-flex items-center gap-1.5">
                      {connIcon(dev)}
                      <span>{dev.info.brand}</span>
                    </span>
                    {dev.offloaded && (
                      <span
                        className="px-2 py-0.5 rounded-full text-[11px] font-semibold border"
                        style={{
                          backgroundColor: "var(--success-soft)",
                          borderColor: "var(--success)",
                          color: "var(--success)",
                        }}
                      >
                        {t.hwChipOffload}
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
                      className="px-2 py-0.5 rounded-lg text-xs shrink-0"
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
          <div className="hero-card divide-y overflow-hidden" style={{ borderColor: "var(--border-hairline)" }}>
            {items.map((dev) => {
              const hasRgb = dev.info.zones.length > 0;
              return (
                <button
                  key={dev.info.id}
                  type="button"
                  onClick={() => onSelectDevice(dev.info.id)}
                  className="w-full min-h-[52px] px-4 py-3 flex items-center justify-between text-left cursor-pointer hover:bg-[var(--bg-elevated)] transition-colors"
                  style={{ borderColor: "var(--border-hairline)" }}
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <span style={{ color: "var(--text-secondary)" }}>{connIcon(dev)}</span>
                    <div className="min-w-0">
                      <div className="text-sm font-medium truncate">{dev.info.name}</div>
                      <div className="text-xs" style={{ color: "var(--text-secondary)" }}>
                        {dev.info.brand} · {dev.info.kind}
                      </div>
                    </div>
                  </div>
                  <div className="flex items-center gap-2 text-xs" style={{ color: "var(--text-secondary)" }}>
                    {dev.offloaded && (
                      <span
                        className="px-2 py-0.5 rounded-full text-[11px] font-semibold"
                        style={{ backgroundColor: "var(--success-soft)", color: "var(--success)" }}
                      >
                        {t.hwChipOffload}
                      </span>
                    )}
                    <span>
                      {hasRgb ? (dev.state.enabled ? `${dev.state.brightness}%` : "Off") : "Non-RGB"}
                    </span>
                  </div>
                </button>
              );
            })}
          </div>
        )}
      </section>
    );
  }

  return (
    <div className="page-fluid space-y-5">
      {/* 5-second System Telemetry Bar (CPU / GPU / RAM / DISK + PawnIO / LHM alerts) */}
      <div className="hero-card px-4 py-3 flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-5 font-mono text-xs sm:text-sm">
          <span className="inline-flex items-center gap-1.5">
            <Cpu size={15} strokeWidth={1.75} style={{ color: "var(--accent)" }} />
            <span style={{ color: "var(--text-secondary)" }}>CPU</span>
            <strong>{telemetry?.cpu.tempC != null ? `${Math.round(telemetry.cpu.tempC)}°C` : "--°C"}</strong>
            <span style={{ color: "var(--text-muted)" }}>
              {telemetry?.cpu.loadPct != null ? `${Math.round(telemetry.cpu.loadPct)}%` : "--%"}
            </span>
          </span>

          <span className="inline-flex items-center gap-1.5">
            <Flame size={15} strokeWidth={1.75} style={{ color: "var(--warning)" }} />
            <span style={{ color: "var(--text-secondary)" }}>GPU</span>
            <strong>{telemetry?.gpu.tempC != null ? `${Math.round(telemetry.gpu.tempC)}°C` : "--°C"}</strong>
            <span style={{ color: "var(--text-muted)" }}>
              {telemetry?.gpu.utilPct != null ? `${Math.round(telemetry.gpu.utilPct)}%` : "--%"}
            </span>
          </span>

          <span className="inline-flex items-center gap-1.5">
            <MemoryStick size={15} strokeWidth={1.75} style={{ color: "var(--success)" }} />
            <span style={{ color: "var(--text-secondary)" }}>RAM</span>
            <strong>{telemetry?.ram.usedPct != null ? `${Math.round(telemetry.ram.usedPct)}%` : "--%"}</strong>
          </span>

          <span className="inline-flex items-center gap-1.5">
            <HardDrive size={15} strokeWidth={1.75} style={{ color: "var(--text-secondary)" }} />
            <span style={{ color: "var(--text-secondary)" }}>DISK</span>
            <strong>{telemetry?.disk?.tempC != null ? `${Math.round(telemetry.disk.tempC)}°C` : "--°C"}</strong>
            <span style={{ color: "var(--text-muted)" }}>
              {telemetry?.disk?.usedPct != null ? `${Math.round(telemetry.disk.usedPct)}%` : "--%"}
            </span>
          </span>

          {(telemetry?.npu?.loadPct != null || telemetry?.npu?.tempC != null) && (
            <span className="inline-flex items-center gap-1.5">
              <Activity size={15} strokeWidth={1.75} style={{ color: "var(--accent)" }} />
              <span style={{ color: "var(--text-secondary)" }}>NPU</span>
              <strong>{telemetry?.npu?.loadPct != null ? `${Math.round(telemetry.npu.loadPct)}%` : "--%"}</strong>
              {telemetry?.npu?.tempC != null && (
                <span style={{ color: "var(--text-muted)" }}>{Math.round(telemetry.npu.tempC)}°C</span>
              )}
            </span>
          )}

          <span className="inline-flex items-center gap-1.5">
            <Network size={15} strokeWidth={1.75} style={{ color: "var(--accent)" }} />
            <span style={{ color: "var(--text-secondary)" }}>NET</span>
            <strong>
              {telemetry?.network?.downloadKbps != null
                ? telemetry.network.downloadKbps >= 1024
                  ? `↓${(telemetry.network.downloadKbps / 1024).toFixed(1)}M`
                  : `↓${Math.round(telemetry.network.downloadKbps)}K`
                : "↓--"}
            </strong>
            <span style={{ color: "var(--text-muted)" }}>
              {telemetry?.network?.uploadKbps != null
                ? telemetry.network.uploadKbps >= 1024
                  ? `↑${(telemetry.network.uploadKbps / 1024).toFixed(1)}M`
                  : `↑${Math.round(telemetry.network.uploadKbps)}K`
                : "↑--"}
            </span>
          </span>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {!pawnioOk && (
            <span
              className="px-2.5 py-1 rounded-full text-xs font-semibold border inline-flex items-center gap-1.5"
              style={{
                backgroundColor: "var(--warning-soft)",
                borderColor: "var(--warning)",
                color: "var(--warning)",
              }}
            >
              <AlertTriangle size={13} strokeWidth={2} />
              {t.pawnioNotInstalled}
            </span>
          )}
          {!lhmOk && (
            <span
              className="px-2.5 py-1 rounded-full text-xs font-semibold border inline-flex items-center gap-1.5"
              style={{
                backgroundColor: "var(--warning-soft)",
                borderColor: "var(--warning)",
                color: "var(--warning)",
              }}
            >
              <AlertTriangle size={13} strokeWidth={2} />
              {lhmFound
                ? lang === "tr"
                  ? "LHM Kurulu (:8085 Web Sunucusu Kapalı)"
                  : "LHM Installed (Enable Web Server :8085)"
                : t.lhmNotInstalled}
            </span>
          )}
        </div>
      </div>

      {/* Single-Row Combined Filter Bar */}
      <div className="hero-card p-3 flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <div
            className="inline-flex rounded-xl p-1 border"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            {(
              [
                { id: "all", label: `${t.filterAll} (${devices.length})` },
                { id: "rgb", label: `${t.filterRgb} (${devices.filter((d) => d.info.zones.length > 0).length})` },
                { id: "peripherals", label: `${t.filterPeripherals} (${devices.filter((d) => d.info.zones.length === 0).length})` },
              ] as const
            ).map((cat) => {
              const active = category === cat.id;
              return (
                <button
                  key={cat.id}
                  type="button"
                  onClick={() => setCategory(cat.id)}
                  className="min-h-[38px] px-3 rounded-lg text-xs font-semibold cursor-pointer transition-colors"
                  style={{
                    backgroundColor: active ? "var(--accent)" : "transparent",
                    color: active ? "var(--accent-fg)" : "var(--text-secondary)",
                  }}
                >
                  {cat.label}
                </button>
              );
            })}
          </div>

          <div className="flex flex-wrap items-center gap-1">
            {brands.map((b) => {
              const active = brandFilter === b;
              return (
                <button
                  key={b}
                  type="button"
                  onClick={() => setBrandFilter(b)}
                  className="min-h-[38px] px-3 rounded-xl text-xs font-medium border cursor-pointer transition-colors"
                  style={{
                    backgroundColor: active ? "var(--accent-soft)" : "var(--bg-elevated)",
                    borderColor: active ? "var(--accent)" : "var(--border-hairline)",
                    color: active ? "var(--accent-hover)" : "var(--text-secondary)",
                  }}
                >
                  {b}
                </button>
              );
            })}
          </div>

          {initialKindFilter && (
            <button
              type="button"
              onClick={onClearKindFilter}
              className="min-h-[38px] px-3 rounded-xl text-xs font-semibold border cursor-pointer"
              style={{
                backgroundColor: "var(--accent-soft)",
                borderColor: "var(--accent)",
                color: "var(--accent-hover)",
              }}
            >
              {initialKindFilter} ✕
            </button>
          )}
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <div
            className="inline-flex rounded-xl p-0.5 border"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            <button
              type="button"
              aria-label="Grid view"
              onClick={() => setViewMode("grid")}
              className="ui-target-44 rounded-lg cursor-pointer"
              style={{
                backgroundColor: viewMode === "grid" ? "var(--bg-elevated)" : "transparent",
                color: viewMode === "grid" ? "var(--text-primary)" : "var(--text-secondary)",
              }}
            >
              <LayoutGrid size={16} strokeWidth={1.75} />
            </button>
            <button
              type="button"
              aria-label="List view"
              onClick={() => setViewMode("list")}
              className="ui-target-44 rounded-lg cursor-pointer"
              style={{
                backgroundColor: viewMode === "list" ? "var(--bg-elevated)" : "transparent",
                color: viewMode === "list" ? "var(--text-primary)" : "var(--text-secondary)",
              }}
            >
              <List size={16} strokeWidth={1.75} />
            </button>
          </div>

          <button
            type="button"
            onClick={() => void handleRefresh()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer whitespace-nowrap"
          >
            <RefreshCw size={15} strokeWidth={1.75} className={refreshing ? "animate-spin" : ""} />
            <span>{t.refresh}</span>
          </button>
        </div>
      </div>

      {filtered.length === 0 ? (
        <div className="hero-card p-10 text-center text-sm" style={{ color: "var(--text-secondary)" }}>
          {t.noDevices}
        </div>
      ) : (
        <div className="space-y-4">
          {renderSection(t.rgbDevices, rgbList)}
          {renderSection(t.nonRgbDevices, nonRgbList)}
          {receiverList.length > 0 && (
            <section className="space-y-3">
              <button
                type="button"
                onClick={() => setReceiversOpen((v) => !v)}
                className="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-wider cursor-pointer"
                style={{ color: "var(--text-secondary)" }}
              >
                {receiversOpen ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                <Usb size={14} />
                <span>
                  {lang === "tr" ? "USB Alıcılar & Dongle'lar" : "USB Receivers & Dongles"} ({receiverList.length})
                </span>
              </button>
              {receiversOpen && renderSection(lang === "tr" ? "Bağlı USB Alıcılar" : "Connected USB Receivers", receiverList)}
            </section>
          )}
        </div>
      )}
    </div>
  );
};
