import { LINKS } from "./tags";
import { HOST } from "./data";

/** A dictionary text with tags in it, as Markdown: what `rich()` is for React. */
export function markdown(text: string): string {
  return Object.entries(LINKS)
    .reduce(
      (t, [tag, href]) => t.replace(new RegExp(`<${tag}>(.*?)</${tag}>`, "g"), (_, c) => `[${c}](${href.startsWith("/") ? HOST + href : href})`),
      text,
    )
    .replace(/<md\/>/g, `\`[![My stats](${HOST}/you/stats)](${HOST})\``)
    .replace(/<code>(.*?)<\/code>/g, "`$1`")
    .replace(/<strong>(.*?)<\/strong>/g, "**$1**")
    .replace(/<em>(.*?)<\/em>/g, "*$1*");
}
