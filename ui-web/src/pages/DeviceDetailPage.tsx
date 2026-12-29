import React, { useEffect, useRef, useState } from "react";
import {
  ArrowLeft,
  Cpu,
  Gauge,
  Headphones,
  Lightbulb,
  Mic,
  MousePointerClick,
  Play,
  RefreshCw,
  Square,
  Volume2,
} from "lucide-react";
import {
  ButtonAction,
  DeviceSnapshot,
  MouseTuningInfo,
  MouseTuningPatch,
  daemonRequest,
  hexToRgb,
  rgbToHex,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";
import { DeviceSvg } from "../components/DeviceSvg";

interface DeviceDetailPageProps {
  lang: Lang;
  device: DeviceSnapshot;
  onBack: () => void;
  onRefresh: () => void;
}

type SubTab = "lighting" | "buttons" | "pointer" | "audio" | "device";
type AudioSection = "acoustics" | "surround" | "mic";

interface HeadsetAudioProfile {
  systemVolume: number;
  micLevel: number;
  bassDb: number;
  trebleDb: number;
  advancedEq: boolean;
  eqBands: [number, number, number, number, number];
  acousticsPreset: string;
  surroundEnabled: boolean;
  surroundMode: "entertainment" | "gaming" | "sports";
  superStereo: "off" | "front" | "wide" | "traditional";
  voiceEnhancement: boolean;
  masterOutput: number;
  voiceEq: [number, number, number];
  micPreset: string;
  customMicPresets: string[];
}

const DEFAULT_AUDIO_PROFILE: HeadsetAudioProfile = {
  systemVolume: 100,
  micLevel: 75,
  bassDb: 0,
  trebleDb: 0,
  advancedEq: false,
  eqBands: [0, 0, 0, 0, 0],
  acousticsPreset: "Flat",
  surroundEnabled: false,
  surroundMode: "gaming",
  superStereo: "off",
  voiceEnhancement: true,
  masterOutput: 100,
  voiceEq: [2, -1, 3],
  micPreset: "Low Voice - Loud",
  customMicPresets: [],
};

const VOICE_PRESET_EQ: Record<string, [number, number, number]> = {
  "AM Radio": [-6, 8, -4],
  "Broadcaster 1": [4, 1, 5],
  "Broadcaster 2": [6, 0, 4],
  "FM Station": [3, 2, 4],
  "High Voice - Loud": [4, 0, 2],
  "High Voice - Soft": [3, -1, 1],
  "Low Voice - Loud": [2, -2, 5],
  "Low Voice - Soft": [1, -1, 4],
};

const ACOUSTIC_PRESETS: Record<string, { bass: number; treble: number }> = {
  Flat: { bass: 0, treble: 0 },
  "Bass Boost": { bass: 6, treble: 1 },
  Cinematic: { bass: 4, treble: 3 },
  Communications: { bass: -2, treble: 4 },
  FPS: { bass: -1, treble: 5 },
  MOBA: { bass: 2, treble: 3 },
};

export const DeviceDetailPage: React.FC<DeviceDetailPageProps> = ({
  lang,
  device,
  onBack,
  onRefresh,
}) => {
  const t = strings[lang];
  const hasRgb = device.info.zones.length > 0;
  const [subTab, setSubTab] = useState<SubTab>(hasRgb ? "lighting" : "device");
  const [tuning, setTuning] = useState<MouseTuningInfo | null>(null);
  const [actions, setActions] = useState<Record<string, ButtonAction>>({});
  const [selectedCid, setSelectedCid] = useState<number | null>(null);
  const [brightness, setBrightness] = useState<number>(device.state.brightness);
  const [colorHex, setColorHex] = useState<string>(rgbToHex(device.current_color));
  const [audioSection, setAudioSection] = useState<AudioSection>("mic");
  const [audioProfile, setAudioProfile] = useState<HeadsetAudioProfile>(() => {
    try {
      const raw = localStorage.getItem(`rgb4all_headset_audio_${device.info.id}`);
      return raw ? { ...DEFAULT_AUDIO_PROFILE, ...JSON.parse(raw) } : DEFAULT_AUDIO_PROFILE;
    } catch {
      return DEFAULT_AUDIO_PROFILE;
    }
  });
  const [newMicPresetName, setNewMicPresetName] = useState("");
  const [recording, setRecording] = useState(false);
  const [recordSec, setRecordSec] = useState(0);
  const [recordedUrl, setRecordedUrl] = useState<string | null>(null);
  const [micTestErr, setMicTestErr] = useState<string | null>(null);
  const mediaRecRef = useRef<MediaRecorder | null>(null);
  const audioPlayRef = useRef<HTMLAudioElement | null>(null);

  useEffect(() => {
    try {
      localStorage.setItem(
        `rgb4all_headset_audio_${device.info.id}`,
        JSON.stringify(audioProfile),
      );
    } catch {
      // ignore storage quota
    }
  }, [audioProfile, device.info.id]);

  useEffect(() => {
    if (!recording) return;
    const id = setInterval(() => setRecordSec((s) => s + 1), 1000);
    return () => clearInterval(id);
  }, [recording]);

  async function toggleMicRecord() {
    setMicTestErr(null);
    if (recording && mediaRecRef.current) {
      mediaRecRef.current.stop();
      setRecording(false);
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const rec = new MediaRecorder(stream);
      const chunks: Blob[] = [];
      rec.ondataavailable = (e) => {
        if (e.data.size > 0) chunks.push(e.data);
      };
      rec.onstop = () => {
        stream.getTracks().forEach((tr) => tr.stop());
        const blob = new Blob(chunks, { type: "audio/webm" });
        setRecordedUrl((prev) => {
          if (prev) URL.revokeObjectURL(prev);
          return URL.createObjectURL(blob);
        });
      };
      mediaRecRef.current = rec;
      setRecordSec(0);
      setRecording(true);
      rec.start();
    } catch (e) {
      setMicTestErr(String(e));
    }
  }

  async function loadTuning() {
    try {
      const info = await daemonRequest<MouseTuningInfo>(
        "GET",
        `/api/devices/${encodeURIComponent(device.info.id)}/mouse-tuning`,
      );
      setTuning(info);
      if (info.programmable_buttons.length > 0 && selectedCid === null) {
        setSelectedCid(info.programmable_buttons[0].cid);
      }
    } catch {
      setTuning(null);
    }
    try {
      const acts = await daemonRequest<Record<string, ButtonAction>>(
        "GET",
        `/api/devices/${encodeURIComponent(device.info.id)}/button-actions`,
      );
      setActions(acts);
    } catch {
      setActions({});
    }
  }

  useEffect(() => {
    void loadTuning();
  }, [device.info.id]);

  async function saveLighting(enabled: boolean, nextBr: number, nextHex: string) {
    await daemonRequest("POST", `/api/devices/${encodeURIComponent(device.info.id)}/state`, {
      enabled,
      brightness: nextBr,
      effect: { type: "Static", color: hexToRgb(nextHex) },
    });
    onRefresh();
  }

  async function patchTuning(patch: MouseTuningPatch) {
    const updated = await daemonRequest<MouseTuningInfo>(
      "POST",
      `/api/devices/${encodeURIComponent(device.info.id)}/mouse-tuning`,
      patch,
    );
    setTuning(updated);
  }

  async function setButtonAction(cid: number, action: ButtonAction) {
    const updated = await daemonRequest<Record<string, ButtonAction>>(
      "POST",
      `/api/devices/${encodeURIComponent(device.info.id)}/button-actions`,
      { cid, layer: 0, action },
    );
    setActions(updated);
  }

  const navItems: Array<{ id: SubTab; label: string; icon: React.ReactNode; show: boolean }> = [
    { id: "lighting", label: t.tabLighting, icon: <Lightbulb size={15} strokeWidth={1.75} />, show: hasRgb },
    {
      id: "buttons",
      label: t.tabButtons,
      icon: <MousePointerClick size={15} strokeWidth={1.75} />,
      show:
        device.info.kind === "Mouse" ||
        device.info.kind === "Keyboard" ||
        (tuning?.programmable_buttons.length ?? 0) > 0,
    },
    {
      id: "pointer",
      label: t.tabPointer,
      icon: <Gauge size={15} strokeWidth={1.75} />,
      show: device.info.kind === "Mouse" && tuning?.dpi_max !== undefined,
    },
    {
      id: "audio",
      label: t.tabAudio,
      icon: <Volume2 size={15} strokeWidth={1.75} />,
      show: device.info.kind === "Headset" || Boolean(tuning?.sidetone_supported),
    },
    { id: "device", label: t.tabDevice, icon: <Cpu size={15} strokeWidth={1.75} />, show: true },
  ];

  const selectedAction = selectedCid !== null ? actions[String(selectedCid)] : undefined;

  return (
    <div className="h-full flex flex-col">
      <div
        className="px-5 py-2.5 border-b flex items-center justify-between"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
      >
        <div className="flex items-center gap-3">
          <button
            type="button"
            onClick={onBack}
            className="hero-ctrl px-3 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
          >
            <ArrowLeft size={14} strokeWidth={1.75} />
            <span>{t.backToDevices}</span>
          </button>
          <span className="text-sm font-bold">{device.info.name}</span>
        </div>

        <span
          className="px-2.5 py-1 rounded-full text-[11px] font-semibold border"
          style={{
            borderColor: "var(--border-hairline)",
            color: device.info.connected ? "var(--success)" : "var(--text-muted)",
          }}
        >
          ● {device.info.connected ? t.connected : t.disconnected}
        </span>
      </div>

      <div className="flex-1 grid grid-cols-1 lg:grid-cols-[200px_1fr_340px] min-h-0">
        <aside
          className="border-r p-3 space-y-1"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          {navItems
            .filter((i) => i.show)
            .map((item) => {
              const active = subTab === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setSubTab(item.id)}
                  className="w-full min-h-[44px] px-3 rounded-xl text-xs font-semibold flex items-center gap-2.5 cursor-pointer transition-colors"
                  style={{
                    backgroundColor: active ? "var(--accent-soft)" : "transparent",
                    color: active ? "var(--accent-hover)" : "var(--text-secondary)",
                  }}
                >
                  {item.icon}
                  <span>{item.label}</span>
                </button>
              );
            })}
        </aside>

        <main className="flex flex-col items-center justify-center p-6 overflow-auto">
          <div className="w-full max-w-md h-80 flex items-center justify-center">
            <DeviceSvg
              kind={device.info.kind}
              color={hexToRgb(colorHex)}
              enabled={hasRgb && device.state.enabled}
              deviceName={device.info.name}
              zoneCount={device.info.zones.length}
              interactive={subTab === "buttons"}
              buttons={tuning?.programmable_buttons ?? []}
              selectedCid={selectedCid}
              onSelectCid={(cid) => {
                setSelectedCid(cid);
                setSubTab("buttons");
              }}
            />
          </div>
          {subTab === "buttons" && (
            <button
              type="button"
              onClick={() => void loadTuning()}
              className="hero-ctrl mt-2 px-3.5 text-xs font-medium inline-flex items-center gap-1.5 cursor-pointer"
            >
              <RefreshCw size={13} strokeWidth={1.75} />
              <span>{t.detectControls}</span>
            </button>
          )}
        </main>

        <aside
          className="border-l p-5 overflow-y-auto space-y-5"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          {subTab === "lighting" && hasRgb && (
            <div className="space-y-4">
              <h3 className="text-sm font-bold">{t.tabLighting}</h3>
              <div className="flex items-center justify-between text-xs min-h-[44px]">
                <span>{t.deviceEnabled}</span>
                <button
                  type="button"
                  aria-label={t.deviceEnabled}
                  className="pill-toggle"
                  data-on={device.state.enabled ? "true" : "false"}
                  onClick={() => void saveLighting(!device.state.enabled, brightness, colorHex)}
                />
              </div>

              <div>
                <div className="text-xs mb-1.5" style={{ color: "var(--text-secondary)" }}>
                  {t.masterColor}
                </div>
                <input
                  type="color"
                  value={colorHex}
                  onChange={(e) => {
                    setColorHex(e.target.value);
                    void saveLighting(true, brightness, e.target.value);
                  }}
                  className="w-full h-11 rounded-xl cursor-pointer bg-transparent border-0"
                />
              </div>

              <div>
                <div className="flex justify-between text-xs mb-2">
                  <span style={{ color: "var(--text-secondary)" }}>{t.brightness}</span>
                  <span className="font-mono">{brightness}%</span>
                </div>
                <div className="min-h-[44px] flex items-center">
                  <input
                    type="range"
                    min={0}
                    max={100}
                    value={brightness}
                    onChange={(e) => setBrightness(Number(e.target.value))}
                    onMouseUp={() => void saveLighting(device.state.enabled, brightness, colorHex)}
                    onTouchEnd={() => void saveLighting(device.state.enabled, brightness, colorHex)}
                    className="w-full rgb-slider"
                  />
                </div>
              </div>
            </div>
          )}

          {subTab === "buttons" && (
            <div className="space-y-4">
              <h3 className="text-sm font-bold">{t.buttonInspector}</h3>
              <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
                {t.selectButtonHint}
              </p>

              <div className="space-y-1.5">
                {(tuning?.programmable_buttons ?? []).map((b) => {
                  const sel = selectedCid === b.cid;
                  return (
                    <button
                      key={b.cid}
                      type="button"
                      onClick={() => setSelectedCid(b.cid)}
                      className="w-full min-h-[44px] px-3 rounded-xl text-xs flex items-center justify-between border cursor-pointer"
                      style={{
                        backgroundColor: sel ? "var(--accent-soft)" : "var(--bg-elevated)",
                        borderColor: sel ? "var(--accent)" : "var(--border-hairline)",
                      }}
                    >
                      <span className="font-mono">CID 0x{b.cid.toString(16).toUpperCase()}</span>
                      <span style={{ color: "var(--text-secondary)" }}>
                        {actions[String(b.cid)]?.type ?? "default"}
                      </span>
                    </button>
                  );
                })}
              </div>

              {selectedCid !== null && (
                <div className="pt-3 border-t space-y-2" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="text-xs font-semibold font-mono">
                    CID 0x{selectedCid.toString(16).toUpperCase()} ({selectedAction?.type ?? "default"})
                  </div>
                  <div className="grid grid-cols-2 gap-1.5">
                    {[
                      { label: "Default", action: { type: "default" } as ButtonAction },
                      { label: "G-Shift", action: { type: "g_shift_hold" } as ButtonAction },
                      { label: "Play/Pause", action: { type: "preset", id: "media_play_pause" } as ButtonAction },
                      { label: "Vol Up", action: { type: "preset", id: "volume_up" } as ButtonAction },
                      { label: "Vol Down", action: { type: "preset", id: "volume_down" } as ButtonAction },
                      { label: "Copy", action: { type: "preset", id: "copy" } as ButtonAction },
                      { label: "Paste", action: { type: "preset", id: "paste" } as ButtonAction },
                      {
                        label: "Ctrl+Shift+M",
                        action: { type: "shortcut", ctrl: true, alt: false, shift: true, win: false, vk: 0x4d } as ButtonAction,
                      },
                    ].map((opt) => (
                      <button
                        key={opt.label}
                        type="button"
                        onClick={() => void setButtonAction(selectedCid, opt.action)}
                        className="hero-ctrl px-2.5 text-xs font-medium cursor-pointer"
                      >
                        {opt.label}
                      </button>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}

          {subTab === "pointer" && tuning && (
            <div className="space-y-4">
              <h3 className="text-sm font-bold">{t.tabPointer}</h3>
              {tuning.dpi != null && (
                <div>
                  <div className="flex justify-between text-xs mb-2">
                    <span style={{ color: "var(--text-secondary)" }}>{t.dpiLabel}</span>
                    <span className="font-mono font-semibold">{tuning.dpi} DPI</span>
                  </div>
                  <div className="min-h-[44px] flex items-center">
                    <input
                      type="range"
                      min={tuning.dpi_min || 200}
                      max={tuning.dpi_max || 16000}
                      step={tuning.dpi_step || 50}
                      value={tuning.dpi}
                      onChange={(e) => setTuning({ ...tuning, dpi: Number(e.target.value) })}
                      onMouseUp={() => void patchTuning({ dpi: tuning.dpi ?? undefined })}
                      onTouchEnd={() => void patchTuning({ dpi: tuning.dpi ?? undefined })}
                      className="w-full rgb-slider"
                    />
                  </div>
                </div>
              )}

              {tuning.supported_polling_hz.length > 0 && (
                <div>
                  <div className="text-xs mb-1.5" style={{ color: "var(--text-secondary)" }}>
                    {t.pollingRate}
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    {tuning.supported_polling_hz.map((hz) => (
                      <button
                        key={hz}
                        type="button"
                        onClick={() => void patchTuning({ polling_hz: hz })}
                        className="min-h-[44px] px-3 rounded-xl text-xs font-mono border cursor-pointer"
                        style={{
                          backgroundColor:
                            tuning.polling_hz === hz ? "var(--accent)" : "var(--bg-elevated)",
                          color:
                            tuning.polling_hz === hz ? "var(--accent-fg)" : "var(--text-primary)",
                          borderColor: "var(--border-hairline)",
                        }}
                      >
                        {hz} Hz
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {tuning.smartshift_supported && (
                <div>
                  <div className="text-xs mb-1.5" style={{ color: "var(--text-secondary)" }}>
                    {t.smartShift}
                  </div>
                  <div className="flex gap-2">
                    {[
                      { label: "Free spin", mode: 1 },
                      { label: "Ratchet", mode: 2 },
                    ].map((m) => (
                      <button
                        key={m.mode}
                        type="button"
                        onClick={() => void patchTuning({ smartshift_mode: m.mode })}
                        className="flex-1 min-h-[44px] rounded-xl text-xs font-semibold border cursor-pointer"
                        style={{
                          backgroundColor:
                            tuning.smartshift_mode === m.mode
                              ? "var(--accent)"
                              : "var(--bg-elevated)",
                          color:
                            tuning.smartshift_mode === m.mode
                              ? "var(--accent-fg)"
                              : "var(--text-primary)",
                          borderColor: "var(--border-hairline)",
                        }}
                      >
                        {m.label}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {tuning.hires_scroll_supported && (
                <div className="space-y-2 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="flex items-center justify-between text-xs min-h-[44px]">
                    <span>{t.hiresScroll}</span>
                    <button
                      type="button"
                      className="pill-toggle"
                      data-on={tuning.hires_scroll_enabled ? "true" : "false"}
                      onClick={() => void patchTuning({ hires_scroll: !tuning.hires_scroll_enabled })}
                    />
                  </div>
                  <div className="flex items-center justify-between text-xs min-h-[44px]">
                    <span>{t.scrollInverted}</span>
                    <button
                      type="button"
                      className="pill-toggle"
                      data-on={tuning.scroll_inverted ? "true" : "false"}
                      onClick={() => void patchTuning({ scroll_inverted: !tuning.scroll_inverted })}
                    />
                  </div>
                </div>
              )}

              {tuning.host_count > 1 && (
                <div className="pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="text-xs mb-1.5" style={{ color: "var(--text-secondary)" }}>
                    {t.easySwitchHost}
                  </div>
                  <div className="flex gap-1.5">
                    {Array.from({ length: tuning.host_count }).map((_, idx) => (
                      <button
                        key={idx}
                        type="button"
                        onClick={() => void patchTuning({ switch_host: idx })}
                        className="flex-1 min-h-[44px] rounded-xl text-xs font-bold border cursor-pointer"
                        style={{
                          backgroundColor:
                            tuning.current_host === idx ? "var(--accent)" : "var(--bg-elevated)",
                          color:
                            tuning.current_host === idx ? "var(--accent-fg)" : "var(--text-primary)",
                          borderColor: "var(--border-hairline)",
                        }}
                      >
                        Host {idx + 1}
                      </button>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}

          {subTab === "audio" && (
            <div className="space-y-4">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <h3 className="text-sm font-bold">{t.tabAudio}</h3>
                <div
                  className="inline-flex rounded-xl p-1 border"
                  style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
                >
                  {(
                    [
                      { id: "acoustics", label: lang === "tr" ? "Akustik" : "Acoustics", icon: <Headphones size={13} /> },
                      { id: "surround", label: "Surround", icon: <Volume2 size={13} /> },
                      { id: "mic", label: lang === "tr" ? "Mikrofon (Voice EQ)" : "Microphone (Voice EQ)", icon: <Mic size={13} /> },
                    ] as const
                  ).map((sec) => (
                    <button
                      key={sec.id}
                      type="button"
                      onClick={() => setAudioSection(sec.id)}
                      className="min-h-[36px] px-3 rounded-lg text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
                      style={{
                        backgroundColor: audioSection === sec.id ? "var(--accent)" : "transparent",
                        color: audioSection === sec.id ? "var(--accent-fg)" : "var(--text-secondary)",
                      }}
                    >
                      {sec.icon}
                      <span>{sec.label}</span>
                    </button>
                  ))}
                </div>
              </div>

              {audioSection === "acoustics" && (
                <div className="space-y-4">
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                    <div>
                      <div className="flex justify-between text-xs mb-1">
                        <span style={{ color: "var(--text-secondary)" }}>System Volume</span>
                        <span className="font-mono">{audioProfile.systemVolume}%</span>
                      </div>
                      <input
                        type="range"
                        min={0}
                        max={100}
                        value={audioProfile.systemVolume}
                        onChange={(e) => setAudioProfile((p) => ({ ...p, systemVolume: Number(e.target.value) }))}
                        className="w-full rgb-slider"
                      />
                    </div>
                    <div>
                      <div className="flex justify-between text-xs mb-1">
                        <span style={{ color: "var(--text-secondary)" }}>Mic Level</span>
                        <span className="font-mono">{audioProfile.micLevel}%</span>
                      </div>
                      <input
                        type="range"
                        min={0}
                        max={100}
                        value={audioProfile.micLevel}
                        onChange={(e) => setAudioProfile((p) => ({ ...p, micLevel: Number(e.target.value) }))}
                        className="w-full rgb-slider"
                      />
                    </div>
                  </div>

                  {tuning?.sidetone_supported && (
                    <div>
                      <div className="flex justify-between text-xs mb-1">
                        <span style={{ color: "var(--text-secondary)" }}>{t.sidetone}</span>
                        <span className="font-mono">{tuning.sidetone_level ?? 0}%</span>
                      </div>
                      <input
                        type="range"
                        min={0}
                        max={100}
                        value={tuning.sidetone_level ?? 0}
                        onChange={(e) => setTuning({ ...tuning, sidetone_level: Number(e.target.value) })}
                        onMouseUp={() => void patchTuning({ sidetone_level: tuning.sidetone_level ?? 0 })}
                        onTouchEnd={() => void patchTuning({ sidetone_level: tuning.sidetone_level ?? 0 })}
                        className="w-full rgb-slider"
                      />
                    </div>
                  )}

                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                    <div>
                      <div className="flex justify-between text-xs mb-1">
                        <span style={{ color: "var(--text-secondary)" }}>Bass</span>
                        <span className="font-mono">{audioProfile.bassDb > 0 ? `+${audioProfile.bassDb}` : audioProfile.bassDb} dB</span>
                      </div>
                      <input
                        type="range"
                        min={-12}
                        max={12}
                        value={audioProfile.bassDb}
                        onChange={(e) => setAudioProfile((p) => ({ ...p, bassDb: Number(e.target.value) }))}
                        className="w-full rgb-slider"
                      />
                    </div>
                    <div>
                      <div className="flex justify-between text-xs mb-1">
                        <span style={{ color: "var(--text-secondary)" }}>Treble</span>
                        <span className="font-mono">{audioProfile.trebleDb > 0 ? `+${audioProfile.trebleDb}` : audioProfile.trebleDb} dB</span>
                      </div>
                      <input
                        type="range"
                        min={-12}
                        max={12}
                        value={audioProfile.trebleDb}
                        onChange={(e) => setAudioProfile((p) => ({ ...p, trebleDb: Number(e.target.value) }))}
                        className="w-full rgb-slider"
                      />
                    </div>
                  </div>

                  <div className="flex items-center justify-between pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                    <span className="text-xs font-medium">Enable Advanced EQ (5-Band)</span>
                    <button
                      type="button"
                      className="pill-toggle"
                      data-on={audioProfile.advancedEq ? "true" : "false"}
                      onClick={() => setAudioProfile((p) => ({ ...p, advancedEq: !p.advancedEq }))}
                    />
                  </div>

                  {audioProfile.advancedEq && (
                    <div className="grid grid-cols-5 gap-2 p-3 rounded-xl border" style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}>
                      {["64 Hz", "250 Hz", "1 kHz", "4 kHz", "16 kHz"].map((band, idx) => (
                        <div key={band} className="text-center space-y-1">
                          <div className="text-[11px] font-mono" style={{ color: "var(--text-muted)" }}>{band}</div>
                          <input
                            type="range"
                            min={-12}
                            max={12}
                            value={audioProfile.eqBands[idx]}
                            onChange={(e) => {
                              const next = [...audioProfile.eqBands] as [number, number, number, number, number];
                              next[idx] = Number(e.target.value);
                              setAudioProfile((p) => ({ ...p, eqBands: next }));
                            }}
                            className="w-full rgb-slider"
                          />
                          <div className="text-[11px] font-mono">{audioProfile.eqBands[idx]} dB</div>
                        </div>
                      ))}
                    </div>
                  )}

                  <div className="flex flex-wrap gap-1.5">
                    {Object.entries(ACOUSTIC_PRESETS).map(([name, vals]) => (
                      <button
                        key={name}
                        type="button"
                        onClick={() =>
                          setAudioProfile((p) => ({
                            ...p,
                            acousticsPreset: name,
                            bassDb: vals.bass,
                            trebleDb: vals.treble,
                          }))
                        }
                        className="min-h-[38px] px-3 rounded-xl text-xs font-semibold border cursor-pointer"
                        style={{
                          backgroundColor: audioProfile.acousticsPreset === name ? "var(--accent)" : "var(--bg-elevated)",
                          color: audioProfile.acousticsPreset === name ? "var(--accent-fg)" : "var(--text-primary)",
                          borderColor: "var(--border-hairline)",
                        }}
                      >
                        {name}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {audioSection === "surround" && (
                <div className="space-y-4">
                  <div className="flex items-center justify-between">
                    <span className="text-xs font-semibold">Enable Surround Sound</span>
                    <button
                      type="button"
                      className="pill-toggle"
                      data-on={audioProfile.surroundEnabled ? "true" : "false"}
                      onClick={() => setAudioProfile((p) => ({ ...p, surroundEnabled: !p.surroundEnabled }))}
                    />
                  </div>
                  <div className="space-y-2">
                    <div className="text-xs" style={{ color: "var(--text-secondary)" }}>Multi-channel Surround Mode</div>
                    <div className="flex flex-wrap gap-2">
                      {(["entertainment", "gaming", "sports"] as const).map((m) => (
                        <button
                          key={m}
                          type="button"
                          disabled={!audioProfile.surroundEnabled}
                          onClick={() => setAudioProfile((p) => ({ ...p, surroundMode: m }))}
                          className="min-h-[40px] px-3.5 rounded-xl text-xs font-semibold border capitalize cursor-pointer disabled:opacity-40"
                          style={{
                            backgroundColor: audioProfile.surroundMode === m ? "var(--accent)" : "var(--bg-elevated)",
                            color: audioProfile.surroundMode === m ? "var(--accent-fg)" : "var(--text-primary)",
                            borderColor: "var(--border-hairline)",
                          }}
                        >
                          {m}
                        </button>
                      ))}
                    </div>
                  </div>
                  <div className="space-y-2">
                    <div className="text-xs" style={{ color: "var(--text-secondary)" }}>Super Stereo Mode</div>
                    <div className="flex flex-wrap gap-2">
                      {(["off", "front", "wide", "traditional"] as const).map((m) => (
                        <button
                          key={m}
                          type="button"
                          disabled={!audioProfile.surroundEnabled}
                          onClick={() => setAudioProfile((p) => ({ ...p, superStereo: m }))}
                          className="min-h-[40px] px-3.5 rounded-xl text-xs font-semibold border capitalize cursor-pointer disabled:opacity-40"
                          style={{
                            backgroundColor: audioProfile.superStereo === m ? "var(--accent)" : "var(--bg-elevated)",
                            color: audioProfile.superStereo === m ? "var(--accent-fg)" : "var(--text-primary)",
                            borderColor: "var(--border-hairline)",
                          }}
                        >
                          {m}
                        </button>
                      ))}
                    </div>
                  </div>
                </div>
              )}

              {audioSection === "mic" && (
                <div className="space-y-4">
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                    <div>
                      <div className="flex justify-between text-xs mb-1">
                        <span style={{ color: "var(--text-secondary)" }}>Mic Level (Input Gain)</span>
                        <span className="font-mono">{audioProfile.micLevel}%</span>
                      </div>
                      <input
                        type="range"
                        min={0}
                        max={100}
                        value={audioProfile.micLevel}
                        onChange={(e) => setAudioProfile((p) => ({ ...p, micLevel: Number(e.target.value) }))}
                        className="w-full rgb-slider"
                      />
                    </div>
                    <div>
                      <div className="flex justify-between text-xs mb-1">
                        <span style={{ color: "var(--text-secondary)" }}>Master Output Level</span>
                        <span className="font-mono">{audioProfile.masterOutput}%</span>
                      </div>
                      <input
                        type="range"
                        min={0}
                        max={100}
                        value={audioProfile.masterOutput}
                        onChange={(e) => setAudioProfile((p) => ({ ...p, masterOutput: Number(e.target.value) }))}
                        className="w-full rgb-slider"
                      />
                    </div>
                  </div>

                  <div className="flex items-center justify-between pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                    <span className="text-xs font-semibold">Enable Pro Voice Enhancement</span>
                    <button
                      type="button"
                      className="pill-toggle"
                      data-on={audioProfile.voiceEnhancement ? "true" : "false"}
                      onClick={() => setAudioProfile((p) => ({ ...p, voiceEnhancement: !p.voiceEnhancement }))}
                    />
                  </div>

                  {/* 3-Band Voice EQ */}
                  <div className="grid grid-cols-3 gap-3 p-3 rounded-xl border" style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}>
                    {(
                      [
                        { label: "LOW (140 Hz)", idx: 0 },
                        { label: "MID (400 Hz)", idx: 1 },
                        { label: "HIGH (3550 Hz)", idx: 2 },
                      ] as const
                    ).map((b) => (
                      <div key={b.label} className="space-y-1 text-center">
                        <div className="text-[11px] font-mono" style={{ color: "var(--text-secondary)" }}>{b.label}</div>
                        <input
                          type="range"
                          min={-15}
                          max={15}
                          disabled={!audioProfile.voiceEnhancement}
                          value={audioProfile.voiceEq[b.idx]}
                          onChange={(e) => {
                            const next = [...audioProfile.voiceEq] as [number, number, number];
                            next[b.idx] = Number(e.target.value);
                            setAudioProfile((p) => ({ ...p, voiceEq: next }));
                          }}
                          className="w-full rgb-slider"
                        />
                        <div className="text-xs font-mono font-bold">
                          {audioProfile.voiceEq[b.idx] > 0 ? `+${audioProfile.voiceEq[b.idx]}` : audioProfile.voiceEq[b.idx]} dB
                        </div>
                      </div>
                    ))}
                  </div>

                  {/* Voice Presets + Create Custom */}
                  <div className="space-y-2">
                    <div className="text-xs" style={{ color: "var(--text-secondary)" }}>Voice Presets</div>
                    <div className="flex flex-wrap gap-1.5">
                      {[...Object.keys(VOICE_PRESET_EQ), ...audioProfile.customMicPresets].map((preset) => (
                        <button
                          key={preset}
                          type="button"
                          onClick={() =>
                            setAudioProfile((p) => ({
                              ...p,
                              micPreset: preset,
                              voiceEq: VOICE_PRESET_EQ[preset] ?? p.voiceEq,
                            }))
                          }
                          className="min-h-[36px] px-3 rounded-xl text-xs font-semibold border cursor-pointer"
                          style={{
                            backgroundColor: audioProfile.micPreset === preset ? "var(--accent)" : "var(--bg-elevated)",
                            color: audioProfile.micPreset === preset ? "var(--accent-fg)" : "var(--text-primary)",
                            borderColor: "var(--border-hairline)",
                          }}
                        >
                          {preset}
                        </button>
                      ))}
                    </div>
                    <div className="flex gap-2">
                      <input
                        type="text"
                        placeholder={lang === "tr" ? "Özel mikrofon preset adı..." : "New custom voice preset..."}
                        value={newMicPresetName}
                        onChange={(e) => setNewMicPresetName(e.target.value)}
                        className="hero-ctrl flex-1 px-3 text-xs outline-none"
                      />
                      <button
                        type="button"
                        onClick={() => {
                          const name = newMicPresetName.trim();
                          if (!name) return;
                          setAudioProfile((p) => ({
                            ...p,
                            micPreset: name,
                            customMicPresets: p.customMicPresets.includes(name)
                              ? p.customMicPresets
                              : [...p.customMicPresets, name],
                          }));
                          setNewMicPresetName("");
                        }}
                        className="min-h-[40px] px-3.5 rounded-xl text-xs font-bold border cursor-pointer"
                        style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-hairline)" }}
                      >
                        + Create Preset
                      </button>
                    </div>
                  </div>

                  {/* Real Mic Test Recorder */}
                  <div className="p-3 rounded-xl border flex flex-wrap items-center justify-between gap-3" style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}>
                    <div className="flex items-center gap-2">
                      <button
                        type="button"
                        onClick={() => void toggleMicRecord()}
                        className="min-h-[40px] px-3.5 rounded-xl text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer"
                        style={{
                          backgroundColor: recording ? "var(--danger)" : "var(--accent)",
                          color: "#ffffff",
                        }}
                      >
                        {recording ? <Square size={12} /> : <Mic size={13} />}
                        <span>{recording ? "Stop" : "Mic Test"}</span>
                      </button>
                      {recordedUrl && (
                        <button
                          type="button"
                          onClick={() => void audioPlayRef.current?.play()}
                          className="hero-ctrl px-3 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
                        >
                          <Play size={12} />
                          <span>Play Sample</span>
                        </button>
                      )}
                      <span className="text-xs font-mono" style={{ color: "var(--text-secondary)" }}>
                        {String(Math.floor(recordSec / 60)).padStart(2, "0")}:{String(recordSec % 60).padStart(2, "0")}
                      </span>
                    </div>
                    {recordedUrl && <audio ref={audioPlayRef} src={recordedUrl} className="hidden" />}
                    {micTestErr && <span className="text-[11px]" style={{ color: "var(--danger)" }}>{micTestErr}</span>}
                  </div>
                </div>
              )}
            </div>
          )}

          {subTab === "device" && (
            <div className="space-y-3 text-xs">
              <h3 className="text-sm font-bold">{t.tabDevice}</h3>
              <div className="flex justify-between gap-2">
                <span style={{ color: "var(--text-secondary)" }}>ID</span>
                <span className="font-mono truncate">{device.info.id}</span>
              </div>
              <div className="flex justify-between">
                <span style={{ color: "var(--text-secondary)" }}>Brand</span>
                <span>{device.info.brand}</span>
              </div>
              <div className="flex justify-between">
                <span style={{ color: "var(--text-secondary)" }}>Kind</span>
                <span>{device.info.kind}</span>
              </div>
              <div className="flex justify-between">
                <span style={{ color: "var(--text-secondary)" }}>Zones</span>
                <span className="font-mono">{device.info.zones.length}</span>
              </div>
              {device.info.note && (
                <p
                  className="pt-2 border-t"
                  style={{ color: "var(--text-secondary)", borderColor: "var(--border-hairline)" }}
                >
                  {device.info.note}
                </p>
              )}
            </div>
          )}
        </aside>
      </div>
    </div>
  );
};
