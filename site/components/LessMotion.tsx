"use client";

import { useEffect } from "react";

/** For readers who asked for less motion: every moving card on the site is held at its first frame. The frame is put
 * over the picture with CSS, so its address, and the switch between day and night, stay as they are. */
export default function LessMotion() {
  useEffect(() => {
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const hold = (img: HTMLImageElement) => {
      if (!img.naturalWidth || new URL(img.currentSrc, location.href).origin !== location.origin) return;
      const c = document.createElement("canvas");
      c.width = img.naturalWidth;
      c.height = img.naturalHeight;
      c.getContext("2d")?.drawImage(img, 0, 0);
      img.style.content = `url(${c.toDataURL()})`;
    };
    const loaded = (e: Event) => e.target instanceof HTMLImageElement && hold(e.target);
    for (const img of document.images) if (img.complete) hold(img);
    document.addEventListener("load", loaded, true);
    return () => document.removeEventListener("load", loaded, true);
  }, []);
  return null;
}
