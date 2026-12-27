import React, { useEffect, useState } from "react";
import { ArrowLeft, Cpu, Gauge, Lightbulb, MousePointerClick, RefreshCw, Volume2 } from "lucide-react";
import {
  ButtonAction,
  DeviceSnapshot,
  MouseTuningInfo,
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

  async function patchTuning(patch: Record<string, unknown>) {
    const updated = await daemonRequest<MouseTuningInfo>(
      "POST",
      `/api/devices/${encodeURIComponent(device.info.id)}/mouse-tuning`,
      patch,
    );
    setTuning(updated);
  }

  async function setButtonPreset(cid: number, action: ButtonAction) {
    const updated = await daemonRequest<Record<string, ButtonAction>>(
      "POST",
      `/api/devices/${encodeURIComponent(device.info.id)}/button-actions`,
      { cid, layer: 0, action },
    );
    setActions(updated);
  }

  const navItems: Array<{ id: SubTab; label: string; icon: React.ReactNode; show: boolean }> = [
    { id: "lighting", label: t.tabLighting, icon: <Lightbulb size={15} />, show: hasRgb },
    {
      id: "buttons",
      label: t.tabButtons,
      icon: <MousePointerClick size={15} />,
      show:
        device.info.kind === "Mouse" ||
        device.info.kind === "Keyboard" ||
        (tuning?.programmable_buttons.length ?? 0) > 0,
    },
    {
      id: "pointer",
      label: t.tabPointer,
      icon: <Gauge size={15} />,
      show: device.info.kind === "Mouse" && tuning?.dpi_max !== undefined,
    },
    {
      id: "audio",
      label: t.tabAudio,
      icon: <Volume2 size={15} />,
      show: Boolean(tuning?.sidetone_supported),
    },
    { id: "device", label: t.tabDevice, icon: <Cpu size={15} />, show: true },
  ];

  const selectedAction = selectedCid !== null ? actions[String(selectedCid)] : undefined;

  return (
    <div className="h-[calc(100vh-3.5rem)] flex flex-col">
      {/* Device detail subheader */}
      <div
        className="px-5 py-3 border-b flex items-center justify-between"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
      >
        <div className="flex items-center gap-3">
          <button
            onClick={onBack}
            className="px-2.5 py-1 rounded-lg text-xs font-medium flex items-center gap-1 cursor-pointer hover:bg-[var(--bg-elevated)]"
            style={{ color: "var(--text-secondary)" }}
          >
            <ArrowLeft size={14} />
            <span>{t.backToDevices}</span>
          </button>
          <span className="text-sm font-semibold">{device.info.name}</span>
        </div>

        <span
          className="px-2.5 py-0.5 rounded-full text-[11px] font-medium border"
          style={{
            borderColor: "var(--border-hairline)",
            color: device.info.connected ? "var(--success)" : "var(--text-muted)",
          }}
        >
          ● {device.info.connected ? t.connected : t.disconnected}
        </span>
      </div>

      {/* 3-Column Detail Workspace */}
      <div className="flex-1 grid grid-cols-1 lg:grid-cols-[200px_1fr_320px] min-h-0">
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
                  onClick={() => setSubTab(item.id)}
                  className="w-full px-3 py-2 rounded-lg text-xs font-medium flex items-center gap-2.5 cursor-pointer transition-colors"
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
              onClick={() => void loadTuning()}
              className="mt-2 px-3 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 border cursor-pointer hover:bg-[var(--bg-hover)]"
              style={{
                backgroundColor: "var(--bg-surface)",
                borderColor: "var(--border-hairline)",
                color: "var(--text-secondary)",
              }}
            >
              <RefreshCw size={12} />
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
              <h3 className="text-sm font-semibold">{t.tabLighting}</h3>
              <div className="flex items-center justify-between text-xs">
                <span>{t.deviceEnabled}</span>
                <button
                  type="button"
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
                  className="w-full h-9 rounded-lg cursor-pointer bg-transparent border-0"
                />
              </div>

              <div>
                <div className="flex justify-between text-xs mb-2">
                  <span style={{ color: "var(--text-secondary)" }}>{t.brightness}</span>
                  <span>{brightness}%</span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={100}
                  value={brightness}
                  onChange={(e) => setBrightness(Number(e.target.value))}
                  onMouseUp={() => void saveLighting(device.state.enabled, brightness, colorHex)}
                  className="w-full rgb-slider"
                />
              </div>
            </div>
          )}

          {subTab === "buttons" && (
            <div className="space-y-4">
              <h3 className="text-sm font-semibold">{t.buttonInspector}</h3>
              <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
                {t.selectButtonHint}
              </p>

              <div className="space-y-1.5">
                {(tuning?.programmable_buttons ?? []).map((b) => {
                  const sel = selectedCid === b.cid;
                  return (
                    <button
                      key={b.cid}
                      onClick={() => setSelectedCid(b.cid)}
                      className="w-full px-3 py-2 rounded-lg text-xs flex items-center justify-between border cursor-pointer"
                      style={{
                        backgroundColor: sel ? "var(--accent-soft)" : "var(--bg-elevated)",
                        borderColor: sel ? "var(--accent)" : "var(--border-hairline)",
                      }}
                    >
                      <span>CID 0x{b.cid.toString(16).toUpperCase()}</span>
                      <span style={{ color: "var(--text-secondary)" }}>
                        {actions[String(b.cid)]?.type ?? "default"}
                      </span>
                    </button>
                  );
                })}
              </div>

              {selectedCid !== null && (
                <div className="pt-2 border-t space-y-2" style={{ borderColor: "var(--border-hairline)" }}>
                  <div className="text-xs font-medium">
                    CID 0x{selectedCid.toString(16).toUpperCase()} ({selectedAction?.type ?? "default"})
                  </div>
                  <div className="grid grid-cols-2 gap-1.5">
                    {[
                      { label: "Default", action: { type: "default" } as ButtonAction },
                      { label: "Play/Pause", action: { type: "preset", id: "media_play_pause" } as ButtonAction },
                      { label: "Vol Up", action: { type: "preset", id: "volume_up" } as ButtonAction },
                      { label: "Vol Down", action: { type: "preset", id: "volume_down" } as ButtonAction },
                      { label: "Copy", action: { type: "preset", id: "copy" } as ButtonAction },
                      { label: "Paste", action: { type: "preset", id: "paste" } as ButtonAction },
                    ].map((opt) => (
                      <button
                        key={opt.label}
                        onClick={() => void setButtonPreset(selectedCid, opt.action)}
                        className="px-2.5 py-1.5 rounded-lg text-xs border cursor-pointer hover:border-[var(--accent)]"
                        style={{
                          backgroundColor: "var(--bg-elevated)",
                          borderColor: "var(--border-hairline)",
                        }}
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
              <h3 className="text-sm font-semibold">{t.tabPointer}</h3>
              {tuning.dpi !== undefined && tuning.dpi !== null && (
                <div>
                  <div className="flex justify-between text-xs mb-2">
                    <span style={{ color: "var(--text-secondary)" }}>{t.dpiLabel}</span>
                    <span className="font-semibold">{tuning.dpi} DPI</span>
                  </div>
                  <input
                    type="range"
                    min={tuning.dpi_min || 200}
                    max={tuning.dpi_max || 16000}
                    step={tuning.dpi_step || 50}
                    value={tuning.dpi}
                    onChange={(e) => setTuning({ ...tuning, dpi: Number(e.target.value) })}
                    onMouseUp={() => void patchTuning({ dpi: tuning.dpi })}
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
                        onClick={() => void patchTuning({ polling_hz: hz })}
                        className="px-2.5 py-1 rounded-lg text-xs border cursor-pointer"
                        style={{
                          backgroundColor:
                            tuning.polling_hz === hz ? "var(--accent)" : "var(--bg-elevated)",
                          color: tuning.polling_hz === hz ? "#ffffff" : "var(--text-primary)",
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
                        onClick={() => void patchTuning({ smartshift_mode: m.mode })}
                        className="flex-1 py-1.5 rounded-lg text-xs border cursor-pointer"
                        style={{
                          backgroundColor:
                            tuning.smartshift_mode === m.mode ? "var(--accent)" : "var(--bg-elevated)",
                          color: tuning.smartshift_mode === m.mode ? "#ffffff" : "var(--text-primary)",
                          borderColor: "var(--border-hairline)",
                        }}
                      >
                        {m.label}
                      </button>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}

          {subTab === "audio" && tuning && (
            <div className="space-y-4">
              <h3 className="text-sm font-semibold">{t.tabAudio}</h3>
              <div>
                <div className="flex justify-between text-xs mb-2">
                  <span style={{ color: "var(--text-secondary)" }}>{t.sidetone}</span>
                  <span>{tuning.sidetone_level ?? 0}%</span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={100}
                  value={tuning.sidetone_level ?? 0}
                  onChange={(e) =>
                    setTuning({ ...tuning, sidetone_level: Number(e.target.value) })
                  }
                  onMouseUp={() => void patchTuning({ sidetone_level: tuning.sidetone_level ?? 0 })}
                  className="w-full rgb-slider"
                />
              </div>
            </div>
          )}

          {subTab === "device" && (
            <div className="space-y-3 text-xs">
              <h3 className="text-sm font-semibold">{t.tabDevice}</h3>
              <div className="flex justify-between">
                <span style={{ color: "var(--text-secondary)" }}>ID</span>
                <span className="font-mono">{device.info.id}</span>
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
                <span>{device.info.zones.length}</span>
              </div>
              {device.info.note && (
                <p className="pt-2 border-t" style={{ color: "var(--text-secondary)", borderColor: "var(--border-hairline)" }}>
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
