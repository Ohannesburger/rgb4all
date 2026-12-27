import React from "react";
import {
  BatteryCharging,
  Cpu,
  Fan,
  Home,
  Moon,
  Palette,
  Power,
  Settings,
  Sun,
  Monitor,
} from "lucide-react";
import { Lang, strings } from "../lib/i18n";

export type NavTab = "rgb" | "devices" | "battery" | "fan" | "home" | "settings";
export type ThemeMode = "system" | "dark" | "light";

interface TopBarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  lang: Lang;
  onToggleLang: () => void;
  theme: ThemeMode;
  onCycleTheme: () => void;
  masterPower: boolean;
  onTogglePower: () => void;
  onBlackout: () => void;
  serviceLive: boolean;
  batteryInstalled: boolean;
  fanInstalled: boolean;
  haInstalled: boolean;
  version: string;
}

export const TopBar: React.FC<TopBarProps> = ({
  activeTab,
  onSelectTab,
  lang,
  onToggleLang,
  theme,
  onCycleTheme,
  masterPower,
  onTogglePower,
  onBlackout,
  serviceLive,
  batteryInstalled,
  fanInstalled,
  haInstalled,
  version,
}) => {
  const t = strings[lang];
  const cleanVer = version.replace(/^v/i, "");

  const tabs: Array<{
    id: NavTab;
    label: string;
    icon: React.ReactNode;
    uninstalled?: boolean;
  }> = [
    { id: "rgb", label: t.navRgb, icon: <Palette size={15} /> },
    { id: "devices", label: t.navDevices, icon: <Cpu size={15} /> },
    {
      id: "battery",
      label: t.navBattery,
      icon: <BatteryCharging size={15} />,
      uninstalled: !batteryInstalled,
    },
    {
      id: "fan",
      label: t.navFan,
      icon: <Fan size={15} />,
      uninstalled: !fanInstalled,
    },
    {
      id: "home",
      label: t.navHome,
      icon: <Home size={15} />,
      uninstalled: !haInstalled,
    },
  ];

  const themeIcon =
    theme === "dark" ? <Moon size={14} /> : theme === "light" ? <Sun size={14} /> : <Monitor size={14} />;

  return (
    <header
      className="h-14 shrink-0 px-4 flex items-center justify-between border-b"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-hairline)",
      }}
    >
      {/* Left: Brand + top tabs */}
      <div className="flex items-center gap-5">
        <div className="flex items-center gap-2.5 pr-2">
          <img
            src="/logo-icon.png"
            alt="rgb4all"
            className="w-8 h-8 rounded-lg object-contain"
          />
          <div className="leading-tight">
            <div className="text-sm font-semibold tracking-tight">rgb4all</div>
            <div className="text-[10px]" style={{ color: "var(--text-secondary)" }}>
              v{cleanVer}
            </div>
          </div>
        </div>

        <nav className="flex items-center gap-1">
          {tabs.map((tab) => {
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                onClick={() => onSelectTab(tab.id)}
                className="px-3 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 transition-colors cursor-pointer hover:bg-[var(--bg-elevated)]"
                style={{
                  backgroundColor: active ? "var(--accent-soft)" : undefined,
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
                    className="w-1.5 h-1.5 rounded-full"
                    style={{ backgroundColor: "var(--text-muted)" }}
                  />
                )}
              </button>
            );
          })}
        </nav>
      </div>

      {/* Right: Service status + quick actions */}
      <div className="flex items-center gap-2">
        <span
          className="hidden sm:inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11px] font-medium border"
          style={{
            borderColor: "var(--border-hairline)",
            color: serviceLive ? "var(--success)" : "var(--danger)",
          }}
        >
          <span
            className="w-1.5 h-1.5 rounded-full"
            style={{ backgroundColor: serviceLive ? "var(--success)" : "var(--danger)" }}
          />
          {serviceLive ? t.serviceLive : t.serviceOffline}
        </span>

        <button
          onClick={onTogglePower}
          className="px-3 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer transition-colors"
          style={{
            backgroundColor: masterPower ? "var(--accent)" : "var(--bg-elevated)",
            color: masterPower ? "#ffffff" : "var(--text-primary)",
          }}
        >
          <Power size={13} />
          <span>{masterPower ? t.powerOn : t.powerOff}</span>
        </button>

        <button
          onClick={onBlackout}
          className="px-2.5 py-1.5 rounded-lg text-xs font-medium cursor-pointer border transition-colors hover:bg-[var(--bg-hover)]"
          style={{
            backgroundColor: "var(--bg-elevated)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-primary)",
          }}
        >
          {t.blackout}
        </button>

        <button
          onClick={onCycleTheme}
          title={t.themeLabel}
          className="p-2 rounded-lg cursor-pointer border transition-colors hover:bg-[var(--bg-hover)]"
          style={{
            backgroundColor: "var(--bg-elevated)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-secondary)",
          }}
        >
          {themeIcon}
        </button>

        <button
          onClick={onToggleLang}
          className="px-2.5 py-1.5 rounded-lg text-[11px] font-semibold cursor-pointer border transition-colors hover:bg-[var(--bg-hover)]"
          style={{
            backgroundColor: "var(--bg-elevated)",
            borderColor: "var(--border-hairline)",
            color: "var(--text-primary)",
          }}
        >
          {lang.toUpperCase()}
        </button>

        <button
          onClick={() => onSelectTab("settings")}
          className="px-2.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer border transition-colors"
          style={{
            backgroundColor: activeTab === "settings" ? "var(--accent-soft)" : "var(--bg-elevated)",
            borderColor: activeTab === "settings" ? "var(--accent)" : "var(--border-hairline)",
            color: activeTab === "settings" ? "var(--accent-hover)" : "var(--text-primary)",
          }}
        >
          <Settings size={14} />
          <span>{t.navSettings}</span>
        </button>
      </div>
    </header>
  );
};
