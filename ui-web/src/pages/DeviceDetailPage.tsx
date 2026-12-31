import React, { useEffect, useRef, useState } from "react";
import {
  ArrowLeft,
  Cpu,
  Download,
  Gauge,
  Lightbulb,
  Mic,
  MicOff,
  MousePointerClick,
  Play,
  Plus,
  RefreshCw,
  Square,
  Trash2,
  Upload,
  Volume2,
  VolumeX,
} from "lucide-react";
import {
  ButtonAction,
  CustomVoicePreset,
  DeviceSnapshot,
  EqualizerApoProfile,
  EqualizerApoStatus,
  MouseTuningInfo,
  MouseTuningPatch,
  SystemAudioPatch,
  SystemAudioState,
  applyEqApoProfile,
  daemonRequest,
  downloadNativeMicSample,
  getEqApoStatus,
  getSystemAudio,
  hexToRgb,
  openEqApoDeviceSelector,
  openExternalUrl,
  patchSystemAudio,
  pickFile,
  rgbToHex,
  saveDownloadFile,
  startNativeMicTest,
  stopNativeMicTest,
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

const HW_EQ_PRESETS: Record<string, number[]> = {
  Flat: [0, 0, 0, 0, 0],
  "Bass Boost": [5, 3, 0, 1, 2],
  Cinematic: [4, 1, 0, 2, 3],
  Communications: [-3, 1, 4, 3, 1],
  FPS: [-2, 0, 2, 4, 5],
  MOBA: [2, 1, 2, 3, 2],
};

interface VoicePresetSpec {
  low: number;
  mid: number;
  high: number;
  hpf: number;
  lpf: number;
  preamp: number;
}

const VOICE_PRESETS: Record<string, VoicePresetSpec> = {
  "Broadcaster 1": { low: 6.5, mid: -3.5, high: 5.5, hpf: 80, lpf: 0, preamp: 0.0 },
  "Broadcaster 2": { low: 8.5, mid: -4.5, high: 4.5, hpf: 75, lpf: 0, preamp: 0.0 },
  "Low Voice - Loud": { low: 9.0, mid: -4.0, high: 2.0, hpf: 60, lpf: 12000, preamp: 1.0 },
  "Low Voice - Soft": { low: 7.0, mid: -2.5, high: 1.5, hpf: 65, lpf: 11000, preamp: 0.5 },
  "High Voice - Loud": { low: -5.5, mid: 3.0, high: 8.5, hpf: 130, lpf: 0, preamp: 0.5 },
  "High Voice - Soft": { low: -3.5, mid: 2.0, high: 6.5, hpf: 115, lpf: 0, preamp: 0.0 },
  "FM Station": { low: 7.5, mid: -3.5, high: 7.0, hpf: 70, lpf: 14500, preamp: 1.5 },
  "AM Radio": { low: -10.0, mid: 7.5, high: -9.0, hpf: 480, lpf: 2400, preamp: 0.0 },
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
  const [sysAudio, setSysAudio] = useState<SystemAudioState | null>(null);
  const [eqApo, setEqApo] = useState<EqualizerApoStatus | null>(null);
  const [recording, setRecording] = useState(false);
  const [recordSec, setRecordSec] = useState(0);
  const [recordedUrl, setRecordedUrl] = useState<string | null>(null);
  const [micTestErr, setMicTestErr] = useState<string | null>(null);
  const [micTestInfo, setMicTestInfo] = useState<string | null>(null);
  const [nativeRecActive, setNativeRecActive] = useState(false);
  const [addingVoice, setAddingVoice] = useState(false);
  const [newVoiceName, setNewVoiceName] = useState("");
  const mediaRecRef = useRef<MediaRecorder | null>(null);
  const audioPlayRef = useRef<HTMLAudioElement | null>(null);

  useEffect(() => {
    if (device.info.kind === "Headset") {
      void getSystemAudio().then(setSysAudio).catch(() => {});
      void getEqApoStatus().then(setEqApo).catch(() => {});
    }
  }, [device.info.id, device.info.kind]);

  async function saveEqApo(nextProfile: EqualizerApoProfile) {
    setEqApo((prev) => (prev ? { ...prev, profile: nextProfile } : prev));
    try {
      const updated = await applyEqApoProfile(nextProfile);
      setEqApo(updated);
    } catch {
      // ignore offline
    }
  }

  async function applySysAudio(patch: SystemAudioPatch) {
    try {
      const next = await patchSystemAudio(patch);
      setSysAudio(next);
    } catch {
      // ignore offline
    }
  }

  useEffect(() => {
    if (!recording) return;
    const id = setInterval(() => setRecordSec((s) => s + 1), 1000);
    return () => clearInterval(id);
  }, [recording]);

  async function toggleMicRecord() {
    setMicTestErr(null);
    setMicTestInfo(null);
    if (recording) {
      setRecording(false);
      if (nativeRecActive) {
        setNativeRecActive(false);
        try {
          const res = await stopNativeMicTest();
          setRecordedUrl(res.wav_data_url);
          setMicTestInfo(
            lang === "tr"
              ? `WAV kaydedildi (${res.device})`
              : `WAV recorded (${res.device})`,
          );
        } catch (e) {
          setMicTestErr(String(e));
        }
        return;
      }
      if (mediaRecRef.current) {
        mediaRecRef.current.stop();
      }
      return;
    }

    // Prefer native Windows shared-mode WinMM WAV capture so Equalizer APO is never bypassed by Chromium RAW mode
    try {
      const started = await startNativeMicTest(device.info.name);
      setNativeRecActive(true);
      setRecordSec(0);
      setRecording(true);
      setMicTestInfo(
        lang === "tr"
          ? `Kaydediliyor: ${started.device}`
          : `Recording: ${started.device}`,
      );
      return;
    } catch {
      setNativeRecActive(false);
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
            <div className="space-y-5">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <h3 className="text-sm font-bold">{t.tabAudio}</h3>
                <span
                  className="px-2.5 py-1 rounded-full text-[11px] font-mono border"
                  style={{
                    backgroundColor: "var(--success-soft)",
                    borderColor: "var(--success)",
                    color: "var(--success)",
                  }}
                >
                  {sysAudio?.backend || "Windows Core Audio"} + HID++
                </span>
              </div>

              {/* Windows Core Audio (Live OS Volume & Mic Input Gain) */}
              <div
                className="p-4 rounded-xl border space-y-4"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              >
                <div className="flex items-center justify-between">
                  <span className="text-xs font-bold">
                    {lang === "tr" ? "Windows Ses & Mikrofon (Canlı)" : "Windows Audio & Microphone (Live)"}
                  </span>
                </div>

                <div className="space-y-2">
                  <div className="flex items-center justify-between text-xs">
                    <span style={{ color: "var(--text-secondary)" }}>System Volume</span>
                    <div className="flex items-center gap-2">
                      <span className="font-mono font-bold">
                        {sysAudio?.system_volume != null ? `${sysAudio.system_volume}%` : "--"}
                      </span>
                      <button
                        type="button"
                        onClick={() => void applySysAudio({ system_muted: !sysAudio?.system_muted })}
                        className="hero-ctrl px-2.5 text-xs inline-flex items-center gap-1 cursor-pointer"
                        style={{
                          color: sysAudio?.system_muted ? "var(--danger)" : "var(--text-secondary)",
                        }}
                      >
                        {sysAudio?.system_muted ? <VolumeX size={13} /> : <Volume2 size={13} />}
                        <span>{sysAudio?.system_muted ? "Muted" : "Mute"}</span>
                      </button>
                    </div>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={100}
                    value={sysAudio?.system_volume ?? 50}
                    onChange={(e) =>
                      setSysAudio((s) =>
                        s ? { ...s, system_volume: Number(e.target.value) } : s,
                      )
                    }
                    onMouseUp={() =>
                      void applySysAudio({ system_volume: sysAudio?.system_volume ?? 50 })
                    }
                    onTouchEnd={() =>
                      void applySysAudio({ system_volume: sysAudio?.system_volume ?? 50 })
                    }
                    className="w-full rgb-slider"
                  />
                </div>

                <div className="space-y-2 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="flex items-center justify-between text-xs">
                    <span style={{ color: "var(--text-secondary)" }}>Mic Level (Input Gain)</span>
                    <div className="flex items-center gap-2">
                      <span className="font-mono font-bold">
                        {sysAudio?.mic_level != null ? `${sysAudio.mic_level}%` : "--"}
                      </span>
                      <button
                        type="button"
                        onClick={() => void applySysAudio({ mic_muted: !sysAudio?.mic_muted })}
                        className="hero-ctrl px-2.5 text-xs inline-flex items-center gap-1 cursor-pointer"
                        style={{
                          color: sysAudio?.mic_muted ? "var(--danger)" : "var(--text-secondary)",
                        }}
                      >
                        {sysAudio?.mic_muted ? <MicOff size={13} /> : <Mic size={13} />}
                        <span>{sysAudio?.mic_muted ? "Muted" : "Mute"}</span>
                      </button>
                    </div>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={100}
                    value={sysAudio?.mic_level ?? 75}
                    onChange={(e) =>
                      setSysAudio((s) => (s ? { ...s, mic_level: Number(e.target.value) } : s))
                    }
                    onMouseUp={() => void applySysAudio({ mic_level: sysAudio?.mic_level ?? 75 })}
                    onTouchEnd={() => void applySysAudio({ mic_level: sysAudio?.mic_level ?? 75 })}
                    className="w-full rgb-slider"
                  />
                </div>
              </div>

              {/* Logitech Onboard Hardware Features (HID++ 0x8310 Sidetone & 0x8300 EQ) */}
              <div
                className="p-4 rounded-xl border space-y-4"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="text-xs font-bold">
                    {lang === "tr" ? "Kulaklık Donanım Ayarları (HID++)" : "Onboard Headset Hardware (HID++)"}
                  </span>
                  <span className="text-[11px] font-mono" style={{ color: "var(--text-muted)" }}>
                    {tuning?.sidetone_supported ? "0x8310 Sidetone OK" : "0x8310 N/A"} ·{" "}
                    {tuning?.eq_supported ? "0x8300 EQ OK" : "0x8300 N/A"}
                  </span>
                </div>

                {tuning?.sidetone_supported && (
                  <div className="space-y-1.5">
                    <div className="flex justify-between text-xs">
                      <span style={{ color: "var(--text-secondary)" }}>{t.sidetone}</span>
                      <span className="font-mono font-bold">{tuning.sidetone_level ?? 0}%</span>
                    </div>
                    <input
                      type="range"
                      min={0}
                      max={100}
                      value={tuning.sidetone_level ?? 0}
                      onChange={(e) =>
                        setTuning({ ...tuning, sidetone_level: Number(e.target.value) })
                      }
                      onMouseUp={() =>
                        void patchTuning({ sidetone_level: tuning.sidetone_level ?? 0 })
                      }
                      onTouchEnd={() =>
                        void patchTuning({ sidetone_level: tuning.sidetone_level ?? 0 })
                      }
                      className="w-full rgb-slider"
                    />
                  </div>
                )}

                {tuning?.eq_supported ? (
                  <div className="space-y-3 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <span className="text-xs font-semibold">Hardware Equalizer (-12..+12 dB)</span>
                      <div className="flex flex-wrap gap-1.5">
                        {Object.entries(HW_EQ_PRESETS).map(([pname, pvals]) => {
                          const len = tuning.eq_bands?.length || 5;
                          const sliced = pvals.slice(0, len);
                          return (
                            <button
                              key={pname}
                              type="button"
                              onClick={() => {
                                setTuning({ ...tuning, eq_bands: sliced });
                                void patchTuning({ eq_bands: sliced });
                              }}
                              className="min-h-[34px] px-2.5 rounded-lg text-[11px] font-semibold border cursor-pointer"
                              style={{
                                backgroundColor: "var(--bg-elevated)",
                                borderColor: "var(--border-hairline)",
                              }}
                            >
                              {pname}
                            </button>
                          );
                        })}
                      </div>
                    </div>
                    <div className="grid grid-cols-5 gap-2">
                      {(tuning.eq_bands ?? [0, 0, 0, 0, 0]).map((db, idx) => {
                        const labels3 = ["Low", "Mid", "High"];
                        const labels5 = ["64Hz", "250Hz", "1kHz", "4kHz", "16kHz"];
                        const len = (tuning.eq_bands ?? []).length;
                        const bandLbl =
                          len === 3 ? labels3[idx] : len === 5 ? labels5[idx] : `B${idx + 1}`;
                        return (
                        <div key={idx} className="text-center space-y-1">
                          <div className="text-[11px] font-mono" style={{ color: "var(--text-muted)" }}>
                            {bandLbl}
                          </div>
                          <input
                            type="range"
                            min={-12}
                            max={12}
                            value={db}
                            onChange={(e) => {
                              const next = [...(tuning.eq_bands ?? [0, 0, 0, 0, 0])];
                              next[idx] = Number(e.target.value);
                              setTuning({ ...tuning, eq_bands: next });
                            }}
                            onMouseUp={() =>
                              void patchTuning({ eq_bands: tuning.eq_bands ?? [] })
                            }
                            onTouchEnd={() =>
                              void patchTuning({ eq_bands: tuning.eq_bands ?? [] })
                            }
                            className="w-full rgb-slider"
                          />
                          <div className="text-[11px] font-mono font-bold">
                            {db > 0 ? `+${db}` : db} dB
                          </div>
                        </div>
                        );
                      })}
                    </div>
                  </div>
                ) : (
                  <p className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                    {lang === "tr"
                      ? "Bu kulaklık HID++ 0x8300 donanım EQ özelliği sunmuyor (Windows Ses & Mikrofon + Sidetone canlı çalışır)."
                      : "Onboard HID++ 0x8300 EQ is not exposed by this firmware (Windows Audio, Mic Gain & Sidetone are live)."}
                  </p>
                )}
              </div>

              {/* Real-Time Audio DSP (Equalizer APO Bridge: Voice EQ, 5-Band EQ, Surround) */}
              {eqApo && (
                <div
                  className="p-4 rounded-xl border space-y-4"
                  style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2">
                      <span className="text-xs font-bold">
                        {lang === "tr" ? "Gerçek Zamanlı Ses DSP (Equalizer APO)" : "Real-Time Audio DSP (Equalizer APO)"}
                      </span>
                      <span
                        className="px-2 py-0.5 rounded-full text-[11px] font-mono border"
                        style={{
                          backgroundColor: eqApo.installed ? "var(--success-soft)" : "var(--warning-soft)",
                          borderColor: eqApo.installed ? "var(--success)" : "var(--warning)",
                          color: eqApo.installed ? "var(--success)" : "var(--warning)",
                        }}
                      >
                        {eqApo.installed ? "Active" : "Not Installed"}
                      </span>
                    </div>
                    <div className="flex items-center gap-2">
                      {eqApo.installed ? (
                        <button
                          type="button"
                          onClick={() => void openEqApoDeviceSelector().catch(() => {})}
                          className="hero-ctrl px-2.5 text-[11px] font-semibold cursor-pointer"
                          style={{ color: "var(--text-secondary)" }}
                        >
                          Device Selector
                        </button>
                      ) : (
                        <button
                          type="button"
                          onClick={() => void openExternalUrl("https://sourceforge.net/projects/equalizerapo/")}
                          className="hero-ctrl px-2.5 text-[11px] font-semibold cursor-pointer"
                          style={{ color: "var(--accent-hover)" }}
                        >
                          Install Equalizer APO
                        </button>
                      )}
                      <button
                        type="button"
                        className="pill-toggle"
                        data-on={eqApo.profile.enabled ? "true" : "false"}
                        onClick={() =>
                          void saveEqApo({ ...eqApo.profile, enabled: !eqApo.profile.enabled })
                        }
                      />
                    </div>
                  </div>
                  {eqApo.installed && (
                    <p className="text-[11px]" style={{ color: "var(--text-muted)" }}>
                      {lang === "tr"
                        ? "İpucu: PRO X / USB mikrofonlarda ses değişmiyorsa Device Selector → Capture devices sekmesinde mikrofon adına tıklayıp 'Troubleshooting options' kutusunu açın ve 'Install as LFX/GFX' seçip PC'yi yeniden başlatın."
                        : "Tip: If USB headset mic ignores APO on Windows 11, open Device Selector → Capture devices, click your microphone name, check 'Troubleshooting options', switch to 'Install as LFX/GFX', and reboot."}
                    </p>
                  )}
                  {eqApo.last_error && (
                    <div className="text-[11px]" style={{ color: "var(--danger)" }}>
                      {eqApo.last_error}
                    </div>
                  )}

                  {/* Blue VO!CE (140Hz / 400Hz / 3550Hz) */}
                  <div className="space-y-3 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <span className="text-xs font-semibold">Blue VO!CE (140 / 400 / 3550 Hz)</span>
                      <div className="flex items-center gap-1.5">
                        <button
                          type="button"
                          onClick={() => setAddingVoice((v) => !v)}
                          className="hero-ctrl px-2 text-[11px] font-semibold inline-flex items-center gap-1 cursor-pointer"
                          title="Save current settings as custom Blue VO!CE preset"
                        >
                          <Plus size={12} />
                          <span>Add New</span>
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            const payload = {
                              custom_voice_presets: eqApo.profile.custom_voice_presets ?? [],
                              active_profile: eqApo.profile,
                            };
                            void saveDownloadFile(
                              "rgb4all-blue-voice.json",
                              JSON.stringify(payload, null, 2),
                            ).catch(() => {});
                          }}
                          className="hero-ctrl px-2 text-[11px] font-semibold inline-flex items-center gap-1 cursor-pointer"
                          title="Export Blue VO!CE presets"
                        >
                          <Download size={12} />
                          <span>Export</span>
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            void (async () => {
                              const picked = await pickFile("Import Blue VO!CE JSON", ["json"]);
                              if (!picked?.content) return;
                              const parsed = JSON.parse(picked.content) as {
                                custom_voice_presets?: CustomVoicePreset[];
                                active_profile?: Partial<EqualizerApoProfile>;
                              };
                              const merged = [
                                ...(eqApo.profile.custom_voice_presets ?? []),
                                ...(parsed.custom_voice_presets ?? []),
                              ];
                              const dedup = merged.filter(
                                (item, idx, arr) =>
                                  arr.findIndex((x) => x.name.toLowerCase() === item.name.toLowerCase()) === idx,
                              );
                              await saveEqApo({
                                ...eqApo.profile,
                                ...(parsed.active_profile ?? {}),
                                custom_voice_presets: dedup,
                              });
                            })().catch(() => {});
                          }}
                          className="hero-ctrl px-2 text-[11px] font-semibold inline-flex items-center gap-1 cursor-pointer"
                          title="Import Blue VO!CE presets"
                        >
                          <Upload size={12} />
                          <span>Import</span>
                        </button>
                        <button
                          type="button"
                          className="pill-toggle"
                          data-on={eqApo.profile.voice_eq_enabled ? "true" : "false"}
                          onClick={() =>
                            void saveEqApo({
                              ...eqApo.profile,
                              voice_eq_enabled: !eqApo.profile.voice_eq_enabled,
                            })
                          }
                        />
                      </div>
                    </div>
                    {addingVoice && (
                      <div className="flex gap-1.5">
                        <input
                          type="text"
                          value={newVoiceName}
                          onChange={(e) => setNewVoiceName(e.target.value)}
                          placeholder={lang === "tr" ? "Özel Blue VO!CE adı..." : "Custom Blue VO!CE name..."}
                          className="hero-ctrl flex-1 px-2.5 text-xs outline-none"
                        />
                        <button
                          type="button"
                          onClick={() => {
                            const name = newVoiceName.trim();
                            if (!name) return;
                            const nextPreset: CustomVoicePreset = {
                              name,
                              preamp_db: eqApo.profile.voice_preamp_db,
                              hpf_hz: eqApo.profile.voice_hpf_hz,
                              lpf_hz: eqApo.profile.voice_lpf_hz,
                              low_db: eqApo.profile.voice_low_db,
                              mid_db: eqApo.profile.voice_mid_db,
                              high_db: eqApo.profile.voice_high_db,
                            };
                            const existing = (eqApo.profile.custom_voice_presets ?? []).filter(
                              (p) => p.name.toLowerCase() !== name.toLowerCase(),
                            );
                            void saveEqApo({
                              ...eqApo.profile,
                              voice_preset: name,
                              custom_voice_presets: [...existing, nextPreset],
                            });
                            setNewVoiceName("");
                            setAddingVoice(false);
                          }}
                          className="min-h-[36px] px-3 rounded-lg text-xs font-bold cursor-pointer"
                          style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                        >
                          Save
                        </button>
                      </div>
                    )}
                    <div className="flex flex-wrap gap-1.5">
                      {Object.entries(VOICE_PRESETS).map(([pname, spec]) => (
                        <button
                          key={pname}
                          type="button"
                          onClick={() =>
                            void saveEqApo({
                              ...eqApo.profile,
                              enabled: true,
                              voice_eq_enabled: true,
                              voice_preset: pname,
                              voice_low_db: spec.low,
                              voice_mid_db: spec.mid,
                              voice_high_db: spec.high,
                              voice_hpf_hz: spec.hpf,
                              voice_lpf_hz: spec.lpf,
                              voice_preamp_db: spec.preamp,
                            })
                          }
                          className="min-h-[34px] px-2.5 rounded-lg text-[11px] font-semibold border cursor-pointer"
                          style={{
                            backgroundColor:
                              eqApo.profile.voice_preset === pname ? "var(--accent)" : "var(--bg-elevated)",
                            color:
                              eqApo.profile.voice_preset === pname ? "var(--accent-fg)" : "var(--text-primary)",
                            borderColor: "var(--border-hairline)",
                          }}
                        >
                          {pname}
                        </button>
                      ))}
                      {(eqApo.profile.custom_voice_presets ?? []).map((cp) => (
                        <div key={cp.name} className="inline-flex items-center gap-0.5">
                          <button
                            type="button"
                            onClick={() =>
                              void saveEqApo({
                                ...eqApo.profile,
                                enabled: true,
                                voice_eq_enabled: true,
                                voice_preset: cp.name,
                                voice_low_db: cp.low_db,
                                voice_mid_db: cp.mid_db,
                                voice_high_db: cp.high_db,
                                voice_hpf_hz: cp.hpf_hz,
                                voice_lpf_hz: cp.lpf_hz,
                                voice_preamp_db: cp.preamp_db,
                              })
                            }
                            className="min-h-[34px] px-2.5 rounded-l-lg text-[11px] font-semibold border cursor-pointer"
                            style={{
                              backgroundColor:
                                eqApo.profile.voice_preset === cp.name ? "var(--accent)" : "var(--bg-elevated)",
                              color:
                                eqApo.profile.voice_preset === cp.name ? "var(--accent-fg)" : "var(--text-primary)",
                              borderColor: "var(--border-hairline)",
                            }}
                          >
                            {cp.name}
                          </button>
                          <button
                            type="button"
                            onClick={() =>
                              void saveEqApo({
                                ...eqApo.profile,
                                custom_voice_presets: (eqApo.profile.custom_voice_presets ?? []).filter(
                                  (p) => p.name !== cp.name,
                                ),
                              })
                            }
                            className="min-h-[34px] px-1.5 rounded-r-lg border border-l-0 cursor-pointer"
                            style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-hairline)", color: "var(--accent-neg, var(--danger))" }}
                            title="Delete custom preset"
                          >
                            <Trash2 size={11} />
                          </button>
                        </div>
                      ))}
                    </div>
                    <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
                      <div>
                        <div className="flex justify-between text-[11px] mb-1">
                          <span style={{ color: "var(--text-secondary)" }}>Preamp / Headroom</span>
                          <span className="font-mono font-bold">
                            {eqApo.profile.voice_preamp_db > 0
                              ? `+${eqApo.profile.voice_preamp_db}`
                              : eqApo.profile.voice_preamp_db}{" "}
                            dB
                          </span>
                        </div>
                        <input
                          type="range"
                          min={-12}
                          max={6}
                          step={0.5}
                          value={eqApo.profile.voice_preamp_db}
                          onChange={(e) =>
                            setEqApo({
                              ...eqApo,
                              profile: {
                                ...eqApo.profile,
                                voice_preamp_db: Number(e.target.value),
                              },
                            })
                          }
                          onMouseUp={() => void saveEqApo(eqApo.profile)}
                          onTouchEnd={() => void saveEqApo(eqApo.profile)}
                          className="w-full rgb-slider"
                        />
                      </div>
                      <div>
                        <div className="flex justify-between text-[11px] mb-1">
                          <span style={{ color: "var(--text-secondary)" }}>High-Pass Filter (Rumble Cut)</span>
                          <span className="font-mono font-bold">
                            {eqApo.profile.voice_hpf_hz > 0
                              ? `${Math.round(eqApo.profile.voice_hpf_hz)} Hz`
                              : "Off"}
                          </span>
                        </div>
                        <div className="flex gap-1">
                          {[0, 75, 80, 90, 100].map((hz) => (
                            <button
                              key={hz}
                              type="button"
                              onClick={() =>
                                void saveEqApo({
                                  ...eqApo.profile,
                                  voice_hpf_hz: hz,
                                  voice_lpf_hz: 0,
                                })
                              }
                              className="flex-1 min-h-[32px] rounded-lg text-[11px] font-mono border cursor-pointer"
                              style={{
                                backgroundColor:
                                  Math.round(eqApo.profile.voice_hpf_hz) === hz
                                    ? "var(--accent)"
                                    : "var(--bg-elevated)",
                                color:
                                  Math.round(eqApo.profile.voice_hpf_hz) === hz
                                    ? "var(--accent-fg)"
                                    : "var(--text-primary)",
                                borderColor: "var(--border-hairline)",
                              }}
                            >
                              {hz === 0 ? "Off" : hz}
                            </button>
                          ))}
                        </div>
                      </div>
                    </div>
                    <div className="grid grid-cols-3 gap-2">
                      {(
                        [
                          { key: "voice_low_db", label: "LOW 140Hz" },
                          { key: "voice_mid_db", label: "MID 400Hz" },
                          { key: "voice_high_db", label: "HIGH 3550Hz" },
                        ] as const
                      ).map((b) => (
                        <div key={b.key} className="text-center space-y-1">
                          <div className="text-[11px] font-mono" style={{ color: "var(--text-muted)" }}>
                            {b.label}
                          </div>
                          <input
                            type="range"
                            min={-15}
                            max={15}
                            value={eqApo.profile[b.key]}
                            onChange={(e) =>
                              setEqApo({
                                ...eqApo,
                                profile: { ...eqApo.profile, [b.key]: Number(e.target.value) },
                              })
                            }
                            onMouseUp={() => void saveEqApo(eqApo.profile)}
                            onTouchEnd={() => void saveEqApo(eqApo.profile)}
                            className="w-full rgb-slider"
                          />
                          <div className="text-[11px] font-mono font-bold">
                            {eqApo.profile[b.key] > 0 ? `+${eqApo.profile[b.key]}` : eqApo.profile[b.key]} dB
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>

                  {/* Playback Surround & Stereo Width */}
                  <div className="space-y-2 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                    <div className="flex items-center justify-between">
                      <span className="text-xs font-semibold">Stereo Width / Surround Mix</span>
                      <button
                        type="button"
                        className="pill-toggle"
                        data-on={eqApo.profile.surround_enabled ? "true" : "false"}
                        onClick={() =>
                          void saveEqApo({
                            ...eqApo.profile,
                            enabled: true,
                            surround_enabled: !eqApo.profile.surround_enabled,
                          })
                        }
                      />
                    </div>
                    <div className="flex flex-wrap gap-1.5">
                      {(["off", "front", "wide", "traditional"] as const).map((m) => (
                        <button
                          key={m}
                          type="button"
                          onClick={() =>
                            void saveEqApo({
                              ...eqApo.profile,
                              enabled: true,
                              surround_enabled: m !== "off",
                              super_stereo: m,
                            })
                          }
                          className="min-h-[34px] px-3 rounded-lg text-[11px] font-semibold border capitalize cursor-pointer"
                          style={{
                            backgroundColor:
                              eqApo.profile.super_stereo === m ? "var(--accent)" : "var(--bg-elevated)",
                            color:
                              eqApo.profile.super_stereo === m ? "var(--accent-fg)" : "var(--text-primary)",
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

              {/* Native Shared-Mode WAV Mic Test Recorder */}
              <div
                className="p-3 rounded-xl border space-y-2"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex flex-wrap items-center gap-2">
                    <button
                      type="button"
                      onClick={() => void toggleMicRecord()}
                      className="min-h-[40px] px-3.5 rounded-xl text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer"
                      style={{
                        backgroundColor: recording ? "var(--accent-neg, var(--danger))" : "var(--accent)",
                        color: "#ffffff",
                      }}
                    >
                      {recording ? <Square size={12} /> : <Mic size={13} />}
                      <span>{recording ? "Stop" : "Mic Test"}</span>
                    </button>
                    {recordedUrl && (
                      <>
                        <button
                          type="button"
                          onClick={() => void audioPlayRef.current?.play()}
                          className="hero-ctrl px-3 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
                        >
                          <Play size={12} />
                          <span>Play Sample</span>
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            const presetSlug = (eqApo?.profile.voice_preset || "sample")
                              .replace(/[^a-zA-Z0-9_-]+/g, "_");
                            const fname = `rgb4all-mic-${presetSlug}.wav`;
                            void downloadNativeMicSample(fname)
                              .then((r) =>
                                setMicTestInfo(
                                  lang === "tr"
                                    ? `İndirildi: ${r.path}`
                                    : `Saved: ${r.path}`,
                                ),
                              )
                              .catch((e) => setMicTestErr(String(e)));
                          }}
                          className="hero-ctrl px-3 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
                        >
                          <Download size={12} />
                          <span>Download Sample</span>
                        </button>
                      </>
                    )}
                    <span className="text-xs font-mono" style={{ color: "var(--text-secondary)" }}>
                      {String(Math.floor(recordSec / 60)).padStart(2, "0")}:
                      {String(recordSec % 60).padStart(2, "0")}
                    </span>
                  </div>
                </div>
                {recordedUrl && <audio ref={audioPlayRef} src={recordedUrl} className="hidden" />}
                {micTestInfo && (
                  <div className="text-[11px] font-mono break-all" style={{ color: "var(--accent-hover)" }}>
                    {micTestInfo}
                  </div>
                )}
                {micTestErr && (
                  <div className="text-[11px]" style={{ color: "var(--danger)" }}>
                    {micTestErr}
                  </div>
                )}
              </div>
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
