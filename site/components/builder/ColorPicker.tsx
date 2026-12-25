"use client";

import { useEffect, useRef, useState } from "react";
import { m } from "@/i18n";
import s from "./builder.module.css";

/** Hue in degrees, saturation and brightness in percent. */
type Hsv = [h: number, s: number, v: number];

const START: Hsv = [45, 60, 100];
const clamp = (n: number, max: number) => Math.max(0, Math.min(max, n));

export function toHex([h, sat, v]: Hsv) {
  const f = (n: number) => {
    const k = (n + h / 60) % 6;
    return Math.round(2.55 * v * (1 - (sat / 100) * clamp(Math.min(k, 4 - k), 1)))
      .toString(16)
      .padStart(2, "0");
  };
  return (f(5) + f(3) + f(1)).toUpperCase();
}

export function toHsv(hex: string): Hsv {
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const v = Math.max(r, g, b);
  const d = v - Math.min(r, g, b);
  const h = !d ? 0 : v === r ? ((g - b) / d + 6) % 6 : v === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h * 60, v ? (d / v) * 100 : 0, v * 100];
}

type Props = {
  id: string;
  label: string;
  value: string;
  /** `done` once the pointer lets go or a ready color is pressed. */
  onChange: (hex: string, done?: boolean) => void;
};

/** A field of saturation and brightness, a hue bar and named colors. `value` is six hex digits, or nothing. The
 * system's own picker is not used: on Windows its choice did not always reach the page. */
export default function ColorPicker({ id, label, value, onChange }: Props) {
  const [hsv, setHsv] = useState<Hsv>(() => (value ? toHsv(value) : START));
  // a color from outside moves the marks; our own does not, as gray and black say nothing about the hue
  useEffect(() => {
    setHsv((now) => (value && toHex(now) !== value ? toHsv(value) : now));
  }, [value]);
  const area = useRef<HTMLDivElement>(null);
  const all = useRef<HTMLDivElement>(null);
  // it opens under its field, which can be the last thing on a small screen
  useEffect(() => all.current?.scrollIntoView({ block: "nearest" }), []);
  const [h, sat, v] = hsv;
  const set = (next: Hsv) => {
    setHsv(next);
    onChange(toHex(next));
  };
  const release = () => onChange(toHex(hsv), true);
  const point = (e: React.PointerEvent) => {
    const r = area.current!.getBoundingClientRect();
    set([h, clamp((e.clientX - r.left) / r.width, 1) * 100, 100 - clamp((e.clientY - r.top) / r.height, 1) * 100]);
  };
  const key = (e: React.KeyboardEvent) => {
    const n = e.shiftKey ? 10 : 1;
    const to: Record<string, [number, number]> = {
      ArrowRight: [n, 0],
      ArrowLeft: [-n, 0],
      ArrowUp: [0, n],
      ArrowDown: [0, -n],
      PageUp: [0, 10],
      PageDown: [0, -10],
      Home: [-100, 0],
      End: [100, 0],
    };
    const d = to[e.key];
    if (!d) return;
    e.preventDefault();
    set([h, clamp(Math.round(sat) + d[0], 100), clamp(Math.round(v) + d[1], 100)]);
  };
  const t = m.builderParts.colorPicker;
  return (
    <div ref={all} id={id} className={s.picker} role="group" aria-label={label}>
      <div className={s.pickerMix}>
        <div
          ref={area}
          className={s.pickerArea}
          style={{ "--hue": `hsl(${h} 100% 50%)` } as React.CSSProperties}
          onPointerDown={(e) => {
            e.currentTarget.setPointerCapture(e.pointerId);
            point(e);
          }}
          onPointerMove={(e) => e.currentTarget.hasPointerCapture(e.pointerId) && point(e)}
          onPointerUp={release}
        >
          <span
            className={s.pickerMark}
            style={{ left: `${sat}%`, top: `${100 - v}%`, background: `#${toHex(hsv)}` }}
            role="slider"
            tabIndex={0}
            aria-label={t.shade}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(sat)}
            aria-valuetext={t.shadeValue(Math.round(sat), Math.round(v))}
            onKeyDown={key}
          />
        </div>
        <input
          type="range"
          className={s.pickerHue}
          min={0}
          max={359}
          value={Math.round(h) % 360}
          onChange={(e) => set([Number(e.target.value), sat, v])}
          onPointerUp={release}
          aria-label={t.hue}
        />
      </div>
      <div className={s.swatches} role="group" aria-label={t.ready}>
        {t.colors.map(([name, hex]) => (
          <button
            key={hex}
            type="button"
            className={s.swatch}
            style={{ background: `#${hex}` }}
            aria-label={name}
            aria-pressed={value === hex}
            title={name}
            onClick={() => {
              setHsv(toHsv(hex));
              onChange(hex, true);
            }}
          />
        ))}
      </div>
    </div>
  );
}
