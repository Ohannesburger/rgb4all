import React, { useEffect, useRef, useState } from "react";
import {
  ArrowLeft,
  ChevronDown,
  ChevronRight,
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
  CustomHeadphonePreset,
  CustomVoicePreset,
  DeviceSnapshot,
  EqualizerApoProfile,
  EqualizerApoStatus,
  MouseTuningInfo,
  MouseTuningPatch,
  SystemAudioPatch,
  SystemAudioState,
  ThumbWheelConfig,
  ThumbWheelMode,
  applyEqApoProfile,
  daemonRequest,
  downloadNativeMicSample,
  getButtonActions,
  getEqApoStatus,
  getMouseTuning,
  getScrollLines,
  getSystemAudio,
  getThumbWheelConfig,
  hexToRgb,
  openEqApoDeviceSelector,
  openExternalUrl,
  patchSystemAudio,
  pickFile,
  playAudioTestTone,
  rgbToHex,
  saveDownloadFile,
  setButtonActionApi,
  setScrollLines,
  setSmbusSafeMode,
  setThumbWheelConfig,
  startNativeMicTest,
  stopNativeMicTest,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";
import { DeviceSvg } from "../components/DeviceSvg";
import { NumericDraftInput } from "../components/NumericDraftInput";

interface DeviceDetailPageProps {
  lang: Lang;
  device: DeviceSnapshot;
  onBack: () => void;
  onRefresh: () => void;
}

type SubTab = "lighting" | "buttons" | "audio" | "device";

type AudioCardKey = "headphone_eq" | "blue_voice" | "onboard_hw" | "system_audio";

interface MacroStepDraft {
  vk: number;
  down: boolean;
  delay_ms: number;
}

const CID_NAMES: Record<number, { en: string; tr: string }> = {
  0x0050: { en: "Left Click", tr: "Sol Tık" },
  0x0051: { en: "Right Click", tr: "Sağ Tık" },
  0x0052: { en: "Middle Click", tr: "Orta Tık" },
  0x0053: { en: "Back (B4)", tr: "Geri (B4)" },
  0x0056: { en: "Forward (B5)", tr: "İleri (B5)" },
  0x005b: { en: "Tilt Left", tr: "Sola Eğ" },
  0x005d: { en: "Tilt Right", tr: "Sağa Eğ" },
  0x00c3: { en: "Gesture / Thumb", tr: "Hareket / Başparmak" },
  0x00c4: { en: "SmartShift Toggle", tr: "SmartShift Geçiş" },
  0x00d7: { en: "Action / Host", tr: "Aksiyon / Cihaz" },
  0x00fd: { en: "DPI Cycle", tr: "DPI Döngü" },
};

const COMMAND_GROUPS: Array<{
  titleEn: string;
  titleTr: string;
  items: Array<{ id: string; en: string; tr: string }>;
}> = [
  {
    titleEn: "Mouse Clicks",
    titleTr: "Fare Tıklamaları",
    items: [
      { id: "mouse_left", en: "Left Click", tr: "Sol Tık" },
      { id: "mouse_right", en: "Right Click", tr: "Sağ Tık" },
      { id: "mouse_middle", en: "Middle Click", tr: "Orta Tık" },
      { id: "mouse_back", en: "Mouse Back", tr: "Fare Geri" },
      { id: "mouse_forward", en: "Mouse Forward", tr: "Fare İleri" },
    ],
  },
  {
    titleEn: "Clipboard & Edit",
    titleTr: "Pano & Düzenle",
    items: [
      { id: "copy", en: "Copy", tr: "Kopyala" },
      { id: "cut", en: "Cut", tr: "Kes" },
      { id: "paste", en: "Paste", tr: "Yapıştır" },
      { id: "undo", en: "Undo (Ctrl+Z)", tr: "Geri Al (Ctrl+Z)" },
      { id: "redo", en: "Redo (Ctrl+Y)", tr: "Yinele (Ctrl+Y)" },
      { id: "select_all", en: "Select All", tr: "Tümünü Seç" },
      { id: "find", en: "Find", tr: "Bul" },
    ],
  },
  {
    titleEn: "Browser & System",
    titleTr: "Tarayıcı & Sistem",
    items: [
      { id: "browser_back", en: "Page Back (Alt+←)", tr: "Sayfa Geri (Alt+←)" },
      { id: "browser_forward", en: "Page Forward (Alt+→)", tr: "Sayfa İleri (Alt+→)" },
      { id: "refresh_f5", en: "Refresh (F5)", tr: "Yenile (F5)" },
      { id: "new_tab", en: "New Tab", tr: "Yeni Sekme" },
      { id: "close_tab", en: "Close Tab", tr: "Sekmeyi Kapat" },
      { id: "tab_next", en: "Next Tab", tr: "Sonraki Sekme" },
      { id: "tab_prev", en: "Prev Tab", tr: "Önceki Sekme" },
      { id: "alt_tab", en: "Alt + Tab", tr: "Alt + Tab" },
      { id: "win_tab", en: "Task View", tr: "Görev Görünümü" },
      { id: "show_desktop", en: "Show Desktop", tr: "Masaüstü" },
      { id: "screenshot", en: "Screenshot", tr: "Ekran Görüntüsü" },
      { id: "lock_screen", en: "Lock PC", tr: "Ekranı Kilitle" },
      { id: "scroll_up", en: "Scroll Up", tr: "Yukarı Kaydır" },
      { id: "scroll_down", en: "Scroll Down", tr: "Aşağı Kaydır" },
      { id: "hscroll_left", en: "Scroll Left", tr: "Sola Kaydır" },
      { id: "hscroll_right", en: "Scroll Right", tr: "Sağa Kaydır" },
      { id: "zoom_in", en: "Zoom In", tr: "Yakınlaştır" },
      { id: "zoom_out", en: "Zoom Out", tr: "Uzaklaştır" },
    ],
  },
  {
    titleEn: "Media & Audio",
    titleTr: "Medya & Ses",
    items: [
      { id: "media_play_pause", en: "Play / Pause", tr: "Oynat / Duraklat" },
      { id: "media_next", en: "Next Track", tr: "Sonraki" },
      { id: "media_prev", en: "Prev Track", tr: "Önceki" },
      { id: "vol_mute", en: "Mute", tr: "Sessize Al" },
      { id: "vol_up", en: "Vol Up", tr: "Ses +" },
      { id: "vol_down", en: "Vol Down", tr: "Ses -" },
      { id: "cycle_audio", en: "Switch Audio Output", tr: "Ses Çıkışı Değiştir" },
    ],
  },
  {
    titleEn: "rgb4all",
    titleTr: "rgb4all",
    items: [
      { id: "rgb_toggle_power", en: "Toggle RGB Power", tr: "RGB Aç / Kapat" },
      { id: "rgb_next_profile", en: "Next Profile", tr: "Sonraki Profil" },
    ],
  },
];

const SHORTCUT_KEY_OPTIONS: Array<{ vk: number; label: string }> = [
  ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("").map((ch, i) => ({ vk: 0x41 + i, label: ch })),
  ..."0123456789".split("").map((ch, i) => ({ vk: 0x30 + i, label: ch })),
  ...Array.from({ length: 12 }, (_, i) => ({ vk: 0x70 + i, label: `F${i + 1}` })),
  { vk: 0x09, label: "Tab" },
  { vk: 0x20, label: "Space" },
  { vk: 0x0d, label: "Enter" },
  { vk: 0x1b, label: "Esc" },
  { vk: 0xad, label: "Mute" },
];

const HEADPHONE_EQ_PRESETS: Record<
  string,
  { bass: number; treble: number; bands: [number, number, number, number, number]; cross: number }
> = {
  Flat: { bass: 0, treble: 0, bands: [0, 0, 0, 0, 0], cross: 0 },
  "Electronic / EDM": { bass: 6.5, treble: 4.5, bands: [6, 1.5, -1, 2.5, 5], cross: -0.24 },
  "Deep Bass": { bass: 8.5, treble: 1.5, bands: [8, 4, -1, 0, 1], cross: -0.18 },
  "FPS Footsteps": { bass: -3.5, treble: 5.5, bands: [-3, -1, 2.5, 6.5, 5], cross: -0.3 },
  "Vocal & Acoustic": { bass: 1.5, treble: 3.0, bands: [1, 2, 4, 3, 2], cross: 0.08 },
};

function cidFriendlyName(cid: number, isTr: boolean): string {
  const hit = CID_NAMES[cid];
  if (hit) return isTr ? hit.tr : hit.en;
  return `CID 0x${cid.toString(16).toUpperCase()}`;
}

function summarizeAction(act: ButtonAction | undefined, isTr: boolean): string {
  if (!act || act.type === "default") return isTr ? "Varsayılan" : "Default";
  if (act.type === "g_shift_hold") return isTr ? "G-Shift (Katman 2)" : "G-Shift (Layer 2)";
  if (act.type === "hardware_remap") return `HW → 0x${act.target_cid.toString(16).toUpperCase()}`;
  if (act.type === "preset") {
    for (const grp of COMMAND_GROUPS) {
      const f = grp.items.find((x) => x.id === act.id);
      if (f) return isTr ? f.tr : f.en;
    }
    return act.id;
  }
  if (act.type === "shortcut") {
    const mods = [
      act.ctrl ? "Ctrl" : "",
      act.alt ? "Alt" : "",
      act.shift ? "Shift" : "",
      act.win ? "Win" : "",
    ].filter(Boolean);
    const key = SHORTCUT_KEY_OPTIONS.find((k) => k.vk === act.vk)?.label ?? `0x${act.vk.toString(16)}`;
    return [...mods, key].join("+");
  }
  if (act.type === "gesture") {
    return isTr ? "Hareket (Gesture)" : "Gesture";
  }
  return `${act.name || "Macro"} (${act.steps.length})`;
}

const DEFAULT_THUMB_WHEEL: ThumbWheelConfig = {
  mode: "native",
  inverted: false,
  up_right: { type: "default" },
  down_left: { type: "default" },
  step_threshold: 15,
};

function presetIdOf(act: ButtonAction | undefined): string {
  if (!act || act.type === "default") return "default";
  if (act.type === "preset") return `preset:${act.id}`;
  return "custom";
}

function actionFromSelectVal(val: string): ButtonAction {
  if (val.startsWith("preset:")) {
    return { type: "preset", id: val.slice("preset:".length) };
  }
  return { type: "default" };
}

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
  "Broadcaster 1": { low: 7.0, mid: -4.0, high: 6.5, hpf: 80, lpf: 0, preamp: 0.0 },
  "Broadcaster 2": { low: 9.0, mid: -5.0, high: 5.5, hpf: 75, lpf: 0, preamp: 0.0 },
  "Low Voice - Loud": { low: 10.0, mid: -4.5, high: -5.0, hpf: 60, lpf: 9500, preamp: 1.0 },
  "Low Voice - Soft": { low: 8.5, mid: -3.5, high: -4.0, hpf: 65, lpf: 9000, preamp: 0.5 },
  "High Voice - Loud": { low: -7.5, mid: 3.0, high: 10.0, hpf: 185, lpf: 0, preamp: 1.0 },
  "High Voice - Soft": { low: -5.5, mid: 2.0, high: 8.0, hpf: 165, lpf: 0, preamp: 0.5 },
  "FM Station": { low: 8.5, mid: -5.0, high: 8.5, hpf: 75, lpf: 14000, preamp: 1.5 },
  "AM Radio": { low: -11.0, mid: 8.5, high: -10.0, hpf: 480, lpf: 2400, preamp: 0.5 },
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
  const [buttonLayer, setButtonLayer] = useState<0 | 1>(0);
  const [scCtrl, setScCtrl] = useState(true);
  const [scAlt, setScAlt] = useState(false);
  const [scShift, setScShift] = useState(false);
  const [scWin, setScWin] = useState(false);
  const [scVk, setScVk] = useState(0x43); // C
  const [macroRecording, setMacroRecording] = useState(false);
  const [macroName, setMacroName] = useState("My Macro");
  const [macroSteps, setMacroSteps] = useState<MacroStepDraft[]>([]);
  const macroLastTsRef = useRef<number | null>(null);
  const [selectedCid, setSelectedCid] = useState<number | null>(null);
  const [actionEditMode, setActionEditMode] = useState<"standard" | "gesture">("standard");
  const [scrollLinesVal, setScrollLinesVal] = useState<number>(3);
  const [testingTone, setTestingTone] = useState(false);
  const [thumbwheel, setThumbwheel] = useState<ThumbWheelConfig>(DEFAULT_THUMB_WHEEL);
  const [detecting, setDetecting] = useState(false);
  const [detectStatus, setDetectStatus] = useState<string | null>(null);
  const [brightness, setBrightness] = useState<number>(device.state.brightness);
  const [colorHex, setColorHex] = useState<string>(rgbToHex(device.current_color));
  const [sysAudio, setSysAudio] = useState<SystemAudioState | null>(null);
  const [eqApo, setEqApo] = useState<EqualizerApoStatus | null>(null);
  const [openAudioCard, setOpenAudioCard] = useState<AudioCardKey | null>("headphone_eq");
  const [addingHpPreset, setAddingHpPreset] = useState(false);
  const [newHpPresetName, setNewHpPresetName] = useState("");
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
    if (device.info.kind === "Mouse") {
      void getScrollLines().then((r) => setScrollLinesVal(r.lines)).catch(() => {});
    }
  }, [device.info.id, device.info.kind]);

  useEffect(() => {
    if (selectedCid == null) return;
    const act = actions[String(selectedCid)];
    setActionEditMode(act?.type === "gesture" ? "gesture" : "standard");
  }, [selectedCid, actions]);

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

  async function loadTuning(force = false) {
    if (force) {
      setDetecting(true);
      setDetectStatus(null);
    }
    try {
      const info = await getMouseTuning(device.info.id, force);
      setTuning(info);
      if (info.programmable_buttons.length > 0 && selectedCid === null) {
        setSelectedCid(info.programmable_buttons[0].cid);
      }
      if (force) {
        const rawCount = info.programmable_buttons.filter((b) => b.rawxy_supported).length;
        const twTxt = info.thumbwheel_supported ? " · 0x2150 Thumbwheel" : "";
        const rawTxt = rawCount > 0 ? ` · ${rawCount} rawXY` : "";
        setDetectStatus(
          lang === "tr"
            ? `${info.programmable_buttons.length} tuş${rawTxt}${twTxt}`
            : `${info.programmable_buttons.length} control(s)${rawTxt}${twTxt}`,
        );
      }
    } catch {
      setTuning(null);
      if (force) {
        setDetectStatus(
          lang === "tr"
            ? "Cihaz uyku modunda veya yanıt vermedi. Fareyi hareket ettirip tekrar deneyin."
            : "Device sleeping or unreachable. Move mouse to wake and retry.",
        );
      }
    } finally {
      if (force) setDetecting(false);
    }
    try {
      const acts = await getButtonActions(device.info.id, buttonLayer);
      setActions(acts);
    } catch {
      setActions({});
    }
    try {
      const tw = await getThumbWheelConfig(device.info.id);
      setThumbwheel(tw);
    } catch {
      setThumbwheel(DEFAULT_THUMB_WHEEL);
    }
  }

  async function saveThumbwheel(next: ThumbWheelConfig) {
    setThumbwheel(next);
    try {
      const saved = await setThumbWheelConfig(device.info.id, next);
      setThumbwheel(saved);
    } catch {
      // ignore offline
    }
  }

  useEffect(() => {
    void loadTuning();
  }, [device.info.id]);

  useEffect(() => {
    if (subTab === "buttons" && !tuning && !detecting) {
      void loadTuning(true);
    }
  }, [subTab]);

  useEffect(() => {
    void getButtonActions(device.info.id, buttonLayer)
      .then(setActions)
      .catch(() => setActions({}));
  }, [device.info.id, buttonLayer]);

  useEffect(() => {
    if (!macroRecording) return;
    const onKey = (ev: KeyboardEvent) => {
      if (ev.repeat) return;
      ev.preventDefault();
      const now = performance.now();
      const delay =
        macroLastTsRef.current == null ? 0 : Math.min(2000, Math.round(now - macroLastTsRef.current));
      macroLastTsRef.current = now;
      const vk = ev.keyCode || 0;
      if (!vk) return;
      setMacroSteps((prev) =>
        prev.length >= 32 ? prev : [...prev, { vk, down: ev.type === "keydown", delay_ms: delay }],
      );
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("keyup", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("keyup", onKey);
    };
  }, [macroRecording]);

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
    const updated = await setButtonActionApi(device.info.id, cid, action, buttonLayer);
    setActions(updated);
  }

  const navItems: Array<{ id: SubTab; label: string; icon: React.ReactNode; show: boolean }> = [
    { id: "lighting", label: t.tabLighting, icon: <Lightbulb size={15} strokeWidth={1.75} />, show: hasRgb },
    {
      id: "buttons",
      label: device.info.kind === "Mouse" ? (lang === "tr" ? "Tuşlar & İşaretçi" : "Controls & Pointer") : t.tabButtons,
      icon: device.info.kind === "Mouse" ? <Gauge size={15} strokeWidth={1.75} /> : <MousePointerClick size={15} strokeWidth={1.75} />,
      show:
        device.info.kind === "Mouse" ||
        device.info.kind === "Keyboard" ||
        (tuning?.programmable_buttons.length ?? 0) > 0,
    },
    {
      id: "audio",
      label: t.tabAudio,
      icon: <Volume2 size={15} strokeWidth={1.75} />,
      show: device.info.kind === "Headset" || Boolean(tuning?.sidetone_supported),
    },
    { id: "device", label: t.tabDevice, icon: <Cpu size={15} strokeWidth={1.75} />, show: true },
  ];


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
              activeAudioZone={subTab === "audio" ? openAudioCard ?? undefined : undefined}
              onSelectAudioZone={(zone) => {
                setSubTab("audio");
                setOpenAudioCard(zone);
              }}
              thumbwheelSupported={Boolean(tuning?.thumbwheel_supported)}
            />
          </div>
          {subTab === "buttons" && (
            <div className="flex flex-col items-center gap-1.5 mt-2">
              <button
                type="button"
                disabled={detecting}
                onClick={() => void loadTuning(true)}
                className="hero-ctrl px-3.5 text-xs font-medium inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-60"
              >
                <RefreshCw size={13} strokeWidth={1.75} className={detecting ? "animate-spin" : ""} />
                <span>{t.detectControls}</span>
              </button>
              {detectStatus && (
                <span className="text-[11px] font-mono" style={{ color: "var(--text-secondary)" }}>
                  {detectStatus}
                </span>
              )}
            </div>
          )}
        </main>

        <aside
          className="border-l p-5 overflow-y-auto space-y-5"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          {subTab === "lighting" && hasRgb && (
            <div className="space-y-4">
              <h3 className="text-sm font-bold">{t.tabLighting}</h3>
              {device.info.kind === "Memory" && device.info.note?.includes("safe_mode=true") && (
                <div
                  className="p-3 rounded-xl border space-y-2 text-xs"
                  style={{
                    backgroundColor: "var(--warning-soft, rgba(245,196,0,0.12))",
                    borderColor: "var(--warning, #f5c400)",
                  }}
                >
                  <div className="font-bold" style={{ color: "var(--warning, #f5c400)" }}>
                    {lang === "tr" ? "RAM SMBus Güvenli Mod Aktif (Salt Okunur)" : "RAM SMBus Safe Mode Active (Read-Only)"}
                  </div>
                  <p className="text-[11px] leading-snug" style={{ color: "var(--text-secondary)" }}>
                    {lang === "tr"
                      ? "Güvenli mod açık olduğu için RAM LED'lerine renk yazılmıyor. RAM RGB kontrolünü aktifleştirmek için SMBus yazmayı açın."
                      : "Safe mode blocks SMBus LED writes so RAM colors are not applied. Enable SMBus writes to control RAM RGB."}
                  </p>
                  <button
                    type="button"
                    onClick={() =>
                      void setSmbusSafeMode({ corsair_safe_mode: false, amd_safe_mode: false }).then(
                        onRefresh,
                      )
                    }
                    className="min-h-[36px] px-3 rounded-lg text-xs font-bold cursor-pointer"
                    style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                  >
                    {lang === "tr" ? "RAM RGB Kontrolünü Aktifleştir" : "Enable RAM RGB Writes"}
                  </button>
                </div>
              )}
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
            <div className="space-y-3">
              {device.info.kind === "Mouse" && tuning && (
                <div className="pb-4 border-b space-y-4" style={{ borderColor: "var(--border-hairline)" }}>
                  <h3 className="text-sm font-bold">{t.tabPointer}</h3>
                  {tuning.dpi != null && (
                    <div>
                      <div className="flex justify-between text-xs mb-1.5">
                        <span style={{ color: "var(--text-secondary)" }}>{t.dpiLabel}</span>
                        <span className="font-mono font-semibold">{tuning.dpi} DPI</span>
                      </div>
                      <input
                        type="range"
                        min={tuning.dpi_min || 200}
                        max={tuning.dpi_max || 16000}
                        step={tuning.dpi_step || 50}
                        value={tuning.dpi}
                        onChange={(e) => setTuning({ ...tuning, dpi: Number(e.target.value) })}
                        onPointerUp={() => void patchTuning({ dpi: tuning.dpi ?? undefined })}
                        onKeyUp={() => void patchTuning({ dpi: tuning.dpi ?? undefined })}
                        className="w-full rgb-slider"
                      />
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
                            className="min-h-[36px] px-3 rounded-xl text-xs font-mono border cursor-pointer"
                            style={{
                              backgroundColor: tuning.polling_hz === hz ? "var(--accent)" : "var(--bg-elevated)",
                              color: tuning.polling_hz === hz ? "var(--accent-fg)" : "var(--text-primary)",
                              borderColor: "var(--border-hairline)",
                            }}
                          >
                            {hz} Hz
                          </button>
                        ))}
                      </div>
                    </div>
                  )}

                  <div>
                    <div className="flex justify-between text-xs mb-1.5">
                      <span style={{ color: "var(--text-secondary)" }}>
                        {lang === "tr" ? "Scroll Tekerlek Hassasiyeti" : "Scroll Wheel Sensitivity"}
                      </span>
                      <span className="font-mono font-semibold">
                        {scrollLinesVal} {lang === "tr" ? "satır" : "lines"}
                      </span>
                    </div>
                    <input
                      type="range"
                      min={1}
                      max={20}
                      step={1}
                      value={scrollLinesVal}
                      onChange={(e) => setScrollLinesVal(Number(e.target.value))}
                      onPointerUp={() => void setScrollLines(scrollLinesVal)}
                      onKeyUp={() => void setScrollLines(scrollLinesVal)}
                      className="w-full rgb-slider"
                    />
                  </div>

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
                            className="flex-1 min-h-[38px] rounded-xl text-xs font-semibold border cursor-pointer"
                            style={{
                              backgroundColor: tuning.smartshift_mode === m.mode ? "var(--accent)" : "var(--bg-elevated)",
                              color: tuning.smartshift_mode === m.mode ? "var(--accent-fg)" : "var(--text-primary)",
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
                    <div className="space-y-1.5 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                      <div className="flex items-center justify-between text-xs min-h-[36px]">
                        <span>{t.hiresScroll}</span>
                        <button
                          type="button"
                          className="pill-toggle"
                          data-on={tuning.hires_scroll_enabled ? "true" : "false"}
                          onClick={() => void patchTuning({ hires_scroll: !tuning.hires_scroll_enabled })}
                        />
                      </div>
                      <div className="flex items-center justify-between text-xs min-h-[36px]">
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
                            className="flex-1 min-h-[38px] rounded-xl text-xs font-bold border cursor-pointer"
                            style={{
                              backgroundColor: tuning.current_host === idx ? "var(--accent)" : "var(--bg-elevated)",
                              color: tuning.current_host === idx ? "var(--accent-fg)" : "var(--text-primary)",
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

              <div className="flex items-center justify-between gap-2">
                <h3 className="text-sm font-bold">{t.buttonInspector}</h3>
                <div className="flex gap-1">
                  {([0, 1] as const).map((ly) => (
                    <button
                      key={ly}
                      type="button"
                      onClick={() => setButtonLayer(ly)}
                      className="min-h-[30px] px-2.5 rounded-lg text-[11px] font-semibold border cursor-pointer"
                      style={{
                        backgroundColor: buttonLayer === ly ? "var(--accent)" : "var(--bg-elevated)",
                        color: buttonLayer === ly ? "var(--accent-fg)" : "var(--text-primary)",
                        borderColor: "var(--border-hairline)",
                      }}
                    >
                      {ly === 0 ? "Normal" : "G-Shift 2"}
                    </button>
                  ))}
                </div>
              </div>
              <p className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                {t.selectButtonHint}
              </p>

              <div className="space-y-1.5">
                {(tuning?.programmable_buttons ?? []).length === 0 && (
                  <button
                    type="button"
                    disabled={detecting}
                    onClick={() => void loadTuning(true)}
                    className="w-full min-h-[40px] px-3 rounded-xl text-xs font-semibold border inline-flex items-center justify-center gap-2 cursor-pointer"
                    style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-hairline)" }}
                  >
                    <RefreshCw size={13} className={detecting ? "animate-spin" : ""} />
                    <span>{t.detectControls}</span>
                  </button>
                )}
                {(tuning?.programmable_buttons ?? []).map((b) => {
                  const sel = selectedCid === b.cid;
                  const isTr = lang === "tr";
                  return (
                    <button
                      key={b.cid}
                      type="button"
                      onClick={() => setSelectedCid(b.cid)}
                      className="w-full min-h-[40px] px-3 rounded-xl text-xs flex items-center justify-between border cursor-pointer gap-2"
                      style={{
                        backgroundColor: sel ? "var(--accent-soft)" : "var(--bg-elevated)",
                        borderColor: sel ? "var(--accent)" : "var(--border-hairline)",
                      }}
                    >
                      <span className="font-semibold truncate flex items-center gap-1.5">
                        <span>{cidFriendlyName(b.cid, isTr)}</span>
                        {b.rawxy_supported && (
                          <span
                            className="px-1.5 py-0.5 rounded text-[9px] font-mono border"
                            style={{ borderColor: "var(--accent)", color: "var(--accent-hover)" }}
                          >
                            rawXY
                          </span>
                        )}
                      </span>
                      <span className="font-mono text-[11px] shrink-0" style={{ color: "var(--text-secondary)" }}>
                        {summarizeAction(actions[String(b.cid)], isTr)}
                      </span>
                    </button>
                  );
                })}
              </div>

              {selectedCid !== null && (() => {
                const isTr = lang === "tr";
                const curAct = actions[String(selectedCid)];
                const selInfo = (tuning?.programmable_buttons ?? []).find((b) => b.cid === selectedCid);
                const supportsRawXy = Boolean(selInfo?.rawxy_supported) || curAct?.type === "gesture";
                const showGestureOnly = supportsRawXy && actionEditMode === "gesture";
                const gAct =
                  curAct?.type === "gesture"
                    ? curAct
                    : {
                        type: "gesture" as const,
                        click: { type: "default" as const },
                        up: { type: "default" as const },
                        down: { type: "default" as const },
                        left: { type: "default" as const },
                        right: { type: "default" as const },
                        threshold: 180,
                      };
                const slots: Array<{ key: "click" | "up" | "down" | "left" | "right"; label: string }> = [
                  { key: "click", label: t.gestureClick },
                  { key: "up", label: t.gestureUp },
                  { key: "down", label: t.gestureDown },
                  { key: "left", label: t.gestureLeft },
                  { key: "right", label: t.gestureRight },
                ];
                return (
                  <div className="pt-3 border-t space-y-3" style={{ borderColor: "var(--border-hairline)" }}>
                    <div className="flex items-center justify-between text-xs font-semibold">
                      <span>{cidFriendlyName(selectedCid, isTr)}</span>
                      <span className="font-mono text-[11px]" style={{ color: "var(--accent-hover)" }}>
                        {summarizeAction(curAct, isTr)}
                      </span>
                    </div>

                    {supportsRawXy && (
                      <div className="grid grid-cols-2 gap-1.5">
                        <button
                          type="button"
                          onClick={() => setActionEditMode("standard")}
                          className="min-h-[32px] px-2 rounded-lg text-[11px] font-semibold border cursor-pointer"
                          style={{
                            backgroundColor: !showGestureOnly ? "var(--accent)" : "var(--bg-elevated)",
                            color: !showGestureOnly ? "var(--accent-fg)" : "var(--text-primary)",
                            borderColor: "var(--border-hairline)",
                          }}
                        >
                          {isTr ? "Tekil Aksiyon" : "Standard Action"}
                        </button>
                        <button
                          type="button"
                          onClick={() => setActionEditMode("gesture")}
                          className="min-h-[32px] px-2 rounded-lg text-[11px] font-semibold border cursor-pointer"
                          style={{
                            backgroundColor: showGestureOnly ? "var(--accent)" : "var(--bg-elevated)",
                            color: showGestureOnly ? "var(--accent-fg)" : "var(--text-primary)",
                            borderColor: "var(--border-hairline)",
                          }}
                        >
                          {t.gestureTitle}
                        </button>
                      </div>
                    )}

                    {!showGestureOnly && (
                      <>
                    <div className="grid grid-cols-2 gap-1.5">
                      <button
                        type="button"
                        onClick={() => void setButtonAction(selectedCid, { type: "default" })}
                        className="min-h-[34px] px-2 rounded-lg text-[11px] font-semibold border cursor-pointer"
                        style={{
                          backgroundColor: !curAct || curAct.type === "default" ? "var(--accent)" : "var(--bg-elevated)",
                          color: !curAct || curAct.type === "default" ? "var(--accent-fg)" : "var(--text-primary)",
                          borderColor: "var(--border-hairline)",
                        }}
                      >
                        {isTr ? "Varsayılan" : "Default"}
                      </button>
                      {buttonLayer === 0 && (
                        <button
                          type="button"
                          onClick={() => void setButtonAction(selectedCid, { type: "g_shift_hold" })}
                          className="min-h-[34px] px-2 rounded-lg text-[11px] font-semibold border cursor-pointer"
                          style={{
                            backgroundColor: curAct?.type === "g_shift_hold" ? "var(--accent)" : "var(--bg-elevated)",
                            color: curAct?.type === "g_shift_hold" ? "var(--accent-fg)" : "var(--text-primary)",
                            borderColor: "var(--border-hairline)",
                          }}
                        >
                          {isTr ? "G-Shift (Katman 2)" : "G-Shift Hold"}
                        </button>
                      )}
                    </div>

                    {COMMAND_GROUPS.map((grp) => (
                      <div key={grp.titleEn} className="space-y-1">
                        <div className="text-[10px] font-bold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                          {isTr ? grp.titleTr : grp.titleEn}
                        </div>
                        <div className="grid grid-cols-2 gap-1">
                          {grp.items.map((it) => {
                            const active = curAct?.type === "preset" && curAct.id === it.id;
                            return (
                              <button
                                key={it.id}
                                type="button"
                                onClick={() => void setButtonAction(selectedCid, { type: "preset", id: it.id })}
                                className="min-h-[32px] px-2 rounded-lg text-[11px] font-medium border cursor-pointer truncate"
                                style={{
                                  backgroundColor: active ? "var(--accent)" : "var(--bg-elevated)",
                                  color: active ? "var(--accent-fg)" : "var(--text-primary)",
                                  borderColor: "var(--border-hairline)",
                                }}
                              >
                                {isTr ? it.tr : it.en}
                              </button>
                            );
                          })}
                        </div>
                      </div>
                    ))}

                    {buttonLayer === 0 && (
                      <div className="space-y-1">
                        <div className="text-[10px] font-bold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                          {isTr ? "Donanım Eşleme (Onboard)" : "Hardware Remap"}
                        </div>
                        <div className="grid grid-cols-3 gap-1">
                          {[
                            { cid: 0x0052, label: isTr ? "Orta" : "Middle" },
                            { cid: 0x0053, label: isTr ? "Geri" : "Back" },
                            { cid: 0x0056, label: isTr ? "İleri" : "Fwd" },
                          ].map((rm) => (
                            <button
                              key={rm.cid}
                              type="button"
                              onClick={() =>
                                void setButtonAction(selectedCid, {
                                  type: "hardware_remap",
                                  target_cid: rm.cid,
                                })
                              }
                              className="min-h-[32px] px-2 rounded-lg text-[11px] font-medium border cursor-pointer"
                              style={{
                                backgroundColor:
                                  curAct?.type === "hardware_remap" && curAct.target_cid === rm.cid
                                    ? "var(--accent)"
                                    : "var(--bg-elevated)",
                                color:
                                  curAct?.type === "hardware_remap" && curAct.target_cid === rm.cid
                                    ? "var(--accent-fg)"
                                    : "var(--text-primary)",
                                borderColor: "var(--border-hairline)",
                              }}
                            >
                              {rm.label}
                            </button>
                          ))}
                        </div>
                      </div>
                    )}

                    <div className="pt-2 border-t space-y-1.5" style={{ borderColor: "var(--border-hairline)" }}>
                      <div className="text-[10px] font-bold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                        {isTr ? "Özel Kısayol" : "Custom Shortcut"}
                      </div>
                      <div className="flex flex-wrap gap-2 text-[11px]">
                        {(
                          [
                            ["Ctrl", scCtrl, setScCtrl],
                            ["Alt", scAlt, setScAlt],
                            ["Shift", scShift, setScShift],
                            ["Win", scWin, setScWin],
                          ] as Array<[string, boolean, (v: boolean) => void]>
                        ).map(([lbl, val, setter]) => (
                          <label key={lbl} className="inline-flex items-center gap-1 cursor-pointer">
                            <input
                              type="checkbox"
                              checked={val}
                              onChange={(e) => setter(e.target.checked)}
                            />
                            <span>{lbl}</span>
                          </label>
                        ))}
                      </div>
                      <div className="flex gap-1.5">
                        <select
                          value={scVk}
                          onChange={(e) => setScVk(Number(e.target.value))}
                          className="hero-ctrl flex-1 px-2 text-xs"
                        >
                          {SHORTCUT_KEY_OPTIONS.map((k) => (
                            <option key={k.vk} value={k.vk}>
                              {k.label}
                            </option>
                          ))}
                        </select>
                        <button
                          type="button"
                          onClick={() =>
                            void setButtonAction(selectedCid, {
                              type: "shortcut",
                              ctrl: scCtrl,
                              alt: scAlt,
                              shift: scShift,
                              win: scWin,
                              vk: scVk,
                            })
                          }
                          className="min-h-[36px] px-3 rounded-lg text-xs font-bold cursor-pointer"
                          style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                        >
                          {isTr ? "Ata" : "Assign"}
                        </button>
                      </div>
                    </div>

                    <div className="pt-2 border-t space-y-1.5" style={{ borderColor: "var(--border-hairline)" }}>
                      <div className="text-[10px] font-bold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                        {isTr ? "Makro Kaydedici" : "Macro Recorder"}
                      </div>
                      <input
                        type="text"
                        value={macroName}
                        onChange={(e) => setMacroName(e.target.value)}
                        placeholder="Macro name..."
                        className="hero-ctrl w-full px-2.5 text-xs outline-none"
                      />
                      <div className="flex gap-1.5">
                        <button
                          type="button"
                          onClick={() => {
                            if (macroRecording) {
                              setMacroRecording(false);
                            } else {
                              setMacroSteps([]);
                              macroLastTsRef.current = null;
                              setMacroRecording(true);
                            }
                          }}
                          className="flex-1 min-h-[34px] px-2.5 rounded-lg text-[11px] font-bold cursor-pointer"
                          style={{
                            backgroundColor: macroRecording ? "var(--danger)" : "var(--bg-elevated)",
                            color: macroRecording ? "#fff" : "var(--text-primary)",
                          }}
                        >
                          {macroRecording
                            ? isTr
                              ? `Durdur (${macroSteps.length})`
                              : `Stop (${macroSteps.length})`
                            : isTr
                              ? "Kayda Başla"
                              : "Record"}
                        </button>
                        <button
                          type="button"
                          disabled={macroSteps.length === 0 || macroRecording}
                          onClick={() =>
                            void setButtonAction(selectedCid, {
                              type: "macro",
                              name: macroName.trim() || "Macro",
                              steps: macroSteps,
                            })
                          }
                          className="min-h-[34px] px-3 rounded-lg text-[11px] font-bold cursor-pointer disabled:opacity-50"
                          style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                        >
                          {isTr ? "Kaydet" : "Save"}
                        </button>
                      </div>
                    </div>
                      </>
                    )}

                    {showGestureOnly && (
                        <div className="space-y-2">
                          <div className="space-y-1.5">
                            {slots.map((s) => (
                              <div key={s.key} className="flex items-center justify-between gap-2 text-[11px]">
                                <span className="w-20 shrink-0" style={{ color: "var(--text-secondary)" }}>
                                  {s.label}
                                </span>
                                <select
                                  value={presetIdOf(gAct[s.key])}
                                  onChange={(e) => {
                                    const nextG = { ...gAct, [s.key]: actionFromSelectVal(e.target.value) };
                                    void setButtonAction(selectedCid, nextG);
                                  }}
                                  className="hero-ctrl flex-1 min-h-[32px] px-2 text-[11px] outline-none"
                                >
                                  <option value="default">{isTr ? "Varsayılan" : "Default"}</option>
                                  {COMMAND_GROUPS.map((grp) => (
                                    <optgroup key={grp.titleEn} label={isTr ? grp.titleTr : grp.titleEn}>
                                      {grp.items.map((p) => (
                                        <option key={p.id} value={`preset:${p.id}`}>
                                          {isTr ? p.tr : p.en}
                                        </option>
                                      ))}
                                    </optgroup>
                                  ))}
                                </select>
                              </div>
                            ))}
                            <div className="space-y-1.5 pt-1">
                              <div className="flex items-center justify-between gap-2 text-[11px]">
                                <span style={{ color: "var(--text-secondary)" }}>
                                  {isTr ? "Deadzone (Eşik)" : "Deadzone (Threshold)"}
                                </span>
                                <NumericDraftInput
                                  min={10}
                                  max={1200}
                                  step={10}
                                  value={gAct.threshold}
                                  onCommit={(thr) =>
                                    void setButtonAction(selectedCid, { ...gAct, threshold: thr })
                                  }
                                  className="hero-ctrl w-20 min-h-[32px] px-2 text-[11px] font-mono text-center outline-none"
                                />
                              </div>
                              <input
                                type="range"
                                min={10}
                                max={1200}
                                step={10}
                                value={Math.min(1200, Math.max(10, gAct.threshold))}
                                onChange={(e) => {
                                  const thr = Number(e.target.value);
                                  setActions((prev) => ({
                                    ...prev,
                                    [String(selectedCid)]: { ...gAct, threshold: thr },
                                  }));
                                }}
                                onPointerUp={() =>
                                  void setButtonAction(selectedCid, {
                                    ...gAct,
                                    threshold: Math.min(1200, Math.max(10, gAct.threshold)),
                                  })
                                }
                                onKeyUp={() =>
                                  void setButtonAction(selectedCid, {
                                    ...gAct,
                                    threshold: Math.min(1200, Math.max(10, gAct.threshold)),
                                  })
                                }
                                className="w-full rgb-slider"
                              />
                            </div>
                          </div>
                        </div>
                    )}
                  </div>
                );
              })()}

              {tuning?.thumbwheel_supported && (
                <div className="pt-3 border-t space-y-2.5" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="flex items-center justify-between">
                    <span className="text-xs font-bold">{t.thumbwheelTitle}</span>
                    <button
                      type="button"
                      className="pill-toggle"
                      data-on={thumbwheel.inverted ? "true" : "false"}
                      title={t.twInvert}
                      onClick={() => void saveThumbwheel({ ...thumbwheel, inverted: !thumbwheel.inverted })}
                    />
                  </div>
                  <div className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                    {t.twInvert}: {thumbwheel.inverted ? "ON" : "OFF"}
                  </div>
                  <div className="grid grid-cols-2 gap-1.5">
                    {(
                      [
                        { id: "native", label: t.twNative },
                        { id: "tab_switch", label: t.twTabSwitch },
                        { id: "zoom", label: t.twZoom },
                        { id: "volume", label: t.twVolume },
                        { id: "custom", label: t.twCustom },
                      ] as Array<{ id: ThumbWheelMode; label: string }>
                    ).map((m) => (
                      <button
                        key={m.id}
                        type="button"
                        onClick={() => void saveThumbwheel({ ...thumbwheel, mode: m.id })}
                        className="min-h-[34px] px-2 rounded-lg text-[11px] font-semibold border cursor-pointer truncate"
                        style={{
                          backgroundColor: thumbwheel.mode === m.id ? "var(--accent)" : "var(--bg-elevated)",
                          color: thumbwheel.mode === m.id ? "var(--accent-fg)" : "var(--text-primary)",
                          borderColor: "var(--border-hairline)",
                        }}
                      >
                        {m.label}
                      </button>
                    ))}
                  </div>
                  {thumbwheel.mode !== "native" && (
                    <div className="space-y-1.5 pt-1">
                      <div className="flex items-center justify-between text-[11px]">
                        <span style={{ color: "var(--text-secondary)" }}>
                          {lang === "tr" ? "Thumbwheel Hassasiyeti" : "Thumbwheel Sensitivity"}
                        </span>
                        <span className="font-mono font-semibold">
                          {thumbwheel.step_threshold <= 8
                            ? lang === "tr"
                              ? "Yüksek"
                              : "High"
                            : thumbwheel.step_threshold <= 20
                              ? lang === "tr"
                                ? "Orta"
                                : "Medium"
                              : lang === "tr"
                                ? "Düşük"
                                : "Low"}{" "}
                          ({thumbwheel.step_threshold})
                        </span>
                      </div>
                      <input
                        type="range"
                        min={3}
                        max={50}
                        step={1}
                        value={53 - Math.min(50, Math.max(3, thumbwheel.step_threshold))}
                        onChange={(e) => {
                          const nextStep = 53 - Number(e.target.value);
                          setThumbwheel({ ...thumbwheel, step_threshold: nextStep });
                        }}
                        onPointerUp={() => void saveThumbwheel(thumbwheel)}
                        onKeyUp={() => void saveThumbwheel(thumbwheel)}
                        className="w-full rgb-slider"
                      />
                    </div>
                  )}
                  {thumbwheel.mode === "custom" && (
                    <div className="space-y-1.5 pt-1">
                      {(
                        [
                          { key: "up_right", label: t.twUpRight },
                          { key: "down_left", label: t.twDownLeft },
                        ] as const
                      ).map((slot) => (
                        <div key={slot.key} className="flex items-center justify-between gap-2 text-[11px]">
                          <span className="w-24 shrink-0" style={{ color: "var(--text-secondary)" }}>
                            {slot.label}
                          </span>
                          <select
                            value={presetIdOf(thumbwheel[slot.key])}
                            onChange={(e) =>
                              void saveThumbwheel({
                                ...thumbwheel,
                                [slot.key]: actionFromSelectVal(e.target.value),
                              })
                            }
                            className="hero-ctrl flex-1 min-h-[32px] px-2 text-[11px] outline-none"
                          >
                            <option value="default">{lang === "tr" ? "Varsayılan" : "Default"}</option>
                            {COMMAND_GROUPS.map((grp) => (
                              <optgroup key={grp.titleEn} label={lang === "tr" ? grp.titleTr : grp.titleEn}>
                                {grp.items.map((p) => (
                                  <option key={p.id} value={`preset:${p.id}`}>
                                    {lang === "tr" ? p.tr : p.en}
                                  </option>
                                ))}
                              </optgroup>
                            ))}
                          </select>
                        </div>
                      ))}
                    </div>
                  )}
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

              {/* 4. System Audio (CoreAudio) — Collapsible */}
              <div
                className="rounded-xl border overflow-hidden"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              >
                <button
                  type="button"
                  onClick={() => setOpenAudioCard(openAudioCard === "system_audio" ? null : "system_audio")}
                  className="w-full px-3.5 py-2.5 flex items-center justify-between text-xs font-bold cursor-pointer"
                >
                  <span>
                    {lang === "tr" ? "Windows Ses & Mikrofon (Canlı)" : "Windows Audio & Microphone (Live)"}
                  </span>
                  {openAudioCard === "system_audio" ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                </button>
                {openAudioCard === "system_audio" && (
                  <div className="px-3.5 pb-3.5 space-y-3 border-t pt-3" style={{ borderColor: "var(--border-hairline)" }}>

                {/* Output Settings */}
                <div className="space-y-2">
                  <div className="text-[10px] font-bold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                    {lang === "tr" ? "Çıkış Ayarları (Output)" : "Output Settings"}
                  </div>
                  {(sysAudio?.output_endpoints?.length ?? 0) > 0 && (() => {
                    const outEps = sysAudio?.output_endpoints ?? [];
                    const defOut = outEps.find((e) => e.is_default) ?? outEps[0];
                    const curFmt = defOut?.format;
                    const curFmtVal = curFmt ? `${curFmt.channels}:${curFmt.bits_per_sample}:${curFmt.sample_rate_hz}` : "";
                    return (
                      <>
                        <select
                          value={defOut?.id ?? ""}
                          onChange={(e) => void applySysAudio({ default_output_id: e.target.value })}
                          className="hero-ctrl w-full min-h-[34px] px-2 text-xs outline-none"
                        >
                          {outEps.map((ep) => (
                            <option key={ep.id} value={ep.id}>
                              {ep.name}{ep.is_default ? " ★" : ""}
                            </option>
                          ))}
                        </select>
                        {defOut && defOut.available_formats.length > 0 && (
                          <div className="flex items-center gap-1.5">
                            <select
                              value={curFmtVal}
                              onChange={(e) => {
                                const [ch, bits, rate] = e.target.value.split(":").map(Number);
                                const found = defOut.available_formats.find(
                                  (f) => f.channels === ch && f.bits_per_sample === bits && f.sample_rate_hz === rate,
                                );
                                if (found) void applySysAudio({ output_format: found });
                              }}
                              className="hero-ctrl flex-1 min-h-[34px] px-2 text-[11px] outline-none"
                            >
                              {defOut.available_formats.map((f) => {
                                const key = `${f.channels}:${f.bits_per_sample}:${f.sample_rate_hz}`;
                                return (
                                  <option key={key} value={key}>
                                    {f.label}
                                  </option>
                                );
                              })}
                            </select>
                            <button
                              type="button"
                              disabled={testingTone}
                              onClick={() => {
                                setTestingTone(true);
                                void playAudioTestTone().finally(() => setTestingTone(false));
                              }}
                              className="hero-ctrl px-3 min-h-[34px] text-xs font-semibold inline-flex items-center gap-1 cursor-pointer disabled:opacity-50"
                            >
                              <Play size={12} />
                              <span>{lang === "tr" ? "Test" : "Test"}</span>
                            </button>
                          </div>
                        )}
                      </>
                    );
                  })()}
                  <div className="flex items-center justify-between text-xs">
                    <span style={{ color: "var(--text-secondary)" }}>
                      {lang === "tr" ? "Ses Düzeyi" : "Volume"}
                    </span>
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

                {/* Input Settings (Microphone) */}
                <div className="space-y-2 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="text-[10px] font-bold uppercase tracking-wider" style={{ color: "var(--text-muted)" }}>
                    {lang === "tr" ? "Giriş Ayarları (Mikrofon)" : "Input Settings (Microphone)"}
                  </div>
                  {(sysAudio?.input_endpoints?.length ?? 0) > 0 && (() => {
                    const inEps = sysAudio?.input_endpoints ?? [];
                    const defIn = inEps.find((e) => e.is_default) ?? inEps[0];
                    const curFmt = defIn?.format;
                    const curFmtVal = curFmt ? `${curFmt.channels}:${curFmt.bits_per_sample}:${curFmt.sample_rate_hz}` : "";
                    return (
                      <>
                        <select
                          value={defIn?.id ?? ""}
                          onChange={(e) => void applySysAudio({ default_input_id: e.target.value })}
                          className="hero-ctrl w-full min-h-[34px] px-2 text-xs outline-none"
                        >
                          {inEps.map((ep) => (
                            <option key={ep.id} value={ep.id}>
                              {ep.name}{ep.is_default ? " ★" : ""}
                            </option>
                          ))}
                        </select>
                        {defIn && defIn.available_formats.length > 0 && (
                          <select
                            value={curFmtVal}
                            onChange={(e) => {
                              const [ch, bits, rate] = e.target.value.split(":").map(Number);
                              const found = defIn.available_formats.find(
                                (f) => f.channels === ch && f.bits_per_sample === bits && f.sample_rate_hz === rate,
                              );
                              if (found) void applySysAudio({ input_format: found });
                            }}
                            className="hero-ctrl w-full min-h-[34px] px-2 text-[11px] outline-none"
                          >
                            {defIn.available_formats.map((f) => {
                              const key = `${f.channels}:${f.bits_per_sample}:${f.sample_rate_hz}`;
                              return (
                                <option key={key} value={key}>
                                  {f.label}
                                </option>
                              );
                            })}
                          </select>
                        )}
                      </>
                    );
                  })()}
                  <div className="flex items-center justify-between text-xs">
                    <span style={{ color: "var(--text-secondary)" }}>
                      {lang === "tr" ? "Giriş Ses Düzeyi" : "Input Volume"}
                    </span>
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
                )}
              </div>

              {/* 3. Logitech Onboard Hardware Features (HID++ 0x8310 Sidetone & 0x8300 EQ) — Collapsible */}
              <div
                className="rounded-xl border overflow-hidden"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              >
                <button
                  type="button"
                  onClick={() => setOpenAudioCard(openAudioCard === "onboard_hw" ? null : "onboard_hw")}
                  className="w-full px-3.5 py-2.5 flex items-center justify-between gap-2 text-xs font-bold cursor-pointer"
                >
                  <span>
                    {lang === "tr" ? "Kulaklık Donanım Ayarları (HID++)" : "Onboard Headset Hardware (HID++)"}
                  </span>
                  <span className="inline-flex items-center gap-1.5 text-[10px] font-mono" style={{ color: "var(--text-muted)" }}>
                    <span>
                      {tuning?.sidetone_supported ? "0x8310 OK" : "0x8310 N/A"} ·{" "}
                      {tuning?.eq_supported ? "0x8300 OK" : "0x8300 N/A"}
                    </span>
                    {openAudioCard === "onboard_hw" ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                  </span>
                </button>
                {openAudioCard === "onboard_hw" && (
                  <div className="px-3.5 pb-3.5 space-y-3 border-t pt-3" style={{ borderColor: "var(--border-hairline)" }}>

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
                )}
              </div>

              {/* 1. Headphone EQ & Surround (APO post-mix) — Collapsible */}
              {eqApo && (
                <div
                  className="rounded-xl border overflow-hidden"
                  style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
                >
                  <button
                    type="button"
                    onClick={() => setOpenAudioCard(openAudioCard === "headphone_eq" ? null : "headphone_eq")}
                    className="w-full px-3.5 py-2.5 flex items-center justify-between gap-2 text-xs font-bold cursor-pointer"
                  >
                    <span className="inline-flex items-center gap-2">
                      <span>{lang === "tr" ? "Kulaklık EQ & Surround (APO)" : "Headphone EQ & Surround (APO)"}</span>
                      <span
                        className="px-1.5 py-0.5 rounded-full text-[10px] font-mono border"
                        style={{
                          backgroundColor: eqApo.installed ? "var(--success-soft)" : "var(--warning-soft)",
                          borderColor: eqApo.installed ? "var(--success)" : "var(--warning)",
                          color: eqApo.installed ? "var(--success)" : "var(--warning)",
                        }}
                      >
                        {eqApo.installed ? "Active" : "Missing"}
                      </span>
                    </span>
                    {openAudioCard === "headphone_eq" ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                  </button>
                  {openAudioCard === "headphone_eq" && (
                    <div className="px-3.5 pb-3.5 space-y-3 border-t pt-3" style={{ borderColor: "var(--border-hairline)" }}>
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <span className="text-[11px]" style={{ color: "var(--text-secondary)" }}>
                          {lang === "tr" ? "Çıkış EQ Aktif" : "Output EQ Active"}
                        </span>
                        <div className="flex items-center gap-1.5">
                          {eqApo.installed ? (
                            <button
                              type="button"
                              onClick={() => void openEqApoDeviceSelector().catch(() => {})}
                              className="hero-ctrl px-2 text-[10px] font-semibold cursor-pointer"
                              style={{ color: "var(--text-secondary)" }}
                            >
                              Device Selector
                            </button>
                          ) : (
                            <button
                              type="button"
                              onClick={() => void openExternalUrl("https://sourceforge.net/projects/equalizerapo/")}
                              className="hero-ctrl px-2 text-[10px] font-semibold cursor-pointer"
                              style={{ color: "var(--accent-hover)" }}
                            >
                              Install APO
                            </button>
                          )}
                          <button
                            type="button"
                            onClick={() => setAddingHpPreset((v) => !v)}
                            className="hero-ctrl px-2 text-[10px] font-semibold inline-flex items-center gap-0.5 cursor-pointer"
                          >
                            <Plus size={11} />
                            <span>Add</span>
                          </button>
                          <button
                            type="button"
                            onClick={() => {
                              const payload = {
                                custom_headphone_presets: eqApo.profile.custom_headphone_presets ?? [],
                                bass_db: eqApo.profile.bass_db,
                                treble_db: eqApo.profile.treble_db,
                                bands_5: eqApo.profile.bands_5,
                                surround_crossfeed: eqApo.profile.surround_crossfeed,
                              };
                              void saveDownloadFile("rgb4all-headphone-eq.json", JSON.stringify(payload, null, 2)).catch(() => {});
                            }}
                            className="hero-ctrl px-1.5 text-[10px] font-semibold cursor-pointer"
                            title="Export Headphone EQ"
                          >
                            <Download size={11} />
                          </button>
                          <button
                            type="button"
                            onClick={() => {
                              void (async () => {
                                const picked = await pickFile("Import Headphone EQ JSON", ["json"]);
                                if (!picked?.content) return;
                                const parsed = JSON.parse(picked.content) as {
                                  custom_headphone_presets?: CustomHeadphonePreset[];
                                  bass_db?: number;
                                  treble_db?: number;
                                  bands_5?: [number, number, number, number, number];
                                  surround_crossfeed?: number;
                                };
                                await saveEqApo({
                                  ...eqApo.profile,
                                  enabled: true,
                                  headphone_eq_enabled: true,
                                  bass_db: parsed.bass_db ?? eqApo.profile.bass_db,
                                  treble_db: parsed.treble_db ?? eqApo.profile.treble_db,
                                  bands_5: parsed.bands_5 ?? eqApo.profile.bands_5,
                                  surround_crossfeed: parsed.surround_crossfeed ?? eqApo.profile.surround_crossfeed,
                                  custom_headphone_presets: [
                                    ...(eqApo.profile.custom_headphone_presets ?? []),
                                    ...(parsed.custom_headphone_presets ?? []),
                                  ],
                                });
                              })().catch(() => {});
                            }}
                            className="hero-ctrl px-1.5 text-[10px] font-semibold cursor-pointer"
                            title="Import Headphone EQ"
                          >
                            <Upload size={11} />
                          </button>
                          <button
                            type="button"
                            className="pill-toggle"
                            data-on={eqApo.profile.headphone_eq_enabled ? "true" : "false"}
                            onClick={() =>
                              void saveEqApo({
                                ...eqApo.profile,
                                enabled: true,
                                headphone_eq_enabled: !eqApo.profile.headphone_eq_enabled,
                              })
                            }
                          />
                        </div>
                      </div>

                      {addingHpPreset && (
                        <div className="flex gap-1.5">
                          <input
                            type="text"
                            value={newHpPresetName}
                            onChange={(e) => setNewHpPresetName(e.target.value)}
                            placeholder={lang === "tr" ? "Özel EQ adı..." : "Custom EQ name..."}
                            className="hero-ctrl flex-1 px-2.5 text-xs outline-none"
                          />
                          <button
                            type="button"
                            onClick={() => {
                              const name = newHpPresetName.trim();
                              if (!name) return;
                              const nextPreset: CustomHeadphonePreset = {
                                name,
                                bass_db: eqApo.profile.bass_db,
                                treble_db: eqApo.profile.treble_db,
                                bands_5: eqApo.profile.bands_5,
                                surround_enabled: eqApo.profile.surround_enabled,
                                surround_crossfeed: eqApo.profile.surround_crossfeed ?? -0.24,
                              };
                              const rest = (eqApo.profile.custom_headphone_presets ?? []).filter(
                                (p) => p.name.toLowerCase() !== name.toLowerCase(),
                              );
                              void saveEqApo({
                                ...eqApo.profile,
                                headphone_preset: name,
                                custom_headphone_presets: [...rest, nextPreset],
                              });
                              setNewHpPresetName("");
                              setAddingHpPreset(false);
                            }}
                            className="min-h-[34px] px-3 rounded-lg text-xs font-bold cursor-pointer"
                            style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                          >
                            Save
                          </button>
                        </div>
                      )}

                      <div className="flex flex-wrap gap-1.5">
                        {Object.entries(HEADPHONE_EQ_PRESETS).map(([pname, spec]) => (
                          <button
                            key={pname}
                            type="button"
                            onClick={() =>
                              void saveEqApo({
                                ...eqApo.profile,
                                enabled: true,
                                headphone_eq_enabled: true,
                                headphone_preset: pname,
                                bass_db: spec.bass,
                                treble_db: spec.treble,
                                bands_5: [...spec.bands] as [number, number, number, number, number],
                                surround_enabled: spec.cross !== 0,
                                surround_crossfeed: spec.cross,
                                super_stereo: spec.cross === 0 ? "off" : spec.cross < 0 ? "wide" : "front",
                              })
                            }
                            className="min-h-[32px] px-2.5 rounded-lg text-[11px] font-semibold border cursor-pointer"
                            style={{
                              backgroundColor: eqApo.profile.headphone_preset === pname ? "var(--accent)" : "var(--bg-elevated)",
                              color: eqApo.profile.headphone_preset === pname ? "var(--accent-fg)" : "var(--text-primary)",
                              borderColor: "var(--border-hairline)",
                            }}
                          >
                            {pname}
                          </button>
                        ))}
                        {(eqApo.profile.custom_headphone_presets ?? []).map((cp) => (
                          <div key={cp.name} className="inline-flex items-center">
                            <button
                              type="button"
                              onClick={() =>
                                void saveEqApo({
                                  ...eqApo.profile,
                                  enabled: true,
                                  headphone_eq_enabled: true,
                                  headphone_preset: cp.name,
                                  bass_db: cp.bass_db,
                                  treble_db: cp.treble_db,
                                  bands_5: cp.bands_5,
                                  surround_enabled: cp.surround_enabled,
                                  surround_crossfeed: cp.surround_crossfeed,
                                })
                              }
                              className="min-h-[32px] px-2.5 rounded-l-lg text-[11px] font-semibold border cursor-pointer"
                              style={{
                                backgroundColor: eqApo.profile.headphone_preset === cp.name ? "var(--accent)" : "var(--bg-elevated)",
                                color: eqApo.profile.headphone_preset === cp.name ? "var(--accent-fg)" : "var(--text-primary)",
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
                                  custom_headphone_presets: (eqApo.profile.custom_headphone_presets ?? []).filter(
                                    (x) => x.name !== cp.name,
                                  ),
                                })
                              }
                              className="min-h-[32px] px-1.5 rounded-r-lg border border-l-0 cursor-pointer"
                              style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-hairline)", color: "var(--danger)" }}
                            >
                              <Trash2 size={11} />
                            </button>
                          </div>
                        ))}
                      </div>

                      <div className="grid grid-cols-2 gap-2.5">
                        <div>
                          <div className="flex justify-between text-[11px] mb-1">
                            <span style={{ color: "var(--text-secondary)" }}>Bass Shelf (105Hz)</span>
                            <span className="font-mono font-bold">{eqApo.profile.bass_db > 0 ? `+${eqApo.profile.bass_db}` : eqApo.profile.bass_db} dB</span>
                          </div>
                          <input
                            type="range"
                            min={-12}
                            max={12}
                            step={0.5}
                            value={eqApo.profile.bass_db}
                            onChange={(e) => setEqApo({ ...eqApo, profile: { ...eqApo.profile, bass_db: Number(e.target.value) } })}
                            onMouseUp={() => void saveEqApo({ ...eqApo.profile, enabled: true, headphone_eq_enabled: true })}
                            onTouchEnd={() => void saveEqApo({ ...eqApo.profile, enabled: true, headphone_eq_enabled: true })}
                            className="w-full rgb-slider"
                          />
                        </div>
                        <div>
                          <div className="flex justify-between text-[11px] mb-1">
                            <span style={{ color: "var(--text-secondary)" }}>Treble Shelf (7.5kHz)</span>
                            <span className="font-mono font-bold">{eqApo.profile.treble_db > 0 ? `+${eqApo.profile.treble_db}` : eqApo.profile.treble_db} dB</span>
                          </div>
                          <input
                            type="range"
                            min={-12}
                            max={12}
                            step={0.5}
                            value={eqApo.profile.treble_db}
                            onChange={(e) => setEqApo({ ...eqApo, profile: { ...eqApo.profile, treble_db: Number(e.target.value) } })}
                            onMouseUp={() => void saveEqApo({ ...eqApo.profile, enabled: true, headphone_eq_enabled: true })}
                            onTouchEnd={() => void saveEqApo({ ...eqApo.profile, enabled: true, headphone_eq_enabled: true })}
                            className="w-full rgb-slider"
                          />
                        </div>
                      </div>

                      <div className="grid grid-cols-5 gap-1.5">
                        {["64Hz", "250Hz", "1kHz", "4kHz", "16kHz"].map((lbl, idx) => (
                          <div key={lbl} className="text-center space-y-1">
                            <div className="text-[10px] font-mono" style={{ color: "var(--text-muted)" }}>{lbl}</div>
                            <input
                              type="range"
                              min={-12}
                              max={12}
                              step={0.5}
                              value={eqApo.profile.bands_5[idx] ?? 0}
                              onChange={(e) => {
                                const next = [...eqApo.profile.bands_5] as [number, number, number, number, number];
                                next[idx] = Number(e.target.value);
                                setEqApo({ ...eqApo, profile: { ...eqApo.profile, bands_5: next } });
                              }}
                              onMouseUp={() => void saveEqApo({ ...eqApo.profile, enabled: true, headphone_eq_enabled: true })}
                              onTouchEnd={() => void saveEqApo({ ...eqApo.profile, enabled: true, headphone_eq_enabled: true })}
                              className="w-full rgb-slider"
                            />
                            <div className="text-[10px] font-mono font-bold">
                              {(eqApo.profile.bands_5[idx] ?? 0) > 0 ? `+${eqApo.profile.bands_5[idx]}` : eqApo.profile.bands_5[idx]}
                            </div>
                          </div>
                        ))}
                      </div>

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
                          {(
                            [
                              { id: "off", cross: 0 },
                              { id: "front", cross: 0.14 },
                              { id: "wide", cross: -0.28 },
                              { id: "traditional", cross: 0.08 },
                            ] as const
                          ).map((m) => (
                            <button
                              key={m.id}
                              type="button"
                              onClick={() =>
                                void saveEqApo({
                                  ...eqApo.profile,
                                  enabled: true,
                                  surround_enabled: m.id !== "off",
                                  super_stereo: m.id,
                                  surround_crossfeed: m.cross,
                                })
                              }
                              className="min-h-[32px] px-2.5 rounded-lg text-[11px] font-semibold border capitalize cursor-pointer"
                              style={{
                                backgroundColor: eqApo.profile.super_stereo === m.id ? "var(--accent)" : "var(--bg-elevated)",
                                color: eqApo.profile.super_stereo === m.id ? "var(--accent-fg)" : "var(--text-primary)",
                                borderColor: "var(--border-hairline)",
                              }}
                            >
                              {m.id}
                            </button>
                          ))}
                        </div>
                        <div>
                          <div className="flex justify-between text-[11px] mb-1">
                            <span style={{ color: "var(--text-secondary)" }}>
                              {lang === "tr" ? "Stereo Genişlik / Crossfeed" : "Stereo Width / Crossfeed"}
                            </span>
                            <span className="font-mono font-bold">
                              {Math.round((eqApo.profile.surround_crossfeed ?? -0.28) * 100)}%
                            </span>
                          </div>
                          <input
                            type="range"
                            min={-0.35}
                            max={0.25}
                            step={0.01}
                            value={eqApo.profile.surround_crossfeed ?? -0.28}
                            onChange={(e) =>
                              setEqApo({
                                ...eqApo,
                                profile: { ...eqApo.profile, surround_crossfeed: Number(e.target.value) },
                              })
                            }
                            onMouseUp={() =>
                              void saveEqApo({ ...eqApo.profile, enabled: true, surround_enabled: true })
                            }
                            onTouchEnd={() =>
                              void saveEqApo({ ...eqApo.profile, enabled: true, surround_enabled: true })
                            }
                            className="w-full rgb-slider"
                          />
                        </div>
                      </div>
                    </div>
                  )}
                </div>
              )}

              {/* 2. Blue VO!CE & Mic Test (APO capture LSC/HSC) — Collapsible */}
              {eqApo && (
                <div
                  className="rounded-xl border overflow-hidden"
                  style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
                >
                  <button
                    type="button"
                    onClick={() => setOpenAudioCard(openAudioCard === "blue_voice" ? null : "blue_voice")}
                    className="w-full px-3.5 py-2.5 flex items-center justify-between gap-2 text-xs font-bold cursor-pointer"
                  >
                    <span>Blue VO!CE &amp; Mic Test (LSC / HSC)</span>
                    {openAudioCard === "blue_voice" ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                  </button>
                  {openAudioCard === "blue_voice" && (
                    <div className="px-3.5 pb-3.5 space-y-3 border-t pt-3" style={{ borderColor: "var(--border-hairline)" }}>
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

                  {/* Blue VO!CE (LSC / PK / HSC) */}
                  <div className="space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <span className="text-xs font-semibold">Blue VO!CE (LSC / PK / HSC)</span>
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
                          { key: "voice_low_db", hzKey: "voice_low_hz", defHz: 200, minHz: 80, maxHz: 400, label: "LSC" },
                          { key: "voice_mid_db", hzKey: "voice_mid_hz", defHz: 500, minHz: 250, maxHz: 1500, label: "PK" },
                          { key: "voice_high_db", hzKey: "voice_high_hz", defHz: 3000, minHz: 2000, maxHz: 8000, label: "HSC" },
                        ] as const
                      ).map((b) => (
                        <div key={b.key} className="text-center space-y-1">
                          <div className="text-[10px] font-mono" style={{ color: "var(--text-muted)" }}>
                            {b.label} {Math.round(eqApo.profile[b.hzKey] ?? b.defHz)}Hz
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
                            onMouseUp={() => void saveEqApo({ ...eqApo.profile, enabled: true, voice_eq_enabled: true })}
                            onTouchEnd={() => void saveEqApo({ ...eqApo.profile, enabled: true, voice_eq_enabled: true })}
                            className="w-full rgb-slider"
                          />
                          <div className="text-[11px] font-mono font-bold">
                            {eqApo.profile[b.key] > 0 ? `+${eqApo.profile[b.key]}` : eqApo.profile[b.key]} dB
                          </div>
                          <input
                            type="range"
                            min={b.minHz}
                            max={b.maxHz}
                            step={10}
                            value={eqApo.profile[b.hzKey] ?? b.defHz}
                            onChange={(e) =>
                              setEqApo({
                                ...eqApo,
                                profile: { ...eqApo.profile, [b.hzKey]: Number(e.target.value) },
                              })
                            }
                            onMouseUp={() => void saveEqApo({ ...eqApo.profile, enabled: true, voice_eq_enabled: true })}
                            onTouchEnd={() => void saveEqApo({ ...eqApo.profile, enabled: true, voice_eq_enabled: true })}
                            className="w-full rgb-slider"
                          />
                        </div>
                      ))}
                    </div>
                  </div>
                    </div>
                  )}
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
              {device.info.kind === "Memory" && (
                <div className="pt-2 border-t flex items-center justify-between gap-2" style={{ borderColor: "var(--border-hairline)" }}>
                  <span>
                    {lang === "tr" ? "RAM SMBus Yazma (Safe Mode Kapalı)" : "RAM SMBus Writes (Safe Mode Off)"}
                  </span>
                  <button
                    type="button"
                    className="pill-toggle shrink-0"
                    data-on={!device.info.note?.includes("safe_mode=true") ? "true" : "false"}
                    onClick={() => {
                      const nextSafe = !device.info.note?.includes("safe_mode=true");
                      void setSmbusSafeMode({
                        corsair_safe_mode: nextSafe,
                        amd_safe_mode: nextSafe,
                      }).then(onRefresh);
                    }}
                  />
                </div>
              )}
            </div>
          )}
        </aside>
      </div>
    </div>
  );
};
