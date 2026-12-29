import React, { useEffect, useMemo, useRef, useState } from "react";
import { ChevronDown, ChevronRight, Download, Fan, FileDown, Play, Plus, RotateCcw, Trash2, Upload, X } from "lucide-react";
import {
  FanCurveConfig,
  FanDashboardSnapshot,
  PcTelemetrySnapshot,
  SetupStatus,
  daemonRequest,
  probeSetupStatus,
  runFanTest,
  runFanTestAll,
  saveDownloadFile,
  stopFanTest,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";

interface FanPageProps {
  lang: Lang;
  snapshot: FanDashboardSnapshot | null;
  onRefresh: () => void;
}

const PRESETS = [
  { id: "ExtraSilent", label: "Extra Silent" },
  { id: "Silent", label: "Silent" },
  { id: "Medium", label: "Medium" },
  { id: "High", label: "High" },
] as const;

export const FanPage: React.FC<FanPageProps> = ({ lang, snapshot, onRefresh }) => {
  const t = strings[lang];
  const [selectedControlId, setSelectedControlId] = useState<string | null>(null);
  const [selectedCurveName, setSelectedCurveName] = useState<string | null>(null);
  const [installing, setInstalling] = useState(false);
  const [draggingIdx, setDraggingIdx] = useState<number | null>(null);
  const [draftPoints, setDraftPoints] = useState<[number, number][] | null>(null);
  const [dropActive, setDropActive] = useState(false);
  const [tuningOpen, setTuningOpen] = useState(false);
  const [customCurveOpen, setCustomCurveOpen] = useState(false);
  const [customCurveName, setCustomCurveName] = useState("");
  const [customCurveSensor, setCustomCurveSensor] = useState("");
  const [notice, setNotice] = useState<string | null>(null);
  const [setupStatus, setSetupStatus] = useState<SetupStatus | null>(null);
  const [telemetry, setTelemetry] = useState<PcTelemetrySnapshot | null>(null);
  const svgRef = useRef<SVGSVGElement | null>(null);

  useEffect(() => {
    void probeSetupStatus().then((st) => st && setSetupStatus(st));
    void daemonRequest<PcTelemetrySnapshot>("GET", "/api/telemetry")
      .then(setTelemetry)
      .catch(() => {});
  }, [snapshot?.config.installed]);

  useEffect(() => {
    if (!notice) return;
    const id = setTimeout(() => setNotice(null), 5000);
    return () => clearTimeout(id);
  }, [notice]);

  const visibleCards = useMemo(() => {
    if (!snapshot) return [];
    return snapshot.config.show_hidden
      ? snapshot.control_cards
      : snapshot.control_cards.filter((c) => !c.hidden);
  }, [snapshot]);

  const backendBadges = useMemo(() => {
    if (!snapshot) return [];
    const backends = new Set(snapshot.control_cards.map((c) => c.backend.toLowerCase()));
    const hasNvapi = Array.from(backends).some((b) => b.includes("nvapi") || b.includes("nvidia"));
    const hasNzxt = Array.from(backends).some((b) => b.includes("nzxt") || b.includes("kraken"));
    const hasPawn = Array.from(backends).some((b) => b.includes("pawn") || b.includes("super"));
    const hasLhm = Array.from(backends).some((b) => b.includes("lhm"));

    const statusFor = (active: boolean, installed: boolean | undefined, idleLabel = "Not Installed") =>
      active ? "Active" : installed ? "Installed" : idleLabel;

    return [
      { label: "NVAPI", state: statusFor(hasNvapi, setupStatus?.nvapi_found) },
      { label: "NZXT HID", state: hasNzxt ? "Active" : "Idle" },
      {
        label: "PawnIO",
        state: statusFor(hasPawn || Boolean(telemetry?.pawnioActive), setupStatus?.pawnio_found),
      },
      {
        label: "LHM",
        state: statusFor(hasLhm || Boolean(telemetry?.lhmActive), setupStatus?.lhm_found),
      },
    ];
  }, [snapshot, setupStatus, telemetry]);

  async function install() {
    if (installing) return;
    setInstalling(true);
    try {
      await daemonRequest("POST", "/api/plugins/fan/install");
      setNotice(lang === "tr" ? "Fan eklentisi kuruldu." : "Fan plugin installed.");
      onRefresh();
    } catch (e) {
      setNotice(String(e));
    } finally {
      setInstalling(false);
    }
  }

  async function uninstall() {
    await daemonRequest("POST", "/api/plugins/fan/uninstall");
    onRefresh();
  }

  async function resetToBios() {
    await daemonRequest("POST", "/api/plugins/fan/reset-auto");
    setNotice("Restored all channels to BIOS / Auto.");
    onRefresh();
  }

  async function applyPreset(preset: string) {
    await daemonRequest("POST", "/api/plugins/fan/preset", { preset });
    onRefresh();
  }

  async function updateFanConfig(patch: Record<string, unknown>) {
    await daemonRequest("POST", "/api/plugins/fan/config", patch);
    onRefresh();
  }

  async function exportFanConfig() {
    try {
      const cfg = await daemonRequest<unknown>("GET", "/api/plugins/fan/export");
      const savedPath = await saveDownloadFile(
        "rgb4all-fan-config.json",
        JSON.stringify(cfg, null, 2),
      );
      setNotice(`Exported: ${savedPath}`);
    } catch (e) {
      setNotice(String(e));
    }
  }

  async function updateControl(
    controlId: string,
    patch: { enabled?: boolean; selected_curve?: string | null; manual_control?: boolean; manual_pct?: number },
  ) {
    if (!snapshot) return;
    const controls = snapshot.config.controls.map((c) =>
      c.id === controlId ? { ...c, ...patch } : c,
    );
    await updateFanConfig({ controls });
  }

  async function updateCurveByName(curveName: string, nextCurve: FanCurveConfig) {
    if (!snapshot) return;
    const curves = snapshot.config.curves.map((c) => (c.name === curveName ? nextCurve : c));
    await updateFanConfig({ curves });
  }

  async function handleAddCustomCurve() {
    if (!snapshot) return;
    const rawName = customCurveName.trim() || `Custom Curve ${snapshot.config.curves.length + 1}`;
    const existingNames = new Set(snapshot.config.curves.map((c) => c.name.toLowerCase()));
    let name = rawName;
    let suffix = 2;
    while (existingNames.has(name.toLowerCase())) {
      name = `${rawName} (${suffix++})`;
    }
    const sensorId = customCurveSensor || snapshot.temp_sensors[0]?.id || "cpu";
    const newCurve: FanCurveConfig = {
      kind: "Graph",
      name,
      temp_source_id: sensorId,
      points: [
        [35, 25],
        [55, 45],
        [75, 75],
        [90, 100],
      ],
      hysteresis: {
        up_c: 2,
        down_c: 3,
        response_up_sec: 2,
        response_down_sec: 5,
      },
    };
    const curves = [...snapshot.config.curves, newCurve];
    let controls = snapshot.config.controls;
    if (selCard) {
      const existsInControls = controls.some((c) => c.id === selCard.id);
      controls = existsInControls
        ? controls.map((c) =>
            c.id === selCard.id ? { ...c, selected_curve: name, manual_control: false } : c,
          )
        : [
            ...controls,
            {
              id: selCard.id,
              nickname: selCard.nickname,
              enabled: selCard.enabled,
              hidden: selCard.hidden,
              selected_curve: name,
              manual_control: false,
              manual_pct: selCard.target_pct,
            },
          ];
    }
    try {
      await updateFanConfig({ curves, controls });
      setSelectedCurveName(name);
      setCustomCurveName("");
      setCustomCurveOpen(false);
      setNotice(lang === "tr" ? `Özel eğri eklendi: ${name}` : `Added custom curve: ${name}`);
      onRefresh();
    } catch (e) {
      setNotice(String(e));
    }
  }

  function handleFile(file: File | undefined) {
    if (!file) return;
    const reader = new FileReader();
    reader.onload = async () => {
      if (typeof reader.result === "string") {
        try {
          await daemonRequest("POST", "/api/plugins/fan/import-fancontrol", { json: reader.result });
          setNotice("Imported FanControl configuration.");
          onRefresh();
        } catch (e) {
          setNotice(String(e));
        }
      }
    };
    reader.readAsText(file);
  }

  if (!snapshot?.config.installed) {
    return (
      <div className="max-w-xl mx-auto p-10">
        <div className="hero-card p-8 text-center space-y-4">
          <Fan size={36} strokeWidth={1.75} className="mx-auto" style={{ color: "var(--accent)" }} />
          <h2 className="text-lg font-bold">{t.fanControl}</h2>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {t.pluginFanDesc}
          </p>
          <button
            type="button"
            disabled={installing}
            onClick={() => void install()}
            className="min-h-[44px] px-5 rounded-xl text-xs font-bold inline-flex items-center gap-2 cursor-pointer disabled:opacity-60"
            style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
          >
            <Download size={15} strokeWidth={1.75} />
            <span>{installing ? (lang === "tr" ? "Kuruluyor..." : "Installing...") : t.installPlugin}</span>
          </button>
        </div>
      </div>
    );
  }

  // IMPORTANT: resolve selected channel & curve FIRST before rendering any options/SVG
  const curves = snapshot.config.curves;
  const selCard =
    visibleCards.find((c) => c.id === selectedControlId) ?? visibleCards[0] ?? null;
  const activeCurve =
    (selectedCurveName ? curves.find((c) => c.name === selectedCurveName) : undefined) ??
    (selCard?.selected_curve
      ? curves.find((c) => c.name === selCard.selected_curve)
      : undefined) ??
    curves[0] ??
    null;

  const isRpmUnit = snapshot.config.control_unit === "Rpm";
  const maxChannelRpm = useMemo(() => {
    if (selCard?.rpm && selCard.rpm > 100 && selCard.target_pct > 5) {
      const est = Math.round(selCard.rpm / (selCard.target_pct / 100) / 100) * 100;
      return Math.max(1200, Math.min(6000, est));
    }
    return 2400;
  }, [selCard?.rpm, selCard?.target_pct]);
  const pctToRpm = (pct: number) =>
    Math.round((Math.max(0, Math.min(100, pct)) / 100) * maxChannelRpm);
  const rpmToPct = (rpm: number) =>
    Math.max(0, Math.min(100, Math.round((rpm / maxChannelRpm) * 100)));

  const graphPoints: [number, number][] =
    activeCurve?.kind === "Graph" ? draftPoints ?? activeCurve.points : [];

  const W = 960;
  const H = 250;
  const PAD_X = 52;
  const PAD_Y = 26;

  const toX = (temp: number) =>
    PAD_X + ((Math.max(20, Math.min(100, temp)) - 20) / 80) * (W - PAD_X * 2);
  const toY = (pct: number) =>
    H - PAD_Y - (Math.max(0, Math.min(100, pct)) / 100) * (H - PAD_Y * 2);
  const fromClient = (clientX: number, clientY: number): [number, number] => {
    const rect = svgRef.current?.getBoundingClientRect();
    if (!rect) return [50, 50];
    const x = ((clientX - rect.left) / rect.width) * W;
    const y = ((clientY - rect.top) / rect.height) * H;
    const temp = Math.round(20 + ((x - PAD_X) / (W - PAD_X * 2)) * 80);
    const pct = Math.round(100 - ((y - PAD_Y) / (H - PAD_Y * 2)) * 100);
    return [Math.max(20, Math.min(100, temp)), Math.max(0, Math.min(100, pct))];
  };

  return (
    <div className="max-w-7xl mx-auto p-5 space-y-5">
      {/* Inline Header: Title + Status Pills together on the same row */}
      <div className="hero-card p-4 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-2">
            <span
              className="px-2.5 py-1 rounded-full text-[11px] font-semibold border"
              style={{
                backgroundColor: snapshot.config.active_control ? "var(--success-soft)" : "var(--warning-soft)",
                borderColor: snapshot.config.active_control ? "var(--success)" : "var(--warning)",
                color: snapshot.config.active_control ? "var(--success)" : "var(--warning)",
              }}
            >
              {snapshot.config.active_control ? t.activeControlMode : t.readOnlyMode}
            </span>
            {backendBadges.map((b) => {
              const isActive = b.state === "Active";
              const isInstalled = b.state === "Installed";
              return (
                <span
                  key={b.label}
                  className="px-2.5 py-1 rounded-full text-[11px] font-mono border"
                  style={{
                    backgroundColor: isActive
                      ? "var(--success-soft)"
                      : isInstalled
                        ? "var(--accent-soft)"
                        : "var(--bg-elevated)",
                    borderColor: isActive
                      ? "var(--success)"
                      : isInstalled
                        ? "var(--accent)"
                        : "var(--border-hairline)",
                    color: isActive
                      ? "var(--success)"
                      : isInstalled
                        ? "var(--accent-hover)"
                        : "var(--text-muted)",
                  }}
                >
                  {b.label}: {b.state}
                </span>
              );
            })}
          </div>

          <button
            type="button"
            onClick={() => void uninstall()}
            className="hero-ctrl px-3 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
            style={{ color: "var(--danger)" }}
          >
            <Trash2 size={14} strokeWidth={1.75} />
            <span>{t.uninstallPlugin}</span>
          </button>
        </div>

        {/* Action Toolbar */}
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={() => void updateFanConfig({ active_control: !snapshot.config.active_control })}
            className="min-h-[44px] px-4 rounded-xl text-xs font-bold border cursor-pointer"
            style={{
              backgroundColor: snapshot.config.active_control ? "var(--accent)" : "var(--bg-elevated)",
              color: snapshot.config.active_control ? "var(--accent-fg)" : "var(--text-primary)",
              borderColor: "var(--border-hairline)",
            }}
          >
            {snapshot.config.active_control ? t.activeControlMode : t.readOnlyMode}
          </button>

          <button
            type="button"
            onClick={() => void resetToBios()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
            style={{ color: "var(--warning)" }}
          >
            <RotateCcw size={14} strokeWidth={1.75} />
            <span>{t.resetToBios}</span>
          </button>

          <label
            onDragOver={(e) => {
              e.preventDefault();
              setDropActive(true);
            }}
            onDragLeave={() => setDropActive(false)}
            onDrop={(e) => {
              e.preventDefault();
              setDropActive(false);
              handleFile(e.dataTransfer.files?.[0]);
            }}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
            style={{
              borderColor: dropActive ? "var(--accent)" : "var(--border-hairline)",
              backgroundColor: dropActive ? "var(--accent-soft)" : undefined,
            }}
          >
            <Upload size={14} strokeWidth={1.75} />
            <span>{t.importFanJson}</span>
            <input
              type="file"
              accept=".json,application/json"
              className="hidden"
              onChange={(e) => handleFile(e.target.files?.[0])}
            />
          </label>

          <button
            type="button"
            onClick={() => void exportFanConfig()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
          >
            <FileDown size={14} strokeWidth={1.75} />
            <span>{t.exportFanConfig}</span>
          </button>

          <div
            className="inline-flex rounded-xl p-0.5 border"
            style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
          >
            {(["Percent", "Rpm"] as const).map((unit) => {
              const active = snapshot.config.control_unit === unit;
              return (
                <button
                  key={unit}
                  type="button"
                  onClick={() => void updateFanConfig({ control_unit: unit })}
                  className="min-h-[38px] px-3 rounded-lg text-xs font-bold cursor-pointer"
                  style={{
                    backgroundColor: active ? "var(--accent)" : "transparent",
                    color: active ? "var(--accent-fg)" : "var(--text-secondary)",
                  }}
                >
                  {unit === "Percent" ? "% PWM" : "RPM"}
                </button>
              );
            })}
          </div>

          <button
            type="button"
            onClick={() => void updateFanConfig({ show_hidden: !snapshot.config.show_hidden })}
            className="hero-ctrl px-3 text-xs font-semibold cursor-pointer"
            style={{
              borderColor: snapshot.config.show_hidden ? "var(--accent)" : "var(--border-hairline)",
              backgroundColor: snapshot.config.show_hidden ? "var(--accent-soft)" : undefined,
            }}
          >
            {t.showHidden}
          </button>

          <button
            type="button"
            onClick={() => {
              if (snapshot.test_status) {
                void stopFanTest()
                  .then(() => {
                    setNotice(lang === "tr" ? "Fan testi durduruldu." : "Fan test stopped.");
                    onRefresh();
                  })
                  .catch((e) => setNotice(String(e)));
              } else {
                void runFanTestAll(65, 20, false)
                  .then(() => {
                    setNotice(
                      lang === "tr"
                        ? "Tüm fanlar %65 hızda 20 sn test ediliyor..."
                        : "Testing all fans at 65% for 20s...",
                    );
                    onRefresh();
                  })
                  .catch((e) => setNotice(String(e)));
              }
            }}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
            style={{
              borderColor: snapshot.test_status ? "var(--warning)" : "var(--border-hairline)",
              backgroundColor: snapshot.test_status ? "var(--warning-soft)" : undefined,
              color: snapshot.test_status ? "var(--warning)" : "var(--text-primary)",
            }}
          >
            <Play size={13} strokeWidth={2} />
            <span>
              {snapshot.test_status
                ? `${lang === "tr" ? "Testi Durdur" : "Stop Test"} (${snapshot.test_status.remaining_sec}s)`
                : lang === "tr"
                  ? "Tümünü Test Et"
                  : "Test All"}
            </span>
          </button>
        </div>
      </div>

      {notice && (
        <div
          className="hero-card px-4 py-2 text-xs flex items-center justify-between"
          style={{ backgroundColor: "var(--accent-soft)", borderColor: "var(--accent)" }}
        >
          <span className="truncate">{notice}</span>
          <button type="button" onClick={() => setNotice(null)} className="ui-target-44 cursor-pointer font-bold">
            ✕
          </button>
        </div>
      )}

      {/* Channel Control Cards ABOVE the Curve Editor */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
        {visibleCards.map((card) => {
          const isSelected = selCard?.id === card.id;
          const primary =
            snapshot.config.control_unit === "Rpm"
              ? `${card.rpm != null ? Math.round(card.rpm) : "--"} RPM`
              : `${Math.round(card.target_pct)}%`;
          const secondary =
            snapshot.config.control_unit === "Rpm"
              ? `${Math.round(card.target_pct)}% PWM`
              : `${card.rpm != null ? Math.round(card.rpm) : "--"} RPM`;

          return (
            <div
              key={card.id}
              className="hero-card p-4 space-y-3 transition-colors"
              style={{
                borderColor: isSelected ? "var(--accent)" : "var(--border-hairline)",
              }}
            >
              <div className="flex items-start justify-between gap-2">
                <div className="min-w-0">
                  <div className="text-sm font-bold truncate">{card.nickname}</div>
                  <div className="text-[11px] font-mono" style={{ color: "var(--text-secondary)" }}>
                    {card.backend} · {secondary}
                  </div>
                </div>
                <div className="flex items-center gap-2 shrink-0">
                  <span className="text-sm font-mono font-bold">{primary}</span>
                  <button
                    type="button"
                    className="pill-toggle"
                    data-on={card.enabled ? "true" : "false"}
                    onClick={() => void updateControl(card.id, { enabled: !card.enabled })}
                  />
                </div>
              </div>

              <div className="flex items-center gap-2">
                <select
                  value={card.selected_curve ?? ""}
                  onChange={(e) =>
                    void updateControl(card.id, {
                      selected_curve: e.target.value || null,
                      manual_control: !e.target.value,
                    })
                  }
                  className="hero-ctrl flex-1 px-2.5 text-xs outline-none"
                >
                  <option value="">Manual</option>
                  {curves.map((c) => (
                    <option key={c.name} value={c.name}>
                      {c.name}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  onClick={() => {
                    setSelectedControlId(card.id);
                    setSelectedCurveName(card.selected_curve ?? null);
                    setDraftPoints(null);
                    setDraggingIdx(null);
                  }}
                  className="min-h-[44px] px-3 rounded-xl text-xs font-semibold border cursor-pointer"
                  style={{
                    backgroundColor: isSelected ? "var(--accent)" : "var(--bg-elevated)",
                    color: isSelected ? "var(--accent-fg)" : "var(--text-primary)",
                    borderColor: isSelected ? "var(--accent)" : "var(--border-hairline)",
                  }}
                >
                  {t.editCurve}
                </button>
              </div>

              <div className="flex items-center justify-between text-[11px]">
                <span style={{ color: card.failsafe_active ? "var(--danger)" : "var(--text-muted)" }}>
                  {card.failsafe_active
                    ? "Fail-safe"
                    : card.overridden_external
                      ? "External override"
                      : card.enabled
                        ? t.active
                        : "Off"}
                </span>
                <button
                  type="button"
                  onClick={() =>
                    void runFanTest(card.id, 70, 20)
                      .then(() => {
                        setNotice(
                          lang === "tr"
                            ? `${card.nickname} %70 hızda 20 sn test ediliyor...`
                            : `Testing ${card.nickname} at 70% for 20s...`,
                        );
                        onRefresh();
                      })
                      .catch((e) => setNotice(String(e)))
                  }
                  className="inline-flex items-center gap-1 font-semibold cursor-pointer"
                  style={{ color: "var(--accent-hover)" }}
                >
                  <Play size={12} strokeWidth={2} />
                  <span>{t.testFan}</span>
                </button>
              </div>
            </div>
          );
        })}
      </div>

      {/* Per-Channel Curve Editor */}
      {activeCurve && (
        <section className="hero-card p-5 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex flex-wrap items-center gap-2">
              <h2 className="text-sm font-bold">
                {t.selectedChannelCurve}: {selCard?.nickname ?? activeCurve.name}
              </h2>
              <select
                value={activeCurve.name}
                onChange={(e) => setSelectedCurveName(e.target.value)}
                className="hero-ctrl px-2.5 text-[11px] font-mono outline-none"
              >
                {curves.map((c) => (
                  <option key={c.name} value={c.name}>
                    {c.name} ({c.kind})
                  </option>
                ))}
              </select>
            </div>

            <div className="flex flex-wrap gap-1.5">
              {PRESETS.map((p) => {
                const isAct = snapshot.config.active_preset === p.id;
                return (
                  <button
                    key={p.id}
                    type="button"
                    onClick={() => void applyPreset(p.id)}
                    className="min-h-[44px] px-3 rounded-xl text-xs font-semibold border cursor-pointer"
                    style={{
                      backgroundColor: isAct ? "var(--accent)" : "var(--bg-elevated)",
                      color: isAct ? "var(--accent-fg)" : "var(--text-primary)",
                      borderColor: "var(--border-hairline)",
                    }}
                  >
                    {p.label}
                  </button>
                );
              })}
              <button
                type="button"
                onClick={() => setCustomCurveOpen((v) => !v)}
                className="min-h-[44px] px-3 rounded-xl text-xs font-semibold border inline-flex items-center gap-1 cursor-pointer"
                style={{
                  backgroundColor: customCurveOpen ? "var(--accent-soft)" : "var(--bg-elevated)",
                  borderColor: customCurveOpen ? "var(--accent)" : "var(--border-hairline)",
                  color: customCurveOpen ? "var(--accent-hover)" : "var(--text-primary)",
                }}
              >
                <Plus size={14} strokeWidth={2} />
                <span>{t.addCustomCurve.replace(/^\+\s*/, "")}</span>
              </button>
            </div>
          </div>

          {customCurveOpen && (
            <div
              className="p-3 rounded-xl border flex flex-wrap items-center gap-2"
              style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
            >
              <input
                type="text"
                placeholder="Custom Curve Name..."
                value={customCurveName}
                onChange={(e) => setCustomCurveName(e.target.value)}
                className="hero-ctrl flex-1 min-w-[160px] px-3 text-xs outline-none"
              />
              <select
                value={customCurveSensor || snapshot.temp_sensors[0]?.id || ""}
                onChange={(e) => setCustomCurveSensor(e.target.value)}
                className="hero-ctrl px-3 text-xs outline-none"
              >
                {snapshot.temp_sensors.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name}
                  </option>
                ))}
              </select>
              <button
                type="button"
                onClick={() => void handleAddCustomCurve()}
                className="min-h-[44px] px-4 rounded-xl text-xs font-bold cursor-pointer"
                style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
              >
                {t.save}
              </button>
            </div>
          )}

          {activeCurve.kind === "Graph" ? (
            <>
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex flex-wrap items-center gap-2">
                  <label className="text-xs font-medium" style={{ color: "var(--text-secondary)" }}>
                    {t.sensorLabel}:
                  </label>
                  <select
                    value={activeCurve.temp_source_id}
                    onChange={(e) =>
                      void updateCurveByName(activeCurve.name, {
                        ...activeCurve,
                        temp_source_id: e.target.value,
                      })
                    }
                    className="hero-ctrl px-3 text-xs outline-none"
                  >
                    {snapshot.temp_sensors.map((s) => (
                      <option key={s.id} value={s.id}>
                        {s.name} {s.temp_c != null ? `(${Math.round(s.temp_c)}°C)` : ""}
                      </option>
                    ))}
                  </select>
                </div>

                <button
                  type="button"
                  onClick={() => {
                    const pts: [number, number][] = [...activeCurve.points, [65, 55] as [number, number]].sort(
                      (a, b) => a[0] - b[0],
                    );
                    void updateCurveByName(activeCurve.name, { ...activeCurve, points: pts });
                  }}
                  className="min-h-[44px] px-3.5 rounded-xl text-xs font-bold cursor-pointer"
                  style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                >
                  {t.addPoint}
                </button>
              </div>

              <svg
                ref={svgRef}
                viewBox={`0 0 ${W} ${H}`}
                className="w-full h-64 rounded-xl border"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
                onMouseMove={(e) => {
                  if (draggingIdx === null) return;
                  const nextPt = fromClient(e.clientX, e.clientY);
                  const base = draftPoints ?? activeCurve.points;
                  setDraftPoints(base.map((p, i) => (i === draggingIdx ? nextPt : p)));
                }}
                onMouseUp={() => {
                  if (draggingIdx !== null) {
                    const committed = (draftPoints ?? activeCurve.points)
                      .slice()
                      .sort((a, b) => a[0] - b[0]);
                    setDraggingIdx(null);
                    setDraftPoints(null);
                    void updateCurveByName(activeCurve.name, { ...activeCurve, points: committed });
                  }
                }}
                onMouseLeave={() => {
                  if (draggingIdx !== null) {
                    const committed = (draftPoints ?? activeCurve.points)
                      .slice()
                      .sort((a, b) => a[0] - b[0]);
                    setDraggingIdx(null);
                    setDraftPoints(null);
                    void updateCurveByName(activeCurve.name, { ...activeCurve, points: committed });
                  }
                }}
              >
                {[0, 25, 50, 75, 100].map((pct) => (
                  <g key={pct}>
                    <line
                      x1={PAD_X}
                      y1={toY(pct)}
                      x2={W - PAD_X}
                      y2={toY(pct)}
                      stroke="var(--border-hairline)"
                      strokeDasharray="3 3"
                    />
                    <text x="6" y={toY(pct) + 4} fontSize="11" fill="var(--text-muted)">
                      {isRpmUnit ? `${pctToRpm(pct)}` : `${pct}%`}
                    </text>
                  </g>
                ))}
                {[20, 40, 60, 80, 100].map((temp) => (
                  <text
                    key={temp}
                    x={toX(temp)}
                    y={H - 6}
                    textAnchor="middle"
                    fontSize="11"
                    fill="var(--text-muted)"
                  >
                    {temp}°C
                  </text>
                ))}
                <polyline
                  fill="none"
                  stroke="var(--accent)"
                  strokeWidth="3"
                  points={graphPoints
                    .slice()
                    .sort((a, b) => a[0] - b[0])
                    .map(([temp, pct]) => `${toX(temp)},${toY(pct)}`)
                    .join(" ")}
                />
                {graphPoints.map(([temp, pct], idx) => (
                  <g
                    key={idx}
                    onMouseDown={() => {
                      setDraftPoints(activeCurve.points.slice());
                      setDraggingIdx(idx);
                    }}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      if (activeCurve.points.length <= 2) return;
                      const next = activeCurve.points.filter((_, i) => i !== idx);
                      void updateCurveByName(activeCurve.name, { ...activeCurve, points: next });
                    }}
                    style={{ cursor: "grab" }}
                  >
                    <circle
                      cx={toX(temp)}
                      cy={toY(pct)}
                      r="7"
                      fill="var(--accent)"
                      stroke="#ffffff"
                      strokeWidth="2"
                    />
                    <text
                      x={toX(temp)}
                      y={toY(pct) - 12}
                      textAnchor="middle"
                      fontSize="11"
                      fill="var(--text-secondary)"
                    >
                      {Math.round(temp)}°C / {isRpmUnit ? `${pctToRpm(pct)} RPM` : `${Math.round(pct)}%`}
                    </text>
                  </g>
                ))}
              </svg>

              {/* Editable Point Cards: Delete (x) + [-] [number input] [+] */}
              <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2.5">
                {activeCurve.points.map(([temp, pct], idx) => (
                  <div
                    key={idx}
                    className="p-3 rounded-xl border space-y-2"
                    style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
                  >
                    <div className="flex items-center justify-between gap-2 text-xs font-mono">
                      <div className="flex items-center gap-1">
                        <input
                          type="number"
                          min={20}
                          max={100}
                          value={Math.round(temp)}
                          onChange={(e) => {
                            const val = Math.max(20, Math.min(100, Number(e.target.value) || 20));
                            const next = activeCurve.points
                              .map((p, i) => (i === idx ? ([val, p[1]] as [number, number]) : p))
                              .sort((a, b) => a[0] - b[0]);
                            void updateCurveByName(activeCurve.name, { ...activeCurve, points: next });
                          }}
                          className="w-14 px-1.5 py-1 rounded-lg border font-mono text-xs text-center outline-none"
                          style={{
                            backgroundColor: "var(--bg-elevated)",
                            borderColor: "var(--border-hairline)",
                            color: "var(--text-primary)",
                          }}
                        />
                        <span style={{ color: "var(--text-muted)" }}>°C</span>
                      </div>

                      <button
                        type="button"
                        aria-label={t.removePoint}
                        disabled={activeCurve.points.length <= 2}
                        onClick={() => {
                          if (activeCurve.points.length <= 2) return;
                          const next = activeCurve.points.filter((_, i) => i !== idx);
                          void updateCurveByName(activeCurve.name, { ...activeCurve, points: next });
                        }}
                        className="p-1.5 rounded-lg cursor-pointer disabled:opacity-30 hover:text-[var(--danger)]"
                        style={{ color: "var(--text-muted)" }}
                      >
                        <X size={14} strokeWidth={2} />
                      </button>
                    </div>

                    <div className="flex items-center gap-1.5">
                      <button
                        type="button"
                        aria-label="Decrease duty"
                        onClick={() => {
                          const nextPct = isRpmUnit
                            ? rpmToPct(Math.max(0, pctToRpm(pct) - 100))
                            : Math.max(0, Math.round(pct) - 5);
                          const next = activeCurve.points.map((p, i) =>
                            i === idx ? ([p[0], nextPct] as [number, number]) : p,
                          );
                          void updateCurveByName(activeCurve.name, { ...activeCurve, points: next });
                        }}
                        className="hero-ctrl w-10 text-sm font-bold cursor-pointer"
                      >
                        -
                      </button>
                      <div className="relative flex-1">
                        <input
                          type="number"
                          min={0}
                          max={isRpmUnit ? maxChannelRpm : 100}
                          step={isRpmUnit ? 50 : 1}
                          value={isRpmUnit ? pctToRpm(pct) : Math.round(pct)}
                          onChange={(e) => {
                            const raw = Number(e.target.value) || 0;
                            const val = isRpmUnit
                              ? rpmToPct(Math.max(0, Math.min(maxChannelRpm, raw)))
                              : Math.max(0, Math.min(100, raw));
                            const next = activeCurve.points.map((p, i) =>
                              i === idx ? ([p[0], val] as [number, number]) : p,
                            );
                            void updateCurveByName(activeCurve.name, { ...activeCurve, points: next });
                          }}
                          className={`hero-ctrl w-full px-2 ${isRpmUnit ? "pr-9" : "pr-5"} font-mono text-xs text-center font-bold outline-none`}
                        />
                        <span
                          className="absolute right-2 top-1/2 -translate-y-1/2 text-[11px] font-mono pointer-events-none"
                          style={{ color: "var(--text-muted)" }}
                        >
                          {isRpmUnit ? "RPM" : "%"}
                        </span>
                      </div>
                      <button
                        type="button"
                        aria-label="Increase duty"
                        onClick={() => {
                          const nextPct = isRpmUnit
                            ? rpmToPct(Math.min(maxChannelRpm, pctToRpm(pct) + 100))
                            : Math.min(100, Math.round(pct) + 5);
                          const next = activeCurve.points.map((p, i) =>
                            i === idx ? ([p[0], nextPct] as [number, number]) : p,
                          );
                          void updateCurveByName(activeCurve.name, { ...activeCurve, points: next });
                        }}
                        className="hero-ctrl w-10 text-sm font-bold cursor-pointer"
                      >
                        +
                      </button>
                    </div>
                  </div>
                ))}
              </div>

              {/* Collapsible Hysteresis Tuning */}
              <button
                type="button"
                onClick={() => setTuningOpen((v) => !v)}
                className="hero-ctrl w-full px-4 flex items-center justify-between text-xs font-semibold cursor-pointer"
              >
                <span>{t.tuningLabel}</span>
                {tuningOpen ? <ChevronDown size={15} /> : <ChevronRight size={15} />}
              </button>
              {tuningOpen && activeCurve.hysteresis && (
                <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs">
                  {(
                    [
                      { k: "up_c", label: t.hystUp, unit: "°C" },
                      { k: "down_c", label: t.hystDown, unit: "°C" },
                      { k: "response_up_sec", label: "Step Up", unit: "s" },
                      { k: "response_down_sec", label: "Step Down", unit: "s" },
                    ] as const
                  ).map((f) => (
                    <div key={f.k}>
                      <div className="mb-1" style={{ color: "var(--text-secondary)" }}>
                        {f.label} ({f.unit})
                      </div>
                      <input
                        type="number"
                        value={activeCurve.hysteresis?.[f.k] ?? 0}
                        onChange={(e) => {
                          if (!activeCurve.hysteresis) return;
                          void updateCurveByName(activeCurve.name, {
                            ...activeCurve,
                            hysteresis: {
                              ...activeCurve.hysteresis,
                              [f.k]: Number(e.target.value),
                            },
                          });
                        }}
                        className="hero-ctrl w-full px-3 font-mono text-xs outline-none"
                      />
                    </div>
                  ))}
                </div>
              )}
            </>
          ) : (
            <div
              className="rounded-xl p-4 border text-xs"
              style={{
                backgroundColor: "var(--bg-canvas)",
                borderColor: "var(--border-hairline)",
                color: "var(--text-secondary)",
              }}
            >
              {t.mixCurveNote} <strong>{activeCurve.function}</strong> →{" "}
              {activeCurve.curve_names.join(" + ")}
            </div>
          )}
        </section>
      )}
    </div>
  );
};
