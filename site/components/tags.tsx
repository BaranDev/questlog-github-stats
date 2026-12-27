import type { ReactNode } from "react";
import type { Tags } from "@/i18n";

/** Where each link tag in the wiki's and the guides' texts leads. */
export const LINKS = {
  builder: "/builder",
  options: "/wiki#options",
  decorations: "/wiki#decorations",
  stats: "/github-stats-card",
  streak: "/github-streak-card",
  languages: "/github-languages-card",
  banners: "/readme-banners",
  readme: "/github-profile-readme",
  fix: "/github-readme-stats-not-working",
  selfhosting: "https://github.com/BaranDev/questlog-github-stats/blob/main/SELF-HOSTING.md",
  new: "https://github.com/new",
  outage: "https://github.com/anuraghazra/github-readme-stats/issues/4737",
  extended: "https://github.com/stats-organization/github-stats-extended",
};

/** The tags the wiki's and the guides' texts use for inline markup. */
export const TAGS: Tags = {
  code: (c?: ReactNode) => <code>{c}</code>,
  strong: (c?: ReactNode) => <strong>{c}</strong>,
  em: (c?: ReactNode) => <em>{c}</em>,
  ...Object.fromEntries(Object.entries(LINKS).map(([tag, href]) => [tag, (c?: ReactNode) => <a href={href}>{c}</a>])),
};
