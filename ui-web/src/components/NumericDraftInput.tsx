import React, { useEffect, useState } from "react";

interface NumericDraftInputProps {
  value: number;
  min?: number;
  max?: number;
  step?: number;
  onCommit: (next: number) => void;
  className?: string;
  style?: React.CSSProperties;
  ariaLabel?: string;
}

/**
 * Uncontrolled-while-focused numeric input:
 * - Lets users clear, type multi-digit numbers freely, and use Up/Down arrows smoothly.
 * - Only clamps & commits on Enter, Blur, or explicit ArrowUp/ArrowDown step.
 */
export const NumericDraftInput: React.FC<NumericDraftInputProps> = ({
  value,
  min,
  max,
  step = 1,
  onCommit,
  className = "",
  style,
  ariaLabel,
}) => {
  const [draft, setDraft] = useState<string>(String(value));
  const [focused, setFocused] = useState(false);

  useEffect(() => {
    if (!focused) {
      setDraft(String(value));
    }
  }, [value, focused]);

  function clampVal(n: number): number {
    let out = n;
    if (min !== undefined) out = Math.max(min, out);
    if (max !== undefined) out = Math.min(max, out);
    return out;
  }

  function commitRaw(raw: string) {
    const parsed = Number(raw.trim());
    if (!Number.isFinite(parsed) || raw.trim() === "") {
      setDraft(String(value));
      return;
    }
    const clamped = clampVal(parsed);
    setDraft(String(clamped));
    if (clamped !== value) {
      onCommit(clamped);
    }
  }

  return (
    <input
      type="text"
      inputMode="numeric"
      aria-label={ariaLabel}
      value={draft}
      onFocus={(e) => {
        setFocused(true);
        e.currentTarget.select();
      }}
      onBlur={() => {
        setFocused(false);
        commitRaw(draft);
      }}
      onChange={(e) => {
        const cleaned = e.target.value.replace(/[^0-9.-]/g, "");
        setDraft(cleaned);
      }}
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          commitRaw(draft);
          e.currentTarget.blur();
        } else if (e.key === "Escape") {
          setDraft(String(value));
          e.currentTarget.blur();
        } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
          e.preventDefault();
          const base = Number.isFinite(Number(draft)) && draft.trim() !== "" ? Number(draft) : value;
          const next = clampVal(base + (e.key === "ArrowUp" ? step : -step));
          setDraft(String(next));
          if (next !== value) onCommit(next);
        }
      }}
      className={className}
      style={style}
    />
  );
};
