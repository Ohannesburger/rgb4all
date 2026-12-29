import React from "react";
import { DeviceKind, DeviceSnapshot, RgbColor, rgbToCss } from "../lib/api";

export type PreviewStyle = "isometric" | "minimal";

interface RigPreviewStageProps {
  devices: DeviceSnapshot[];
  masterPower: boolean;
  previewStyle?: PreviewStyle;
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
 * Interactive hardware schematic preview:
 * - "isometric": detailed brandless 3D tower case, gaming headset, unbranded gaming mouse, mechanical keyboard + connector lines.
 * - "minimal": clean flat 2D schematic.
 */
export const RigPreviewStage: React.FC<RigPreviewStageProps> = ({
  devices,
  masterPower,
  previewStyle = "isometric",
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

  if (previewStyle === "minimal") {
    return (
      <svg
        viewBox="0 0 320 420"
        className="w-full max-w-[300px] mx-auto select-none"
        role="img"
        aria-label="Live Hardware Preview"
      >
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
          {[92, 160, 228].map((cx) => (
            <g key={cx} onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}>
              <circle cx={cx} cy="44" r="18" fill={fillGlow(cooler, 0.2)} stroke={stroke(cooler)} strokeWidth="2" />
              <circle cx={cx} cy="44" r="6" fill={stroke(cooler)} />
            </g>
          ))}
          <circle
            cx="120"
            cy="100"
            r="20"
            fill={fillGlow(cooler, 0.28)}
            stroke={stroke(cooler)}
            strokeWidth="2.5"
            onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
          />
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
            <line x1="88" y1="145" x2="232" y2="145" stroke={stroke(gpu)} strokeWidth="3" strokeLinecap="round" />
          </g>
          <text x="160" y="177" textAnchor="middle" fontSize="9" fill="var(--text-muted)" fontFamily="var(--font-mono)">
            PC CASE
          </text>
        </g>

        <g className="cursor-pointer" onClick={() => onSelectKind("Headset")}>
          <rect x="30" y="200" width="116" height="108" rx="14" fill="var(--bg-elevated)" stroke="var(--border-hairline)" strokeWidth="1.2" />
          <path d="M62 260 C62 224 114 224 114 260" fill="none" stroke={stroke(headset)} strokeWidth="6" strokeLinecap="round" />
          <rect x="54" y="252" width="16" height="32" rx="7" fill={fillGlow(headset, 0.35)} stroke={stroke(headset)} strokeWidth="2" />
          <rect x="106" y="252" width="16" height="32" rx="7" fill={fillGlow(headset, 0.35)} stroke={stroke(headset)} strokeWidth="2" />
          <text x="88" y="300" textAnchor="middle" fontSize="9" fill="var(--text-muted)" fontFamily="var(--font-mono)">
            HEADSET
          </text>
        </g>

        <g className="cursor-pointer" onClick={() => onSelectKind("Mouse")}>
          <rect x="174" y="200" width="116" height="108" rx="14" fill="var(--bg-elevated)" stroke="var(--border-hairline)" strokeWidth="1.2" />
          <path
            d="M232 216 C214 216 208 232 208 250 L208 268 C208 282 218 290 232 290 C246 290 256 282 256 268 L256 250 C256 232 250 216 232 216 Z"
            fill="var(--svg-shell)"
            stroke={stroke(mouse)}
            strokeWidth="2"
          />
          <rect x="229" y="228" width="6" height="16" rx="3" fill={stroke(mouse)} />
          <text x="232" y="300" textAnchor="middle" fontSize="9" fill="var(--text-muted)" fontFamily="var(--font-mono)">
            MOUSE
          </text>
        </g>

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
          <rect x="104" y="383" width="112" height="10" rx="3" fill={fillGlow(keyboard, 0.35)} stroke={stroke(keyboard)} strokeWidth="1.1" />
        </g>
      </svg>
    );
  }

  // Default: Detailed Brandless Isometric Hardware Schematic
  return (
    <svg
      viewBox="0 0 420 400"
      className="w-full max-w-[390px] mx-auto select-none"
      role="img"
      aria-label="Live Hardware Preview"
    >
      {/* Subtle Connector Lines */}
      <g stroke="var(--border-hairline)" strokeWidth="1.2" fill="none">
        <path d="M132 108 L78 108 L78 134" />
        <circle cx="78" cy="134" r="2.5" fill="var(--text-muted)" />
        <path d="M294 108 L342 108 L342 134" />
        <circle cx="342" cy="134" r="2.5" fill="var(--text-muted)" />
        <path d="M78 242 L78 296 L108 296" />
        <circle cx="108" cy="296" r="2.5" fill="var(--text-muted)" />
        <path d="M342 242 L342 296 L312 296" />
        <circle cx="312" cy="296" r="2.5" fill="var(--text-muted)" />
      </g>

      {/* Top-Center: Isometric Tower Case (True Parallel Projection) */}
      <g className="cursor-pointer" onClick={() => onSelectKind("Motherboard")}>
        {/* Top Exhaust Panel */}
        <polygon
          points="142,48 200,28 286,46 228,66"
          fill="var(--bg-surface)"
          stroke={stroke(mobo)}
          strokeWidth="1.2"
          strokeLinejoin="round"
        />
        {/* Left Glass Side Panel */}
        <polygon
          points="142,48 228,66 228,212 142,194"
          fill="var(--svg-shell)"
          stroke={stroke(mobo)}
          strokeWidth={mobo.active ? 2 : 1.5}
          strokeLinejoin="round"
        />
        {/* Right Front Mesh Panel */}
        <polygon
          points="228,66 286,46 286,192 228,212"
          fill="var(--bg-elevated)"
          stroke={stroke(mobo)}
          strokeWidth={mobo.active ? 2 : 1.5}
          strokeLinejoin="round"
        />
        {/* Top Exhaust Fans (2x) */}
        <g onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}>
          <ellipse cx="195" cy="49" rx="14" ry="5" fill={fillGlow(cooler, 0.35)} stroke={stroke(cooler)} strokeWidth="1.4" />
          <ellipse cx="232" cy="43" rx="14" ry="5" fill={fillGlow(cooler, 0.35)} stroke={stroke(cooler)} strokeWidth="1.4" />
        </g>
        {/* Front 3x RGB Intake Fans */}
        <g onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}>
          {[88, 132, 176].map((cy) => (
            <g key={cy}>
              <ellipse cx="257" cy={cy} rx="17" ry="18" fill={fillGlow(cooler, 0.25)} stroke={stroke(cooler)} strokeWidth="2" />
              <ellipse cx="257" cy={cy} rx="5.5" ry="6.5" fill={stroke(cooler)} />
            </g>
          ))}
        </g>
        {/* Rear Exhaust Fan */}
        <ellipse
          cx="158"
          cy="94"
          rx="10"
          ry="13"
          fill={fillGlow(cooler, 0.28)}
          stroke={stroke(cooler)}
          strokeWidth="1.6"
          onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
        />
        {/* Interior AIO Pump */}
        <circle
          cx="188"
          cy="112"
          r="11"
          fill={fillGlow(cooler, 0.35)}
          stroke={stroke(cooler)}
          strokeWidth="2"
          onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
        />
        {/* Interior RAM DIMMs */}
        <g onClick={(e) => { e.stopPropagation(); onSelectKind("Memory"); }}>
          {[205, 211, 217].map((x, i) => (
            <line
              key={x}
              x1={x}
              y1={94 + i * 1.2}
              x2={x}
              y2={126 + i * 1.2}
              stroke={stroke(memory)}
              strokeWidth="2.4"
              strokeLinecap="round"
            />
          ))}
        </g>
        {/* Interior GPU Bar */}
        <g onClick={(e) => { e.stopPropagation(); onSelectKind("Gpu"); }}>
          <polygon
            points="154,142 218,155 218,171 154,158"
            fill={fillGlow(gpu, 0.35)}
            stroke={stroke(gpu)}
            strokeWidth="1.8"
            strokeLinejoin="round"
          />
          <line x1="158" y1="150" x2="214" y2="162" stroke={stroke(gpu)} strokeWidth="2.4" strokeLinecap="round" />
        </g>
        <text x="214" y="229" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
          TOWER CASE
        </text>
      </g>

      {/* Middle-Left: Detailed Gaming Headset (Brandless) */}
      <g className="cursor-pointer" onClick={() => onSelectKind("Headset")}>
        {/* Headband */}
        <path
          d="M44 190 C44 146 112 146 112 190"
          fill="none"
          stroke={stroke(headset)}
          strokeWidth="6"
          strokeLinecap="round"
        />
        <path
          d="M52 178 C54 156 102 156 104 178"
          fill="none"
          stroke="var(--svg-shell)"
          strokeWidth="2.5"
          strokeLinecap="round"
        />
        {/* Left & Right Earcups */}
        <rect x="35" y="184" width="18" height="36" rx="8" fill={fillGlow(headset, 0.3)} stroke={stroke(headset)} strokeWidth="2" />
        <rect x="40" y="191" width="8" height="22" rx="4" fill="none" stroke={stroke(headset)} strokeWidth="1.2" />
        <rect x="103" y="184" width="18" height="36" rx="8" fill={fillGlow(headset, 0.3)} stroke={stroke(headset)} strokeWidth="2" />
        <rect x="108" y="191" width="8" height="22" rx="4" fill="none" stroke={stroke(headset)} strokeWidth="1.2" />
        {/* Mic Boom */}
        <path d="M44 218 Q48 232 68 233" fill="none" stroke={stroke(headset)} strokeWidth="2" strokeLinecap="round" />
        <text x="78" y="250" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
          HEADSET
        </text>
      </g>

      {/* Middle-Right: Ergonomic Gaming Mouse (Strictly Brandless - Zero Logo) */}
      <g className="cursor-pointer" onClick={() => onSelectKind("Mouse")}>
        <path
          d="M342 146 C324 146 316 164 316 184 L314 210 C314 226 326 236 342 236 C358 236 370 226 370 210 L368 184 C368 164 360 146 342 146 Z"
          fill="var(--svg-shell)"
          stroke={stroke(mouse)}
          strokeWidth="2"
        />
        {/* Button Split & Scroll Wheel */}
        <path d="M318 178 Q342 182 366 178" fill="none" stroke={stroke(mouse)} strokeWidth="1.2" />
        <line x1="342" y1="147" x2="342" y2="180" stroke={stroke(mouse)} strokeWidth="1.2" />
        <rect x="339" y="156" width="6" height="15" rx="3" fill={fillGlow(mouse, 0.5)} stroke={stroke(mouse)} strokeWidth="1.5" />
        {/* Side Edge Glow Strips (No Brand Emblem) */}
        <path d="M321 190 L321 214" stroke={stroke(mouse)} strokeWidth="2" strokeLinecap="round" />
        <path d="M363 190 L363 214" stroke={stroke(mouse)} strokeWidth="2" strokeLinecap="round" />
        <text x="342" y="252" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
          MOUSE
        </text>
      </g>

      {/* Bottom: Full-Layout Mechanical Keyboard */}
      <g className="cursor-pointer" onClick={() => onSelectKind("Keyboard")}>
        <rect
          x="52"
          y="272"
          width="316"
          height="102"
          rx="12"
          fill="var(--svg-shell)"
          stroke={stroke(keyboard)}
          strokeWidth={keyboard.active ? 2.2 : 1.6}
        />
        {/* Main Key Matrix */}
        {[0, 1, 2, 3].map((r) =>
          Array.from({ length: 12 }).map((_, c) => (
            <rect
              key={`m-${r}-${c}`}
              x={64 + c * 17}
              y={284 + r * 16}
              width="13"
              height="11"
              rx="2.2"
              fill={fillGlow(keyboard, 0.25)}
              stroke={stroke(keyboard)}
              strokeWidth="0.85"
            />
          )),
        )}
        {/* Numpad Cluster */}
        {[0, 1, 2, 3].map((r) =>
          Array.from({ length: 4 }).map((_, c) => (
            <rect
              key={`n-${r}-${c}`}
              x={284 + c * 18}
              y={284 + r * 16}
              width="14"
              height="11"
              rx="2.2"
              fill={fillGlow(keyboard, 0.25)}
              stroke={stroke(keyboard)}
              strokeWidth="0.85"
            />
          )),
        )}
        {/* Spacebar */}
        <rect
          x="108"
          y="348"
          width="116"
          height="12"
          rx="3"
          fill={fillGlow(keyboard, 0.35)}
          stroke={stroke(keyboard)}
          strokeWidth="1.2"
        />
        <text x="210" y="390" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
          MECHANICAL KEYBOARD
        </text>
      </g>
    </svg>
  );
};
