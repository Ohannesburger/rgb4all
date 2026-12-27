import React, { useState } from "react";
import { Check, Plus, Trash2 } from "lucide-react";
import {
  DeviceSnapshot,
  Effect,
  Profile,
  RgbColor,
  daemonRequest,
  hexToRgb,
  rgbToCss,
  rgbToHex,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";

interface RgbPageProps {
  lang: Lang;
  devices: DeviceSnapshot[];
  profiles: Profile[];
  activeProfile?: string | null;
  onRefresh: () => void;
  onSelectDevice: (id: string) => void;
}

const PRESET_COLORS: Array<{ name: string; color: RgbColor }> = [
  { name: "Cobalt", color: { r: 47, g: 111, b: 237 } },
  { name: "Cyan", color: { r: 0, g: 180, b: 255 } },
  { name: "Emerald", color: { r: 34, g: 197, b: 94 } },
  { name: "Amber", color: { r: 245, g: 158, b: 11 } },
  { name: "Coral", color: { r: 239, g: 68, b: 68 } },
  { name: "Magenta", color: { r: 217, g: 70, b: 239 } },
  { name: "Violet", color: { r: 139, g: 92, b: 246 } },
  { name: "Warm White", color: { r: 255, g: 214, b: 170 } },
  { name: "Pure White", color: { r: 255, g: 255, b: 255 } },
  { name: "Mint", color: { r: 45, g: 212, b: 191 } },
];

const EFFECT_TYPES = [
  "Static",
  "Breathing",
  "Rainbow",
  "SpectrumCycle",
  "Aurora",
  "Cyberpunk",
  "Sunset",
  "ColorPulse",
  "Candle",
  "Strobe",
  "ScreenAmbience",
  "Off",
] as const;

export const RgbPage: React.FC<RgbPageProps> = ({
  lang,
  devices,
  profiles,
  activeProfile,
  onRefresh,
  onSelectDevice,
}) => {
  const t = strings[lang];
  const [color, setColor] = useState<RgbColor>({ r: 0, g: 180, b: 255 });
  const [effectType, setEffectType] = useState<string>("Static");
  const [brightness, setBrightness] = useState<number>(85);
  const [speed, setSpeed] = useState<number>(1.0);
  const [newProfileName, setNewProfileName] = useState("");

  function buildEffect(type: string, c: RgbColor, spd: number): Effect {
    switch (type) {
      case "Off":
        return { type: "Off" };
      case "Breathing":
        return { type: "Breathing", color: c, speed: spd };
      case "Rainbow":
        return { type: "Rainbow", speed: spd };
      case "SpectrumCycle":
        return { type: "SpectrumCycle", speed: spd };
      case "Aurora":
        return { type: "Aurora", speed: spd };
      case "Cyberpunk":
        return { type: "Cyberpunk", speed: spd };
      case "Sunset":
        return { type: "Sunset", speed: spd };
      case "ColorPulse":
        return { type: "ColorPulse", color: c, secondary: { r: 47, g: 111, b: 237 }, speed: spd };
      case "Candle":
        return { type: "Candle", color: c, speed: spd };
      case "Strobe":
        return { type: "Strobe", color: c, speed: spd };
      case "ScreenAmbience":
        return { type: "ScreenAmbience", speed: spd };
      default:
        return { type: "Static", color: c };
    }
  }

  async function applyGlobal(nextType = effectType, nextColor = color, nextBr = brightness, nextSpd = speed) {
    if (nextType === "Static") {
      await daemonRequest("POST", "/api/all/color", {
        r: nextColor.r,
        g: nextColor.g,
        b: nextColor.b,
        brightness: nextBr,
      });
    } else {
      await daemonRequest("POST", "/api/all/effect", {
        effect: buildEffect(nextType, nextColor, nextSpd),
        brightness: nextBr,
      });
    }
    onRefresh();
  }

  async function handleSaveProfile() {
    const name = newProfileName.trim();
    if (!name) return;
    await daemonRequest("POST", "/api/profiles", {
      name,
      brightness,
      effect: buildEffect(effectType, color, speed),
      overrides: {},
    });
    setNewProfileName("");
    onRefresh();
  }

  async function handleApplyProfile(name: string) {
    await daemonRequest("POST", `/api/profiles/${encodeURIComponent(name)}/apply`);
    onRefresh();
  }

  async function handleDeleteProfile(name: string) {
    await daemonRequest("DELETE", `/api/profiles/${encodeURIComponent(name)}`);
    onRefresh();
  }

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-6">
      {/* Master Control + Profiles Grid */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
        <section
          className="lg:col-span-2 rounded-xl p-5 border space-y-5"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <div className="flex items-center justify-between">
            <h2 className="text-base font-semibold">{t.masterControl}</h2>
            <span className="text-xs" style={{ color: "var(--text-secondary)" }}>
              {devices.length} {t.devicesCount}
            </span>
          </div>

          {/* 10 Quick Presets */}
          <div>
            <div className="text-xs font-medium mb-2" style={{ color: "var(--text-secondary)" }}>
              {t.quickPresets}
            </div>
            <div className="flex flex-wrap gap-2">
              {PRESET_COLORS.map((p) => {
                const selected =
                  p.color.r === color.r && p.color.g === color.g && p.color.b === color.b;
                return (
                  <button
                    key={p.name}
                    title={p.name}
                    onClick={() => {
                      setColor(p.color);
                      setEffectType("Static");
                      void applyGlobal("Static", p.color, brightness, speed);
                    }}
                    className="w-8 h-8 rounded-lg border flex items-center justify-center cursor-pointer transition-transform hover:scale-105"
                    style={{
                      backgroundColor: rgbToCss(p.color),
                      borderColor: selected ? "var(--text-primary)" : "var(--border-strong)",
                    }}
                  >
                    {selected && <Check size={14} color="#111827" strokeWidth={3} />}
                  </button>
                );
              })}
              <label
                className="px-3 h-8 rounded-lg border flex items-center gap-2 text-xs cursor-pointer"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                <input
                  type="color"
                  value={rgbToHex(color)}
                  onChange={(e) => {
                    const next = hexToRgb(e.target.value);
                    setColor(next);
                    void applyGlobal(effectType, next, brightness, speed);
                  }}
                  className="w-4 h-4 bg-transparent border-0 cursor-pointer"
                />
                <span>{rgbToHex(color).toUpperCase()}</span>
              </label>
            </div>
          </div>

          {/* Effect + Brightness + Speed */}
          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 pt-1">
            <div>
              <label className="block text-xs font-medium mb-1.5" style={{ color: "var(--text-secondary)" }}>
                {t.allEffects}
              </label>
              <select
                value={effectType}
                onChange={(e) => {
                  const next = e.target.value;
                  setEffectType(next);
                  void applyGlobal(next, color, brightness, speed);
                }}
                className="w-full px-3 py-2 rounded-lg text-xs border outline-none"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-hairline)",
                  color: "var(--text-primary)",
                }}
              >
                {EFFECT_TYPES.map((ef) => (
                  <option key={ef} value={ef}>
                    {ef}
                  </option>
                ))}
              </select>
            </div>

            <div>
              <div className="flex justify-between text-xs mb-1.5">
                <span style={{ color: "var(--text-secondary)" }}>{t.brightness}</span>
                <span className="font-medium">{brightness}%</span>
              </div>
              <input
                type="range"
                min={0}
                max={100}
                value={brightness}
                onChange={(e) => setBrightness(Number(e.target.value))}
                onMouseUp={() => void applyGlobal(effectType, color, brightness, speed)}
                className="w-full"
              />
            </div>

            <div>
              <div className="flex justify-between text-xs mb-1.5">
                <span style={{ color: "var(--text-secondary)" }}>{t.speed}</span>
                <span className="font-medium">{speed.toFixed(1)}x</span>
              </div>
              <input
                type="range"
                min={0.2}
                max={3.0}
                step={0.1}
                value={speed}
                onChange={(e) => setSpeed(Number(e.target.value))}
                onMouseUp={() => void applyGlobal(effectType, color, brightness, speed)}
                className="w-full"
              />
            </div>
          </div>
        </section>

        {/* Profiles Card */}
        <section
          className="rounded-xl p-5 border flex flex-col justify-between gap-4"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <div className="space-y-3">
            <h2 className="text-base font-semibold">{t.savedProfiles}</h2>
            <div className="space-y-1.5 max-h-48 overflow-y-auto pr-1">
              {profiles.map((prof) => {
                const isActive = activeProfile === prof.name;
                return (
                  <div
                    key={prof.name}
                    className="flex items-center justify-between px-3 py-2 rounded-lg border"
                    style={{
                      backgroundColor: isActive ? "var(--accent-soft)" : "var(--bg-elevated)",
                      borderColor: isActive ? "var(--accent)" : "var(--border-hairline)",
                    }}
                  >
                    <button
                      onClick={() => void handleApplyProfile(prof.name)}
                      className="text-xs font-medium text-left flex-1 cursor-pointer truncate"
                    >
                      {prof.name}
                    </button>
                    <button
                      onClick={() => void handleDeleteProfile(prof.name)}
                      className="p-1 opacity-60 hover:opacity-100 cursor-pointer"
                      title={t.delete}
                    >
                      <Trash2 size={13} />
                    </button>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="flex gap-2">
            <input
              type="text"
              placeholder={t.profileName}
              value={newProfileName}
              onChange={(e) => setNewProfileName(e.target.value)}
              className="flex-1 px-3 py-1.5 rounded-lg text-xs border outline-none"
              style={{
                backgroundColor: "var(--bg-elevated)",
                borderColor: "var(--border-hairline)",
                color: "var(--text-primary)",
              }}
            />
            <button
              onClick={() => void handleSaveProfile()}
              className="px-3 py-1.5 rounded-lg text-xs font-medium text-white flex items-center gap-1 cursor-pointer"
              style={{ backgroundColor: "var(--accent)" }}
            >
              <Plus size={13} />
              <span>{t.saveProfile}</span>
            </button>
          </div>
        </section>
      </div>

      {/* Live Device RGB Summary Strip */}
      <section className="space-y-3">
        <h3 className="text-sm font-semibold" style={{ color: "var(--text-secondary)" }}>
          {t.connectedDevices}
        </h3>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
          {devices.map((dev) => (
            <button
              key={dev.info.id}
              onClick={() => onSelectDevice(dev.info.id)}
              className="rounded-xl p-4 border flex items-center justify-between text-left cursor-pointer transition-colors"
              style={{
                backgroundColor: "var(--bg-surface)",
                borderColor: "var(--border-hairline)",
              }}
            >
              <div className="min-w-0 pr-3">
                <div className="text-xs font-semibold truncate">{dev.info.name}</div>
                <div className="text-[11px] mt-0.5" style={{ color: "var(--text-secondary)" }}>
                  {dev.info.brand} · {dev.info.kind} · {dev.state.brightness}%
                </div>
              </div>
              <div
                className="w-5 h-5 rounded-full shrink-0 border"
                style={{
                  backgroundColor: dev.state.enabled ? rgbToCss(dev.current_color) : "transparent",
                  borderColor: "var(--border-strong)",
                }}
              />
            </button>
          ))}
        </div>
      </section>
    </div>
  );
};
