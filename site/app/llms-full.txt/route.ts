import { DECORATIONS, HOST, REPO, RUNES, THEMES, cardName, sceneName } from "@/components/data";
import { markdown } from "@/components/markdown";
import { FIRES, OPTIONS, STATS_ROWS } from "@/components/reference";
import { m } from "@/i18n";

// The whole wiki as one Markdown file, written from the same texts, for language models.
export const dynamic = "force-static";

const W = m.wiki;
const row = (cells: readonly (string | number)[]) => `| ${cells.map((c) => String(c).replace(/\|/g, "\\|")).join(" | ")} |`;
const table = (head: string[], rows: (readonly (string | number)[])[]) =>
  [row(head), row(head.map(() => "---")), ...rows.map(row)].join("\n");
const bullets = (items: string[]) => items.map((t) => `- ${markdown(t)}`).join("\n");

export function GET() {
  const parts = [
    `# questlog: full reference`,
    `> questlog is a free, open source service that draws pixel art cards of a GitHub user's public stats, top languages and contribution streak, as images for a GitHub profile README. Made by Cevdet Baran Oral. Site: ${HOST}. Code: ${REPO}.`,

    `## ${W.gettingStarted.title}`,
    markdown(W.gettingStarted.paste),
    `\`\`\`md\n![My Character Sheet](${HOST}/you/stats/forest)\n\`\`\``,
    markdown(W.gettingStarted.address),
    `### ${W.gettingStarted.nightTitle}`,
    markdown(W.gettingStarted.night),
    `\`\`\`html\n<picture>\n  <source media="(prefers-color-scheme: dark)" srcset="${HOST}/you/stats/forest/night">\n  <img alt="My Character Sheet" src="${HOST}/you/stats/forest">\n</picture>\n\`\`\``,
    markdown(W.gettingStarted.note),

    `## ${W.cards.title}`,
    `### ${W.cards.sheetTitle}`,
    table(["Row", "Key", W.cards.whatItCounts], STATS_ROWS.map(([name, key, text]) => [name, `\`${key}\``, text])),
    `**${W.cards.levelsTitle}.** ${markdown(W.cards.levels)}`,
    `**${W.cards.classesTitle}.** ${W.cards.classes}`,
    table([W.cards.topLanguage, W.cards.classHeader], W.cards.classRows.map((c) => [c.lang, c.cls])),
    `### ${W.cards.spellbookTitle}`,
    W.cards.spellbook,
    `${W.runes.intro} The languages with a rune: ${RUNES.slice(0, -1).map((r) => `${r.lang} (${r.rune})`).join(", ")}.`,
    `### ${W.cards.fireTitle}`,
    bullets([W.cards.fireCurrent, W.cards.fireBest, W.cards.fireTotal, W.cards.fireNames]),
    table(["Fire", "Current streak"], FIRES.map(([, name, range]) => [name, range])),

    `## Scenes`,
    "Every scene has all three cards, by day and by night.",
    table(
      ["Theme", "`scene=`", "Name", "Streak card"],
      THEMES.flatMap((t) => t.scenes.map((sc) => [t.name, `\`${sc}\``, sceneName(sc), cardName("streak", sc)])),
    ),

    `## ${W.decorations.title}`,
    markdown(W.decorations.intro),
    `\`\`\`md\n![About Me](${HOST}/decorations/reading-nook?title=About%20Me)\n\`\`\``,
    `The banners: ${DECORATIONS.map((d) => `\`${d.name}\``).join(", ")}.`,
    markdown(W.decorations.options).replace(/ The ones below switch.*$/, ""),

    `## ${W.options.title}`,
    markdown(W.options.intro),
    table([W.options.parameter, W.options.values, W.options.default], OPTIONS.map(([k, v, d]) => [`\`${k}\``, v, d])),
    markdown(W.options.note),

    `## ${W.messages.title}`,
    W.messages.intro,
    bullets((["placeholder", "quota", "unknown", "busy", "failed", "error"] as const).map((k) => `<code>${k}</code>: ${W.messages[k]}`)),

    `## ${W.limits.title}`,
    bullets([W.limits.every12, W.limits.scribe, W.limits.hourly, W.limits.private]),

    `## ${W.selfHosting.title}`,
    W.selfHosting.intro,
    `\`\`\`bash\ngit clone ${REPO}\ncd questlog-github-stats\ndocker build -t questlog .\ndocker run -d -p 8080:8080 --env-file .env -v questlog-data:/data questlog\n\`\`\``,
    `${markdown(W.selfHosting.env)} \`GITHUB_TOKEN=github_pat_...\``,
    markdown(W.selfHosting.note),

    `## ${W.faq.title}`,
    ...W.faq.items.map(({ q, a }) => `**${q}** ${a}`),

    ...m.guides.list.flatMap((g) => [`## ${g.title}`, g.answer, `More: ${HOST}/${g.slug}`, ...g.faq.map(({ q, a }) => `**${q}** ${a}`)]),
  ];
  return new Response(parts.join("\n\n") + "\n", { headers: { "content-type": "text/plain; charset=utf-8" } });
}
