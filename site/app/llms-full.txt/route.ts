import { DECORATIONS, HOST, REPO, THEMES, cardLine, sceneName } from "@/components/data";
import { markdown } from "@/components/markdown";
import { FIRES, OPTIONS, STATS_ROWS, TREES } from "@/components/reference";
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
    `> questlog is a free, open source service that draws pixel art cards of a GitHub user's public stats, top languages, contribution streak, last twelve months, latest repositories and visits, as images for a GitHub profile README or any other document or page that shows images. Made by Cevdet Baran Oral. Site: ${HOST}. Code: ${REPO}.`,

    `## ${W.gettingStarted.title}`,
    markdown(W.gettingStarted.paste),
    `\`\`\`md\n${cardLine("My GitHub stats", `${HOST}/you/stats/forest`)}\n\`\`\``,
    markdown(W.gettingStarted.address),
    `### ${W.gettingStarted.brokenTitle}`,
    markdown(W.gettingStarted.broken),
    `### ${W.gettingStarted.nightTitle}`,
    markdown(W.gettingStarted.night),
    `\`\`\`html\n<a href="${HOST}">\n  <picture>\n    <source media="(prefers-color-scheme: dark)" srcset="${HOST}/you/stats/forest/night">\n    <img alt="My GitHub stats" src="${HOST}/you/stats/forest">\n  </picture>\n</a>\n\`\`\``,
    markdown(W.gettingStarted.note),

    `## ${W.cards.title}`,
    `### ${W.cards.statsTitle}`,
    table(["Row", "Key", W.cards.whatItCounts], STATS_ROWS.map(([name, key, text]) => [name, `\`${key}\``, text])),
    `**${W.cards.levelsTitle}.** ${markdown(W.cards.levels)}`,
    `### ${W.cards.languagesTitle}`,
    W.cards.languages,
    `### ${W.cards.fireTitle}`,
    bullets([W.cards.fireCurrent, W.cards.fireBest, W.cards.fireTotal]),
    table(["Fire", "Current streak"], FIRES.map(([, name, range]) => [name, range])),
    `### ${W.cards.visitorsTitle}`,
    W.cards.visitors,
    `### ${W.cards.forestTitle}`,
    W.cards.forest,
    table(W.cards.treeAndShare, TREES),
    `### ${W.cards.questsTitle}`,
    markdown(W.cards.quests),
    markdown(W.cards.ownPainting),

    `## Scenes`,
    "Every scene has the stats, languages, streak and visitors cards, by day and by night.",
    table(
      ["Theme", "`scene=`", "Name"],
      THEMES.flatMap((t) => t.scenes.map((sc) => [t.name, `\`${sc}\``, sceneName(sc)])),
    ),

    `## ${W.decorations.title}`,
    markdown(W.decorations.intro),
    `\`\`\`md\n### [![About Me](${HOST}/decorations/reading-nook?title=About%20Me)](${HOST})\n\`\`\``,
    `The banners: ${DECORATIONS.map((d) => `\`${d.name}\``).join(", ")}, and every scene in the table above.`,
    `${markdown(W.decorations.words)} \`${HOST}/decorations/crystal-owl?title=Install&code=npm%20install%20my-project\``,
    `${markdown(W.decorations.places)} \`${HOST}/decorations/castle?title=Install&place=top-right&text_place=bottom-left&code=git%20clone%20https://github.com/me/my-project%0Acd%20my-project%0Anpm%20start\``,
    markdown(W.decorations.options).replace(/ The ones below switch.*$/, ""),

    `## ${W.options.title}`,
    markdown(W.options.intro),
    table([W.options.parameter, W.options.values, W.options.default], OPTIONS.map(([k, v, d]) => [`\`${k}\``, v, d])),
    markdown(W.options.note),

    `## ${W.messages.title}`,
    W.messages.intro,
    bullets((["placeholder", "quota", "unknown", "busy", "failed", "error"] as const).map((k) => `<code>${k}</code>: ${W.messages[k]}`)),

    `## ${W.limits.title}`,
    bullets([W.limits.every12, W.limits.first, W.limits.hourly, W.limits.private]),

    `## ${W.selfHosting.title}`,
    markdown(W.selfHosting.intro),
    `\`\`\`bash\ngit clone ${REPO}\ncd questlog-github-stats\ndocker build -t questlog .\ndocker run -d -p 8080:8080 --env-file .env -v questlog-data:/data questlog\n\`\`\``,
    `${markdown(W.selfHosting.env)} \`GITHUB_TOKEN=github_pat_...\``,
    markdown(W.selfHosting.note),

    `## ${W.faq.title}`,
    ...W.faq.items.map(({ q, a }) => `**${q}** ${a}`),

    ...m.blog.list.flatMap((g) => [`## ${g.title}`, g.answer, `More: ${HOST}/blog/${g.slug}`, ...g.faq.map(({ q, a }) => `**${q}** ${a}`)]),
  ];
  return new Response(parts.join("\n\n") + "\n", { headers: { "content-type": "text/plain; charset=utf-8" } });
}
