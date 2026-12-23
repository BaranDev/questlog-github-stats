"use client";

import { m } from "@/i18n";

const SUN = "M4 0h1v1h-1zM1 1h1v1h-1zM7 1h1v1h-1zM3 2h3v1h-3zM2 3h5v3h-5zM0 4h1v1h-1zM8 4h1v1h-1zM3 6h3v1h-3zM1 7h1v1h-1zM7 7h1v1h-1zM4 8h1v1h-1z";
const MOON = "M3 0h3v1h-3zM2 1h3v1h-3zM1 2h3v1h-3zM1 3h3v2h-3zM1 5h4v1h-4zM8 5h1v1h-1zM2 6h7v1h-7zM3 7h5v1h-5zM4 8h3v1h-3z";

/** Turns the whole site, its paintings and its cards from day to night and back (TIME in app/layout.tsx). */
export default function TimeSwitch() {
  const flip = () => {
    const set = document.documentElement.dataset.time;
    const night = set ? set === "night" : matchMedia("(prefers-color-scheme: dark)").matches;
    (window as unknown as { questlogTime: (t: string) => void }).questlogTime(night ? "day" : "night");
  };
  return (
    <button type="button" className="time" onClick={flip} aria-label={m.site.nav.time} title={m.site.nav.time}>
      {(["sun", "moon"] as const).map((name) => (
        <svg key={name} className={name} viewBox="0 0 9 9" shapeRendering="crispEdges" aria-hidden="true">
          <path d={name === "sun" ? SUN : MOON} fill="var(--gold)" stroke="var(--ink)" strokeWidth="1.6" paintOrder="stroke" />
        </svg>
      ))}
    </button>
  );
}
