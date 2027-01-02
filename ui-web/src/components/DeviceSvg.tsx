import React from "react";
import { DeviceKind, ProgrammableButtonInfo, RgbColor, rgbToCss } from "../lib/api";

interface DeviceSvgProps {
  kind: DeviceKind;
  color: RgbColor;
  enabled: boolean;
  deviceName?: string;
  zoneCount?: number;
  interactive?: boolean;
  buttons?: ProgrammableButtonInfo[];
  selectedCid?: number | null;
  onSelectCid?: (cid: number) => void;
  activeAudioZone?: string;
  onSelectAudioZone?: (zone: "headphone_eq" | "blue_voice") => void;
  thumbwheelSupported?: boolean;
  className?: string;
}

function buttonLabel(cid: number): string {
  switch (cid) {
    case 0x0052:
      return "Middle Click";
    case 0x0053:
      return "Back (B4)";
    case 0x0056:
      return "Forward (B5)";
    case 0x005b:
      return "Tilt Left";
    case 0x005d:
      return "Tilt Right";
    case 0x00c3:
      return "Gesture";
    case 0x00c4:
      return "SmartShift";
    case 0x00fd:
      return "DPI Cycle";
    default:
      return `CID 0x${cid.toString(16).toUpperCase()}`;
  }
}

export const DeviceSvg: React.FC<DeviceSvgProps> = ({
  kind,
  color,
  enabled,
  deviceName = "",
  zoneCount = 0,
  interactive = false,
  buttons = [],
  selectedCid = null,
  onSelectCid,
  activeAudioZone,
  onSelectAudioZone,
  thumbwheelSupported = false,
  className = "w-full h-full",
}) => {
  const glowColor = enabled ? rgbToCss(color) : "transparent";
  const glowStroke = enabled ? rgbToCss(color) : "var(--svg-stroke)";
  const uid = React.useId().replace(/:/g, "");

  if (kind === "Mouse") {
    const callouts = [
      { cid: 0x0052, ax: 160, ay: 86, lx: 245, ly: 72, side: "right" as const },
      { cid: 0x00fd, ax: 160, ay: 122, lx: 245, ly: 122, side: "right" as const },
      { cid: 0x00c4, ax: 160, ay: 121, lx: 245, ly: 146, side: "right" as const },
      { cid: 0x005b, ax: 152, ay: 86, lx: 75, ly: 72, side: "left" as const },
      { cid: 0x0056, ax: 118, ay: 118, lx: 75, ly: 118, side: "left" as const },
      { cid: 0x0053, ax: 116, ay: 146, lx: 75, ly: 158, side: "left" as const },
      { cid: 0x00c3, ax: 112, ay: 184, lx: 75, ly: 198, side: "left" as const },
      { cid: 0x005d, ax: 168, ay: 86, lx: 245, ly: 186, side: "right" as const },
    ];
    const activeCallouts = interactive
      ? callouts.filter((c) => buttons.some((b) => b.cid === c.cid))
      : [];

    return (
      <svg viewBox="0 0 320 260" className={className}>
        <defs>
          <filter id={`glow-${uid}`} x="-40%" y="-40%" width="180%" height="180%">
            <feGaussianBlur stdDeviation="5" result="blur" />
            <feMerge>
              <feMergeNode in="blur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>

        <path
          d="M160 32 C122 32 106 62 106 112 L106 178 C106 218 130 232 160 232 C190 232 214 218 214 178 L214 112 C214 62 198 32 160 32 Z"
          fill="var(--svg-shell)"
          stroke="var(--svg-stroke)"
          strokeWidth="2"
        />
        <path d="M110 102 Q160 108 210 102" fill="none" stroke="var(--svg-stroke)" strokeWidth="1.4" />
        <line x1="160" y1="34" x2="160" y2="104" stroke="var(--svg-stroke)" strokeWidth="1.4" />
        <rect
          x="153"
          y="58"
          width="14"
          height="36"
          rx="6"
          fill="var(--bg-elevated)"
          stroke={glowStroke}
          strokeWidth="1.8"
          filter={enabled ? `url(#glow-${uid})` : undefined}
        />
        <rect x="155" y="114" width="10" height="14" rx="3" fill="var(--bg-elevated)" stroke="var(--svg-stroke)" strokeWidth="1.2" />
        <rect x="108" y="110" width="6" height="22" rx="2" fill="var(--bg-elevated)" stroke="var(--svg-stroke)" strokeWidth="1.2" />
        <rect x="108" y="138" width="6" height="22" rx="2" fill="var(--bg-elevated)" stroke="var(--svg-stroke)" strokeWidth="1.2" />
        {thumbwheelSupported && (
          <rect
            x="99"
            y="112"
            width="6"
            height="34"
            rx="3"
            fill="var(--accent-soft)"
            stroke="var(--accent)"
            strokeWidth="1.4"
          />
        )}
        <circle
          cx="160"
          cy="178"
          r="13"
          fill={enabled ? glowColor : "none"}
          fillOpacity={enabled ? 0.35 : 0}
          stroke={glowStroke}
          strokeWidth="2"
          filter={enabled ? `url(#glow-${uid})` : undefined}
        />

        {/* Interactive leader callouts */}
        {activeCallouts.map((c) => {
          const isSel = selectedCid === c.cid;
          const stroke = isSel ? "var(--accent)" : "var(--svg-stroke)";
          return (
            <g
              key={c.cid}
              onClick={() => onSelectCid?.(c.cid)}
              style={{ cursor: "pointer" }}
            >
              <polyline
                points={`${c.ax},${c.ay} ${c.lx},${c.ly}`}
                fill="none"
                stroke={stroke}
                strokeWidth={isSel ? 2 : 1.2}
              />
              <circle cx={c.ax} cy={c.ay} r="3.5" fill={isSel ? "var(--accent)" : "var(--text-secondary)"} />
              <rect
                x={c.side === "left" ? 4 : c.lx}
                y={c.ly - 13}
                width="70"
                height="26"
                rx="6"
                fill="var(--bg-surface)"
                stroke={isSel ? "var(--accent)" : "var(--border-strong)"}
                strokeWidth={isSel ? 1.8 : 1}
              />
              <text
                x={c.side === "left" ? 39 : c.lx + 35}
                y={c.ly + 4}
                textAnchor="middle"
                fontSize="10"
                fontWeight={isSel ? "600" : "500"}
                fill="var(--text-primary)"
              >
                {buttonLabel(c.cid)}
              </text>
            </g>
          );
        })}
      </svg>
    );
  }

  if (kind === "Keyboard") {
    return (
      <svg viewBox="0 0 320 200" className={className}>
        <defs>
          <filter id={`glow-${uid}`} x="-30%" y="-30%" width="160%" height="160%">
            <feGaussianBlur stdDeviation="4" result="blur" />
            <feMerge>
              <feMergeNode in="blur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>
        <rect
          x="22"
          y="42"
          width="276"
          height="116"
          rx="12"
          fill="var(--svg-shell)"
          stroke={enabled ? glowStroke : "var(--svg-stroke)"}
          strokeWidth="2"
          filter={enabled ? `url(#glow-${uid})` : undefined}
        />
        {[0, 1, 2, 3].map((row) =>
          Array.from({ length: 12 }).map((_, col) => (
            <rect
              key={`${row}-${col}`}
              x={34 + col * 21}
              y={56 + row * 19}
              width="17"
              height="14"
              rx="3"
              fill="var(--bg-elevated)"
              stroke={enabled ? glowStroke : "var(--svg-stroke)"}
              strokeOpacity={enabled ? 0.65 : 0.7}
              strokeWidth="1"
            />
          )),
        )}
        <rect
          x="96"
          y="132"
          width="112"
          height="14"
          rx="3"
          fill="var(--bg-elevated)"
          stroke={enabled ? glowStroke : "var(--svg-stroke)"}
          strokeWidth="1.2"
        />
        {interactive &&
          buttons.slice(0, 6).map((b, idx) => {
            const isSel = selectedCid === b.cid;
            const label =
              b.cid >= 0xd1 && b.cid <= 0xd6
                ? `G${b.cid - 0xd0}`
                : `CID 0x${b.cid.toString(16).toUpperCase()}`;
            const kx = 42 + idx * 42;
            const ky = 56;
            const lx = 34 + idx * 46;
            const ly = 18;
            return (
              <g
                key={b.cid}
                onClick={() => onSelectCid?.(b.cid)}
                style={{ cursor: "pointer" }}
              >
                <line
                  x1={kx}
                  y1={ky}
                  x2={lx + 20}
                  y2={ly + 16}
                  stroke={isSel ? "var(--accent)" : "var(--svg-stroke)"}
                  strokeWidth={isSel ? 2 : 1.2}
                />
                <circle
                  cx={kx}
                  cy={ky}
                  r="3.5"
                  fill={isSel ? "var(--accent)" : "var(--text-secondary)"}
                />
                <rect
                  x={lx}
                  y={ly - 4}
                  width="40"
                  height="20"
                  rx="5"
                  fill="var(--bg-surface)"
                  stroke={isSel ? "var(--accent)" : "var(--border-strong)"}
                  strokeWidth={isSel ? 1.8 : 1}
                />
                <text
                  x={lx + 20}
                  y={ly + 9}
                  textAnchor="middle"
                  fontSize="9"
                  fontWeight={isSel ? "700" : "500"}
                  fill="var(--text-primary)"
                >
                  {label}
                </text>
              </g>
            );
          })}
      </svg>
    );
  }

  if (kind === "Headset") {
    return (
      <svg viewBox="0 0 320 240" className={className}>
        <defs>
          <filter id={`glow-${uid}`} x="-30%" y="-30%" width="160%" height="160%">
            <feGaussianBlur stdDeviation="5" result="blur" />
            <feMerge>
              <feMergeNode in="blur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>
        <path
          d="M84 134 C84 68 118 36 160 36 C202 36 236 68 236 134"
          fill="none"
          stroke="var(--svg-stroke)"
          strokeWidth="12"
          strokeLinecap="round"
        />
        <rect
          x="64"
          y="120"
          width="36"
          height="64"
          rx="14"
          fill="var(--svg-shell)"
          stroke={glowStroke}
          strokeWidth="2.5"
          filter={enabled ? `url(#glow-${uid})` : undefined}
        />
        <rect
          x="220"
          y="120"
          width="36"
          height="64"
          rx="14"
          fill="var(--svg-shell)"
          stroke={glowStroke}
          strokeWidth="2.5"
          filter={enabled ? `url(#glow-${uid})` : undefined}
        />
        <path d="M84 180 Q96 206 136 206" fill="none" stroke="var(--svg-stroke)" strokeWidth="4" strokeLinecap="round" />
        {onSelectAudioZone && (
          <>
            <g
              onClick={() => onSelectAudioZone("headphone_eq")}
              style={{ cursor: "pointer" }}
            >
              <line
                x1={256}
                y1={148}
                x2={278}
                y2={122}
                stroke={activeAudioZone === "headphone_eq" ? "var(--accent)" : "var(--svg-stroke)"}
                strokeWidth={activeAudioZone === "headphone_eq" ? 2 : 1.2}
              />
              <circle
                cx={256}
                cy={148}
                r={4.5}
                fill={activeAudioZone === "headphone_eq" ? "var(--accent)" : "var(--svg-shell)"}
                stroke="var(--accent)"
                strokeWidth="1.5"
              />
              <rect
                x={208}
                y={88}
                width={106}
                height={24}
                rx={12}
                fill={activeAudioZone === "headphone_eq" ? "var(--accent)" : "var(--bg-elevated)"}
                stroke="var(--accent)"
                strokeWidth="1.2"
              />
              <text
                x={261}
                y={104}
                textAnchor="middle"
                fontSize="10"
                fontWeight="700"
                fill={activeAudioZone === "headphone_eq" ? "#05111d" : "var(--text-primary)"}
              >
                Output EQ
              </text>
            </g>
            <g
              onClick={() => onSelectAudioZone("blue_voice")}
              style={{ cursor: "pointer" }}
            >
              <line
                x1={136}
                y1={206}
                x2={176}
                y2={212}
                stroke={activeAudioZone === "blue_voice" ? "var(--accent)" : "var(--svg-stroke)"}
                strokeWidth={activeAudioZone === "blue_voice" ? 2 : 1.2}
              />
              <circle
                cx={136}
                cy={206}
                r={4.5}
                fill={activeAudioZone === "blue_voice" ? "var(--accent)" : "var(--svg-shell)"}
                stroke="var(--accent)"
                strokeWidth="1.5"
              />
              <rect
                x={178}
                y={199}
                width={110}
                height={24}
                rx={12}
                fill={activeAudioZone === "blue_voice" ? "var(--accent)" : "var(--bg-elevated)"}
                stroke="var(--accent)"
                strokeWidth="1.2"
              />
              <text
                x={233}
                y={215}
                textAnchor="middle"
                fontSize="10"
                fontWeight="700"
                fill={activeAudioZone === "blue_voice" ? "#05111d" : "var(--text-primary)"}
              >
                Blue VO!CE
              </text>
            </g>
          </>
        )}
        {interactive &&
          buttons.slice(0, 4).map((b, idx) => {
            const isSel = selectedCid === b.cid;
            const label = `CID 0x${b.cid.toString(16).toUpperCase()}`;
            const ay = 132 + idx * 14;
            const ly = 112 + idx * 28;
            return (
              <g
                key={b.cid}
                onClick={() => onSelectCid?.(b.cid)}
                style={{ cursor: "pointer" }}
              >
                <line
                  x1={64}
                  y1={ay}
                  x2={48}
                  y2={ly}
                  stroke={isSel ? "var(--accent)" : "var(--svg-stroke)"}
                  strokeWidth={isSel ? 2 : 1.2}
                />
                <circle
                  cx={64}
                  cy={ay}
                  r="3.5"
                  fill={isSel ? "var(--accent)" : "var(--text-secondary)"}
                />
                <rect
                  x={4}
                  y={ly - 11}
                  width="46"
                  height="22"
                  rx="5"
                  fill="var(--bg-surface)"
                  stroke={isSel ? "var(--accent)" : "var(--border-strong)"}
                  strokeWidth={isSel ? 1.8 : 1}
                />
                <text
                  x={27}
                  y={ly + 3}
                  textAnchor="middle"
                  fontSize="8.5"
                  fontWeight={isSel ? "700" : "500"}
                  fill="var(--text-primary)"
                >
                  {label.slice(0, 8)}
                </text>
              </g>
            );
          })}
      </svg>
    );
  }

  if (kind === "Gpu") {
    return (
      <svg viewBox="0 0 320 200" className={className}>
        <defs>
          <filter id={`glow-${uid}`} x="-30%" y="-30%" width="160%" height="160%">
            <feGaussianBlur stdDeviation="4" result="blur" />
            <feMerge>
              <feMergeNode in="blur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>
        <rect x="26" y="48" width="268" height="104" rx="10" fill="var(--svg-shell)" stroke="var(--svg-stroke)" strokeWidth="2" />
        <line
          x1="44"
          y1="56"
          x2="276"
          y2="56"
          stroke={glowStroke}
          strokeWidth="4"
          strokeLinecap="round"
          filter={enabled ? `url(#glow-${uid})` : undefined}
        />
        {[82, 160, 238].map((cx) => (
          <g key={cx}>
            <circle cx={cx} cy="104" r="30" fill="var(--bg-elevated)" stroke="var(--svg-stroke)" strokeWidth="1.6" />
            <circle
              cx={cx}
              cy="104"
              r="9"
              fill={enabled ? glowColor : "var(--svg-shell)"}
              fillOpacity={enabled ? 0.5 : 1}
              stroke={glowStroke}
              strokeWidth="1.5"
            />
          </g>
        ))}
      </svg>
    );
  }

  if (kind === "Cooler") {
    return (
      <svg viewBox="0 0 260 220" className={className}>
        <defs>
          <filter id={`glow-${uid}`} x="-30%" y="-30%" width="160%" height="160%">
            <feGaussianBlur stdDeviation="5" result="blur" />
            <feMerge>
              <feMergeNode in="blur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>
        <circle cx="130" cy="110" r="68" fill="var(--svg-shell)" stroke="var(--svg-stroke)" strokeWidth="2" />
        <circle
          cx="130"
          cy="110"
          r="50"
          fill="var(--bg-elevated)"
          stroke={glowStroke}
          strokeWidth="3.5"
          filter={enabled ? `url(#glow-${uid})` : undefined}
        />
        <circle cx="130" cy="110" r="24" fill="var(--svg-shell)" stroke="var(--svg-stroke)" strokeWidth="1.5" />
      </svg>
    );
  }

  if (kind === "Memory") {
    const dimmMatch = deviceName.match(/(\d+)\s*DIMM/i);
    const stickCount = Math.max(
      1,
      Math.min(4, dimmMatch ? Number(dimmMatch[1]) : zoneCount > 0 && zoneCount <= 4 ? zoneCount : 2),
    );
    const gap = 36;
    const width = 22;
    const totalW = (stickCount - 1) * gap + width;
    const startX = 140 - totalW / 2;

    return (
      <svg viewBox="0 0 280 200" className={className}>
        <defs>
          <filter id={`glow-${uid}`} x="-30%" y="-30%" width="160%" height="160%">
            <feGaussianBlur stdDeviation="4" result="blur" />
            <feMerge>
              <feMergeNode in="blur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>
        {Array.from({ length: stickCount }).map((_, idx) => {
          const x = startX + idx * gap;
          return (
            <g key={x}>
              <rect x={x} y="32" width={width} height="136" rx="4" fill="var(--svg-shell)" stroke="var(--svg-stroke)" strokeWidth="1.6" />
              <rect
                x={x + 4}
                y="36"
                width={width - 8}
                height="28"
                rx="2"
                fill={enabled ? glowColor : "var(--bg-elevated)"}
                fillOpacity={enabled ? 0.8 : 1}
                filter={enabled ? `url(#glow-${uid})` : undefined}
              />
            </g>
          );
        })}
      </svg>
    );
  }

  if (kind === "Gamepad") {
    return (
      <svg viewBox="0 0 320 220" className={className}>
        <path
          d="M78 72 C52 72 38 118 44 162 C48 182 68 186 84 166 L108 140 L212 140 L236 166 C252 186 272 182 276 162 C282 118 268 72 242 72 Z"
          fill="var(--svg-shell)"
          stroke={enabled ? glowStroke : "var(--svg-stroke)"}
          strokeWidth="2"
        />
        <circle cx="104" cy="106" r="14" fill="var(--bg-elevated)" stroke="var(--svg-stroke)" strokeWidth="1.5" />
        <circle cx="216" cy="106" r="14" fill="var(--bg-elevated)" stroke="var(--svg-stroke)" strokeWidth="1.5" />
        <circle cx="160" cy="102" r="8" fill={enabled ? glowColor : "var(--bg-elevated)"} stroke={glowStroke} strokeWidth="1.5" />
      </svg>
    );
  }

  return (
    <svg viewBox="0 0 260 220" className={className}>
      <rect
        x="48"
        y="34"
        width="164"
        height="152"
        rx="12"
        fill="var(--svg-shell)"
        stroke={enabled ? glowStroke : "var(--svg-stroke)"}
        strokeWidth="2"
      />
      <rect x="86" y="70" width="88" height="68" rx="8" fill="var(--bg-elevated)" stroke="var(--svg-stroke)" strokeWidth="1.5" />
      <circle cx="130" cy="104" r="16" fill={enabled ? glowColor : "none"} fillOpacity={0.35} stroke={glowStroke} strokeWidth="2" />
    </svg>
  );
};
