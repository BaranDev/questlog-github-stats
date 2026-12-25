import { THUMBS } from "@/components/builder/cards";
import { ALL_CARDS } from "@/components/combos";
import { OWN_WIDGETS, SCENES, SCENE_WIDGETS, card, scenery } from "@/components/data";

// The card addresses the pages build in the browser, written out at build time for scripts/snap_cards.py; the
// pages' other cards are found in their HTML.
export const dynamic = "force-static";

/** What the home page shows once a scene is picked: its painting and its cards. */
const HOME = [...SCENES.flatMap((scene) => [
  ...(["day", "night"] as const).flatMap((time) => [scenery(scene, time), scenery(scene, time, true)]),
  ...SCENE_WIDGETS.flatMap((w) => [card(w, scene, "&scale=2"), card(w, scene, "&time=night&scale=2")]),
]), ...OWN_WIDGETS.flatMap((w) => [card(w, "", "&scale=2"), card(w, "", "&time=night&scale=2")])];

export function GET() {
  return Response.json([...new Set([...THUMBS, ...ALL_CARDS, ...HOME])]);
}
