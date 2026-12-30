export const REPO = "https://github.com/BaranDev/questlog-github-stats";
import snapped from "./snapped.json";
import { m } from "@/i18n";

export const DEMO_USER = "BaranDev";
/** The primary host; questlog.cevdetbaran.com still answers too. */
export const HOST = "https://questlog.cc";
/** A card's Markdown the way the site hands it out: a click on it opens the site instead of the bare picture. */
/** Where a click on somebody's card leads: the site, which then says whose card it was. */
export const siteLink = (user: string, origin = HOST) => (user ? `${origin}/?u=${user}` : origin);
export const cardLine = (alt: string, url: string, link = HOST) => `[![${alt}](${url})](${link})`;

/** The picture a page shows when its link is shared: its scene, the brand, what the page is and a button. Raise the number when
 * the pictures change, or chats and social sites keep the old ones. */
export const ogImages = (page: string, alt: string) => [{ url: `/static/og/${page}.png?v=2`, width: 1200, height: 630, alt }];

export type Widget = "stats" | "languages" | "streak" | "visitors" | "forest" | "quests";
/** The cards that come in every scene, and those with one painting of their own. */
export const SCENE_WIDGETS = ["stats", "languages", "streak"] as const;
/** Comes in every scene too, but nobody needs it beside the other three, so the pages that show those leave it out. */
export const COUNTER = "visitors" as const;
export const OWN_WIDGETS = ["forest", "quests"] as const;
export const WIDGETS: Widget[] = [...SCENE_WIDGETS, COUNTER, ...OWN_WIDGETS];
export const hasOwnPainting = (w: string) => (OWN_WIDGETS as readonly string[]).includes(w);

export const THEMES = [
  {
    id: "forest",
    name: m.catalog.themes.forest.name,
    cover: "forest",
    blurb: m.catalog.themes.forest.blurb,
    scenes: ["forest", "forest-autumn", "forest-misty", "forest-moonlit"],
  },
  {
    id: "castle",
    name: m.catalog.themes.castle.name,
    cover: "castle-aurora",
    blurb: m.catalog.themes.castle.blurb,
    scenes: ["castle", "castle-aurora", "castle-sky", "castle-storm"],
  },
  {
    id: "cozy",
    name: m.catalog.themes.cozy.name,
    cover: "witch-cottage",
    blurb: m.catalog.themes.cozy.blurb,
    scenes: ["fairy-garden", "witch-cottage", "cloud-kingdom", "rose-garden"],
  },
  {
    id: "scholarly",
    name: m.catalog.themes.scholarly.name,
    cover: "observatory",
    blurb: m.catalog.themes.scholarly.blurb,
    scenes: ["royal-library", "war-room", "guild-hall", "observatory"],
  },
];

export const SCENES = THEMES.flatMap((t) => t.scenes);


/** What a card is called on this site. */
export const cardName = (w: Widget): string => m.catalog.cards[w];
/** What a card is called in the text a README shows when images are off. */
export const cardAlt = (w: Widget): string => m.catalog.alts[w];

/** A scene's name: "forest-autumn" is "Forest autumn". A scene the dictionary does not know is named after its id. */
export function sceneName(scene: string): string {
  const known = (m.catalog.scenes as Record<string, string>)[scene];
  if (known) return known;
  const s = scene.replace(/-/g, " ");
  return s[0].toUpperCase() + s.slice(1);
}

/** The painted banners at /decorations/<name>: an example title (the divider has none) and the painting's height
 * on the 320-wide card grid. */
export const DECORATIONS = [
  { name: "reading-nook", label: m.catalog.decorations["reading-nook"], title: "About Me", h: 128 },
  { name: "workbench", label: m.catalog.decorations["workbench"], title: "Technical Skills", h: 128 },
  { name: "raven-moon", label: m.catalog.decorations["raven-moon"], title: "Projects", h: 128 },
  { name: "enchanted-clearing", label: m.catalog.decorations["enchanted-clearing"], title: "Get In Touch", h: 128 },
  { name: "crystal-owl", label: m.catalog.decorations["crystal-owl"], title: "Learning Focus", h: 128 },
  { name: "forest-divider", label: m.catalog.decorations["forest-divider"], title: "", h: 80 },
  { name: "forest-footer", label: m.catalog.decorations["forest-footer"], title: "", h: 80 },
] as const;

export const decorationLabel = (name: string) => DECORATIONS.find((d) => d.name === name)?.label ?? (SCENES.includes(name) ? sceneName(name) : name);

/** A live card of the demo profile on this host. A card with its own painting has no use for the scene. */
export function card(w: Widget, scene: string, extra = ""): string {
  return `/${w}?user=${DEMO_USER}${hasOwnPainting(w) ? "" : `&scene=${scene}`}${extra}`;
}

/** A scene with its fire burning, its creatures about and no words on it. */
export const scenery = (scene: string, time: "day" | "night", still = false) =>
  `/demo/streak?scene=${scene}&streak=60&hide=title,current,best,total,goal&time=${time}&scale=1&mark=off${still ? "&animate=false" : "&movement=on"}`;

/** The site's own WebP copy of a card, drawn by scripts/snap_cards.py so the site never asks the card server for one.
 * "/stats?user=x&scene=y" is cards/stats.user=x,scene=y.webp; a character a file name can't hold becomes ~ and its hex
 * bytes (":" is ~3A). The version changes on every redraw so browsers and Cloudflare fetch the new files. */
export function snap(url: string): string {
  const [path, query = ""] = url.slice(1).split(/\?(.*)/s);
  const safe = (part: string) =>
    part.replace(/[^A-Za-z0-9=._-]/g, (c) => Array.from(new TextEncoder().encode(c), (b) => `~${b.toString(16).toUpperCase().padStart(2, "0")}`).join(""));
  const name = path.replace("/", "_") + (query ? `.${query.split("&").map(safe).join(",")}` : "");
  return `/static/cards/${name}.webp?v=${snapped.version}`;
}
