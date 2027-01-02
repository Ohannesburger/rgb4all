import React, { useEffect, useRef, useState } from "react";
import {
  Download,
  FolderPlus,
  Plus,
  Power,
  Trash2,
  Upload,
} from "lucide-react";
import {
  DeviceKind,
  DeviceSnapshot,
  Effect,
  HaEntityCard,
  HistoryEntry,
  Profile,
  RgbColor,
  RgbDeviceGroup,
  daemonRequest,
  exportProfilesJson,
  hexToRgb,
  importExternalProfiles,
  importProfilesJson,
  pickFile,
  rgbToCss,
  rgbToHex,
  saveDownloadFile,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";
import { PreviewStyle, RigPreviewStage } from "../components/RigPreviewStage";

interface RgbPageProps {
  lang: Lang;
  devices: DeviceSnapshot[];
  profiles: Profile[];
  activeProfile?: string | null;
  masterPower: boolean;
  history: HistoryEntry[];
  deviceGroups: RgbDeviceGroup[];
  haEntities?: HaEntityCard[];
  previewStyle?: PreviewStyle;
  onSaveGroups: (groups: RgbDeviceGroup[]) => Promise<void>;
  onTogglePower: () => void;
  onBlackout: () => void;
  onRefresh: () => void;
  onSelectDevice: (id: string) => void;
  onSelectKind: (kind: DeviceKind) => void;
}

const STANDARD_6_PRESETS = ["Gaming", "Rainbow", "Spectrum", "Cinema", "Work", "Red"] as const;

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
  "Police",
  "TempReactive",
  "ScreenAmbience",
  "Off",
] as const;

export const RgbPage: React.FC<RgbPageProps> = ({
  lang,
  devices,
  profiles,
  activeProfile,
  masterPower,
  history,
  deviceGroups,
  haEntities = [],
  previewStyle = "isometric",
  onSaveGroups,
  onTogglePower,
  onBlackout,
  onRefresh,
  onSelectDevice,
  onSelectKind,
}) => {
  const t = strings[lang];
  const [color, setColor] = useState<RgbColor>({ r: 0, g: 169, b: 206 });
  const [hexInput, setHexInput] = useState<string>("#00A9CE");
  const [effectType, setEffectType] = useState<string>("Static");
  const [brightness, setBrightness] = useState<number>(85);
  const [speed, setSpeed] = useState<number>(1.0);
  const [newProfileName, setNewProfileName] = useState("");
  const [newGroupOpen, setNewGroupOpen] = useState(false);
  const [newGroupName, setNewGroupName] = useState("");
  const [newGroupIds, setNewGroupIds] = useState<string[]>([]);
  const [newGroupHaIds, setNewGroupHaIds] = useState<string[]>([]);
  const [externalOpen, setExternalOpen] = useState(false);
  const [externalText, setExternalText] = useState("");
  const [notice, setNotice] = useState<string | null>(null);
  const syncedOnce = useRef(false);

  useEffect(() => {
    if (!notice) return;
    const id = setTimeout(() => setNotice(null), 5000);
    return () => clearTimeout(id);
  }, [notice]);

  useEffect(() => {
    if (syncedOnce.current) return;
    const firstRgb = devices.find((d) => d.info.zones.length > 0 && d.state.enabled);
    if (firstRgb) {
      syncedOnce.current = true;
      setColor(firstRgb.current_color);
      setHexInput(rgbToHex(firstRgb.current_color).toUpperCase());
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
        return { type: "ColorPulse", color: c, secondary: { r: 213, g: 0, b: 28 }, speed: spd };
      case "Candle":
        return { type: "Candle", color: c, speed: spd };
      case "Strobe":
        return { type: "Strobe", color: c, speed: spd };
      case "Police":
        return { type: "Police", speed: spd };
      case "TempReactive":
        return {
          type: "TempReactive",
          source: "cpu",
          low_c: 35,
          high_c: 85,
          cold_color: { r: 0, g: 169, b: 206 },
          hot_color: { r: 213, g: 0, b: 28 },
        };
      case "ScreenAmbience":
        return { type: "ScreenAmbience", speed: spd };
      default:
        return { type: "Static", color: c };
    }
  }

  async function applyGlobal(
    nextType = effectType,
    nextColor = color,
    nextBr = brightness,
    nextSpd = speed,
  ) {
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
    setNotice(`Saved profile: ${name}`);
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

  async function handleExportProfiles() {
    try {
      const list = await exportProfilesJson();
      const out = await saveDownloadFile("rgb4all-profiles.json", JSON.stringify(list, null, 2));
      setNotice(`Exported profiles: ${out}`);
    } catch (e) {
      setNotice(String(e));
    }
  }

  async function handleImportProfiles() {
    try {
      const picked = await pickFile("Import Profiles JSON", ["json"]);
      if (picked?.content) {
        const parsed = JSON.parse(picked.content) as Profile[] | { profiles: Profile[] };
        const arr = Array.isArray(parsed) ? parsed : parsed.profiles;
        await importProfilesJson(arr);
        setNotice(`Imported ${arr.length} profile(s).`);
        onRefresh();
        return;
      }
      // Browser fallback via hidden input
      const input = document.createElement("input");
      input.type = "file";
      input.accept = ".json";
      input.onchange = () => {
        const f = input.files?.[0];
        if (!f) return;
        const r = new FileReader();
        r.onload = async () => {
          try {
            const parsed = JSON.parse(String(r.result)) as Profile[] | { profiles: Profile[] };
            const arr = Array.isArray(parsed) ? parsed : parsed.profiles;
            await importProfilesJson(arr);
            setNotice(`Imported ${arr.length} profile(s).`);
            onRefresh();
          } catch (err) {
            setNotice(String(err));
          }
        };
        r.readAsText(f);
      };
      input.click();
    } catch (e) {
      setNotice(String(e));
    }
  }

  async function handleImportExternal() {
    if (!externalText.trim()) return;
    try {
      const res = await importExternalProfiles(externalText);
      setNotice(
        `Imported ${res.imported_profiles} profile(s), ${res.imported_macros} macro(s).`,
      );
      setExternalOpen(false);
      setExternalText("");
      onRefresh();
    } catch (e) {
      setNotice(String(e));
    }
  }

  async function handleCreateGroup() {
    const name = newGroupName.trim();
    if (!name || (newGroupIds.length === 0 && newGroupHaIds.length === 0)) return;
    const next = [...deviceGroups, { name, device_ids: newGroupIds, ha_entity_ids: newGroupHaIds }];
    await onSaveGroups(next);
    setNewGroupName("");
    setNewGroupIds([]);
    setNewGroupHaIds([]);
    setNewGroupOpen(false);
  }

  async function handleDeleteGroup(name: string) {
    await onSaveGroups(deviceGroups.filter((g) => g.name !== name));
  }

  async function applyGroupColor(g: RgbDeviceGroup) {
    const eff = buildEffect(effectType, color, speed);
    const turnOn = effectType !== "Off" && masterPower;
    await Promise.all([
      ...g.device_ids.map((id) =>
        daemonRequest("POST", `/api/devices/${encodeURIComponent(id)}/state`, {
          enabled: true,
          brightness,
          effect: eff,
        }),
      ),
      ...(g.ha_entity_ids ?? []).map((eid) =>
        daemonRequest("POST", "/api/plugins/ha/entity/control", {
          entity_id: eid,
          domain: eid.split(".")[0] || "light",
          turn_on: turnOn,
          rgb_color: turnOn ? [color.r, color.g, color.b] : null,
          brightness: turnOn ? brightness : null,
        }).catch(() => {}),
      ),
    ]);
    onRefresh();
  }

  const LEGACY_SINGLE_COLOR_PROFILES = new Set([
    "tam kırmızı",
    "tam beyaz",
    "cyan",
    "full green",
    "full blue",
    "purple",
    "orange",
    "yellow",
    "magenta",
    "turquoise",
    "emerald",
    "gold",
    "crimson",
    "sakura pink",
    "warm white",
    "off",
    "sunset",
  ]);
  // Strictly show 6 standard presets in the quick grid
  const standardPresets = STANDARD_6_PRESETS.map((stdName) => {
    const found = profiles.find((p) => p.name.toLowerCase() === stdName.toLowerCase());
    return { label: stdName, target: found?.name ?? stdName };
  });
  const extraProfiles = profiles.filter(
    (p) =>
      !STANDARD_6_PRESETS.some((s) => s.toLowerCase() === p.name.toLowerCase()) &&
      !LEGACY_SINGLE_COLOR_PROFILES.has(p.name.toLowerCase()),
  );
  const rgbDevices = devices.filter((d) => d.info.zones.length > 0);
  const recentHistory = history.slice(0, 5);

  return (
    <div className="page-fluid space-y-5">
      {notice && (
        <div
          className="hero-card px-4 py-2 text-xs flex items-center justify-between"
          style={{ borderColor: "var(--accent)", backgroundColor: "var(--accent-soft)" }}
        >
          <span className="truncate">{notice}</span>
          <button
            type="button"
            onClick={() => setNotice(null)}
            className="ui-target-44 cursor-pointer font-bold"
          >
            ✕
          </button>
        </div>
      )}

      {/* Container-responsive Bento: Live Hardware Preview (Left) === Master + Quick Profiles (Right) */}
      <div className="rgb-bento">
        <section className="hero-card p-5 flex flex-col justify-between gap-3 h-full">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-bold tracking-tight">{t.livePreview}</h2>
            <span className="text-[11px] font-mono" style={{ color: "var(--text-muted)" }}>
              {rgbDevices.length} RGB
            </span>
          </div>
          <div className="flex-1 flex items-center justify-center min-h-0">
            <RigPreviewStage
              devices={devices}
              masterPower={masterPower}
              previewStyle={previewStyle}
              onSelectKind={onSelectKind}
            />
          </div>
          <p className="text-[11px] text-center" style={{ color: "var(--text-muted)" }}>
            {t.previewHint}
          </p>
        </section>

        <div className="flex flex-col gap-5 h-full">
          {/* Master Control (ONLY place with Power ON/OFF; NO Global Default Colors swatch row) */}
          <section className="hero-card p-5 space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h2 className="text-base font-bold tracking-tight">{t.masterControl}</h2>
              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  onClick={onTogglePower}
                  className="min-h-[44px] px-3.5 rounded-xl text-xs font-bold inline-flex items-center gap-2 cursor-pointer transition-colors"
                  style={{
                    backgroundColor: masterPower ? "var(--accent)" : "var(--bg-elevated)",
                    color: masterPower ? "var(--accent-fg)" : "var(--text-primary)",
                    border: "1px solid var(--border-hairline)",
                  }}
                >
                  <Power size={15} strokeWidth={2} />
                  <span>{masterPower ? t.powerOn : t.powerOff}</span>
                </button>
                <button
                  type="button"
                  onClick={onBlackout}
                  className="hero-ctrl px-3.5 text-xs font-semibold cursor-pointer"
                >
                  {t.blackout}
                </button>
                <button
                  type="button"
                  onClick={() => void applyGlobal(effectType, color, brightness, speed)}
                  className="min-h-[44px] px-4 rounded-xl text-xs font-bold cursor-pointer"
                  style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                >
                  {t.applyToAll}
                </button>
              </div>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 items-end">
              {/* Color Picker + Hex */}
              <div>
                <label
                  className="block text-xs font-medium mb-1.5"
                  style={{ color: "var(--text-secondary)" }}
                >
                  {t.masterColor}
                </label>
                <div className="flex items-center gap-2">
                  <label className="ui-target-44 rounded-xl border cursor-pointer overflow-hidden shrink-0" style={{ borderColor: "var(--border-strong)" }}>
                    <input
                      type="color"
                      value={rgbToHex(color)}
                      onChange={(e) => {
                        const next = hexToRgb(e.target.value);
                        setColor(next);
                        setHexInput(e.target.value.toUpperCase());
                        void applyGlobal(effectType, next, brightness, speed);
                      }}
                      className="w-11 h-11 border-0 p-0 cursor-pointer bg-transparent"
                    />
                  </label>
                  <input
                    type="text"
                    value={hexInput}
                    onChange={(e) => {
                      const val = e.target.value;
                      setHexInput(val);
                      if (/^#?[0-9a-fA-F]{6}$/.test(val.trim())) {
                        const norm = val.trim().startsWith("#") ? val.trim() : `#${val.trim()}`;
                        const next = hexToRgb(norm);
                        setColor(next);
                        void applyGlobal(effectType, next, brightness, speed);
                      }
                    }}
                    className="hero-ctrl flex-1 px-3 font-mono text-xs outline-none"
                  />
                </div>
              </div>

              {/* Effect Selector (15 effects) */}
              <div>
                <label
                  className="block text-xs font-medium mb-1.5"
                  style={{ color: "var(--text-secondary)" }}
                >
                  {t.allEffects}
                </label>
                <select
                  value={effectType}
                  onChange={(e) => {
                    const next = e.target.value;
                    setEffectType(next);
                    void applyGlobal(next, color, brightness, speed);
                  }}
                  className="hero-ctrl w-full px-3 text-xs outline-none"
                >
                  {EFFECT_TYPES.map((ef) => (
                    <option key={ef} value={ef}>
                      {ef}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            {/* Sliders + Apply */}
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-1">
              <div>
                <div className="flex justify-between text-xs mb-2">
                  <span style={{ color: "var(--text-secondary)" }}>{t.brightness}</span>
                  <span className="font-mono font-semibold">{brightness}%</span>
                </div>
                <div className="min-h-[44px] flex items-center">
                  <input
                    type="range"
                    min={0}
                    max={100}
                    value={brightness}
                    onChange={(e) => setBrightness(Number(e.target.value))}
                    onMouseUp={() => void applyGlobal(effectType, color, brightness, speed)}
                    onTouchEnd={() => void applyGlobal(effectType, color, brightness, speed)}
                    className="w-full rgb-slider"
                  />
                </div>
              </div>

              <div>
                <div className="flex justify-between text-xs mb-2">
                  <span style={{ color: "var(--text-secondary)" }}>{t.speed}</span>
                  <span className="font-mono font-semibold">{speed.toFixed(1)}x</span>
                </div>
                <div className="min-h-[44px] flex items-center">
                  <input
                    type="range"
                    min={0.2}
                    max={3.0}
                    step={0.1}
                    value={speed}
                    onChange={(e) => setSpeed(Number(e.target.value))}
                    onMouseUp={() => void applyGlobal(effectType, color, brightness, speed)}
                    onTouchEnd={() => void applyGlobal(effectType, color, brightness, speed)}
                    className="w-full rgb-slider"
                  />
                </div>
              </div>
            </div>
          </section>

          {/* Consolidated Quick Profiles & Groups (flex-1 aligns bottom with Live Hardware Preview) */}
          <section className="hero-card p-5 space-y-4 flex-1 flex flex-col justify-between">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h2 className="text-base font-bold tracking-tight">{t.quickProfiles}</h2>
              <div className="flex flex-wrap gap-1.5">
                <button
                  type="button"
                  onClick={() => setNewGroupOpen((v) => !v)}
                  className="hero-ctrl px-2.5 text-xs font-medium inline-flex items-center gap-1 cursor-pointer"
                >
                  <FolderPlus size={14} strokeWidth={1.75} />
                  <span>{t.addGroup}</span>
                </button>
                <button
                  type="button"
                  onClick={() => void handleExportProfiles()}
                  className="hero-ctrl px-2.5 text-xs font-medium inline-flex items-center gap-1 cursor-pointer"
                >
                  <Download size={14} strokeWidth={1.75} />
                  <span>{t.exportProfiles}</span>
                </button>
                <button
                  type="button"
                  onClick={() => void handleImportProfiles()}
                  className="hero-ctrl px-2.5 text-xs font-medium inline-flex items-center gap-1 cursor-pointer"
                >
                  <Upload size={14} strokeWidth={1.75} />
                  <span>{t.importProfiles}</span>
                </button>
                <button
                  type="button"
                  onClick={() => setExternalOpen((v) => !v)}
                  className="hero-ctrl px-2.5 text-xs font-medium cursor-pointer"
                >
                  {t.importExternal}
                </button>
              </div>
            </div>

            {/* Exactly 6 Standard Presets */}
            <div className="grid grid-cols-2 sm:grid-cols-3 gap-2">
              {standardPresets.map((p) => {
                const isAct = activeProfile?.toLowerCase() === p.target.toLowerCase();
                return (
                  <button
                    key={p.label}
                    type="button"
                    onClick={() => void handleApplyProfile(p.target)}
                    className="min-h-[44px] px-3 rounded-xl text-xs font-semibold border cursor-pointer transition-colors"
                    style={{
                      backgroundColor: isAct ? "var(--accent-soft)" : "var(--bg-elevated)",
                      borderColor: isAct ? "var(--accent)" : "var(--border-hairline)",
                      color: isAct ? "var(--accent-hover)" : "var(--text-primary)",
                    }}
                  >
                    {p.label}
                  </button>
                );
              })}
            </div>

            {/* Custom Profiles */}
            {extraProfiles.length > 0 && (
              <div className="flex flex-wrap gap-2 pt-1">
                {extraProfiles.map((prof) => {
                  const isAct = activeProfile === prof.name;
                  return (
                    <div
                      key={prof.name}
                      className="inline-flex items-center rounded-xl border overflow-hidden"
                      style={{
                        backgroundColor: isAct ? "var(--accent-soft)" : "var(--bg-elevated)",
                        borderColor: isAct ? "var(--accent)" : "var(--border-hairline)",
                      }}
                    >
                      <button
                        type="button"
                        onClick={() => void handleApplyProfile(prof.name)}
                        className="min-h-[44px] px-3 text-xs font-medium cursor-pointer"
                      >
                        {prof.name}
                      </button>
                      <button
                        type="button"
                        aria-label={t.delete}
                        onClick={() => void handleDeleteProfile(prof.name)}
                        className="min-h-[44px] px-2.5 cursor-pointer hover:text-[var(--danger)]"
                        style={{ color: "var(--text-muted)" }}
                      >
                        <Trash2 size={14} strokeWidth={1.75} />
                      </button>
                    </div>
                  );
                })}
              </div>
            )}

            {/* Create New Profile */}
            <div className="flex gap-2">
              <input
                type="text"
                placeholder={t.profileName}
                value={newProfileName}
                onChange={(e) => setNewProfileName(e.target.value)}
                className="hero-ctrl flex-1 px-3 text-xs outline-none"
              />
              <button
                type="button"
                onClick={() => void handleSaveProfile()}
                className="min-h-[44px] px-4 rounded-xl text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer"
                style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
              >
                <Plus size={15} strokeWidth={2} />
                <span>{t.saveProfile}</span>
              </button>
            </div>

            {/* Device Groups */}
            {deviceGroups.length > 0 && (
              <div className="pt-2 border-t space-y-2" style={{ borderColor: "var(--border-hairline)" }}>
                <div className="text-xs font-semibold" style={{ color: "var(--text-secondary)" }}>
                  {t.deviceGroups}
                </div>
                <div className="flex flex-wrap gap-2">
                  {deviceGroups.map((g) => (
                    <div
                      key={g.name}
                      className="inline-flex items-center rounded-xl border overflow-hidden"
                      style={{
                        backgroundColor: "var(--bg-elevated)",
                        borderColor: "var(--border-hairline)",
                      }}
                    >
                      <button
                        type="button"
                        onClick={() => void applyGroupColor(g)}
                        className="min-h-[44px] px-3 text-xs font-medium cursor-pointer"
                      >
                        {g.name} ({g.device_ids.length + (g.ha_entity_ids?.length ?? 0)})
                      </button>
                      <button
                        type="button"
                        onClick={() => void handleDeleteGroup(g.name)}
                        className="min-h-[44px] px-2.5 cursor-pointer"
                        style={{ color: "var(--text-muted)" }}
                      >
                        <Trash2 size={14} strokeWidth={1.75} />
                      </button>
                    </div>
                  ))}
                </div>
              </div>
            )}

            {/* Inline + Group creator */}
            {newGroupOpen && (
              <div
                className="p-3 rounded-xl border space-y-2.5"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              >
                <input
                  type="text"
                  placeholder="Group name..."
                  value={newGroupName}
                  onChange={(e) => setNewGroupName(e.target.value)}
                  className="hero-ctrl w-full px-3 text-xs outline-none"
                />
                <div className="flex flex-wrap gap-2">
                  {rgbDevices.map((d) => {
                    const checked = newGroupIds.includes(d.info.id);
                    return (
                      <button
                        key={d.info.id}
                        type="button"
                        onClick={() =>
                          setNewGroupIds((prev) =>
                            checked ? prev.filter((x) => x !== d.info.id) : [...prev, d.info.id],
                          )
                        }
                        className="min-h-[44px] px-3 rounded-xl text-xs border cursor-pointer"
                        style={{
                          backgroundColor: checked ? "var(--accent-soft)" : "var(--bg-surface)",
                          borderColor: checked ? "var(--accent)" : "var(--border-hairline)",
                        }}
                      >
                        {d.info.name}
                      </button>
                    );
                  })}
                  {haEntities
                    .filter((e) => e.domain === "light" && e.supports_rgb)
                    .map((e) => {
                      const checked = newGroupHaIds.includes(e.entity_id);
                      return (
                        <button
                          key={e.entity_id}
                          type="button"
                          onClick={() =>
                            setNewGroupHaIds((prev) =>
                              checked ? prev.filter((x) => x !== e.entity_id) : [...prev, e.entity_id],
                            )
                          }
                          className="min-h-[44px] px-3 rounded-xl text-xs border cursor-pointer"
                          style={{
                            backgroundColor: checked ? "var(--accent-soft)" : "var(--bg-surface)",
                            borderColor: checked ? "var(--accent)" : "var(--border-hairline)",
                          }}
                        >
                          HA: {e.friendly_name}
                        </button>
                      );
                    })}
                </div>
                <div className="flex gap-2 justify-end">
                  <button
                    type="button"
                    onClick={() => setNewGroupOpen(false)}
                    className="hero-ctrl px-3 text-xs cursor-pointer"
                  >
                    {t.cancel}
                  </button>
                  <button
                    type="button"
                    onClick={() => void handleCreateGroup()}
                    className="min-h-[44px] px-4 rounded-xl text-xs font-bold cursor-pointer"
                    style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                  >
                    {t.save}
                  </button>
                </div>
              </div>
            )}

            {/* Inline External Import */}
            {externalOpen && (
              <div
                className="p-3 rounded-xl border space-y-2.5"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              >
                <div className="text-xs font-medium" style={{ color: "var(--text-secondary)" }}>
                  {t.importExternalHint}
                </div>
                <textarea
                  rows={4}
                  value={externalText}
                  onChange={(e) => setExternalText(e.target.value)}
                  className="w-full p-2.5 rounded-xl border font-mono text-xs outline-none"
                  style={{
                    backgroundColor: "var(--bg-surface)",
                    borderColor: "var(--border-hairline)",
                    color: "var(--text-primary)",
                  }}
                />
                <div className="flex gap-2 justify-end">
                  <button
                    type="button"
                    onClick={() => setExternalOpen(false)}
                    className="hero-ctrl px-3 text-xs cursor-pointer"
                  >
                    {t.cancel}
                  </button>
                  <button
                    type="button"
                    onClick={() => void handleImportExternal()}
                    className="min-h-[44px] px-4 rounded-xl text-xs font-bold cursor-pointer"
                    style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                  >
                    {t.importExternal}
                  </button>
                </div>
              </div>
            )}
          </section>
        </div>
      </div>

      {/* Connected RGB Devices Quick Grid */}
      <section className="space-y-2.5">
        <h3 className="text-xs font-bold uppercase tracking-wider" style={{ color: "var(--text-secondary)" }}>
          {t.rgbDevices} ({rgbDevices.length})
        </h3>
        <div className="fluid-card-grid-compact">
          {rgbDevices.map((dev) => (
            <button
              key={dev.info.id}
              type="button"
              onClick={() => onSelectDevice(dev.info.id)}
              className="hero-card p-4 flex items-center justify-between text-left cursor-pointer hover:border-[var(--accent)] transition-colors"
            >
              <div className="min-w-0 pr-3">
                <div className="flex items-center gap-1.5 min-w-0">
                  <span className="text-xs font-semibold truncate">{dev.info.name}</span>
                  {dev.info.note?.includes("safe_mode=true") && (
                    <span
                      className="px-1.5 py-0.5 rounded text-[9px] font-bold uppercase shrink-0"
                      style={{
                        backgroundColor: "var(--warning-soft, rgba(245,196,0,0.16))",
                        color: "var(--warning, #f5c400)",
                      }}
                    >
                      SAFE MODE
                    </span>
                  )}
                </div>
                <div className="text-[11px] mt-0.5" style={{ color: "var(--text-secondary)" }}>
                  {dev.info.brand} · {dev.info.kind} · {dev.state.brightness}%
                </div>
              </div>
              <span
                className="w-5 h-5 rounded-full shrink-0 border"
                style={{
                  backgroundColor: dev.state.enabled && masterPower ? rgbToCss(dev.current_color) : "transparent",
                  borderColor: "var(--border-strong)",
                }}
              />
            </button>
          ))}
        </div>
      </section>

      {/* Process History (Last 5) */}
      <section className="hero-card p-4 space-y-2.5">
        <div className="flex items-center justify-between">
          <h3 className="text-xs font-bold uppercase tracking-wider" style={{ color: "var(--text-secondary)" }}>
            {t.processHistory}
          </h3>
          <span className="text-[11px] font-mono" style={{ color: "var(--text-muted)" }}>
            {recentHistory.length}/5
          </span>
        </div>
        {recentHistory.length === 0 ? (
          <p className="text-xs" style={{ color: "var(--text-muted)" }}>
            {t.historyEmpty}
          </p>
        ) : (
          <ul className="space-y-1.5">
            {recentHistory.map((h, i) => (
              <li
                key={`${h.ts}-${i}`}
                className="px-3 py-2 rounded-xl border flex items-center gap-3 text-xs"
                style={{
                  backgroundColor: "var(--bg-canvas)",
                  borderColor: "var(--border-hairline)",
                }}
              >
                <span className="font-mono text-[11px] shrink-0" style={{ color: "var(--text-muted)" }}>
                  {h.ts}
                </span>
                <span
                  className="px-2 py-0.5 rounded-full text-[10px] font-bold uppercase shrink-0"
                  style={{
                    backgroundColor: "var(--accent-soft)",
                    color: "var(--accent-hover)",
                  }}
                >
                  {h.kind}
                </span>
                <span className="truncate">{lang === "tr" ? h.message_tr : h.message_en}</span>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
};
