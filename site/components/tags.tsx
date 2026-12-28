import type { ReactNode } from "react";
import type { Tags } from "@/i18n";

/** Where each link tag in the wiki's and the blog's texts leads. */
export const LINKS = {
  builder: "/builder",
  options: "/wiki#options",
  decorations: "/wiki#decorations",
  stats: "/blog/github-stats-card",
  streak: "/blog/github-streak-card",
  languages: "/blog/github-languages-card",
  banners: "/blog/readme-banners",
  readme: "/blog/github-profile-readme",
  fix: "/blog/github-readme-stats-not-working",
  selfhosting: "https://github.com/BaranDev/questlog-github-stats/blob/main/SELF-HOSTING.md",
  new: "https://github.com/new",
};

/** The tags the wiki's and the blog's texts use for inline markup. */
export const TAGS: Tags = {
  code: (c?: ReactNode) => <code>{c}</code>,
  strong: (c?: ReactNode) => <strong>{c}</strong>,
  em: (c?: ReactNode) => <em>{c}</em>,
  ...Object.fromEntries(Object.entries(LINKS).map(([tag, href]) => [tag, (c?: ReactNode) => <a href={href}>{c}</a>])),
};
