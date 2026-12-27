// Cards of other services in a README, and the questlog card that shows the same numbers. The builder offers the swap
// only for pictures that do not load, so a card that works is left alone.
import { LOGIN, findSpots, linkAll, replaceSpot, type Card, type Spot } from "./cards";
import type { Widget } from "../data";

export type Rival = { spot: Spot; urls: string[] };

const STATS_KEYS = ["stars", "commits", "prs", "issues"];

/** The questlog card for another service's address, or null when there is none. */
export function rivalCard(src: string, origin: string): Card | null {
  let u: URL;
  try {
    u = new URL(src.trim().replace(/&amp;/g, "&").replace(/^\/\//, "https://"));
  } catch {
    return null;
  }
  const q = u.searchParams;
  const user = (q.get("username") ?? q.get("user") ?? "").trim();
  if (!/^https?:$/.test(u.protocol) || !LOGIN.test(user)) return null;
  const path = u.pathname.replace(/\/+$/, "").toLowerCase();
  const hash = /^#gh-(dark|light)-mode-only$/.test(u.hash) ? u.hash : "";
  const make = (widget: Widget, params: [string, string][] = []): Card => ({
    origin,
    user,
    widget,
    scene: "forest",
    night: hash === "#gh-dark-mode-only",
    params: params.filter(([, v]) => v),
    hash,
  });
  const title = (q.get("custom_title") ?? "").trim().slice(0, 60);
  const hide = (q.get("hide") ?? "").split(",").map((h) => h.trim().toLowerCase());
  const h = u.hostname;
  if (/readme-stats|stats-extended/.test(h)) {
    if (path === "/api") return make("stats", [["title", title], ["hide", hide.filter((k) => STATS_KEYS.includes(k)).join(",")]]);
    if (path === "/api/top-langs") {
      const few = Number(q.get("langs_count") ?? 5) <= 3;
      return make("languages", [["title", title], ["hide", hide.filter(Boolean).join(",")], ["langs", few ? "3" : ""]]);
    }
    return null;
  }
  if (/summary-cards/.test(h)) {
    if (path === "/api/cards/stats") return make("stats");
    if (path === "/api/cards/most-commit-language" || path === "/api/cards/repos-per-language") return make("languages");
    return null;
  }
  if (/activity-graph/.test(h)) return make("forest");
  if (/streak/.test(h)) return make("streak", [["fire", "themed"]]);
  return null;
}

/** The other services' cards in a README that questlog has a card for. */
export function rivals(text: string, origin: string): Rival[] {
  return findSpots(text, "", (src) => rivalCard(src, origin)).map((spot) => ({ spot, urls: spot.urls.map((u) => text.slice(u.start, u.end).replace(/&amp;/g, "&")) }));
}

/** The size a card keeps: one side only, since the two services' pictures differ in shape. Cards side by side without
 * a size get one, or each would fill the line. */
function sized(spot: Spot): Spot {
  let { attrs } = spot;
  if (/\swidth\s*=/i.test(attrs)) attrs = attrs.replace(/\sheight\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'>]+)/gi, "");
  else if (!/\sheight\s*=/i.test(attrs) && spot.inline) attrs += ' width="400"';
  return { ...spot, attrs };
}

/** The text with every card whose picture is in `dead` swapped for ours. */
export function swapCards(text: string, dead: ReadonlySet<string>, origin: string, ownHost = ""): string {
  let out = text;
  for (const { spot, urls } of rivals(text, origin).reverse()) {
    if (urls.some((u) => dead.has(u))) out = replaceSpot(out, sized(spot), spot.card, spot.card.hash ? "single" : "auto");
  }
  return linkAll(out, origin, ownHost);
}
