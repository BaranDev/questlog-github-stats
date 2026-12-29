// Every card combination the All cards page shows, shared with the snapshot list so scripts/snap_cards.py draws each one.
import { COUNTER, DECORATIONS, OWN_WIDGETS, SCENES, SCENE_WIDGETS, THEMES, cardName, sceneName } from "./data";
import { m } from "@/i18n";

const c = m.catalog.combos;

/** The four looks every card comes in, in the order of the columns. */
export const LOOKS = [
  { time: "day", chunky: false, label: c.looks.dayFine },
  { time: "day", chunky: true, label: c.looks.dayChunky },
  { time: "night", chunky: false, label: c.looks.nightFine },
  { time: "night", chunky: true, label: c.looks.nightChunky },
] as const;

export type Look = (typeof LOOKS)[number];

/** One row of cards: what it is called and its address without the look. */
export type Row = { name: string; base: string; h: number };
export type Group = { title: string; note?: string; rows: Row[]; looks?: readonly Look[] };
/** The looks a group shows: all of them unless it names its own. */
export const looksOf = (g: Group): readonly Look[] => g.looks ?? LOOKS;

/** The sample account's streak for each fire size: no streak, 1 to 6 days, 7 to 29, 30 and more. */
const FIRES = [
  { streak: 0, label: c.fires.ashes },
  { streak: 3, label: c.fires.small },
  { streak: 14, label: c.fires.steady },
  { streak: 60, label: c.fires.bonfire },
];

const MESSAGES = [
  { kind: "placeholder", label: c.messages.placeholder },
  { kind: "quota", label: c.messages.quota },
  { kind: "unknown", label: c.messages.unknown },
  { kind: "busy", label: c.messages.busy },
  { kind: "failed", label: c.messages.failed },
  { kind: "error", label: c.messages.error },
];

export function groups(scene: string): Group[] {
  return [
    { title: cardName("stats"), rows: [{ name: cardName("stats"), base: `/demo/stats?scene=${scene}`, h: 128 }] },
    {
      title: cardName("languages"),
      rows: [
        { name: c.top5, base: `/demo/languages?scene=${scene}`, h: 128 },
        { name: c.top3, base: `/demo/languages?scene=${scene}&langs=3`, h: 128 },
      ],
    },
    {
      title: cardName("streak"),
      note: c.fireNote,
      rows: FIRES.flatMap((f) =>
        ["classic", "themed"].map((style) => ({
          name: c.fireRow(style === "themed", f.label),
          base: `/demo/streak?scene=${scene}&streak=${f.streak}${style === "themed" ? "&fire=themed" : ""}`,
          h: 128,
        })),
      ),
    },
    { title: cardName(COUNTER), note: c.counterNote, rows: [{ name: cardName(COUNTER), base: `/demo/${COUNTER}?scene=${scene}`, h: 128 }] },
    {
      title: c.movementTitle,
      note: c.movementNote,
      looks: LOOKS.filter((l) => !l.chunky),
      rows: [...SCENE_WIDGETS, COUNTER].map((w) => ({
        name: c.movementRow(cardName(w)),
        base: `/demo/${w}?scene=${scene}&movement=on${w === "streak" ? "&streak=60" : ""}`,
        h: 128,
      })),
    },
  ];
}

/** The messages read the same in every scene, so one scene shows them all. */
const MESSAGE_SCENE = "forest";
export const MESSAGE_GROUPS: Group[] = [
  {
    title: c.messagesTitle,
    note: c.messagesNote,
    rows: MESSAGES.flatMap((msg) =>
      SCENE_WIDGETS.map((w) => ({
        name: c.messageRow(cardName(w), msg.label),
        base: `/demo/message?kind=${msg.kind}&widget=${w}&scene=${MESSAGE_SCENE}`,
        h: 128,
      })),
    ),
  },
];

/** The cards with a painting of their own look the same in every scene. */
export const OWN_GROUPS: Group[] = OWN_WIDGETS.flatMap((w) => [
  { title: cardName(w), note: c.ownNotes[w], rows: [{ name: cardName(w), base: `/demo/${w}`, h: 128 }] },
  { title: c.movementRow(cardName(w)), looks: LOOKS.filter((l) => !l.chunky), rows: [{ name: c.movementRow(cardName(w)), base: `/demo/${w}?movement=on`, h: 128 }] },
]);

export const DECORATION_GROUPS: Group[] = [
  {
    title: c.decorationsTitle,
    note: c.decorationsNote,
    rows: DECORATIONS.map((d) => ({
      name: d.label,
      base: `/decorations/${d.name}${d.title ? `?title=${encodeURIComponent(d.title)}` : ""}`,
      h: d.h,
    })),
  },
  { title: c.placesTitle, note: c.placesNote, looks: LOOKS.filter((l) => !l.chunky), rows: c.places.map((p) => ({ name: p.name, base: `/decorations/${p.address}`, h: 128 })) },
  {
    title: c.sceneBannersTitle,
    note: c.sceneBannersNote,
    looks: LOOKS.filter((l) => !l.chunky),
    rows: SCENES.map((sc) => ({ name: sceneName(sc), base: `/decorations/${sc}?title=${encodeURIComponent(sceneName(sc))}`, h: 128 })),
  },
];

const join = (base: string, query: string) => `${base}${base.includes("?") ? "&" : "?"}${query}`;

/** A row's address in a look: what goes in a README (demo cards show a sample account). */
export const address = (r: Row, l: Look) => join(r.base, `time=${l.time}${l.chunky ? "&pixels=chunky" : ""}`);
/** The site's one copy of it: the grid and the preview show this file, so a visitor never makes the server draw. */
export const copyOf = (a: string) => `${a}&scale=2`;

/** Every copy the page can show, for scripts/snap_cards.py. */
export const ALL_CARDS = [...THEMES.flatMap((t) => t.scenes).flatMap(groups), ...OWN_GROUPS, ...DECORATION_GROUPS, ...MESSAGE_GROUPS].flatMap((g) =>
  g.rows.flatMap((r) => looksOf(g).map((l) => copyOf(address(r, l)))),
);
