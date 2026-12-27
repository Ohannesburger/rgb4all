import React, { useRef, useState } from "react";
import { Download, Fan, RotateCcw, Trash2, Upload } from "lucide-react";
import { FanCurveConfig, FanCurvePoint, FanDashboardSnapshot, daemonRequest } from "../lib/api";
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
  const [draftPoints, setDraftPoints] = useState<FanCurvePoint[] | null>(null);
  const [dropActive, setDropActive] = useState(false);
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

  async function toggleReadOnly(readOnly: boolean) {
    await daemonRequest("POST", "/api/plugins/fan/config", { read_only_mode: readOnly });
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
  const activeCurve = curves[selectedCurveIdx] ?? curves[0];
  const renderedPoints = draftPoints ?? activeCurve?.points ?? [];

  const W = 520;
  const H = 220;
  const PAD = 28;

  const toX = (temp: number) => PAD + ((Math.max(20, Math.min(100, temp)) - 20) / 80) * (W - PAD * 2);
  const toY = (pct: number) => H - PAD - (Math.max(0, Math.min(100, pct)) / 100) * (H - PAD * 2);
  const fromClient = (clientX: number, clientY: number) => {
    const rect = svgRef.current?.getBoundingClientRect();
    if (!rect) return { temp_c: 50, pct: 50 };
    const x = ((clientX - rect.left) / rect.width) * W;
    const y = ((clientY - rect.top) / rect.height) * H;
    const temp = Math.round(20 + ((x - PAD) / (W - PAD * 2)) * 80);
    const pct = Math.round(100 - ((y - PAD) / (H - PAD * 2)) * 100);
    return {
      temp_c: Math.max(20, Math.min(100, temp)),
      pct: Math.max(0, Math.min(100, pct)),
    };
  };

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-xl font-semibold">{t.fanControl}</h1>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {snapshot.control_cards.length} channels ·{" "}
            {snapshot.config.read_only_mode ? t.readOnlyMode : t.activeControlMode}
          </p>
        </div>

        <div className="flex flex-wrap gap-2">
          <button
            onClick={() => void toggleReadOnly(!snapshot.config.read_only_mode)}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border cursor-pointer"
            style={{
              backgroundColor: snapshot.config.read_only_mode ? "var(--bg-surface)" : "var(--accent)",
              color: snapshot.config.read_only_mode ? "var(--text-primary)" : "#ffffff",
              borderColor: "var(--border-hairline)",
            }}
          >
            {snapshot.config.read_only_mode ? t.readOnlyMode : t.activeControlMode}
          </button>

          <button
            onClick={() => void resetToBios()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
          >
            <RotateCcw size={13} />
            <span>{t.resetToBios}</span>
          </button>

          <button
            onClick={() => void uninstall()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer"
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
            {PRESETS.map((p) => (
              <button
                key={p.id}
                onClick={() => void applyPreset(p.id)}
                className="py-2 rounded-lg text-xs font-medium border cursor-pointer hover:border-[var(--accent)]"
                style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-hairline)" }}
              >
                {p.label}
              </button>
            ))}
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
        {snapshot.control_cards.filter((c) => !c.hidden).map((card) => (
          <div
            key={card.id}
            className="rounded-xl p-4 border space-y-2"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <div className="text-sm font-semibold truncate">{card.nickname}</div>
                <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                  {card.backend} · {card.selected_curve ?? "Manual"}
                </div>
              </div>
              <span className="text-sm font-bold">{Math.round(card.target_pct)}%</span>
            </div>
            <div className="flex justify-between text-xs" style={{ color: "var(--text-secondary)" }}>
              <span>{card.rpm != null ? `${Math.round(card.rpm)} RPM` : "-- RPM"}</span>
              <span>{card.failsafe_active ? "Fail-safe" : card.enabled ? "Active" : "Off"}</span>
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
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <span className="text-sm font-semibold">{t.curves}:</span>
              <select
                value={selectedCurveIdx}
                onChange={(e) => setSelectedCurveIdx(Number(e.target.value))}
                className="px-2.5 py-1 rounded-lg text-xs border"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-hairline)",
                  color: "var(--text-primary)",
                }}
              >
                {curves.map((c, idx) => (
                  <option key={c.name} value={idx}>
                    {c.name}
                  </option>
                ))}
              </select>
            </div>
            <button
              onClick={() => {
                const pts = [...activeCurve.points, { temp_c: 65, pct: 55 }].sort(
                  (a, b) => a.temp_c - b.temp_c,
                );
                void updateCurve(selectedCurveIdx, { ...activeCurve, points: pts });
              }}
              className="px-3 py-1 rounded-lg text-xs font-medium text-white cursor-pointer"
              style={{ backgroundColor: "var(--accent)" }}
            >
              {t.addPoint}
            </button>
          </div>

          <svg
            ref={svgRef}
            viewBox={`0 0 ${W} ${H}`}
            className="w-full h-56 rounded-lg border"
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
                  .sort((a, b) => a.temp_c - b.temp_c);
                setDraggingIdx(null);
                setDraftPoints(null);
                void updateCurve(selectedCurveIdx, { ...activeCurve, points: committed });
              }
            }}
            onMouseLeave={() => {
              if (draggingIdx !== null) {
                const committed = (draftPoints ?? activeCurve.points)
                  .slice()
                  .sort((a, b) => a.temp_c - b.temp_c);
                setDraggingIdx(null);
                setDraftPoints(null);
                void updateCurve(selectedCurveIdx, { ...activeCurve, points: committed });
              }
            }}
          >
            {/* Grid lines */}
            {[25, 50, 75, 100].map((pct) => (
              <line
                key={pct}
                x1={PAD}
                y1={toY(pct)}
                x2={W - PAD}
                y2={toY(pct)}
                stroke="var(--border-hairline)"
                strokeDasharray="3 3"
              />
            ))}
            {/* Curve polyline */}
            <polyline
              fill="none"
              stroke="var(--accent)"
              strokeWidth="2.5"
              points={renderedPoints
                .slice()
                .sort((a, b) => a.temp_c - b.temp_c)
                .map((p) => `${toX(p.temp_c)},${toY(p.pct)}`)
                .join(" ")}
            />
            {/* Draggable nodes */}
            {renderedPoints.map((pt, idx) => (
              <g
                key={idx}
                onMouseDown={() => {
                  setDraftPoints(activeCurve.points.slice());
                  setDraggingIdx(idx);
                }}
                style={{ cursor: "grab" }}
              >
                <circle
                  cx={toX(pt.temp_c)}
                  cy={toY(pt.pct)}
                  r="6"
                  fill="var(--accent)"
                  stroke="#ffffff"
                  strokeWidth="2"
                />
                <text
                  x={toX(pt.temp_c)}
                  y={toY(pt.pct) - 10}
                  textAnchor="middle"
                  fontSize="10"
                  fill="var(--text-secondary)"
                >
                  {pt.temp_c}°C / {pt.pct}%
                </text>
              </g>
            ))}
          </svg>
        </div>
      )}
    </div>
  );
};
