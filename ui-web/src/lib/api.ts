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
  | { type: "Strobe"; color: RgbColor; speed: number }
  | { type: "Police"; speed: number };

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

export interface PcTelemetrySnapshot {
  cpu: {
    name?: string | null;
    loadPct?: number | null;
    tempC?: number | null;
    powerW?: number | null;
    clockMhz?: number | null;
    coreVoltageV?: number | null;
  };
  ram: {
    usedGb?: number | null;
    totalGb?: number | null;
    usedPct?: number | null;
  };
  gpu: {
    name?: string | null;
    utilPct?: number | null;
    tempC?: number | null;
    powerW?: number | null;
    clockMhz?: number | null;
    vramUsedGb?: number | null;
    vramTotalGb?: number | null;
    fanPct?: number | null;
    fanRpm?: number | null;
  };
  disk?: {
    usedGb?: number | null;
    totalGb?: number | null;
    usedPct?: number | null;
    tempC?: number | null;
  };
  npu?: {
    name?: string | null;
    loadPct?: number | null;
    tempC?: number | null;
  };
  network?: {
    name?: string | null;
    downloadKbps?: number | null;
    uploadKbps?: number | null;
  };
  liquidTempC?: number | null;
  pcPowerW?: number | null;
  uptimeSec?: number | null;
  pawnioActive?: boolean;
  lhmActive?: boolean;
}

export interface HistoryEntry {
  ts: string;
  message_en: string;
  message_tr: string;
  kind: string;
}

export interface ProcessRule {
  process: string;
  profile: string;
}

export interface HotkeyBinding {
  mods: string;
  key: string;
  action: string;
}

export type UiMode = "windows" | "web" | "modern";
export type TrayIconStyle = "mono_white" | "mono_cyan" | "color_mascot";

export type AccentPalette =
  | "guards-red"
  | "racing-yellow"
  | "irish-green"
  | "miami-blue"
  | "lava-orange"
  | "chalk"
  | "carrara-white"
  | "carmine-red";

export const PORSCHE_ACCENTS: Array<{ id: AccentPalette; label: string; swatch: string }> = [
  { id: "guards-red", label: "Guards Red", swatch: "#D5001C" },
  { id: "racing-yellow", label: "Racing Yellow", swatch: "#F5C400" },
  { id: "irish-green", label: "Irish Green", swatch: "#006B3F" },
  { id: "miami-blue", label: "Miami Blue", swatch: "#00A9CE" },
  { id: "lava-orange", label: "Lava Orange", swatch: "#E85D04" },
  { id: "chalk", label: "Chalk", swatch: "#C8C6BE" },
  { id: "carrara-white", label: "Carrara White", swatch: "#F4F4F5" },
  { id: "carmine-red", label: "Carmine Red", swatch: "#A51C30" },
];

export interface PluginsSummary {
  battery_installed: boolean;
  battery_enabled: boolean;
  fan_installed: boolean;
  fan_enabled: boolean;
  fan_active_control: boolean;
  ha_installed: boolean;
  ha_enabled: boolean;
}

export interface RgbDeviceGroup {
  name: string;
  device_ids: string[];
  ha_entity_ids: string[];
}

export interface ExternalImportResp {
  imported_profiles: number;
  imported_macros: number;
  warnings: string[];
}

export interface SetupStatus {
  target_dir: string;
  installed: boolean;
  startup_task_enabled: boolean;
  uninstall_registered: boolean;
  is_elevated: boolean;
  run_as_admin_compat: boolean;
  pawnio_found?: boolean;
  nvapi_found?: boolean;
  lhm_found?: boolean;
}

export interface InstallPlan {
  target_dir: string;
  enable_startup: boolean;
  create_start_menu: boolean;
  create_desktop_shortcut: boolean;
  stop_conflicts: boolean;
}

export interface UninstallPlan {
  target_dir: string;
  keep_config: boolean;
}

export interface InstallReport {
  ok: boolean;
  summary: string;
  logs: string[];
}

export interface AutomationPatch {
  process_auto_switch_enabled?: boolean;
  global_hotkeys_enabled?: boolean;
  lock_screen_blackout_enabled?: boolean;
  fullscreen_polling_boost?: boolean;
  desktop_polling_hz?: number;
  fullscreen_polling_hz?: number;
  openrgb_sdk_enabled?: boolean;
  hardware_offload?: boolean;
  language?: string;
  preferred_ui?: UiMode;
  tray_icon_style?: TrayIconStyle;
  process_rules?: ProcessRule[];
  hotkeys?: HotkeyBinding[];
}

export interface ProgrammableButtonInfo {
  cid: number;
  flags: number;
  diverted: boolean;
  remapped_to_cid?: number | null;
  rawxy_supported?: boolean;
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
  eq_supported?: boolean;
  eq_bands?: number[];
  thumbwheel_supported?: boolean;
  thumbwheel_diverted?: boolean;
  thumbwheel_inverted?: boolean;
}

export interface MouseTuningPatch {
  dpi?: number;
  polling_hz?: number;
  smartshift_mode?: number;
  smartshift_threshold?: number;
  hires_scroll?: boolean;
  scroll_inverted?: boolean;
  switch_host?: number;
  button_remap?: [number, number | null];
  sidetone_level?: number;
  eq_bands?: number[];
  divert_cid?: [number, boolean];
  divert_cid_rawxy?: [number, boolean, boolean];
  thumbwheel_divert?: boolean;
  thumbwheel_inverted?: boolean;
}

export interface AudioFormatSpec {
  channels: number;
  bits_per_sample: number;
  sample_rate_hz: number;
  label: string;
}

export interface AudioEndpointInfo {
  id: string;
  name: string;
  is_default: boolean;
  format?: AudioFormatSpec | null;
  available_formats: AudioFormatSpec[];
}

export interface SystemAudioState {
  system_volume?: number | null;
  system_muted?: boolean | null;
  mic_level?: number | null;
  mic_muted?: boolean | null;
  backend: string;
  output_endpoints?: AudioEndpointInfo[];
  input_endpoints?: AudioEndpointInfo[];
}

export interface SystemAudioPatch {
  system_volume?: number;
  system_muted?: boolean;
  mic_level?: number;
  mic_muted?: boolean;
  default_output_id?: string;
  default_input_id?: string;
  output_format?: AudioFormatSpec;
  input_format?: AudioFormatSpec;
}

export interface CustomVoicePreset {
  name: string;
  preamp_db: number;
  hpf_hz: number;
  lpf_hz: number;
  low_db: number;
  mid_db: number;
  high_db: number;
}

export interface CustomHeadphonePreset {
  name: string;
  bass_db: number;
  treble_db: number;
  bands_5: [number, number, number, number, number];
  surround_enabled: boolean;
  surround_crossfeed: number;
}

export interface EqualizerApoProfile {
  enabled: boolean;
  voice_eq_enabled: boolean;
  voice_preamp_db: number;
  voice_low_db: number;
  voice_mid_db: number;
  voice_high_db: number;
  voice_low_hz?: number;
  voice_mid_hz?: number;
  voice_high_hz?: number;
  voice_hpf_hz: number;
  voice_lpf_hz: number;
  voice_preset: string;
  headphone_eq_enabled: boolean;
  headphone_preset?: string;
  bass_db: number;
  treble_db: number;
  bands_5: [number, number, number, number, number];
  surround_enabled: boolean;
  surround_mode: string;
  super_stereo: string;
  surround_crossfeed?: number | null;
  custom_voice_presets?: CustomVoicePreset[];
  custom_headphone_presets?: CustomHeadphonePreset[];
}

export interface EqualizerApoStatus {
  installed: boolean;
  config_path?: string | null;
  profile: EqualizerApoProfile;
  last_error?: string | null;
}

export type ButtonAction =
  | { type: "default" }
  | { type: "hardware_remap"; target_cid: number }
  | { type: "preset"; id: string }
  | { type: "shortcut"; ctrl: boolean; alt: boolean; shift: boolean; win: boolean; vk: number }
  | { type: "g_shift_hold" }
  | { type: "macro"; name: string; steps: Array<{ vk: number; down: boolean; delay_ms: number }> }
  | {
      type: "gesture";
      click: ButtonAction;
      up: ButtonAction;
      down: ButtonAction;
      left: ButtonAction;
      right: ButtonAction;
      threshold: number;
    };

export type ThumbWheelMode = "native" | "tab_switch" | "zoom" | "volume" | "custom";

export interface ThumbWheelConfig {
  mode: ThumbWheelMode;
  inverted: boolean;
  up_right: ButtonAction;
  down_left: ButtonAction;
  step_threshold: number;
}

export interface StatusResponse {
  app: string;
  version: string;
  master_power: boolean;
  active_profile?: string | null;
  lhm?: LhmSnapshot;
  profiles: Profile[];
  devices: DeviceSnapshot[];
  history: HistoryEntry[];
  conflicts: string[];
  process_auto_switch_enabled: boolean;
  global_hotkeys_enabled: boolean;
  lock_screen_blackout_enabled: boolean;
  fullscreen_polling_boost: boolean;
  desktop_polling_hz: number;
  fullscreen_polling_hz: number;
  openrgb_sdk_enabled: boolean;
  openrgb_sdk_clients: string[];
  hardware_offload: boolean;
  process_rules: ProcessRule[];
  hotkeys: HotkeyBinding[];
  language?: string | null;
  preferred_ui: UiMode;
  tray_icon_style: TrayIconStyle;
  corsair_safe_mode?: boolean;
  amd_safe_mode?: boolean;
  lan_enabled: boolean;
  auth_required: boolean;
  plugins: PluginsSummary;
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

export interface FanHysteresisConfig {
  up_c: number;
  down_c: number;
  response_up_sec: number;
  response_down_sec: number;
  ignore_at_limits?: boolean;
}

export type FanCurveConfig =
  | {
      kind: "Graph";
      name: string;
      hidden?: boolean;
      temp_source_id: string;
      points: [number, number][];
      hysteresis?: FanHysteresisConfig;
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
  test_status?: {
    mode: string;
    target_control_id?: string | null;
    target_pct: number;
    remaining_sec: number;
    include_pumps: boolean;
  } | null;
}

export interface HaProfileRule {
  rgb_profile: string;
  entity_id: string;
  action: "turn_on" | "turn_off" | "activate_scene";
  rgb_color?: [number, number, number] | null;
  brightness?: number | null;
}

export interface HaEntityCard {
  entity_id: string;
  friendly_name: string;
  domain: string;
  state: string;
  supports_rgb: boolean;
  color_modes?: string[];
  has_manual_effect?: boolean;
  supports_brightness?: boolean;
  supports_transition?: boolean;
  effect?: string | null;
  sub_status?: string | null;
  rgb_color?: [number, number, number] | null;
  brightness?: number | null;
  synced: boolean;
}

export interface HaDashboardSnapshot {
  config: {
    installed: boolean;
    enabled: boolean;
    ha_url: string;
    sync_lights_enabled: boolean;
    favorite_entity_ids: string[];
    synced_entity_ids: string[];
    rgb_light_entity_ids: string[];
    switch_fan_entity_ids: string[];
    mqtt_enabled: boolean;
    mqtt_host: string;
    mqtt_port: number;
    mqtt_user: string;
    node_id: string;
    device_name: string;
    publish_interval_sec: number;
    expose_rgb: boolean;
    expose_fan: boolean;
    expose_temps: boolean;
    expose_battery: boolean;
    profile_rules: HaProfileRule[];
  };
  has_token: boolean;
  has_mqtt_pass: boolean;
  ha_connected: boolean;
  mqtt_connected: boolean;
  last_error?: string | null;
  entities: HaEntityCard[];
  last_sync_epoch_sec?: number | null;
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

export function isTauriRuntime(): boolean {
  return getTauri() !== null;
}

export async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const t = getTauri();
  if (!t) {
    throw new Error(`Tauri runtime unavailable for command: ${cmd}`);
  }
  return t.invoke<T>(cmd, args);
}

let cachedDaemonUrl = "http://127.0.0.1:7878";
let cachedToken: string | null = null;

export function getCachedToken(): string | null {
  return cachedToken;
}

export function setFallbackConnection(url: string, token?: string | null) {
  cachedDaemonUrl = url.replace(/\/+$/, "");
  if (token !== undefined) {
    cachedToken = token;
  }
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
  const headers: Record<string, string> = { "Content-Type": "application/json" };
  if (cachedToken) headers.Authorization = `Bearer ${cachedToken}`;
  const resp = await fetch(`${cachedDaemonUrl}${path}`, {
    method,
    headers,
    body: body !== undefined ? JSON.stringify(body) : undefined,
  });
  if (!resp.ok) {
    throw new Error(`HTTP ${resp.status}`);
  }
  const text = await resp.text();
  return (text.trim() ? JSON.parse(text) : { ok: true }) as T;
}

const WS_BACKOFF_MS = [4000, 8000, 15000, 30000];

export function connectDaemonWs(
  daemonUrl: string,
  token: string | null | undefined,
  onEvent: () => void,
): () => void {
  let ws: WebSocket | null = null;
  let closed = false;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;
  let retryAttempt = 0;

  const scheduleReconnect = () => {
    if (closed || retryTimer !== null) return;
    const delay = WS_BACKOFF_MS[Math.min(retryAttempt, WS_BACKOFF_MS.length - 1)];
    retryAttempt += 1;
    retryTimer = setTimeout(() => {
      retryTimer = null;
      connect();
    }, delay);
  };

  const connect = () => {
    if (closed) return;
    try {
      const wsBase = daemonUrl
        .replace(/\/+$/, "")
        .replace(/^https:/i, "wss:")
        .replace(/^http:/i, "ws:");
      const q = token ? `?token=${encodeURIComponent(token)}` : "";
      ws = new WebSocket(`${wsBase}/ws${q}`);
      ws.onopen = () => {
        retryAttempt = 0;
      };
      ws.onmessage = () => onEvent();
      ws.onclose = () => {
        ws = null;
        scheduleReconnect();
      };
      ws.onerror = () => {
        ws?.close();
      };
    } catch {
      ws = null;
      scheduleReconnect();
    }
  };

  connect();
  return () => {
    closed = true;
    if (retryTimer !== null) {
      clearTimeout(retryTimer);
      retryTimer = null;
    }
    ws?.close();
    ws = null;
  };
}

export async function getBootstrap(): Promise<BootstrapInfo> {
  const t = getTauri();
  if (t) {
    const info = await t.invoke<BootstrapInfo>("get_ui_bootstrap");
    setFallbackConnection(info.daemon_url);
    return info;
  }
  return {
    version: "0.8.6-beta.6",
    launch_mode: "normal",
    daemon_url: cachedDaemonUrl,
    autostart: false,
    tray_icon_style: "mono_white",
  };
}

export async function setDaemonConnection(
  daemonUrl: string,
  apiToken?: string | null,
): Promise<BootstrapInfo> {
  setFallbackConnection(daemonUrl, apiToken ?? null);
  const t = getTauri();
  if (t) {
    return t.invoke<BootstrapInfo>("set_daemon_connection", {
      daemonUrl,
      apiToken: apiToken ?? null,
    });
  }
  return getBootstrap();
}

export async function pickFile(
  title: string,
  extensions: string[],
): Promise<{ path: string; content?: string } | null> {
  const t = getTauri();
  if (t) {
    return t.invoke<{ path: string; content?: string } | null>("pick_file", {
      title,
      extensions,
    });
  }
  return null;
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
  await daemonRequest("POST", "/api/automation", { tray_icon_style: style });
  return style;
}

export async function setUiMode(mode: UiMode): Promise<UiMode> {
  const t = getTauri();
  if (t) {
    return t.invoke<UiMode>("set_ui_mode", { mode });
  }
  await daemonRequest("POST", "/api/automation", { preferred_ui: mode });
  return mode;
}

export async function restartUi(mode: UiMode): Promise<void> {
  const t = getTauri();
  if (t) {
    await t.invoke("restart_ui", { mode });
    return;
  }
  await setUiMode(mode);
  window.location.reload();
}

export async function windowMinimize(): Promise<void> {
  const t = getTauri();
  if (t) await t.invoke("window_minimize");
}

export async function windowToggleMaximize(): Promise<boolean> {
  const t = getTauri();
  if (t) return t.invoke<boolean>("window_toggle_maximize");
  return false;
}

export async function windowClose(): Promise<void> {
  const t = getTauri();
  if (t) await t.invoke("window_close");
}

export async function windowStartDragging(): Promise<void> {
  const t = getTauri();
  if (t) await t.invoke("window_start_dragging");
}

export async function getDeviceGroups(): Promise<RgbDeviceGroup[]> {
  const t = getTauri();
  if (t) {
    try {
      return await t.invoke<RgbDeviceGroup[]>("get_device_groups");
    } catch {
      // Fallback below
    }
  }
  try {
    const raw = localStorage.getItem("rgb4all_device_groups");
    return raw ? (JSON.parse(raw) as RgbDeviceGroup[]) : [];
  } catch {
    return [];
  }
}

export async function saveDeviceGroups(groups: RgbDeviceGroup[]): Promise<RgbDeviceGroup[]> {
  localStorage.setItem("rgb4all_device_groups", JSON.stringify(groups));
  const t = getTauri();
  if (t) {
    try {
      return await t.invoke<RgbDeviceGroup[]>("save_device_groups", { groups });
    } catch {
      // Fallback already persisted locally
    }
  }
  return groups;
}

export async function probeSetupStatus(): Promise<SetupStatus | null> {
  const t = getTauri();
  if (!t) return null;
  try {
    return await t.invoke<SetupStatus>("probe_setup_status");
  } catch {
    return null;
  }
}

export async function stopVendorConflicts(): Promise<string> {
  return tauriInvoke<string>("stop_vendor_conflicts");
}

export async function setRunAsAdmin(enabled: boolean): Promise<boolean> {
  return tauriInvoke<boolean>("set_run_as_admin", { enabled });
}

export async function relaunchAsAdmin(launchArg?: string): Promise<void> {
  await tauriInvoke("relaunch_as_admin", { launchArg: launchArg ?? null });
}

export async function runInstall(plan: InstallPlan): Promise<InstallReport> {
  return tauriInvoke<InstallReport>("run_install", { plan });
}

export async function runUninstall(plan: UninstallPlan): Promise<string> {
  return tauriInvoke<string>("run_uninstall", { plan });
}

export async function startLocalDaemon(): Promise<void> {
  await tauriInvoke("start_local_daemon");
}

export const stopLocalDaemon = () =>
  daemonRequest<{ ok: boolean }>("POST", "/api/service/stop", {});

export const getUpdateStatus = () =>
  daemonRequest<{ pct: number; status: string }>("GET", "/api/update/status");

export async function saveDownloadFile(filename: string, content: string): Promise<string> {
  const t = getTauri();
  if (t) {
    return t.invoke<string>("save_download_file", { filename, content });
  }
  const now = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  const stamp = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}_${pad(now.getHours())}-${pad(now.getMinutes())}`;
  const dot = filename.lastIndexOf(".");
  const stamped =
    dot > 0 ? `${filename.slice(0, dot)}_${stamp}${filename.slice(dot)}` : `${filename}_${stamp}`;
  const blob = new Blob([content], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = stamped;
  a.click();
  URL.revokeObjectURL(url);
  return stamped;
}

export async function openExternalUrl(url: string): Promise<void> {
  const t = getTauri();
  if (t) {
    await t.invoke("open_external_url", { url });
  } else {
    window.open(url, "_blank", "noopener,noreferrer");
  }
}

// Convenience REST wrappers
export const importExternalProfiles = (content: string, formatHint?: string) =>
  daemonRequest<ExternalImportResp>("POST", "/api/import/external", {
    content,
    format: formatHint ?? null,
  });

export const exportProfilesJson = () => daemonRequest<Profile[]>("GET", "/api/profiles/export");

export const importProfilesJson = (profiles: Profile[]) =>
  daemonRequest<Profile[]>("POST", "/api/profiles/import", { profiles });

export const exportAllSettingsJson = () =>
  daemonRequest<Record<string, unknown>>("GET", "/api/settings/export");

export const importAllSettingsJson = (payload: Record<string, unknown>) =>
  daemonRequest<Record<string, unknown>>("POST", "/api/settings/import", payload);

export const updateAutomation = (patch: AutomationPatch) =>
  daemonRequest<StatusResponse>("POST", "/api/automation", patch);

export const getSystemAudio = () => daemonRequest<SystemAudioState>("GET", "/api/audio/system");

export const patchSystemAudio = (patch: SystemAudioPatch) =>
  daemonRequest<SystemAudioState>("POST", "/api/audio/system", patch);

export const playAudioTestTone = () =>
  daemonRequest<{ ok: boolean }>("POST", "/api/audio/test");

export const getScrollLines = () =>
  daemonRequest<{ lines: number }>("GET", "/api/mouse/scroll-lines");

export const setScrollLines = (lines: number) =>
  daemonRequest<{ lines: number }>("POST", "/api/mouse/scroll-lines", { lines });

export const getEqApoStatus = () =>
  daemonRequest<EqualizerApoStatus>("GET", "/api/audio/eq-apo");

export const getMouseTuning = (deviceId: string, force = false) =>
  daemonRequest<MouseTuningInfo>(
    "GET",
    `/api/devices/${encodeURIComponent(deviceId)}/mouse-tuning${force ? "?force=1" : ""}`,
  );

export const patchMouseTuning = (deviceId: string, patch: MouseTuningPatch) =>
  daemonRequest<MouseTuningInfo>(
    "POST",
    `/api/devices/${encodeURIComponent(deviceId)}/mouse-tuning`,
    patch,
  );

export const getThumbWheelConfig = (deviceId: string) =>
  daemonRequest<ThumbWheelConfig>(
    "GET",
    `/api/devices/${encodeURIComponent(deviceId)}/thumbwheel`,
  );

export const setThumbWheelConfig = (deviceId: string, config: ThumbWheelConfig) =>
  daemonRequest<ThumbWheelConfig>(
    "POST",
    `/api/devices/${encodeURIComponent(deviceId)}/thumbwheel`,
    config,
  );

export const getButtonActions = (deviceId: string, layer = 0) =>
  daemonRequest<Record<string, ButtonAction>>(
    "GET",
    `/api/devices/${encodeURIComponent(deviceId)}/button-actions?layer=${layer}`,
  );
export const setButtonActionApi = (
  deviceId: string,
  cid: number,
  action: ButtonAction,
  layer = 0,
) =>
  daemonRequest<Record<string, ButtonAction>>(
    "POST",
    `/api/devices/${encodeURIComponent(deviceId)}/button-actions`,
    { cid, layer, action },
  );
export const applyEqApoProfile = (profile: EqualizerApoProfile) =>
  daemonRequest<EqualizerApoStatus>("POST", "/api/audio/eq-apo", profile);

export const openEqApoDeviceSelector = () =>
  daemonRequest<{ ok: boolean; path?: string }>("POST", "/api/audio/eq-apo/configurator");

export const startNativeMicTest = (deviceHint?: string) =>
  daemonRequest<{ ok: boolean; device: string }>("POST", "/api/audio/mic-test/start", {
    device_hint: deviceHint ?? null,
  });

export const stopNativeMicTest = () =>
  daemonRequest<{ ok: boolean; device: string; bytes: number; wav_data_url: string }>(
    "POST",
    "/api/audio/mic-test/stop",
    {},
  );

export const downloadNativeMicSample = (filename?: string) =>
  daemonRequest<{ ok: boolean; path: string }>("POST", "/api/audio/mic-test/download", {
    filename: filename ?? null,
  });

export const runFanTest = (controlId: string, pct = 70, durationSec = 20) =>
  daemonRequest<FanDashboardSnapshot>("POST", "/api/plugins/fan/test", {
    mode: "single",
    control_id: controlId,
    pct,
    duration_sec: durationSec,
  });

export const runFanTestAll = (pct = 65, durationSec = 20, includePumps = false) =>
  daemonRequest<FanDashboardSnapshot>("POST", "/api/plugins/fan/test", {
    mode: "global",
    pct,
    duration_sec: durationSec,
    include_pumps: includePumps,
  });

export const stopFanTest = () =>
  daemonRequest<FanDashboardSnapshot>("POST", "/api/plugins/fan/test", {
    mode: "stop",
  });

export const setSmbusSafeMode = (patch: {
  corsair_safe_mode?: boolean;
  amd_safe_mode?: boolean;
}) => daemonRequest<StatusResponse>("POST", "/api/drivers/smbus", patch);

export function rgbToCss(c: RgbColor): string {
  return `rgb(${c.r}, ${c.g}, ${c.b})`;
}

export function rgbToHex(c: RgbColor): string {
  const h = (n: number) => Math.max(0, Math.min(255, n)).toString(16).padStart(2, "0");
  return `#${h(c.r)}${h(c.g)}${h(c.b)}`;
}

export function hexToRgb(hex: string): RgbColor {
  const clean = hex.replace("#", "").trim();
  if (clean.length !== 6) return { r: 0, g: 169, b: 206 };
  return {
    r: parseInt(clean.slice(0, 2), 16) || 0,
    g: parseInt(clean.slice(2, 4), 16) || 0,
    b: parseInt(clean.slice(4, 6), 16) || 0,
  };
}

export function deriveMqttHost(haUrl: string): string {
  try {
    return new URL(haUrl).hostname || "127.0.0.1";
  } catch {
    return haUrl.replace(/^https?:\/\//i, "").split(/[:/]/)[0] || "127.0.0.1";
  }
}
