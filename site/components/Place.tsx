import type { ReactNode } from "react";
import Nav from "./Nav";
import { scenery, snap } from "./data";

const DARK = "(prefers-color-scheme: dark)";
const STILL = "(prefers-reduced-motion: reduce)";

/** The top of every page: the painting of the place the page is in, with the site's nav and the page's title set on it
 * like the words of a card. The rest of the page takes its colors from the place (app/places.css). */
export default function Place({ scene, art, title, at, className = "", children }: {
  scene: string;
  /** Another painting than the scene's own: a folder with day.webp, night.webp and both standing still. */
  art?: string;
  title: ReactNode;
  at?: string;
  className?: string;
  children?: ReactNode;
}) {
  const painting = (time: "day" | "night", still = false) => (art ? `${art}/${time}${still ? "-still" : ""}.webp` : snap(scenery(scene, time, still)));
  return (
    <header className={`place ${className}`} data-place={scene} data-art={art && ""}>
      <picture className="place-art pix">
        <source media={`${STILL} and ${DARK}`} srcSet={painting("night", true)} suppressHydrationWarning />
        <source media={STILL} srcSet={painting("day", true)} />
        <source media={DARK} srcSet={painting("night")} suppressHydrationWarning />
        <img src={painting("day")} width={320} height={128} alt="" fetchPriority="high" />
      </picture>
      <div className="place-in">
        <Nav at={at} />
        <div>
          <h1 className="sign">{title}</h1>
          {children}
        </div>
      </div>
    </header>
  );
}
