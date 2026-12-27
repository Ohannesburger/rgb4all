import React, { useState } from "react";
import { Download, Home, Lightbulb, RefreshCw, Trash2 } from "lucide-react";
import { HaDashboardSnapshot, HaEntityCard, daemonRequest } from "../lib/api";
import { Lang, strings } from "../lib/i18n";

interface HomePageProps {
  lang: Lang;
  snapshot: HaDashboardSnapshot | null;
  onRefresh: () => void;
}

type HaFilter = "favorites" | "lights" | "switches" | "all";

export const HomePage: React.FC<HomePageProps> = ({ lang, snapshot, onRefresh }) => {
  const t = strings[lang];
  const [haUrl, setHaUrl] = useState(snapshot?.config.ha_url ?? "http://homeassistant.local:8123");
  const [haToken, setHaToken] = useState("");
  const [optimistic, setOptimistic] = useState<Record<string, string>>({});
  const [filter, setFilter] = useState<HaFilter>("favorites");
  const [showUnavailable, setShowUnavailable] = useState(false);

  async function install() {
    await daemonRequest("POST", "/api/plugins/ha/install");
    onRefresh();
  }

  async function uninstall() {
    await daemonRequest("POST", "/api/plugins/ha/uninstall");
    onRefresh();
  }

  async function saveAndRefresh() {
    const patch: Record<string, unknown> = { ha_url: haUrl, enabled: true };
    if (haToken.trim()) patch.ha_token = haToken.trim();
    await daemonRequest("POST", "/api/plugins/ha/config", patch);
    await daemonRequest("POST", "/api/plugins/ha/refresh");
    setHaToken("");
    onRefresh();
  }

  async function toggleEntity(ent: HaEntityCard) {
    const current = optimistic[ent.entity_id] ?? ent.state;
    const nextState = current === "on" ? "off" : "on";
    setOptimistic((prev) => ({ ...prev, [ent.entity_id]: nextState }));
    try {
      await daemonRequest("POST", "/api/plugins/ha/entity/control", {
        entity_id: ent.entity_id,
        domain: ent.domain,
        turn_on: nextState === "on",
      });
    } finally {
      setTimeout(() => {
        onRefresh();
        setOptimistic((prev) => {
          const copy = { ...prev };
          delete copy[ent.entity_id];
          return copy;
        });
      }, 650);
    }
  }

  if (!snapshot?.config.installed) {
    return (
      <div className="max-w-xl mx-auto p-10">
        <div
          className="rounded-xl p-8 border text-center space-y-4"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
        >
          <Home size={36} className="mx-auto" style={{ color: "var(--accent)" }} />
          <h2 className="text-lg font-semibold">{t.homeAssistant}</h2>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            {t.pluginHaDesc}
          </p>
          <button
            onClick={() => void install()}
            className="px-4 py-2 rounded-lg text-xs font-medium text-white inline-flex items-center gap-2 cursor-pointer"
            style={{ backgroundColor: "var(--accent)" }}
          >
            <Download size={14} />
            <span>{t.installPlugin}</span>
          </button>
        </div>
      </div>
    );
  }

  const favIds = new Set(snapshot.config.favorite_entity_ids ?? []);
  const effectiveFilter = filter === "favorites" && favIds.size === 0 ? "lights" : filter;

  const filtered = snapshot.entities.filter((ent) => {
    const st = (optimistic[ent.entity_id] ?? ent.state).toLowerCase();
    if (!showUnavailable && (st === "unavailable" || st === "unknown")) return false;
    if (effectiveFilter === "favorites") return favIds.has(ent.entity_id);
    if (effectiveFilter === "lights") return ent.domain === "light";
    if (effectiveFilter === "switches") return ent.domain === "switch" || ent.domain === "fan";
    return true;
  });

  return (
    <div className="max-w-6xl mx-auto p-6 space-y-5">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-xl font-semibold">{t.homeAssistant}</h1>
          <p className="text-xs" style={{ color: "var(--text-secondary)" }}>
            REST: {snapshot.ha_connected ? "OK" : "Offline"} · MQTT:{" "}
            {snapshot.mqtt_connected ? "OK" : "Offline"}
          </p>
        </div>
        <div className="flex gap-2">
          <button
            onClick={() => void daemonRequest("POST", "/api/plugins/ha/refresh").then(onRefresh)}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer hover:bg-[var(--bg-hover)]"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
          >
            <RefreshCw size={13} />
            <span>{t.refresh}</span>
          </button>
          <button
            onClick={() => void uninstall()}
            className="px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 cursor-pointer hover:bg-[var(--bg-hover)]"
            style={{
              backgroundColor: "var(--bg-surface)",
              borderColor: "var(--border-hairline)",
              color: "var(--danger)",
            }}
          >
            <Trash2 size={13} />
            <span>{t.uninstallPlugin}</span>
          </button>
        </div>
      </div>

      {/* Connection Bar */}
      <div
        className="rounded-xl p-4 border grid grid-cols-1 md:grid-cols-[1fr_1fr_auto] gap-3 items-end"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-hairline)" }}
      >
        <div>
          <label className="block text-xs mb-1" style={{ color: "var(--text-secondary)" }}>
            {t.haUrl}
          </label>
          <input
            type="text"
            value={haUrl}
            onChange={(e) => setHaUrl(e.target.value)}
            className="w-full px-3 py-1.5 rounded-lg text-xs border outline-none"
            style={{
              backgroundColor: "var(--bg-elevated)",
              borderColor: "var(--border-hairline)",
              color: "var(--text-primary)",
            }}
          />
        </div>
        <div>
          <label className="block text-xs mb-1" style={{ color: "var(--text-secondary)" }}>
            {t.haToken} {snapshot.has_token ? "(Saved)" : ""}
          </label>
          <input
            type="password"
            placeholder="eyJ..."
            value={haToken}
            onChange={(e) => setHaToken(e.target.value)}
            className="w-full px-3 py-1.5 rounded-lg text-xs border outline-none"
            style={{
              backgroundColor: "var(--bg-elevated)",
              borderColor: "var(--border-hairline)",
              color: "var(--text-primary)",
            }}
          />
        </div>
        <button
          onClick={() => void saveAndRefresh()}
          className="px-4 py-1.5 rounded-lg text-xs font-medium text-white cursor-pointer"
          style={{ backgroundColor: "var(--accent)" }}
        >
          {t.saveConnect}
        </button>
      </div>

      {/* Filter Tabs */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex gap-1.5">
          {(
            [
              { id: "favorites", label: t.haFavs },
              { id: "lights", label: t.haLights },
              { id: "switches", label: t.haSwitches },
              { id: "all", label: t.haAll },
            ] as const
          ).map((tab) => {
            const active = effectiveFilter === tab.id;
            return (
              <button
                key={tab.id}
                onClick={() => setFilter(tab.id)}
                className="px-3 py-1.5 rounded-lg text-xs font-medium border cursor-pointer"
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

      {/* Entities Grid */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
        {filtered.map((ent) => {
          const effectiveState = optimistic[ent.entity_id] ?? ent.state;
          const isOn = effectiveState === "on";
          return (
            <button
              key={ent.entity_id}
              onClick={() => void toggleEntity(ent)}
              className="rounded-xl p-4 border flex items-center justify-between text-left cursor-pointer transition-colors hover:border-[var(--accent)]"
              style={{
                backgroundColor: isOn ? "var(--accent-soft)" : "var(--bg-surface)",
                borderColor: isOn ? "var(--accent)" : "var(--border-hairline)",
              }}
            >
              <div className="min-w-0 pr-3">
                <div className="text-sm font-semibold truncate">{ent.friendly_name}</div>
                <div className="text-[11px] truncate" style={{ color: "var(--text-secondary)" }}>
                  {ent.entity_id}
                </div>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                <Lightbulb size={15} style={{ color: isOn ? "var(--accent)" : "var(--text-muted)" }} />
                <span className="text-xs font-semibold uppercase">{effectiveState}</span>
              </div>
            </button>
          );
        })}
      </div>
    </div>
  );
};
