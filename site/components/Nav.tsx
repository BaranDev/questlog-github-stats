import { REPO } from "./data";
import GitHubMark from "./GitHubMark";
import TimeSwitch from "./TimeSwitch";
import { m } from "@/i18n";

const PAGES = [
  ["/builder", m.site.nav.makeCards],
  ["/cards", m.site.nav.allCards],
  ["/year", m.site.nav.year],
  ["/wiki", m.site.nav.wiki],
  ["/blog", m.blog.label],
] as const;

/** The site's name and pages, set on the painting at the top. `at`: the address of the page it is on. */
export default function Nav({ at }: { at?: string }) {
  return (
    <div className="nav">
      <a className="nav-mark sign" href="/" aria-label={m.site.nav.home}>
        questlog
      </a>
      <nav aria-label={m.site.nav.label}>
        {PAGES.map(([href, name]) => (
          <a key={href} className="sign" href={href} aria-current={href === at ? "page" : undefined}>
            {name}
          </a>
        ))}
        <a href={REPO} className="nav-gh sign">
          <GitHubMark className="gh-mark" />
          <span>{m.site.nav.github}</span>
        </a>
        <TimeSwitch />
      </nav>
    </div>
  );
}
