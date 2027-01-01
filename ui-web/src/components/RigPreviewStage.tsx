import React, { useState } from "react";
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
 * Interactive hardware schematic preview with HeroUI hover highlight & component badge:
 * - "isometric": enlarged brandless 3D tower case, headset, unbranded mouse, mechanical keyboard + connector lines.
 * - "minimal": clean flat 2D schematic.
 */
export const RigPreviewStage: React.FC<RigPreviewStageProps> = ({
  devices,
  masterPower,
  previewStyle = "isometric",
  onSelectKind,
}) => {
  const [hoveredPart, setHoveredPart] = useState<string | null>(null);

  const cooler = colorForKinds(devices, ["Cooler"], masterPower);
  const memory = colorForKinds(devices, ["Memory"], masterPower);
  const gpu = colorForKinds(devices, ["Gpu"], masterPower);
  const mobo = colorForKinds(devices, ["Motherboard"], masterPower);
  const headset = colorForKinds(devices, ["Headset"], masterPower);
  const mouse = colorForKinds(devices, ["Mouse"], masterPower);
  const keyboard = colorForKinds(devices, ["Keyboard"], masterPower);

  const stroke = (s: { color: RgbColor; active: boolean }, id: string) =>
    hoveredPart === id ? "var(--accent)" : s.active ? rgbToCss(s.color) : "var(--svg-stroke)";
  const fillGlow = (s: { color: RgbColor; active: boolean }, id: string, op = 0.25) =>
    hoveredPart === id
      ? "var(--accent-soft)"
      : s.active
        ? `rgba(${s.color.r}, ${s.color.g}, ${s.color.b}, ${op})`
        : "var(--bg-elevated)";
  const partStyle = (id: string, colorRgb: RgbColor, isActive: boolean): React.CSSProperties => {
    const isHov = hoveredPart === id;
    const glowColor = isHov
      ? "var(--accent)"
      : isActive
        ? `rgba(${colorRgb.r}, ${colorRgb.g}, ${colorRgb.b}, 0.7)`
        : "transparent";
    return {
      transition: "filter 160ms ease, opacity 160ms ease",
      filter: isHov ? `drop-shadow(0 0 8px ${glowColor})` : undefined,
      opacity: hoveredPart && !isHov ? 0.78 : 1,
    };
  };

  if (previewStyle === "minimal") {
    return (
      <div className="w-full h-full flex flex-col items-center justify-center gap-2">
        <svg
          viewBox="0 0 340 460"
          className="w-full max-w-[380px] max-h-[460px] h-auto mx-auto select-none"
          role="img"
          aria-label="Live Hardware Preview"
        >
          <g
            className="cursor-pointer"
            style={partStyle("Motherboard", mobo.color, mobo.active)}
            onMouseEnter={() => setHoveredPart("Motherboard")}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={() => onSelectKind("Motherboard")}
          >
            <rect
              x="44"
              y="12"
              width="252"
              height="204"
              rx="18"
              fill="var(--svg-shell)"
              stroke={stroke(mobo, "Motherboard")}
              strokeWidth={hoveredPart === "Motherboard" || mobo.active ? 2.4 : 1.6}
            />
            {[94, 170, 246].map((cx) => (
              <g
                key={cx}
                style={partStyle("Cooler", cooler.color, cooler.active)}
                onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Cooler"); }}
                onMouseLeave={() => setHoveredPart(null)}
                onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
              >
                <circle cx={cx} cy="48" r="22" fill={fillGlow(cooler, "Cooler", 0.22)} stroke={stroke(cooler, "Cooler")} strokeWidth="2.2" />
                <circle cx={cx} cy="48" r="7" fill={stroke(cooler, "Cooler")} />
              </g>
            ))}
            <circle
              cx="116"
              cy="118"
              r="24"
              fill={fillGlow(cooler, "Cooler", 0.28)}
              stroke={stroke(cooler, "Cooler")}
              strokeWidth="2.6"
              style={partStyle("Cooler", cooler.color, cooler.active)}
              onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Cooler"); }}
              onMouseLeave={() => setHoveredPart(null)}
              onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
            />
            <g
              style={partStyle("Memory", memory.color, memory.active)}
              onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Memory"); }}
              onMouseLeave={() => setHoveredPart(null)}
              onClick={(e) => { e.stopPropagation(); onSelectKind("Memory"); }}
            >
              {[174, 192, 210, 228].map((x) => (
                <rect
                  key={x}
                  x={x}
                  y="90"
                  width="11"
                  height="52"
                  rx="3"
                  fill={fillGlow(memory, "Memory", 0.5)}
                  stroke={stroke(memory, "Memory")}
                  strokeWidth="1.6"
                />
              ))}
            </g>
            <g
              style={partStyle("Gpu", gpu.color, gpu.active)}
              onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Gpu"); }}
              onMouseLeave={() => setHoveredPart(null)}
              onClick={(e) => { e.stopPropagation(); onSelectKind("Gpu"); }}
            >
              <rect
                x="72"
                y="162"
                width="196"
                height="34"
                rx="8"
                fill={fillGlow(gpu, "Gpu", 0.28)}
                stroke={stroke(gpu, "Gpu")}
                strokeWidth="2.2"
              />
              <line x1="86" y1="171" x2="254" y2="171" stroke={stroke(gpu, "Gpu")} strokeWidth="3.2" strokeLinecap="round" />
            </g>
            <text x="170" y="209" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
              PC CASE
            </text>
          </g>

          <g
            className="cursor-pointer"
            style={partStyle("Headset", headset.color, headset.active)}
            onMouseEnter={() => setHoveredPart("Headset")}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={() => onSelectKind("Headset")}
          >
            <rect x="34" y="232" width="124" height="114" rx="14" fill="var(--bg-elevated)" stroke={hoveredPart === "Headset" ? "var(--accent)" : "var(--border-hairline)"} strokeWidth="1.4" />
            <path d="M68 294 C68 256 124 256 124 294" fill="none" stroke={stroke(headset, "Headset")} strokeWidth="6" strokeLinecap="round" />
            <rect x="60" y="286" width="16" height="32" rx="7" fill={fillGlow(headset, "Headset", 0.35)} stroke={stroke(headset, "Headset")} strokeWidth="2" />
            <rect x="116" y="286" width="16" height="32" rx="7" fill={fillGlow(headset, "Headset", 0.35)} stroke={stroke(headset, "Headset")} strokeWidth="2" />
            <text x="96" y="337" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
              HEADSET
            </text>
          </g>

          <g
            className="cursor-pointer"
            style={partStyle("Mouse", mouse.color, mouse.active)}
            onMouseEnter={() => setHoveredPart("Mouse")}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={() => onSelectKind("Mouse")}
          >
            <rect x="182" y="232" width="124" height="114" rx="14" fill="var(--bg-elevated)" stroke={hoveredPart === "Mouse" ? "var(--accent)" : "var(--border-hairline)"} strokeWidth="1.4" />
            <path
              d="M244 248 C226 248 220 264 220 282 L220 300 C220 314 230 322 244 322 C258 322 268 314 268 300 L268 282 C268 264 262 248 244 248 Z"
              fill="var(--svg-shell)"
              stroke={stroke(mouse, "Mouse")}
              strokeWidth="2"
            />
            <rect x="241" y="260" width="6" height="16" rx="3" fill={stroke(mouse, "Mouse")} />
            <text x="244" y="337" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
              MOUSE
            </text>
          </g>

          <g
            className="cursor-pointer"
            style={partStyle("Keyboard", keyboard.color, keyboard.active)}
            onMouseEnter={() => setHoveredPart("Keyboard")}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={() => onSelectKind("Keyboard")}
          >
            <rect
              x="24"
              y="362"
              width="292"
              height="86"
              rx="14"
              fill="var(--svg-shell)"
              stroke={stroke(keyboard, "Keyboard")}
              strokeWidth={hoveredPart === "Keyboard" || keyboard.active ? 2.4 : 1.6}
            />
            {[0, 1, 2].map((r) =>
              Array.from({ length: 13 }).map((_, c) => (
                <rect
                  key={`${r}-${c}`}
                  x={42 + c * 20}
                  y={375 + r * 16}
                  width="15"
                  height="11"
                  rx="2.5"
                  fill={fillGlow(keyboard, "Keyboard", 0.25)}
                  stroke={stroke(keyboard, "Keyboard")}
                  strokeWidth="0.9"
                />
              )),
            )}
            <rect x="112" y="424" width="116" height="11" rx="3" fill={fillGlow(keyboard, "Keyboard", 0.35)} stroke={stroke(keyboard, "Keyboard")} strokeWidth="1.1" />
          </g>
        </svg>
        <div className="h-5 text-[11px] font-mono" style={{ color: hoveredPart ? "var(--accent)" : "var(--text-muted)" }}>
          {hoveredPart ? `Inspect: ${hoveredPart}` : ""}
        </div>
      </div>
    );
  }

  // Default: Enlarged Brandless Isometric Hardware Schematic with HeroUI Hover Glow
  return (
    <div className="w-full h-full flex flex-col items-center justify-center gap-2">
      <svg
        viewBox="0 0 440 460"
        className="w-full max-w-[460px] max-h-[460px] h-auto mx-auto select-none"
        role="img"
        aria-label="Live Hardware Preview"
      >
        {/* Subtle Connector Lines */}
        <g stroke="var(--border-hairline)" strokeWidth="1.2" fill="none">
          <path d="M126 116 L68 116 L68 164" />
          <circle cx="68" cy="164" r="2.5" fill="var(--text-muted)" />
          <path d="M314 116 L372 116 L372 164" />
          <circle cx="372" cy="164" r="2.5" fill="var(--text-muted)" />
          <path d="M68 282 L68 346 L104 346" />
          <circle cx="104" cy="346" r="2.5" fill="var(--text-muted)" />
          <path d="M372 282 L372 346 L336 346" />
          <circle cx="336" cy="346" r="2.5" fill="var(--text-muted)" />
        </g>

        {/* Top-Center: Large Isometric Tower Case (True Parallel Projection) */}
        <g
          className="cursor-pointer"
          style={partStyle("Motherboard", mobo.color, mobo.active)}
          onMouseEnter={() => setHoveredPart("Motherboard")}
          onMouseLeave={() => setHoveredPart(null)}
          onClick={() => onSelectKind("Motherboard")}
        >
          {/* Top Exhaust Panel */}
          <polygon
            points="126,46 196,20 314,44 244,70"
            fill="var(--bg-surface)"
            stroke={stroke(mobo, "Motherboard")}
            strokeWidth="1.4"
            strokeLinejoin="round"
          />
          {/* Left Glass Side Panel */}
          <polygon
            points="126,46 244,70 244,258 126,234"
            fill="var(--svg-shell)"
            stroke={stroke(mobo, "Motherboard")}
            strokeWidth={hoveredPart === "Motherboard" || mobo.active ? 2.2 : 1.6}
            strokeLinejoin="round"
          />
          {/* Right Front Mesh Panel */}
          <polygon
            points="244,70 314,44 314,232 244,258"
            fill="var(--bg-elevated)"
            stroke={stroke(mobo, "Motherboard")}
            strokeWidth={hoveredPart === "Motherboard" || mobo.active ? 2.2 : 1.6}
            strokeLinejoin="round"
          />
          {/* Top Exhaust Fans (2x) */}
          <g
            style={partStyle("Cooler", cooler.color, cooler.active)}
            onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Cooler"); }}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
          >
            <ellipse cx="195" cy="46" rx="18" ry="6.5" fill={fillGlow(cooler, "Cooler", 0.35)} stroke={stroke(cooler, "Cooler")} strokeWidth="1.6" />
            <ellipse cx="242" cy="39" rx="18" ry="6.5" fill={fillGlow(cooler, "Cooler", 0.35)} stroke={stroke(cooler, "Cooler")} strokeWidth="1.6" />
          </g>
          {/* Front 3x RGB Intake Fans */}
          <g
            style={partStyle("Cooler", cooler.color, cooler.active)}
            onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Cooler"); }}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
          >
            {[98, 154, 210].map((cy) => (
              <g key={cy}>
                <ellipse cx="279" cy={cy} rx="21" ry="22" fill={fillGlow(cooler, "Cooler", 0.25)} stroke={stroke(cooler, "Cooler")} strokeWidth="2.2" />
                <ellipse cx="279" cy={cy} rx="7" ry="8" fill={stroke(cooler, "Cooler")} />
              </g>
            ))}
          </g>
          {/* Rear Exhaust Fan */}
          <ellipse
            cx="146"
            cy="104"
            rx="13"
            ry="17"
            fill={fillGlow(cooler, "Cooler", 0.28)}
            stroke={stroke(cooler, "Cooler")}
            strokeWidth="1.8"
            style={partStyle("Cooler", cooler.color, cooler.active)}
            onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Cooler"); }}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
          />
          {/* Interior AIO Pump (Large Hit Target) */}
          <circle
            cx="184"
            cy="128"
            r="16"
            fill={fillGlow(cooler, "Cooler", 0.38)}
            stroke={stroke(cooler, "Cooler")}
            strokeWidth="2.4"
            style={partStyle("Cooler", cooler.color, cooler.active)}
            onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Cooler"); }}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={(e) => { e.stopPropagation(); onSelectKind("Cooler"); }}
          />
          {/* Interior RAM DIMMs (Large Hit Target) */}
          <g
            style={partStyle("Memory", memory.color, memory.active)}
            onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Memory"); }}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={(e) => { e.stopPropagation(); onSelectKind("Memory"); }}
          >
            <rect x="205" y="96" width="28" height="54" fill="transparent" />
            {[208, 216, 224, 232].map((x, i) => (
              <line
                key={x}
                x1={x}
                y1={102 + i * 1.4}
                x2={x}
                y2={146 + i * 1.4}
                stroke={stroke(memory, "Memory")}
                strokeWidth="3.2"
                strokeLinecap="round"
              />
            ))}
          </g>
          {/* Interior GPU Bar (Large Hit Target) */}
          <g
            style={partStyle("Gpu", gpu.color, gpu.active)}
            onMouseEnter={(e) => { e.stopPropagation(); setHoveredPart("Gpu"); }}
            onMouseLeave={() => setHoveredPart(null)}
            onClick={(e) => { e.stopPropagation(); onSelectKind("Gpu"); }}
          >
            <polygon
              points="142,168 228,186 228,208 142,190"
              fill={fillGlow(gpu, "Gpu", 0.35)}
              stroke={stroke(gpu, "Gpu")}
              strokeWidth="2"
              strokeLinejoin="round"
            />
            <line x1="148" y1="179" x2="222" y2="195" stroke={stroke(gpu, "Gpu")} strokeWidth="3" strokeLinecap="round" />
          </g>
          <text x="220" y="276" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
            TOWER CASE
          </text>
        </g>

        {/* Middle-Left: Detailed Gaming Headset (Brandless) */}
        <g
          className="cursor-pointer"
          style={partStyle("Headset", headset.color, headset.active)}
          onMouseEnter={() => setHoveredPart("Headset")}
          onMouseLeave={() => setHoveredPart(null)}
          onClick={() => onSelectKind("Headset")}
        >
          <path d="M34 222 C34 176 102 176 102 222" fill="none" stroke={stroke(headset, "Headset")} strokeWidth="6" strokeLinecap="round" />
          <path d="M42 210 C44 186 92 186 94 210" fill="none" stroke="var(--svg-shell)" strokeWidth="2.5" strokeLinecap="round" />
          <rect x="25" y="216" width="18" height="36" rx="8" fill={fillGlow(headset, "Headset", 0.3)} stroke={stroke(headset, "Headset")} strokeWidth="2" />
          <rect x="30" y="223" width="8" height="22" rx="4" fill="none" stroke={stroke(headset, "Headset")} strokeWidth="1.2" />
          <rect x="93" y="216" width="18" height="36" rx="8" fill={fillGlow(headset, "Headset", 0.3)} stroke={stroke(headset, "Headset")} strokeWidth="2" />
          <rect x="98" y="223" width="8" height="22" rx="4" fill="none" stroke={stroke(headset, "Headset")} strokeWidth="1.2" />
          <path d="M34 250 Q38 264 58 265" fill="none" stroke={stroke(headset, "Headset")} strokeWidth="2" strokeLinecap="round" />
          <text x="68" y="282" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
            HEADSET
          </text>
        </g>

        {/* Middle-Right: Ergonomic Gaming Mouse (Strictly Brandless - Zero Logo) */}
        <g
          className="cursor-pointer"
          style={partStyle("Mouse", mouse.color, mouse.active)}
          onMouseEnter={() => setHoveredPart("Mouse")}
          onMouseLeave={() => setHoveredPart(null)}
          onClick={() => onSelectKind("Mouse")}
        >
          <path
            d="M372 178 C354 178 346 196 346 216 L344 242 C344 258 356 268 372 268 C388 268 400 258 400 242 L398 216 C398 196 390 178 372 178 Z"
            fill="var(--svg-shell)"
            stroke={stroke(mouse, "Mouse")}
            strokeWidth="2"
          />
          <path d="M348 210 Q372 214 396 210" fill="none" stroke={stroke(mouse, "Mouse")} strokeWidth="1.2" />
          <line x1="372" y1="179" x2="372" y2="212" stroke={stroke(mouse, "Mouse")} strokeWidth="1.2" />
          <rect x="369" y="188" width="6" height="15" rx="3" fill={fillGlow(mouse, "Mouse", 0.5)} stroke={stroke(mouse, "Mouse")} strokeWidth="1.5" />
          <path d="M351 222 L351 246" stroke={stroke(mouse, "Mouse")} strokeWidth="2.2" strokeLinecap="round" />
          <path d="M393 222 L393 246" stroke={stroke(mouse, "Mouse")} strokeWidth="2.2" strokeLinecap="round" />
          <text x="372" y="284" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
            MOUSE
          </text>
        </g>

        {/* Bottom: Full-Layout Mechanical Keyboard */}
        <g
          className="cursor-pointer"
          style={partStyle("Keyboard", keyboard.color, keyboard.active)}
          onMouseEnter={() => setHoveredPart("Keyboard")}
          onMouseLeave={() => setHoveredPart(null)}
          onClick={() => onSelectKind("Keyboard")}
        >
          <rect
            x="48"
            y="306"
            width="344"
            height="110"
            rx="14"
            fill="var(--svg-shell)"
            stroke={stroke(keyboard, "Keyboard")}
            strokeWidth={hoveredPart === "Keyboard" || keyboard.active ? 2.4 : 1.7}
          />
          {[0, 1, 2, 3].map((r) =>
            Array.from({ length: 12 }).map((_, c) => (
              <rect
                key={`m-${r}-${c}`}
                x={62 + c * 18}
                y={320 + r * 17}
                width="14"
                height="12"
                rx="2.4"
                fill={fillGlow(keyboard, "Keyboard", 0.25)}
                stroke={stroke(keyboard, "Keyboard")}
                strokeWidth="0.9"
              />
            )),
          )}
          {[0, 1, 2, 3].map((r) =>
            Array.from({ length: 4 }).map((_, c) => (
              <rect
                key={`n-${r}-${c}`}
                x={300 + c * 19}
                y={320 + r * 17}
                width="15"
                height="12"
                rx="2.4"
                fill={fillGlow(keyboard, "Keyboard", 0.25)}
                stroke={stroke(keyboard, "Keyboard")}
                strokeWidth="0.9"
              />
            )),
          )}
          <rect
            x="110"
            y="388"
            width="126"
            height="13"
            rx="3"
            fill={fillGlow(keyboard, "Keyboard", 0.35)}
            stroke={stroke(keyboard, "Keyboard")}
            strokeWidth="1.2"
          />
          <text x="220" y="434" textAnchor="middle" fontSize="9.5" fill="var(--text-muted)" fontFamily="var(--font-mono)">
            MECHANICAL KEYBOARD
          </text>
        </g>
      </svg>
      <div className="h-5 text-[11px] font-mono" style={{ color: hoveredPart ? "var(--accent)" : "var(--text-muted)" }}>
        {hoveredPart ? `Inspect: ${hoveredPart}` : ""}
      </div>
    </div>
  );
};
