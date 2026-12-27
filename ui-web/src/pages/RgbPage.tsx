import React, { useEffect, useRef, useState } from "react";
import { Check, Cpu, Flame, MemoryStick, Plus, Trash2 } from "lucide-react";
import {
  DeviceSnapshot,
  Effect,
  LhmSnapshot,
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
  lhm?: LhmSnapshot;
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
  lhm,
  onRefresh,
  onSelectDevice,
}) => {
  const t = strings[lang];
  const [color, setColor] = useState<RgbColor>({ r: 0, g: 180, b: 255 });
  const [effectType, setEffectType] = useState<string>("Static");
  const [brightness, setBrightness] = useState<number>(85);
  const [speed, setSpeed] = useState<number>(1.0);
  const [newProfileName, setNewProfileName] = useState("");
  const syncedOnce = useRef(false);

  // Sync initial Master Control state from live RGB devices once
  useEffect(() => {
    if (syncedOnce.current) return;
    const firstRgb = devices.find((d) => d.info.zones.length > 0 && d.state.enabled);
    if (firstRgb) {
      syncedOnce.current = true;
      setColor(firstRgb.current_color);
      setBrightness(firstRgb.state.brightness);
      setEffectType(firstRgb.state.effect.type);
    }
  }, [devices]);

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

  const quickProfiles = profiles.slice(0, 10);
  const extraProfiles = profiles.slice(10);
  const rgbDevices = devices.filter((d) => d.info.zones.length > 0);
  const nonRgbDevices = devices.filter((d) => d.info.zones.length === 0);

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-5">
      {/* Live PC Telemetry Strip */}
      {lhm && (lhm.cpu_temp_c != null || lhm.gpu_temp_c != null) && (
        <div
          className="rounded-xl px-4 py-2.5 border flex flex-wrap items-center justify-between gap-4 text-xs"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <div className="flex flex-wrap items-center gap-5">
            {lhm.cpu_temp_c != null && (
              <span className="inline-flex items-center gap-1.5">
                <Cpu size={13} style={{ color: "var(--accent)" }} />
                <span style={{ color: "var(--text-secondary)" }}>CPU</span>
                <span className="font-semibold">{Math.round(lhm.cpu_temp_c)}°C</span>
                {lhm.cpu_power_w != null && (
                  <span style={{ color: "var(--text-secondary)" }}>· {lhm.cpu_power_w.toFixed(0)}W</span>
                )}
                {lhm.cpu_clock_mhz != null && (
                  <span style={{ color: "var(--text-muted)" }}>· {Math.round(lhm.cpu_clock_mhz)} MHz</span>
                )}
              </span>
            )}
            {lhm.gpu_temp_c != null && (
              <span className="inline-flex items-center gap-1.5">
                <Flame size={13} style={{ color: "var(--warning)" }} />
                <span style={{ color: "var(--text-secondary)" }}>GPU</span>
                <span className="font-semibold">{Math.round(lhm.gpu_temp_c)}°C</span>
                {lhm.gpu_power_w != null && (
                  <span style={{ color: "var(--text-secondary)" }}>· {lhm.gpu_power_w.toFixed(0)}W</span>
                )}
              </span>
            )}
            {lhm.ram_used_pct != null && (
              <span className="inline-flex items-center gap-1.5">
                <MemoryStick size={13} style={{ color: "var(--success)" }} />
                <span style={{ color: "var(--text-secondary)" }}>RAM</span>
                <span className="font-semibold">{Math.round(lhm.ram_used_pct)}%</span>
              </span>
            )}
          </div>
          {activeProfile && (
            <span className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
              Active: <strong style={{ color: "var(--text-primary)" }}>{activeProfile}</strong>
            </span>
          )}
        </div>
      )}

      {/* Master Control + Quick Profiles */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
        <section
          className="lg:col-span-2 rounded-xl p-5 border space-y-5"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <div className="flex items-center justify-between">
            <h2 className="text-base font-semibold">{t.masterControl}</h2>
            <span className="text-xs" style={{ color: "var(--text-secondary)" }}>
              {rgbDevices.length} RGB · {devices.length} {t.devicesCount}
            </span>
          </div>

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
              <div className="flex justify-between text-xs mb-2">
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
                className="w-full rgb-slider"
              />
            </div>

            <div>
              <div className="flex justify-between text-xs mb-2">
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
                className="w-full rgb-slider"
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
            <div className="flex flex-wrap gap-1.5">
              {quickProfiles.map((prof) => {
                const isActive = activeProfile === prof.name;
                return (
                  <div
                    key={prof.name}
                    className="inline-flex items-center rounded-lg border text-xs overflow-hidden"
                    style={{
                      backgroundColor: isActive ? "var(--accent-soft)" : "var(--bg-elevated)",
                      borderColor: isActive ? "var(--accent)" : "var(--border-hairline)",
                    }}
                  >
                    <button
                      onClick={() => void handleApplyProfile(prof.name)}
                      className="px-2.5 py-1.5 font-medium cursor-pointer hover:text-[var(--accent-hover)]"
                    >
                      {prof.name}
                    </button>
                    <button
                      onClick={() => void handleDeleteProfile(prof.name)}
                      className="pr-2 opacity-50 hover:opacity-100 cursor-pointer"
                      title={t.delete}
                    >
                      <Trash2 size={11} />
                    </button>
                  </div>
                );
              })}
            </div>

            {extraProfiles.length > 0 && (
              <select
                value=""
                onChange={(e) => {
                  if (e.target.value) void handleApplyProfile(e.target.value);
                }}
                className="w-full px-3 py-1.5 rounded-lg text-xs border outline-none"
                style={{
                  backgroundColor: "var(--bg-elevated)",
                  borderColor: "var(--border-hairline)",
                  color: "var(--text-primary)",
                }}
              >
                <option value="">{t.moreProfiles}</option>
                {extraProfiles.map((p) => (
                  <option key={p.name} value={p.name}>
                    {p.name}
                  </option>
                ))}
              </select>
            )}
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

      {/* RGB Devices */}
      <section className="space-y-2.5">
        <h3 className="text-xs font-semibold uppercase tracking-wider" style={{ color: "var(--text-secondary)" }}>
          {t.rgbDevices} ({rgbDevices.length})
        </h3>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
          {rgbDevices.map((dev) => (
            <button
              key={dev.info.id}
              onClick={() => onSelectDevice(dev.info.id)}
              className="rounded-xl p-4 border flex items-center justify-between text-left cursor-pointer transition-colors hover:border-[var(--accent)]"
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

      {/* Non-RGB Peripherals */}
      {nonRgbDevices.length > 0 && (
        <section className="space-y-2.5">
          <h3 className="text-xs font-semibold uppercase tracking-wider" style={{ color: "var(--text-secondary)" }}>
            {t.nonRgbDevices} ({nonRgbDevices.length})
          </h3>
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
            {nonRgbDevices.map((dev) => (
              <button
                key={dev.info.id}
                onClick={() => onSelectDevice(dev.info.id)}
                className="rounded-xl p-4 border flex items-center justify-between text-left cursor-pointer transition-colors hover:border-[var(--accent)]"
                style={{
                  backgroundColor: "var(--bg-surface)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                <div className="min-w-0 pr-3">
                  <div className="text-xs font-semibold truncate">{dev.info.name}</div>
                  <div className="text-[11px] mt-0.5" style={{ color: "var(--text-secondary)" }}>
                    {dev.info.brand} · {dev.info.kind}
                  </div>
                </div>
                <span
                  className="px-2 py-0.5 rounded-md text-[10px] font-medium"
                  style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-secondary)" }}
                >
                  Non-RGB
                </span>
              </button>
            ))}
          </div>
        </section>
      )}
    </div>
  );
};
