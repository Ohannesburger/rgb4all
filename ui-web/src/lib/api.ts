export interface RgbColor {
  r: number;
  g: number;
  b: number;
}

export type Effect =
  | { type: "Off" }
  | { type: "Static"; color: RgbColor }
  | { type: "Breathing"; color: RgbColor; speed: number }
  | { type: "Rainbow"; speed: number }
  | { type: "Wave"; colors: RgbColor[]; speed: number }
  | {
      type: "TempReactive";
      source: string;
      low_c: number;
      high_c: number;
      cold_color: RgbColor;
      hot_color: RgbColor;
    }
  | { type: "ScreenAmbience"; speed: number }
  | { type: "ColorPulse"; color: RgbColor; secondary: RgbColor; speed: number }
  | { type: "SpectrumCycle"; speed: number }
  | { type: "Cyberpunk"; speed: number }
  | { type: "Aurora"; speed: number }
  | { type: "Sunset"; speed: number }
  | { type: "Candle"; color: RgbColor; speed: number }
  | { type: "Strobe"; color: RgbColor; speed: number };

export type DeviceKind =
  | "Keyboard"
  | "Mouse"
  | "Headset"
  | "Gamepad"
  | "Cooler"
  | "Motherboard"
  | "Gpu"
  | "Memory"
  | "Other";

export interface ZoneInfo {
  id: string;
  name: string;
  led_count: number;
}

export interface DeviceInfo {
  id: string;
  name: string;
  brand: string;
  kind: DeviceKind;
  zones: ZoneInfo[];
  connected: boolean;
  note?: string | null;
}

export interface DeviceState {
  enabled: boolean;
  brightness: number;
  effect: Effect;
}

export interface DeviceSnapshot {
  info: DeviceInfo;
  state: DeviceState;
  current_color: RgbColor;
  offloaded?: boolean;
}

export interface Profile {
  name: string;
  brightness: number;
  effect: Effect;
  overrides: Record<string, DeviceState>;
}

export interface LhmSnapshot {
  cpu_temp_c?: number | null;
  gpu_temp_c?: number | null;
  cpu_power_w?: number | null;
  gpu_power_w?: number | null;
  cpu_load_pct?: number | null;
  gpu_load_pct?: number | null;
  ram_used_pct?: number | null;
  cpu_clock_mhz?: number | null;
  cpu_core_voltage_v?: number | null;
}

export type TrayIconStyle = "mono_white" | "mono_cyan" | "color_mascot";

export interface ProgrammableButtonInfo {
  cid: number;
  flags: number;
  diverted: boolean;
  remapped_to_cid?: number | null;
}

export interface MouseTuningInfo {
  dpi?: number | null;
  dpi_min: number;
  dpi_max: number;
  dpi_step: number;
  polling_hz?: number | null;
  supported_polling_hz: number[];
  smartshift_supported: boolean;
  smartshift_mode?: number | null;
  smartshift_threshold?: number | null;
  hires_scroll_supported: boolean;
  hires_scroll_enabled: boolean;
  scroll_inverted: boolean;
  host_count: number;
  current_host?: number | null;
  programmable_buttons: ProgrammableButtonInfo[];
  sidetone_supported: boolean;
  sidetone_level?: number | null;
}

export type ButtonAction =
  | { type: "default" }
  | { type: "hardware_remap"; target_cid: number }
  | { type: "preset"; id: string }
  | { type: "shortcut"; ctrl: boolean; alt: boolean; shift: boolean; win: boolean; vk: number }
  | { type: "g_shift_hold" }
  | { type: "macro"; name: string; steps: Array<{ vk: number; down: boolean; delay_ms: number }> };

export interface StatusResponse {
  app: string;
  version: string;
  master_power: boolean;
  active_profile?: string | null;
  lhm?: LhmSnapshot;
  profiles: Profile[];
  devices: DeviceSnapshot[];
  conflicts: string[];
  process_auto_switch_enabled: boolean;
  global_hotkeys_enabled: boolean;
  lock_screen_blackout_enabled: boolean;
  fullscreen_polling_boost: boolean;
  tray_icon_style?: TrayIconStyle;
}

export type BatteryChargeState =
  | "Discharging"
  | "Charging"
  | "Full"
  | "Sleeping"
  | "Wired"
  | "Offline";

export interface BatteryDeviceCard {
  id: string;
  name: string;
  brand: string;
  kind: DeviceKind;
  connection: string;
  percent?: number | null;
  voltage_mv?: number | null;
  state: BatteryChargeState;
  last_seen_epoch_sec: number;
  history: [number, number][];
  drain_pct_per_hr?: number | null;
  est_hours_left?: number | null;
  low_battery_alert: boolean;
}

export interface BatteryDashboardSnapshot {
  config: {
    installed: boolean;
    enabled: boolean;
    poll_interval_sec: number;
    low_battery_threshold: number;
    notify_low_battery: boolean;
    show_in_tray_tooltip: boolean;
    hide_wired_devices: boolean;
    smart_sleep_detection: boolean;
  };
  devices: BatteryDeviceCard[];
  lowest_percent?: number | null;
  charging_count: number;
  last_poll_epoch_sec?: number | null;
}

export type FanCurveConfig =
  | {
      kind: "Graph";
      name: string;
      hidden?: boolean;
      temp_source_id: string;
      points: [number, number][];
      hysteresis?: {
        up_c: number;
        down_c: number;
        response_up_sec: number;
        response_down_sec: number;
        ignore_at_limits?: boolean;
      };
    }
  | {
      kind: "Mix";
      name: string;
      hidden?: boolean;
      function: string;
      curve_names: string[];
    };

export interface ControlCardSnap {
  id: string;
  nickname: string;
  backend: string;
  enabled: boolean;
  hidden: boolean;
  selected_curve?: string | null;
  manual_control: boolean;
  manual_pct: number;
  target_pct: number;
  measured_pct?: number | null;
  rpm?: number | null;
  overridden_external: boolean;
  failsafe_active: boolean;
}

export interface TempSensorSnap {
  id: string;
  name: string;
  temp_c?: number | null;
}

export interface FanControlCardConfig {
  id: string;
  nickname: string;
  enabled: boolean;
  hidden: boolean;
  selected_curve?: string | null;
  manual_control: boolean;
  manual_pct: number;
}

export interface FanDashboardSnapshot {
  config: {
    installed: boolean;
    enabled: boolean;
    active_control: boolean;
    show_hidden: boolean;
    control_unit: "Percent" | "Rpm";
    active_preset?: string | null;
    curves: FanCurveConfig[];
    controls: FanControlCardConfig[];
  };
  temp_sensors: TempSensorSnap[];
  control_cards: ControlCardSnap[];
  suspended: boolean;
}

export interface HaEntityCard {
  entity_id: string;
  friendly_name: string;
  domain: string;
  state: string;
  supports_rgb: boolean;
  rgb_color?: [number, number, number] | null;
  brightness?: number | null;
  synced: boolean;
}

export interface HaDashboardSnapshot {
  config: {
    installed: boolean;
    enabled: boolean;
    ha_url: string;
    favorite_entity_ids: string[];
    synced_entity_ids: string[];
    mqtt_host: string;
    mqtt_port: number;
    poll_interval_sec: number;
    expose_rgb: boolean;
    expose_fan: boolean;
    expose_temps: boolean;
    expose_battery: boolean;
  };
  has_token: boolean;
  has_mqtt_pass: boolean;
  ha_connected: boolean;
  mqtt_connected: boolean;
  last_error?: string | null;
  entities: HaEntityCard[];
}

export interface BootstrapInfo {
  version: string;
  launch_mode: string;
  daemon_url: string;
  autostart: boolean;
  tray_icon_style: TrayIconStyle;
}

export interface UpdateCheckResponse {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  is_prerelease?: boolean;
  is_beta_ahead_of_stable?: boolean;
  release_url?: string | null;
}

interface TauriInternals {
  invoke: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
}

function getTauri(): TauriInternals | null {
  const w = window as unknown as { __TAURI_INTERNALS__?: TauriInternals };
  return w.__TAURI_INTERNALS__ ?? null;
}

export async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const t = getTauri();
  if (!t) {
    throw new Error(`Tauri runtime unavailable for command: ${cmd}`);
  }
  return t.invoke<T>(cmd, args);
}

export async function daemonRequest<T>(
  method: "GET" | "POST" | "DELETE",
  path: string,
  body?: unknown,
): Promise<T> {
  const t = getTauri();
  if (t) {
    return t.invoke<T>("daemon_request", {
      method,
      path,
      body: body ?? null,
    });
  }
  const resp = await fetch(`http://127.0.0.1:7878${path}`, {
    method,
    headers: { "Content-Type": "application/json" },
    body: body !== undefined ? JSON.stringify(body) : undefined,
  });
  if (!resp.ok) {
    throw new Error(`HTTP ${resp.status}`);
  }
  return (await resp.json()) as T;
}

export async function getBootstrap(): Promise<BootstrapInfo> {
  const t = getTauri();
  if (t) {
    return t.invoke<BootstrapInfo>("get_ui_bootstrap");
  }
  return {
    version: "0.8.4-beta.2",
    launch_mode: "normal",
    daemon_url: "http://127.0.0.1:7878",
    autostart: false,
    tray_icon_style: "mono_white",
  };
}

export async function setAutostart(enabled: boolean): Promise<boolean> {
  const t = getTauri();
  if (t) {
    return t.invoke<boolean>("set_autostart", { enabled });
  }
  return enabled;
}

export async function setTrayIconStyle(style: TrayIconStyle): Promise<TrayIconStyle> {
  const t = getTauri();
  if (t) {
    return t.invoke<TrayIconStyle>("set_tray_icon_style", { style });
  }
  return style;
}

export async function saveDownloadFile(filename: string, content: string): Promise<string> {
  const t = getTauri();
  if (t) {
    return t.invoke<string>("save_download_file", { filename, content });
  }
  const blob = new Blob([content], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
  return filename;
}

export async function openExternalUrl(url: string): Promise<void> {
  const t = getTauri();
  if (t) {
    await t.invoke("open_external_url", { url });
  } else {
    window.open(url, "_blank", "noopener,noreferrer");
  }
}

export function rgbToCss(c: RgbColor): string {
  return `rgb(${c.r}, ${c.g}, ${c.b})`;
}

export function rgbToHex(c: RgbColor): string {
  const h = (n: number) => Math.max(0, Math.min(255, n)).toString(16).padStart(2, "0");
  return `#${h(c.r)}${h(c.g)}${h(c.b)}`;
}

export function hexToRgb(hex: string): RgbColor {
  const clean = hex.replace("#", "");
  if (clean.length !== 6) return { r: 0, g: 180, b: 255 };
  return {
    r: parseInt(clean.slice(0, 2), 16) || 0,
    g: parseInt(clean.slice(2, 4), 16) || 0,
    b: parseInt(clean.slice(4, 6), 16) || 0,
  };
}
