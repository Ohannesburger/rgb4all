import React, { useEffect, useRef, useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  Download,
  FileDown,
  Heart,
  Home,
  RefreshCw,
  Trash2,
} from "lucide-react";
import {
  HaDashboardSnapshot,
  HaEntityCard,
  HaProfileRule,
  Profile,
  daemonRequest,
  deriveMqttHost,
  hexToRgb,
  rgbToCss,
  rgbToHex,
  saveDownloadFile,
} from "../lib/api";
import { Lang, strings } from "../lib/i18n";

interface HomePageProps {
  lang: Lang;
  snapshot: HaDashboardSnapshot | null;
  profiles: Profile[];
  onRefresh: () => void;
}

type HaFilter = "favorites" | "lights" | "switches" | "scenes" | "all";

export const HomePage: React.FC<HomePageProps> = ({ lang, snapshot, profiles, onRefresh }) => {
  const t = strings[lang];
  const [bridgeOpen, setBridgeOpen] = useState(false);
  const [haUrl, setHaUrl] = useState(snapshot?.config.ha_url ?? "http://homeassistant.local:8123");
  const [haToken, setHaToken] = useState("");
  const [mqttEnabled, setMqttEnabled] = useState(snapshot?.config.mqtt_enabled ?? true);
  const [mqttUser, setMqttUser] = useState(snapshot?.config.mqtt_user ?? "");
  const [mqttPass, setMqttPass] = useState("");
  const [optimistic, setOptimistic] = useState<Record<string, string>>({});
  const [filter, setFilter] = useState<HaFilter>("favorites");
  const [showUnavailable, setShowUnavailable] = useState(false);
  const [ruleProfile, setRuleProfile] = useState(profiles[0]?.name ?? "Cinema");
  const [ruleAction, setRuleAction] = useState<"turn_on" | "turn_off" | "activate_scene">("turn_off");
  const [ruleEntity, setRuleEntity] = useState("");
  const [ruleColor, setRuleColor] = useState("#00A9CE");
  const [ruleUseColor, setRuleUseColor] = useState(false);
  const hydratedRef = useRef(false);
  const migratedRulesRef = useRef(false);

  useEffect(() => {
    if (!snapshot || hydratedRef.current) return;
    hydratedRef.current = true;
    setHaUrl(snapshot.config.ha_url || "http://homeassistant.local:8123");
    setMqttEnabled(Boolean(snapshot.config.mqtt_enabled));
    setMqttUser(snapshot.config.mqtt_user || "");
  }, [snapshot]);

  useEffect(() => {
    if (!snapshot?.config.installed || !snapshot.has_token) return;
    const id = setInterval(() => {
      void daemonRequest("POST", "/api/plugins/ha/refresh")
        .then(onRefresh)
        .catch(() => {});
    }, 8000);
    return () => clearInterval(id);
  }, [snapshot?.config.installed, snapshot?.has_token, onRefresh]);

  useEffect(() => {
    if (!snapshot?.config.installed || migratedRulesRef.current) return;
    migratedRulesRef.current = true;
    try {
      const raw = localStorage.getItem("rgb4all_ha_rules");
      if (!raw) return;
      const legacy = JSON.parse(raw) as Array<{ profile?: string; action?: string; entity_id?: string }>;
      localStorage.removeItem("rgb4all_ha_rules");
      if (Array.isArray(legacy) && legacy.length > 0 && (snapshot.config.profile_rules?.length ?? 0) === 0) {
        const converted: HaProfileRule[] = legacy
          .filter((r) => r.profile && r.entity_id)
          .map((r) => ({
            rgb_profile: r.profile!,
            entity_id: r.entity_id!,
            action: r.action === "turn_on" ? "turn_on" : "turn_off",
          }));
        if (converted.length > 0) {
          void daemonRequest("POST", "/api/plugins/ha/config", { profile_rules: converted }).then(onRefresh);
        }
      }
    } catch {
      // Ignore malformed legacy rules
    }
  }, [snapshot, onRefresh]);

  async function install() {
    await daemonRequest("POST", "/api/plugins/ha/install");
    onRefresh();
  }

  async function uninstall() {
    await daemonRequest("POST", "/api/plugins/ha/uninstall");
    onRefresh();
  }

  async function saveAndConnect() {
    const derivedHost = deriveMqttHost(haUrl);
    const patch: Record<string, unknown> = {
      ha_url: haUrl,
      enabled: true,
      sync_lights_enabled: snapshot?.config.sync_lights_enabled ?? true,
      mqtt_enabled: mqttEnabled,
      mqtt_host: mqttEnabled ? derivedHost : "",
      mqtt_port: snapshot?.config.mqtt_port || 1883,
    };
    if (haToken.trim()) patch.ha_token = haToken.trim();
    if (mqttUser.trim()) patch.mqtt_user = mqttUser.trim();
    if (mqttPass.trim()) patch.mqtt_pass = mqttPass.trim();
    await daemonRequest("POST", "/api/plugins/ha/config", patch);
    await daemonRequest("POST", "/api/plugins/ha/refresh");
    setHaToken("");
    setMqttPass("");
    onRefresh();
  }

  async function patchConfig(patch: Record<string, unknown>) {
    await daemonRequest("POST", "/api/plugins/ha/config", patch);
    onRefresh();
  }

  async function exportHaConfig() {
    if (!snapshot) return;
    await saveDownloadFile("rgb4all-ha-config.json", JSON.stringify(snapshot.config, null, 2));
  }

  async function toggleFavorite(entityId: string) {
    if (!snapshot) return;
    const set = new Set(snapshot.config.favorite_entity_ids ?? []);
    if (set.has(entityId)) set.delete(entityId);
    else set.add(entityId);
    await patchConfig({ favorite_entity_ids: Array.from(set) });
  }

  async function toggleSynced(entityId: string) {
    if (!snapshot) return;
    const set = new Set(snapshot.config.synced_entity_ids ?? []);
    if (set.has(entityId)) set.delete(entityId);
    else set.add(entityId);
    await patchConfig({ synced_entity_ids: Array.from(set) });
  }

  async function toggleEntity(ent: HaEntityCard) {
    const current = optimistic[ent.entity_id] ?? ent.state;
    const nextState = ent.domain === "scene" ? "on" : current === "on" ? "off" : "on";
    setOptimistic((prev) => ({ ...prev, [ent.entity_id]: nextState }));
    try {
      await daemonRequest("POST", "/api/plugins/ha/entity/control", {
        entity_id: ent.entity_id,
        domain: ent.domain,
        turn_on: nextState === "on",
      });
    } finally {
      setTimeout(() => {
        void daemonRequest("POST", "/api/plugins/ha/refresh")
          .then(onRefresh)
          .catch(onRefresh)
          .finally(() => {
            setOptimistic((prev) => {
              const copy = { ...prev };
              delete copy[ent.entity_id];
              return copy;
            });
          });
      }, 750);
    }
  }

  async function setEntityColor(ent: HaEntityCard, hex: string) {
    const c = hexToRgb(hex);
    setOptimistic((prev) => ({ ...prev, [ent.entity_id]: "on" }));
    try {
      await daemonRequest("POST", "/api/plugins/ha/entity/control", {
        entity_id: ent.entity_id,
        domain: ent.domain,
        turn_on: true,
        rgb_color: [c.r, c.g, c.b],
      });
    } finally {
      setTimeout(() => {
        void daemonRequest("POST", "/api/plugins/ha/refresh")
          .then(onRefresh)
          .catch(onRefresh)
          .finally(() => {
            setOptimistic((prev) => {
              const copy = { ...prev };
              delete copy[ent.entity_id];
              return copy;
            });
          });
      }, 750);
    }
  }

  async function restoreAmbilightVideo(ent: HaEntityCard) {
    await daemonRequest("POST", "/api/plugins/ha/entity/control", {
      entity_id: ent.entity_id,
      domain: "light",
      turn_on: true,
      effect: "FOLLOW_VIDEO: STANDARD",
    });
    setTimeout(() => {
      void daemonRequest("POST", "/api/plugins/ha/refresh").then(onRefresh);
    }, 650);
  }

  async function pasteInto(setter: (v: string) => void) {
    try {
      const txt = await navigator.clipboard.readText();
      if (txt) setter(txt.trim());
    } catch {
      // Clipboard unavailable
    }
  }

  async function addRule() {
    const ent = ruleEntity.trim();
    if (!ent || !snapshot) return;
    const c = hexToRgb(ruleColor);
    const next: HaProfileRule[] = [
      ...(snapshot.config.profile_rules ?? []),
      {
        rgb_profile: ruleProfile,
        action: ruleAction,
        entity_id: ent,
        rgb_color: ruleAction === "turn_on" && ruleUseColor ? [c.r, c.g, c.b] : null,
      },
    ];
    await patchConfig({ profile_rules: next });
    setRuleEntity("");
  }

  if (!snapshot?.config.installed) {
    return (
      <div className="max-w-xl mx-auto p-10">
        <div className="hero-card p-8 text-center space-y-4">
          <Home size={36} strokeWidth={1.75} className="mx-auto" style={{ color: "var(--accent)" }} />
          <h2 className="text-lg font-bold">{t.homeAssistant}</h2>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {t.pluginHaDesc}
          </p>
          <button
            type="button"
            onClick={() => void install()}
            className="min-h-[44px] px-5 rounded-xl text-xs font-bold inline-flex items-center gap-2 cursor-pointer"
            style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
          >
            <Download size={15} strokeWidth={1.75} />
            <span>{t.installPlugin}</span>
          </button>
        </div>
      </div>
    );
  }

  const favIds = new Set(snapshot.config.favorite_entity_ids ?? []);
  const syncIds = new Set(snapshot.config.synced_entity_ids ?? []);
  const effectiveFilter = filter === "favorites" && favIds.size === 0 ? "lights" : filter;

  const filtered = snapshot.entities.filter((ent) => {
    const st = (optimistic[ent.entity_id] ?? ent.state).toLowerCase();
    if (!showUnavailable && (st === "unavailable" || st === "unknown")) return false;
    if (effectiveFilter === "favorites") return favIds.has(ent.entity_id);
    if (effectiveFilter === "lights") return ent.domain === "light";
    if (effectiveFilter === "switches") return ent.domain === "switch" || ent.domain === "fan";
    if (effectiveFilter === "scenes") return ent.domain === "scene";
    return true;
  });

  return (
    <div className="page-fluid space-y-5">
      {/* Header + Status Badges */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2">
          <span
            className="px-2.5 py-1 rounded-full text-[11px] font-semibold border"
            style={{
              backgroundColor: snapshot.ha_connected ? "var(--success-soft)" : "var(--danger-soft)",
              borderColor: snapshot.ha_connected ? "var(--success)" : "var(--danger)",
              color: snapshot.ha_connected ? "var(--success)" : "var(--danger)",
            }}
          >
            {snapshot.ha_connected ? "HA Connected" : "HA Offline"}
          </span>
          <span
            className="px-2.5 py-1 rounded-full text-[11px] font-semibold border"
            style={{
              backgroundColor: snapshot.mqtt_connected ? "var(--success-soft)" : "var(--bg-elevated)",
              borderColor: snapshot.mqtt_connected ? "var(--success)" : "var(--border-hairline)",
              color: snapshot.mqtt_connected ? "var(--success)" : "var(--text-muted)",
            }}
          >
            {snapshot.mqtt_connected ? "MQTT Active" : "MQTT Idle"}
          </span>
        </div>

        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => void daemonRequest("POST", "/api/plugins/ha/refresh").then(onRefresh)}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
          >
            <RefreshCw size={14} strokeWidth={1.75} />
            <span>{t.refresh}</span>
          </button>
          <button
            type="button"
            onClick={() => void uninstall()}
            className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
            style={{ color: "var(--danger)" }}
          >
            <Trash2 size={14} strokeWidth={1.75} />
            <span>{t.uninstallPlugin}</span>
          </button>
        </div>
      </div>

      {/* Collapsible Bridge Settings (NO duplicate Broker/Port inputs; wide User/Pass) */}
      <section className="hero-card overflow-hidden">
        <button
          type="button"
          onClick={() => setBridgeOpen((v) => !v)}
          className="w-full min-h-[48px] px-5 flex items-center justify-between text-sm font-bold cursor-pointer hover:bg-[var(--bg-elevated)] transition-colors"
        >
          <span>{t.bridgeSettings}</span>
          <span className="inline-flex items-center gap-2 text-xs font-mono" style={{ color: "var(--text-muted)" }}>
            <span className="hidden sm:inline">{snapshot.config.ha_url}</span>
            {bridgeOpen ? <ChevronDown size={16} /> : <ChevronRight size={16} />}
          </span>
        </button>

        {bridgeOpen && (
          <div className="p-5 pt-2 border-t space-y-4" style={{ borderColor: "var(--border-hairline)" }}>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs mb-1" style={{ color: "var(--text-secondary)" }}>
                  {t.haUrl}
                </label>
                <div className="flex gap-2">
                  <input
                    type="text"
                    value={haUrl}
                    onChange={(e) => setHaUrl(e.target.value)}
                    className="hero-ctrl flex-1 px-3 text-xs outline-none"
                  />
                  <button
                    type="button"
                    onClick={() => void pasteInto(setHaUrl)}
                    className="hero-ctrl px-3 text-xs font-semibold cursor-pointer"
                  >
                    {t.pasteBtn}
                  </button>
                </div>
              </div>

              <div>
                <label className="block text-xs mb-1" style={{ color: "var(--text-secondary)" }}>
                  {t.haToken} {snapshot.has_token ? "(Saved)" : ""}
                </label>
                <div className="flex gap-2">
                  <input
                    type="password"
                    placeholder="eyJ..."
                    value={haToken}
                    onChange={(e) => setHaToken(e.target.value)}
                    className="hero-ctrl flex-1 px-3 text-xs outline-none"
                  />
                  <button
                    type="button"
                    onClick={() => void pasteInto(setHaToken)}
                    className="hero-ctrl px-3 text-xs font-semibold cursor-pointer"
                  >
                    {t.pasteBtn}
                  </button>
                </div>
              </div>
            </div>

            {snapshot.last_error && (
              <div
                className="px-3 py-2 rounded-xl border text-xs"
                style={{
                  backgroundColor: "var(--danger-soft)",
                  borderColor: "var(--danger)",
                  color: "var(--danger)",
                }}
              >
                {snapshot.last_error}
              </div>
            )}

            {/* MQTT Auto-Discovery (derived host, NO duplicate Broker/Port inputs, wide User/Pass) */}
            <div className="flex flex-wrap items-center gap-3">
              <label className="flex items-center gap-2 text-xs font-semibold cursor-pointer min-h-[44px]">
                <input
                  type="checkbox"
                  checked={mqttEnabled}
                  onChange={(e) => {
                    const next = e.target.checked;
                    setMqttEnabled(next);
                    if (snapshot.config.installed) {
                      void patchConfig({
                        mqtt_enabled: next,
                        mqtt_host: next ? deriveMqttHost(haUrl) : "",
                      });
                    }
                  }}
                />
                <span>{t.mqttAutoDiscovery}</span>
              </label>
              <span className="text-[11px] font-mono" style={{ color: "var(--text-muted)" }}>
                ({deriveMqttHost(haUrl)}:{snapshot.config.mqtt_port || 1883})
              </span>
              <input
                type="text"
                placeholder={t.mqttUser}
                value={mqttUser}
                onChange={(e) => setMqttUser(e.target.value)}
                className="hero-ctrl flex-1 min-w-[140px] px-3 text-xs outline-none"
              />
              <input
                type="password"
                placeholder={snapshot.has_mqtt_pass ? `${t.mqttPass} (Saved)` : t.mqttPass}
                value={mqttPass}
                onChange={(e) => setMqttPass(e.target.value)}
                className="hero-ctrl flex-1 min-w-[140px] px-3 text-xs outline-none"
              />
            </div>

            {/* 5 Exposure Checkboxes + Save & Connect + Export HA Config */}
            <div className="flex flex-wrap items-center justify-between gap-3 pt-2 border-t" style={{ borderColor: "var(--border-hairline)" }}>
              <div className="flex flex-wrap items-center gap-4 text-xs">
                <label className="flex items-center gap-1.5 cursor-pointer min-h-[38px]">
                  <input
                    type="checkbox"
                    checked={snapshot.config.sync_lights_enabled}
                    onChange={() =>
                      void patchConfig({ sync_lights_enabled: !snapshot.config.sync_lights_enabled })
                    }
                  />
                  <span>{t.syncRoomLights}</span>
                </label>
                <label className="flex items-center gap-1.5 cursor-pointer min-h-[38px]">
                  <input
                    type="checkbox"
                    checked={snapshot.config.expose_rgb}
                    onChange={() => void patchConfig({ expose_rgb: !snapshot.config.expose_rgb })}
                  />
                  <span>{t.exposeRgb}</span>
                </label>
                <label className="flex items-center gap-1.5 cursor-pointer min-h-[38px]">
                  <input
                    type="checkbox"
                    checked={snapshot.config.expose_fan}
                    onChange={() => void patchConfig({ expose_fan: !snapshot.config.expose_fan })}
                  />
                  <span>{t.exposeFans}</span>
                </label>
                <label className="flex items-center gap-1.5 cursor-pointer min-h-[38px]">
                  <input
                    type="checkbox"
                    checked={snapshot.config.expose_temps}
                    onChange={() => void patchConfig({ expose_temps: !snapshot.config.expose_temps })}
                  />
                  <span>{t.exposeTemps}</span>
                </label>
                <label className="flex items-center gap-1.5 cursor-pointer min-h-[38px]">
                  <input
                    type="checkbox"
                    checked={snapshot.config.expose_battery}
                    onChange={() => void patchConfig({ expose_battery: !snapshot.config.expose_battery })}
                  />
                  <span>{t.exposeBatteries}</span>
                </label>
              </div>

              <div className="flex gap-2">
                <button
                  type="button"
                  onClick={() => void saveAndConnect()}
                  className="min-h-[44px] px-4 rounded-xl text-xs font-bold cursor-pointer"
                  style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
                >
                  {t.saveConnect}
                </button>
                <button
                  type="button"
                  onClick={() => void exportHaConfig()}
                  className="hero-ctrl px-3.5 text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
                >
                  <FileDown size={14} strokeWidth={1.75} />
                  <span>{t.exportHaConfig}</span>
                </button>
              </div>
            </div>
          </div>
        )}
      </section>

      {/* Filter Tabs */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap gap-1.5">
          {(
            [
              { id: "favorites", label: `${t.haFavs} (${favIds.size})` },
              { id: "lights", label: t.haLights },
              { id: "switches", label: t.haSwitches },
              { id: "scenes", label: t.haScenes },
              { id: "all", label: `${t.haAll} (${snapshot.entities.length})` },
            ] as const
          ).map((tab) => {
            const active = effectiveFilter === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                onClick={() => setFilter(tab.id)}
                className="min-h-[44px] px-3.5 rounded-xl text-xs font-semibold border cursor-pointer"
                style={{
                  backgroundColor: active ? "var(--accent-soft)" : "var(--bg-surface)",
                  borderColor: active ? "var(--accent)" : "var(--border-hairline)",
                  color: active ? "var(--accent-hover)" : "var(--text-secondary)",
                }}
              >
                {tab.label}
              </button>
            );
          })}
          <button
            type="button"
            onClick={() => setFilter("all")}
            className="hero-ctrl px-3 text-xs font-semibold cursor-pointer"
          >
            {t.haAddDevice}
          </button>
        </div>

        <label className="flex items-center gap-2 text-xs cursor-pointer" style={{ color: "var(--text-secondary)" }}>
          <span>{t.haShowUnavailable}</span>
          <button
            type="button"
            className="pill-toggle"
            data-on={showUnavailable ? "true" : "false"}
            onClick={() => setShowUnavailable((v) => !v)}
          />
        </label>
      </div>

      {/* Entity Cards with inline ON/OFF Pill toggle */}
      <div className="fluid-card-grid">
        {filtered.map((ent) => {
          const effectiveState = optimistic[ent.entity_id] ?? ent.state;
          const isOn = effectiveState === "on";
          const isFav = favIds.has(ent.entity_id);
          const isSynced = syncIds.has(ent.entity_id) || ent.synced;

          return (
            <div
              key={ent.entity_id}
              className="hero-card p-4 flex flex-col justify-between gap-3 transition-colors"
              style={{
                borderColor: isOn ? "var(--accent)" : "var(--border-hairline)",
              }}
            >
              <div className="flex items-start justify-between gap-2">
                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    <span className="text-sm font-bold truncate">{ent.friendly_name}</span>
                    <button
                      type="button"
                      aria-label="Favorite"
                      onClick={() => void toggleFavorite(ent.entity_id)}
                      className="cursor-pointer shrink-0 p-1"
                    >
                      <Heart
                        size={14}
                        strokeWidth={1.75}
                        fill={isFav ? "var(--danger)" : "none"}
                        color={isFav ? "var(--danger)" : "var(--text-muted)"}
                      />
                    </button>
                  </div>
                  <div className="text-[11px] font-mono truncate" style={{ color: "var(--text-muted)" }}>
                    {ent.entity_id}
                  </div>
                </div>

                {/* Inline ON/OFF Pill Switch */}
                <button
                  type="button"
                  role="switch"
                  aria-checked={isOn}
                  onClick={() => void toggleEntity(ent)}
                  className="pill-toggle"
                  data-on={isOn ? "true" : "false"}
                  title={isOn ? "ON" : "OFF"}
                />
              </div>

              <div className="flex items-center justify-between pt-2 border-t text-xs gap-2" style={{ borderColor: "var(--border-hairline)" }}>
                <div className="flex items-center gap-2 min-w-0">
                  <span
                    className="font-mono font-bold uppercase text-[11px] shrink-0"
                    style={{ color: isOn ? "var(--accent-hover)" : "var(--text-muted)" }}
                  >
                    {effectiveState}
                  </span>
                  {(ent.sub_status || ent.effect) && (
                    <span
                      className="text-[10px] font-mono px-1.5 py-0.5 rounded truncate"
                      style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-secondary)" }}
                      title={ent.sub_status ?? ent.effect ?? ""}
                    >
                      {ent.sub_status ?? ent.effect}
                    </span>
                  )}
                </div>
                <div className="flex items-center gap-2 shrink-0">
                  {ent.has_manual_effect && ent.effect === "Mode: manual" && (
                    <button
                      type="button"
                      onClick={() => void restoreAmbilightVideo(ent)}
                      className="px-2 py-0.5 rounded-lg border text-[10px] font-semibold cursor-pointer"
                      style={{ borderColor: "var(--border-hairline)", color: "var(--text-secondary)" }}
                      title="Restore Ambilight Video Mode"
                    >
                      TV Video
                    </button>
                  )}
                  {ent.domain === "light" && ent.supports_rgb && (
                    <input
                      type="color"
                      aria-label={`${ent.friendly_name} color`}
                      value={
                        ent.rgb_color
                          ? rgbToHex({ r: ent.rgb_color[0], g: ent.rgb_color[1], b: ent.rgb_color[2] })
                          : "#00A9CE"
                      }
                      onChange={(e) => void setEntityColor(ent, e.target.value)}
                      className="w-6 h-6 rounded cursor-pointer border bg-transparent p-0"
                      style={{
                        borderColor: "var(--border-strong)",
                        backgroundColor: ent.rgb_color
                          ? rgbToCss({ r: ent.rgb_color[0], g: ent.rgb_color[1], b: ent.rgb_color[2] })
                          : undefined,
                      }}
                    />
                  )}
                  {matchesDomainSync(ent.domain) && (
                    <label className="flex items-center gap-1.5 cursor-pointer text-[11px]" style={{ color: "var(--text-secondary)" }}>
                      <input
                        type="checkbox"
                        checked={isSynced}
                        onChange={() => void toggleSynced(ent.entity_id)}
                      />
                      <span>{t.haSyncPc}</span>
                    </label>
                  )}
                </div>
              </div>
            </div>
          );
        })}
      </div>

      {/* RGB Profile -> Home Assistant Rules */}
      <section className="hero-card p-5 space-y-3">
        <h2 className="text-sm font-bold">{t.haRulesTitle}</h2>
        <div className="flex flex-wrap items-center gap-2">
          <select
            value={ruleProfile}
            onChange={(e) => setRuleProfile(e.target.value)}
            className="hero-ctrl px-3 text-xs outline-none"
          >
            {["Gaming", "Rainbow", "Spectrum", "Cinema", "Work", "Red", ...profiles.map((p) => p.name)]
              .filter((v, i, a) => a.indexOf(v) === i)
              .map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
          </select>
          <select
            value={ruleAction}
            onChange={(e) => setRuleAction(e.target.value as "turn_on" | "turn_off" | "activate_scene")}
            className="hero-ctrl px-3 text-xs outline-none"
          >
            <option value="turn_off">turn_off</option>
            <option value="turn_on">turn_on</option>
            <option value="activate_scene">activate_scene</option>
          </select>
          <input
            type="text"
            list="ha-rule-entities"
            placeholder="light.h60b0_253e"
            value={ruleEntity}
            onChange={(e) => setRuleEntity(e.target.value)}
            className="hero-ctrl flex-1 min-w-[180px] px-3 font-mono text-xs outline-none"
          />
          <datalist id="ha-rule-entities">
            {snapshot.entities.map((e) => (
              <option key={e.entity_id} value={e.entity_id}>
                {e.friendly_name}
              </option>
            ))}
          </datalist>
          {ruleAction === "turn_on" && (
            <label className="inline-flex items-center gap-1.5 text-xs cursor-pointer">
              <input
                type="checkbox"
                checked={ruleUseColor}
                onChange={(e) => setRuleUseColor(e.target.checked)}
              />
              <input
                type="color"
                value={ruleColor}
                disabled={!ruleUseColor}
                onChange={(e) => setRuleColor(e.target.value)}
                className="w-7 h-7 rounded cursor-pointer border-0 bg-transparent disabled:opacity-40"
              />
            </label>
          )}
          <button
            type="button"
            onClick={() => void addRule()}
            className="min-h-[44px] px-4 rounded-xl text-xs font-bold cursor-pointer"
            style={{ backgroundColor: "var(--accent)", color: "var(--accent-fg)" }}
          >
            {t.haAddRule}
          </button>
        </div>

        {(snapshot.config.profile_rules ?? []).length > 0 && (
          <div className="space-y-1.5 pt-2">
            {(snapshot.config.profile_rules ?? []).map((r, idx) => (
              <div
                key={`${r.rgb_profile}-${r.entity_id}-${idx}`}
                className="px-3 py-2 rounded-xl border flex items-center justify-between text-xs"
                style={{ backgroundColor: "var(--bg-canvas)", borderColor: "var(--border-hairline)" }}
              >
                <span className="font-mono flex items-center gap-2">
                  <span>
                    <strong>{r.rgb_profile}</strong> → {r.action} ({r.entity_id})
                  </span>
                  {r.rgb_color && (
                    <span
                      className="w-3.5 h-3.5 rounded-full border inline-block"
                      style={{
                        backgroundColor: rgbToCss({
                          r: r.rgb_color[0],
                          g: r.rgb_color[1],
                          b: r.rgb_color[2],
                        }),
                        borderColor: "var(--border-strong)",
                      }}
                    />
                  )}
                </span>
                <button
                  type="button"
                  onClick={() => {
                    const next = (snapshot.config.profile_rules ?? []).filter((_, i) => i !== idx);
                    void patchConfig({ profile_rules: next });
                  }}
                  className="ui-target-44 cursor-pointer"
                  style={{ color: "var(--danger)" }}
                >
                  <Trash2 size={14} />
                </button>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
};

function matchesDomainSync(domain: string): boolean {
  return domain === "light" || domain === "switch";
}
