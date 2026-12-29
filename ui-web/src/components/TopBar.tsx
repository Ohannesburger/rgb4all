import React from "react";
import {
  AlertTriangle,
  BatteryCharging,
  Cpu,
  Fan,
  Home,
  Menu,
  Minus,
  Palette,
  Settings,
  Square,
  X,
} from "lucide-react";
import { windowClose, windowMinimize, windowStartDragging, windowToggleMaximize } from "../lib/api";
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
    { id: "rgb", label: t.navRgb, icon: <Palette size={17} strokeWidth={1.75} /> },
    { id: "devices", label: t.navDevices, icon: <Cpu size={17} strokeWidth={1.75} /> },
    {
      id: "battery",
      label: t.navBattery,
      icon: <BatteryCharging size={17} strokeWidth={1.75} />,
      uninstalled: !batteryInstalled,
    },
    {
      id: "fan",
      label: t.navFan,
      icon: <Fan size={17} strokeWidth={1.75} />,
      uninstalled: !fanInstalled,
    },
    {
      id: "home",
      label: t.navHome,
      icon: <Home size={17} strokeWidth={1.75} />,
      uninstalled: !haInstalled,
    },
    { id: "settings", label: t.navSettings, icon: <Settings size={17} strokeWidth={1.75} /> },
  ];
}

interface TopBarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  lang: Lang;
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
 * HeroUI Frameless Top Bar.
 * - Integrates native Windows Minimize / Maximize / Close controls on the right.
 * - When sidebar is OPEN (!sidebarCollapsed), brand + Service Active are NOT duplicated here.
 * - When sidebar is COLLAPSED, displays 44x44px logo (matching hamburger) + stacked Service Active + 6 nav tabs.
 * - Language switcher removed (Settings only).
 */
export const TopBar: React.FC<TopBarProps> = ({
  activeTab,
  onSelectTab,
  lang,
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
  const activeItem = items.find((i) => i.id === activeTab);

  function handleDragMouseDown(e: React.MouseEvent<HTMLElement>) {
    if (e.button !== 0) return;
    const el = e.target as HTMLElement;
    if (el.closest("button, a, input, select, textarea")) return;
    void windowStartDragging();
  }

  return (
    <header
      onMouseDown={handleDragMouseDown}
      onDoubleClick={(e) => {
        const el = e.target as HTMLElement;
        if (!el.closest("button, a, input, select")) {
          void windowToggleMaximize();
        }
      }}
      className="shrink-0 px-3 py-2 flex items-center justify-between gap-2 border-b min-h-[62px] select-none"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-hairline)",
      }}
    >
      {/* Left: Hamburger + (when collapsed: 44x44 Logo + Brand/Service; when open: Page title) */}
      <div className="flex items-center gap-3 shrink-0">
        <button
          type="button"
          onClick={onToggleSidebar}
          aria-label={t.toggleSidebar}
          className="ui-target-44 w-11 h-11 rounded-xl border cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
          style={{
            backgroundColor: "var(--bg-elevated)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-primary)",
          }}
        >
          <Menu size={19} strokeWidth={1.75} />
        </button>

        {sidebarCollapsed ? (
          <div className="flex items-center gap-2.5 shrink-0">
            <img
              src="/logo-icon.png"
              alt="rgb4all"
              className="w-11 h-11 rounded-xl object-contain shrink-0"
            />
            <div className="flex flex-col justify-center leading-none">
              <span className="text-base font-bold tracking-tight">rgb4all</span>
              <span
                className="inline-flex items-center gap-1.5 mt-1 text-xs font-medium whitespace-nowrap"
                style={{ color: serviceLive ? "var(--success)" : "var(--danger)" }}
              >
                <span
                  className="w-2 h-2 rounded-full shrink-0"
                  style={{ backgroundColor: serviceLive ? "var(--success)" : "var(--danger)" }}
                />
                {serviceLive ? t.serviceLive : t.serviceOffline}
              </span>
            </div>
          </div>
        ) : (
          <span className="text-sm font-bold tracking-tight" style={{ color: "var(--text-secondary)" }}>
            {activeItem?.label}
          </span>
        )}
      </div>

      {/* Center: All 6 navigation items inline ONLY when sidebar is collapsed */}
      {sidebarCollapsed ? (
        <nav className="flex-1 flex items-center justify-center gap-1 overflow-x-auto min-w-0 px-1">
          {items.map((tab) => {
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                aria-current={active ? "page" : undefined}
                onClick={() => onSelectTab(tab.id)}
                className="min-h-[44px] px-3 rounded-xl text-[13px] font-semibold inline-flex items-center gap-1.5 whitespace-nowrap shrink-0 cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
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
                    className="w-2 h-2 rounded-full shrink-0"
                    style={{ backgroundColor: "var(--warning)" }}
                  />
                )}
              </button>
            );
          })}
        </nav>
      ) : (
        <div className="flex-1 h-full" />
      )}

      {/* Right: Conflict indicator (optional) + Native Frameless Window Controls */}
      <div className="flex items-center gap-1.5 shrink-0">
        {conflicts.length > 0 && (
          <button
            type="button"
            onClick={onStopConflicts}
            title={conflicts.join(", ")}
            className="min-h-[44px] px-3 rounded-xl text-xs font-semibold inline-flex items-center gap-1.5 border cursor-pointer whitespace-nowrap mr-1"
            style={{
              backgroundColor: "var(--warning-soft)",
              borderColor: "var(--warning)",
              color: "var(--warning)",
            }}
          >
            <AlertTriangle size={15} strokeWidth={1.75} />
            <span className="hidden xl:inline">{t.stopConflicts}</span>
          </button>
        )}

        <button
          type="button"
          aria-label="Minimize"
          onClick={() => void windowMinimize()}
          className="ui-target-44 w-11 h-11 rounded-xl cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
          style={{ color: "var(--text-secondary)" }}
        >
          <Minus size={16} strokeWidth={1.75} />
        </button>
        <button
          type="button"
          aria-label="Maximize"
          onClick={() => void windowToggleMaximize()}
          className="ui-target-44 w-11 h-11 rounded-xl cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
          style={{ color: "var(--text-secondary)" }}
        >
          <Square size={14} strokeWidth={1.75} />
        </button>
        <button
          type="button"
          aria-label="Close"
          onClick={() => void windowClose()}
          className="ui-target-44 w-11 h-11 rounded-xl cursor-pointer transition-colors hover:bg-[var(--danger-soft)] hover:text-[var(--danger)]"
          style={{ color: "var(--text-secondary)" }}
        >
          <X size={17} strokeWidth={1.75} />
        </button>
      </div>
    </header>
  );
};

interface SidebarNavProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  lang: Lang;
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
    <aside className="hero-sidebar hidden md:flex w-[240px] shrink-0 m-3 mr-0 p-3.5 flex-col justify-between">
      <div className="space-y-4">
        {/* Stacked brand + Service status (single source when sidebar is open) */}
        <div className="flex items-center gap-3 px-1.5 pt-1">
          <img
            src="/logo-icon.png"
            alt="rgb4all"
            className="w-11 h-11 rounded-xl object-contain shrink-0"
          />
          <div className="flex flex-col justify-center leading-tight min-w-0">
            <span className="text-base font-bold tracking-tight truncate">rgb4all</span>
            <span
              className="inline-flex items-center gap-1.5 mt-1 text-xs font-medium"
              style={{ color: serviceLive ? "var(--success)" : "var(--danger)" }}
            >
              <span
                className="w-2 h-2 rounded-full shrink-0"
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
                className="w-full min-h-[44px] px-3 rounded-xl text-sm font-semibold flex items-center justify-between gap-2 cursor-pointer transition-colors hover:bg-[var(--bg-hover)]"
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
                    className="text-[11px] px-2 py-0.5 rounded-full border shrink-0"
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

      {/* Footer: version only (language switcher lives in Settings) */}
      <div
        className="pt-3 mt-3 border-t px-2"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div className="text-xs font-mono truncate" style={{ color: "var(--text-muted)" }}>
          v{cleanVer} · x64
        </div>
      </div>
    </aside>
  );
};
