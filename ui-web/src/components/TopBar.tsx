import React from "react";
import {
  BatteryCharging,
  Cpu,
  Fan,
  Home,
  Menu,
  Palette,
  Settings,
  AlertTriangle,
} from "lucide-react";
import { Lang, strings } from "../lib/i18n";

export type NavTab = "rgb" | "devices" | "battery" | "fan" | "home" | "settings";
export type ThemeMode = "system" | "dark" | "light";

interface NavItemDef {
  id: NavTab;
  label: string;
  icon: React.ReactNode;
  uninstalled?: boolean;
}

export function buildNavItems(
  lang: Lang,
  batteryInstalled: boolean,
  fanInstalled: boolean,
  haInstalled: boolean,
): NavItemDef[] {
  const t = strings[lang];
  return [
    { id: "rgb", label: t.navRgb, icon: <Palette size={16} strokeWidth={1.75} /> },
    { id: "devices", label: t.navDevices, icon: <Cpu size={16} strokeWidth={1.75} /> },
    {
      id: "battery",
      label: t.navBattery,
      icon: <BatteryCharging size={16} strokeWidth={1.75} />,
      uninstalled: !batteryInstalled,
    },
    {
      id: "fan",
      label: t.navFan,
      icon: <Fan size={16} strokeWidth={1.75} />,
      uninstalled: !fanInstalled,
    },
    {
      id: "home",
      label: t.navHome,
      icon: <Home size={16} strokeWidth={1.75} />,
      uninstalled: !haInstalled,
    },
    { id: "settings", label: t.navSettings, icon: <Settings size={16} strokeWidth={1.75} /> },
  ];
}

interface TopBarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  lang: Lang;
  onToggleLang: () => void;
  serviceLive: boolean;
  sidebarCollapsed: boolean;
  onToggleSidebar: () => void;
  batteryInstalled: boolean;
  fanInstalled: boolean;
  haInstalled: boolean;
  conflicts: string[];
  onStopConflicts?: () => void;
}

/**
 * HeroUI Top Navigation Bar.
 * When sidebar is collapsed (hamburger closed), Service Active sits directly
 * underneath the `rgb4all` brand text so all 6 tabs fit cleanly on one row.
 * Theme switcher and Master Power are intentionally NOT placed here.
 */
export const TopBar: React.FC<TopBarProps> = ({
  activeTab,
  onSelectTab,
  lang,
  onToggleLang,
  serviceLive,
  sidebarCollapsed,
  onToggleSidebar,
  batteryInstalled,
  fanInstalled,
  haInstalled,
  conflicts,
  onStopConflicts,
}) => {
  const t = strings[lang];
  const items = buildNavItems(lang, batteryInstalled, fanInstalled, haInstalled);

  return (
    <header
      className="shrink-0 px-3 py-2 flex items-center justify-between gap-2 border-b min-h-[60px]"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-hairline)",
      }}
    >
      {/* Left: Hamburger + Centered Brand (with Service status underneath) */}
      <div className="flex items-center gap-2.5 shrink-0">
        <button
          type="button"
          onClick={onToggleSidebar}
          aria-label={t.toggleSidebar}
          className="ui-target-44 rounded-xl border cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
          style={{
            backgroundColor: "var(--bg-elevated)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-primary)",
          }}
        >
          <Menu size={18} strokeWidth={1.75} />
        </button>

        <div className="flex items-center gap-2.5 shrink-0">
          <img
            src="/logo-icon.png"
            alt="rgb4all"
            className="w-8 h-8 rounded-lg object-contain shrink-0"
          />
          <div className="flex flex-col justify-center leading-none">
            <span className="text-[15px] font-bold tracking-tight">rgb4all</span>
            <span
              className="inline-flex items-center gap-1 mt-1 text-[11px] font-medium whitespace-nowrap"
              style={{ color: serviceLive ? "var(--success)" : "var(--danger)" }}
            >
              <span
                className="w-1.5 h-1.5 rounded-full shrink-0"
                style={{ backgroundColor: serviceLive ? "var(--success)" : "var(--danger)" }}
              />
              {serviceLive ? t.serviceLive : t.serviceOffline}
            </span>
          </div>
        </div>
      </div>

      {/* Center: All 6 navigation items inline ONLY when sidebar is collapsed */}
      {sidebarCollapsed && (
        <nav className="flex-1 flex items-center justify-center gap-1 overflow-x-auto min-w-0 px-1">
          {items.map((tab) => {
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                aria-current={active ? "page" : undefined}
                onClick={() => onSelectTab(tab.id)}
                className="min-h-[44px] px-3 rounded-xl text-xs font-semibold inline-flex items-center gap-1.5 whitespace-nowrap shrink-0 cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
                style={{
                  backgroundColor: active ? "var(--accent-soft)" : "transparent",
                  color: active
                    ? "var(--accent-hover)"
                    : tab.uninstalled
                      ? "var(--text-muted)"
                      : "var(--text-secondary)",
                }}
              >
                {tab.icon}
                <span>{tab.label}</span>
                {tab.uninstalled && (
                  <span
                    className="w-1.5 h-1.5 rounded-full shrink-0"
                    style={{ backgroundColor: "var(--warning)" }}
                  />
                )}
              </button>
            );
          })}
        </nav>
      )}

      {/* Right: Conflict indicator (when present) + Language toggle */}
      <div className="flex items-center gap-2 shrink-0">
        {conflicts.length > 0 && (
          <button
            type="button"
            onClick={onStopConflicts}
            title={conflicts.join(", ")}
            className="min-h-[44px] px-2.5 rounded-xl text-xs font-medium inline-flex items-center gap-1.5 border cursor-pointer whitespace-nowrap"
            style={{
              backgroundColor: "var(--warning-soft)",
              borderColor: "var(--warning)",
              color: "var(--warning)",
            }}
          >
            <AlertTriangle size={14} strokeWidth={1.75} />
            <span className="hidden xl:inline">{t.stopConflicts}</span>
          </button>
        )}

        <button
          type="button"
          onClick={onToggleLang}
          className="ui-target-44 px-3 rounded-xl text-xs font-bold border cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
          style={{
            backgroundColor: "var(--bg-elevated)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-primary)",
          }}
        >
          {lang.toUpperCase()}
        </button>
      </div>
    </header>
  );
};

interface SidebarNavProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  lang: Lang;
  onToggleLang: () => void;
  serviceLive: boolean;
  batteryInstalled: boolean;
  fanInstalled: boolean;
  haInstalled: boolean;
  version: string;
}

export const SidebarNav: React.FC<SidebarNavProps> = ({
  activeTab,
  onSelectTab,
  lang,
  onToggleLang,
  serviceLive,
  batteryInstalled,
  fanInstalled,
  haInstalled,
  version,
}) => {
  const t = strings[lang];
  const items = buildNavItems(lang, batteryInstalled, fanInstalled, haInstalled);
  const cleanVer = version.replace(/^v/i, "");

  return (
    <aside className="hero-sidebar hidden md:flex w-[228px] shrink-0 m-3 mr-0 p-3 flex-col justify-between">
      <div className="space-y-4">
        {/* Stacked brand + Service status */}
        <div className="flex items-center gap-3 px-2 pt-1">
          <img
            src="/logo-icon.png"
            alt="rgb4all"
            className="w-9 h-9 rounded-xl object-contain shrink-0"
          />
          <div className="flex flex-col justify-center leading-tight min-w-0">
            <span className="text-base font-bold tracking-tight truncate">rgb4all</span>
            <span
              className="inline-flex items-center gap-1.5 mt-0.5 text-[11px] font-medium"
              style={{ color: serviceLive ? "var(--success)" : "var(--danger)" }}
            >
              <span
                className="w-1.5 h-1.5 rounded-full shrink-0"
                style={{ backgroundColor: serviceLive ? "var(--success)" : "var(--danger)" }}
              />
              {serviceLive ? t.serviceLive : t.serviceOffline}
            </span>
          </div>
        </div>

        {/* 6 Nav Routes */}
        <nav className="space-y-1">
          {items.map((tab) => {
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                aria-current={active ? "page" : undefined}
                onClick={() => onSelectTab(tab.id)}
                className="w-full min-h-[44px] px-3 rounded-xl text-xs font-semibold flex items-center justify-between gap-2 cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
                style={{
                  backgroundColor: active ? "var(--accent-soft)" : "transparent",
                  color: active
                    ? "var(--accent-hover)"
                    : tab.uninstalled
                      ? "var(--text-muted)"
                      : "var(--text-secondary)",
                }}
              >
                <span className="inline-flex items-center gap-2.5 truncate">
                  {tab.icon}
                  <span className="truncate">{tab.label}</span>
                </span>
                {tab.uninstalled && (
                  <span
                    className="text-[10px] px-1.5 py-0.5 rounded-full border shrink-0"
                    style={{
                      borderColor: "var(--warning)",
                      color: "var(--warning)",
                    }}
                  >
                    {t.needsInstall}
                  </span>
                )}
              </button>
            );
          })}
        </nav>
      </div>

      {/* Footer: version + EN/TR */}
      <div
        className="pt-3 mt-3 border-t flex items-center justify-between gap-2 px-1"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div className="text-[11px] font-mono truncate" style={{ color: "var(--text-muted)" }}>
          v{cleanVer} · x64
        </div>
        <button
          type="button"
          onClick={onToggleLang}
          className="min-h-[44px] min-w-[44px] px-2.5 rounded-xl text-xs font-bold border cursor-pointer hover:bg-[var(--bg-hover)]"
          style={{
            backgroundColor: "var(--bg-elevated)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-primary)",
          }}
        >
          {lang.toUpperCase()}
        </button>
      </div>
    </aside>
  );
};
