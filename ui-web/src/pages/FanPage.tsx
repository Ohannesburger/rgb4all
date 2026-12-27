import React, { useRef, useState } from "react";
import { Download, Fan, FileDown, RotateCcw, Trash2, Upload } from "lucide-react";
import { FanCurveConfig, FanDashboardSnapshot, daemonRequest, saveDownloadFile } from "../lib/api";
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
  const [selectedCurveIdx, setSelectedCurveIdx] = useState(0);
  const [draggingIdx, setDraggingIdx] = useState<number | null>(null);
  const [draftPoints, setDraftPoints] = useState<[number, number][] | null>(null);
  const [dropActive, setDropActive] = useState(false);
  const [exportMsg, setExportMsg] = useState<string | null>(null);
  const svgRef = useRef<SVGSVGElement | null>(null);

  async function install() {
    await daemonRequest("POST", "/api/plugins/fan/install");
    onRefresh();
  }

  async function uninstall() {
    await daemonRequest("POST", "/api/plugins/fan/uninstall");
    onRefresh();
  }

  async function resetToBios() {
    await daemonRequest("POST", "/api/plugins/fan/reset-auto");
    onRefresh();
  }

  async function applyPreset(preset: string) {
    await daemonRequest("POST", "/api/plugins/fan/preset", { preset });
    onRefresh();
  }

  async function toggleActiveControl(active: boolean) {
    await daemonRequest("POST", "/api/plugins/fan/config", { active_control: active });
    onRefresh();
  }

  async function toggleShowHidden(show: boolean) {
    await daemonRequest("POST", "/api/plugins/fan/config", { show_hidden: show });
    onRefresh();
  }

  async function exportFanConfig() {
    try {
      const cfg = await daemonRequest<unknown>("GET", "/api/plugins/fan/export");
      const savedPath = await saveDownloadFile(
        "rgb4all-fan-config.json",
        JSON.stringify(cfg, null, 2),
      );
      setExportMsg(savedPath);
    } catch (e) {
      setExportMsg(String(e));
    }
  }

  async function updateControl(controlId: string, patch: { enabled?: boolean; selected_curve?: string | null }) {
    if (!snapshot) return;
    const controls = snapshot.config.controls.map((c) =>
      c.id === controlId ? { ...c, ...patch } : c,
    );
    await daemonRequest("POST", "/api/plugins/fan/config", { controls });
    onRefresh();
  }

  async function updateCurve(curveIdx: number, nextCurve: FanCurveConfig) {
    if (!snapshot) return;
    const curves = snapshot.config.curves.map((c, i) => (i === curveIdx ? nextCurve : c));
    await daemonRequest("POST", "/api/plugins/fan/config", { curves });
    onRefresh();
  }

  async function importFanControlText(rawJson: string) {
    await daemonRequest("POST", "/api/plugins/fan/import-fancontrol", { json: rawJson });
    onRefresh();
  }

  function handleFile(file: File | undefined) {
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === "string") {
        void importFanControlText(reader.result);
      }
    };
    reader.readAsText(file);
  }

  if (!snapshot?.config.installed) {
    return (
      <div className="max-w-xl mx-auto p-10">
        <div
          className="rounded-xl p-8 border text-center space-y-4"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <Fan size={36} className="mx-auto" style={{ color: "var(--accent)" }} />
          <h2 className="text-lg font-semibold">{t.fanControl}</h2>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {t.pluginFanDesc}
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

  const curves = snapshot.config.curves;
  const safeIdx = Math.min(selectedCurveIdx, Math.max(0, curves.length - 1));
  const activeCurve = curves[safeIdx];
  const graphPoints: [number, number][] =
    activeCurve?.kind === "Graph" ? draftPoints ?? activeCurve.points : [];

  const W = 560;
  const H = 230;
  const PAD = 32;

  const toX = (temp: number) =>
    PAD + ((Math.max(20, Math.min(100, temp)) - 20) / 80) * (W - PAD * 2);
  const toY = (pct: number) =>
    H - PAD - (Math.max(0, Math.min(100, pct)) / 100) * (H - PAD * 2);
  const fromClient = (clientX: number, clientY: number): [number, number] => {
    const rect = svgRef.current?.getBoundingClientRect();
    if (!rect) return [50, 50];
    const x = ((clientX - rect.left) / rect.width) * W;
    const y = ((clientY - rect.top) / rect.height) * H;
    const temp = Math.round(20 + ((x - PAD) / (W - PAD * 2)) * 80);
    const pct = Math.round(100 - ((y - PAD) / (H - PAD * 2)) * 100);
    return [Math.max(20, Math.min(100, temp)), Math.max(0, Math.min(100, pct))];
  };

  const visibleCards = snapshot.config.show_hidden
    ? snapshot.control_cards
    : snapshot.control_cards.filter((c) => !c.hidden);

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-xl font-semibold">{t.fanControl}</h1>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {visibleCards.length} channels ·{" "}
            {snapshot.config.active_control ? t.activeControlMode : t.readOnlyMode}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={() => void toggleActiveControl(!snapshot.config.active_control)}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border cursor-pointer"
            style={{
              backgroundColor: snapshot.config.active_control ? "var(--accent)" : "var(--bg-surface)",
              color: snapshot.config.active_control ? "#ffffff" : "var(--text-primary)",
              borderColor: "var(--border-hairline)",
            }}
          >
            {snapshot.config.active_control ? t.activeControlMode : t.readOnlyMode}
          </button>

          <button
            onClick={() => void toggleShowHidden(!snapshot.config.show_hidden)}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border cursor-pointer"
            style={{
              backgroundColor: snapshot.config.show_hidden ? "var(--accent-soft)" : "var(--bg-surface)",
              borderColor: snapshot.config.show_hidden ? "var(--accent)" : "var(--border-hairline)",
            }}
          >
            {t.showHidden}
          </button>

          <button
            onClick={() => void exportFanConfig()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer hover:bg-[var(--bg-hover)]"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
          >
            <FileDown size={13} />
            <span>{t.exportFanConfig}</span>
          </button>

          <button
            onClick={() => void resetToBios()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer hover:bg-[var(--bg-hover)]"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
          >
            <RotateCcw size={13} />
            <span>{t.resetToBios}</span>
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

      {exportMsg && (
        <div
          className="rounded-lg px-3.5 py-2 text-xs border flex items-center justify-between"
          style={{
            backgroundColor: "var(--accent-soft)",
            borderColor: "var(--accent)",
          }}
        >
          <span className="truncate">Exported: {exportMsg}</span>
          <button onClick={() => setExportMsg(null)} className="ml-3 font-semibold cursor-pointer">
            ✕
          </button>
        </div>
      )}

      {/* Presets + Drag-Drop FanControl JSON */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div
          className="rounded-xl p-4 border space-y-2.5"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <div className="text-xs font-medium" style={{ color: "var(--text-secondary)" }}>
            {t.fanPresets}
          </div>
          <div className="grid grid-cols-4 gap-2">
            {PRESETS.map((p) => {
              const isAct = snapshot.config.active_preset === p.id;
              return (
                <button
                  key={p.id}
                  onClick={() => void applyPreset(p.id)}
                  className="py-2 rounded-lg text-xs font-medium border cursor-pointer hover:border-[var(--accent)]"
                  style={{
                    backgroundColor: isAct ? "var(--accent-soft)" : "var(--bg-elevated)",
                    borderColor: isAct ? "var(--accent)" : "var(--border-hairline)",
                  }}
                >
                  {p.label}
                </button>
              );
            })}
          </div>
        </div>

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
          className="rounded-xl p-4 border border-dashed flex items-center justify-center gap-2.5 text-xs cursor-pointer transition-colors"
          style={{
            backgroundColor: dropActive ? "var(--accent-soft)" : "var(--bg-surface)",
            borderColor: dropActive ? "var(--accent)" : "var(--border-strong)",
            color: "var(--text-secondary)",
          }}
        >
          <Upload size={15} />
          <span>{t.dropJsonHint}</span>
          <input
            type="file"
            accept=".json,application/json"
            className="hidden"
            onChange={(e) => handleFile(e.target.files?.[0])}
          />
        </label>
      </div>

      {/* Control Cards */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
        {visibleCards.map((card) => (
          <div
            key={card.id}
            className="rounded-xl p-4 border space-y-3"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <div className="text-sm font-semibold truncate">{card.nickname}</div>
                <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                  {card.backend} · {card.rpm != null ? `${Math.round(card.rpm)} RPM` : "-- RPM"}
                </div>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                <span className="text-sm font-bold">{Math.round(card.target_pct)}%</span>
                <button
                  type="button"
                  className="pill-toggle"
                  data-on={card.enabled ? "true" : "false"}
                  onClick={() => void updateControl(card.id, { enabled: !card.enabled })}
                />
              </div>
            </div>

            <div className="flex items-center justify-between gap-2">
              <select
                value={card.selected_curve ?? ""}
                onChange={(e) =>
                  void updateControl(card.id, {
                    selected_curve: e.target.value || null,
                  })
                }
                className="flex-1 px-2.5 py-1.5 rounded-lg text-xs border outline-none"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-hairline)",
                  color: "var(--text-primary)",
                }}
              >
                <option value="">Manual</option>
                {curves.map((c) => (
                  <option key={c.name} value={c.name}>
                    {c.name}
                  </option>
                ))}
              </select>
              <span
                className="text-[11px] shrink-0"
                style={{ color: card.failsafe_active ? "var(--danger)" : "var(--text-secondary)" }}
              >
                {card.failsafe_active ? "Fail-safe" : card.enabled ? t.active : "Off"}
              </span>
            </div>
          </div>
        ))}
      </div>

      {/* Interactive SVG Curve Editor */}
      {activeCurve && (
        <div
          className="rounded-xl p-5 border space-y-4"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2.5">
              <span className="text-sm font-semibold">{t.curves}:</span>
              <select
                value={safeIdx}
                onChange={(e) => {
                  setSelectedCurveIdx(Number(e.target.value));
                  setDraftPoints(null);
                  setDraggingIdx(null);
                }}
                className="px-2.5 py-1.5 rounded-lg text-xs border outline-none"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-hairline)",
                  color: "var(--text-primary)",
                }}
              >
                {curves.map((c, idx) => (
                  <option key={c.name} value={idx}>
                    {c.name} ({c.kind})
                  </option>
                ))}
              </select>
            </div>

            {activeCurve.kind === "Graph" && (
              <div className="flex items-center gap-3">
                <span className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                  {t.removePointHint}
                </span>
                <button
                  onClick={() => {
                    const pts: [number, number][] = [
                      ...activeCurve.points,
                      [65, 55] as [number, number],
                    ].sort((a, b) => a[0] - b[0]);
                    void updateCurve(safeIdx, { ...activeCurve, points: pts });
                  }}
                  className="px-3 py-1 rounded-lg text-xs font-medium text-white cursor-pointer"
                  style={{ backgroundColor: "var(--accent)" }}
                >
                  {t.addPoint}
                </button>
              </div>
            )}
          </div>

          {activeCurve.kind === "Graph" ? (
            <svg
              ref={svgRef}
              viewBox={`0 0 ${W} ${H}`}
              className="w-full h-60 rounded-lg border"
              style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              onMouseMove={(e) => {
                if (draggingIdx === null) return;
                const nextPt = fromClient(e.clientX, e.clientY);
                const base = draftPoints ?? activeCurve.points;
                const pts = base.map((p, i) => (i === draggingIdx ? nextPt : p));
                setDraftPoints(pts);
              }}
              onMouseUp={() => {
                if (draggingIdx !== null) {
                  const committed = (draftPoints ?? activeCurve.points)
                    .slice()
                    .sort((a, b) => a[0] - b[0]);
                  setDraggingIdx(null);
                  setDraftPoints(null);
                  void updateCurve(safeIdx, { ...activeCurve, points: committed });
                }
              }}
              onMouseLeave={() => {
                if (draggingIdx !== null) {
                  const committed = (draftPoints ?? activeCurve.points)
                    .slice()
                    .sort((a, b) => a[0] - b[0]);
                  setDraggingIdx(null);
                  setDraftPoints(null);
                  void updateCurve(safeIdx, { ...activeCurve, points: committed });
                }
              }}
            >
              {[0, 25, 50, 75, 100].map((pct) => (
                <g key={pct}>
                  <line
                    x1={PAD}
                    y1={toY(pct)}
                    x2={W - PAD}
                    y2={toY(pct)}
                    stroke="var(--border-hairline)"
                    strokeDasharray="3 3"
                  />
                  <text x="6" y={toY(pct) + 3} fontSize="9" fill="var(--text-muted)">
                    {pct}%
                  </text>
                </g>
              ))}
              {[20, 40, 60, 80, 100].map((temp) => (
                <text
                  key={temp}
                  x={toX(temp)}
                  y={H - 8}
                  textAnchor="middle"
                  fontSize="9"
                  fill="var(--text-muted)"
                >
                  {temp}°C
                </text>
              ))}
              <polyline
                fill="none"
                stroke="var(--accent)"
                strokeWidth="2.5"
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
                    void updateCurve(safeIdx, { ...activeCurve, points: next });
                  }}
                  style={{ cursor: "grab" }}
                >
                  <circle
                    cx={toX(temp)}
                    cy={toY(pct)}
                    r="6"
                    fill="var(--accent)"
                    stroke="#ffffff"
                    strokeWidth="2"
                  />
                  <text
                    x={toX(temp)}
                    y={toY(pct) - 10}
                    textAnchor="middle"
                    fontSize="10"
                    fill="var(--text-secondary)"
                  >
                    {Math.round(temp)}°C / {Math.round(pct)}%
                  </text>
                </g>
              ))}
            </svg>
          ) : (
            <div
              className="rounded-lg p-4 border text-xs"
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
        </div>
      )}
    </div>
  );
};
