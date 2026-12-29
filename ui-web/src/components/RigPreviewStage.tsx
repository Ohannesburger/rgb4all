import React from "react";
import { DeviceKind, DeviceSnapshot, RgbColor, rgbToCss } from "../lib/api";

interface RigPreviewStageProps {
  devices: DeviceSnapshot[];
  masterPower: boolean;
  onSelectKind: (kind: DeviceKind) => void;
}

function colorForKinds(
  devices: DeviceSnapshot[],
  kinds: DeviceKind[],
  masterPower: boolean,
): { color: RgbColor; active: boolean } {
  if (!masterPower) return { color: { r: 60, g: 66, b: 78 }, active: false };
  const match = devices.find((d) => kinds.includes(d.info.kind) && d.info.zones.length > 0);
  if (!match || !match.state.enabled) {
    return { color: { r: 70, g: 76, b: 90 }, active: false };
  }
  return { color: match.current_color, active: true };
}

/**
 * Vertical hardware schematic preview:
 *   Top:    PC Case (Cooler / RAM / GPU / Motherboard)
 *   Middle: Headset (left) + Mouse (right)
 *   Bottom: Keyboard
 */
export const RigPreviewStage: React.FC<RigPreviewStageProps> = ({
  devices,
  masterPower,
  onSelectKind,
}) => {
  const cooler = colorForKinds(devices, ["Cooler"], masterPower);
  const memory = colorForKinds(devices, ["Memory"], masterPower);
  const gpu = colorForKinds(devices, ["Gpu"], masterPower);
  const mobo = colorForKinds(devices, ["Motherboard"], masterPower);
  const headset = colorForKinds(devices, ["Headset"], masterPower);
  const mouse = colorForKinds(devices, ["Mouse"], masterPower);
  const keyboard = colorForKinds(devices, ["Keyboard"], masterPower);

  const stroke = (s: { color: RgbColor; active: boolean }) =>
    s.active ? rgbToCss(s.color) : "var(--svg-stroke)";
  const fillGlow = (s: { color: RgbColor; active: boolean }, op = 0.25) =>
    s.active ? `rgba(${s.color.r}, ${s.color.g}, ${s.color.b}, ${op})` : "var(--bg-elevated)";

  return (
    <svg
      viewBox="0 0 320 420"
      className="w-full max-w-[300px] mx-auto select-none"
      role="img"
      aria-label="Live Hardware Preview"
    >
      {/* Top: PC Case */}
      <g className="cursor-pointer" onClick={() => onSelectKind("Motherboard")}>
        <rect
          x="52"
          y="14"
          width="216"
          height="168"
          rx="16"
          fill="var(--svg-shell)"
          stroke={stroke(mobo)}
          strokeWidth={mobo.active ? 2.2 : 1.6}
        />
        {/* Radiator Fans (3x) */}
        {[92, 160, 228].map((cx) => (
          <g key={cx} onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}>
            <circle
              cx={cx}
              cy="44"
              r="18"
              fill={fillGlow(cooler, 0.2)}
              stroke={stroke(cooler)}
              strokeWidth="2"
            />
            <circle cx={cx} cy="44" r="6" fill={stroke(cooler)} />
          </g>
        ))}
        {/* AIO Pump */}
        <circle
          cx="120"
          cy="100"
          r="20"
          fill={fillGlow(cooler, 0.28)}
          stroke={stroke(cooler)}
          strokeWidth="2.5"
          onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
        />
        {/* RAM DIMMs */}
        <g onClick={(e) => { e.stopPropagation(); onSelectKind("Memory"); }}>
          {[166, 180, 194, 208].map((x) => (
            <rect
              key={x}
              x={x}
              y="76"
              width="8"
              height="44"
              rx="2.5"
              fill={fillGlow(memory, 0.5)}
              stroke={stroke(memory)}
              strokeWidth="1.4"
            />
          ))}
        </g>
        {/* GPU Bar */}
        <g onClick={(e) => { e.stopPropagation(); onSelectKind("Gpu"); }}>
          <rect
            x="76"
            y="138"
            width="168"
            height="28"
            rx="7"
            fill={fillGlow(gpu, 0.28)}
            stroke={stroke(gpu)}
            strokeWidth="2"
          />
          <line
            x1="88"
            y1="145"
            x2="232"
            y2="145"
            stroke={stroke(gpu)}
            strokeWidth="3"
            strokeLinecap="round"
          />
        </g>
        <text
          x="160"
          y="177"
          textAnchor="middle"
          fontSize="9"
          fill="var(--text-muted)"
          fontFamily="var(--font-mono)"
        >
          PC CASE
        </text>
      </g>

      {/* Middle Left: Headset */}
      <g className="cursor-pointer" onClick={() => onSelectKind("Headset")}>
        <rect
          x="30"
          y="200"
          width="116"
          height="108"
          rx="14"
          fill="var(--bg-elevated)"
          stroke="var(--border-hairline)"
          strokeWidth="1.2"
        />
        <path
          d="M62 260 C62 224 114 224 114 260"
          fill="none"
          stroke={stroke(headset)}
          strokeWidth="6"
          strokeLinecap="round"
        />
        <rect
          x="54"
          y="252"
          width="16"
          height="32"
          rx="7"
          fill={fillGlow(headset, 0.35)}
          stroke={stroke(headset)}
          strokeWidth="2"
        />
        <rect
          x="106"
          y="252"
          width="16"
          height="32"
          rx="7"
          fill={fillGlow(headset, 0.35)}
          stroke={stroke(headset)}
          strokeWidth="2"
        />
        <text
          x="88"
          y="300"
          textAnchor="middle"
          fontSize="9"
          fill="var(--text-muted)"
          fontFamily="var(--font-mono)"
        >
          HEADSET
        </text>
      </g>

      {/* Middle Right: Mouse */}
      <g className="cursor-pointer" onClick={() => onSelectKind("Mouse")}>
        <rect
          x="174"
          y="200"
          width="116"
          height="108"
          rx="14"
          fill="var(--bg-elevated)"
          stroke="var(--border-hairline)"
          strokeWidth="1.2"
        />
        <path
          d="M232 216 C214 216 208 232 208 250 L208 268 C208 282 218 290 232 290 C246 290 256 282 256 268 L256 250 C256 232 250 216 232 216 Z"
          fill="var(--svg-shell)"
          stroke={stroke(mouse)}
          strokeWidth="2"
        />
        <rect
          x="229"
          y="228"
          width="6"
          height="16"
          rx="3"
          fill={stroke(mouse)}
        />
        <circle cx="232" cy="268" r="5" fill={fillGlow(mouse, 0.6)} stroke={stroke(mouse)} strokeWidth="1.5" />
        <text
          x="232"
          y="300"
          textAnchor="middle"
          fontSize="9"
          fill="var(--text-muted)"
          fontFamily="var(--font-mono)"
        >
          MOUSE
        </text>
      </g>

      {/* Bottom: Keyboard */}
      <g className="cursor-pointer" onClick={() => onSelectKind("Keyboard")}>
        <rect
          x="24"
          y="324"
          width="272"
          height="82"
          rx="14"
          fill="var(--svg-shell)"
          stroke={stroke(keyboard)}
          strokeWidth={keyboard.active ? 2.2 : 1.6}
        />
        {[0, 1, 2].map((r) =>
          Array.from({ length: 13 }).map((_, c) => (
            <rect
              key={`${r}-${c}`}
              x={38 + c * 19}
              y={337 + r * 15}
              width="14"
              height="10"
              rx="2.5"
              fill={fillGlow(keyboard, 0.25)}
              stroke={stroke(keyboard)}
              strokeWidth="0.9"
            />
          )),
        )}
        <rect
          x="104"
          y="383"
          width="112"
          height="10"
          rx="3"
          fill={fillGlow(keyboard, 0.35)}
          stroke={stroke(keyboard)}
          strokeWidth="1.1"
        />
      </g>
    </svg>
  );
};
