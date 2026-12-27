// The options and row keys the cards take, for the wiki, the guides and llms-full.txt.
import { m } from "@/i18n";

const STATS_KEYS = ["level", "commits", "prs", "repos", "stars", "issues", "reviews", "followers", "contributions"] as const;
/** The rows of the stats card: its name, its key and what it counts. */
export const STATS_ROWS = STATS_KEYS.map((key) => [m.wiki.cards.statsRows[key].row, key, m.wiki.cards.statsRows[key].text]);

/** How big a month's tree is on the forest card, by its share of the best month. */
export const TREES = m.wiki.cards.trees;

/** Each fire tier: a streak that shows it, its name and its range. */
export const FIRES = [
  [0, m.wiki.fire.ashes.name, m.wiki.fire.ashes.range],
  [4, m.wiki.fire.small.name, m.wiki.fire.small.range],
  [12, m.wiki.fire.steady.name, m.wiki.fire.steady.range],
  [45, m.wiki.fire.bonfire.name, m.wiki.fire.bonfire.range],
] as const;

/** Every option: its name, what it takes and its default. */
export const OPTIONS = [
  ["user", m.wiki.options.rows.user.values, m.wiki.options.rows.user.default],
  ["scene", m.wiki.options.rows.scene.values, "forest"],
  ["time", "day, night", "day"],
  ["movement", m.wiki.options.rows.movement.values, "off"],
  ["pixels", m.wiki.options.rows.pixels.values, "fine"],
  ["mark", m.wiki.options.rows.mark.values, "on"],
  ["title", m.wiki.options.rows.title.values, m.wiki.options.rows.title.default],
  ["subtitle", m.wiki.options.rows.subtitle.values, m.wiki.options.rows.subtitle.default],
  ["labels", m.wiki.options.rows.labels.values, m.wiki.options.rows.labels.default],
  ["values", m.wiki.options.rows.valuesKey.values, m.wiki.options.rows.valuesKey.default],
  ["note", m.wiki.options.rows.note.values, m.wiki.options.rows.note.default],
  ["title_color", m.wiki.options.rows.titleColor.values, m.wiki.options.rows.titleColor.default],
  ["text_color", m.wiki.options.rows.textColor.values, m.wiki.options.rows.textColor.default],
  ["outline_color", m.wiki.options.rows.outlineColor.values, m.wiki.options.rows.outlineColor.default],
  ["fire", m.wiki.options.rows.fire.values, "classic"],
  ["langs", m.wiki.options.rows.langs.values, "5"],
  ["hide", m.wiki.options.rows.hide.values, m.wiki.options.rows.hide.default],
  ["truncate", m.wiki.options.rows.truncate.values, "true"],
  ["animate", "true, false", "true"],
  ["scale", m.wiki.options.rows.scale.values, "5"],
];
