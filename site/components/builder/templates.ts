// Ready-made READMEs to start from: simple, with some details, one with every card and decoration, and one for a project.
import { m } from "@/i18n";
import { autoAlt, writeBanner, writeSpot, type Card } from "./cards";
import { cardAlt, siteLink, type Widget } from "../data";

export type TemplateKind = "project" | "simple" | "details" | "everything";
/** A page that is not a profile is most often a project's README. */
export const templates = (other: boolean): TemplateKind[] => [...(other ? (["project"] as const) : []), "simple", "details", "everything"];

type Ctx = { origin: string; login: string; name: string; other: boolean };

const T = () => m.builder.templates;

/** A card that switches with the reader's theme. */
function card(c: Ctx, widget: Widget, scene: string, params: [string, string][] = []): string {
  const k: Card = { origin: c.origin, user: c.login, widget, scene, night: false, params, hash: "" };
  return writeSpot(k, T().alt(c.login, cardAlt(widget)), "auto", "", false, false, siteLink(c.login, c.origin));
}

/** A decoration that switches with the reader's theme; `title` empty for none. */
function deco(c: Ctx, name: string, title = "", more: [string, string][] = []): string {
  const k: Card = { origin: c.origin, user: "", widget: "decorations", scene: name, night: false, params: [...(title ? [["title", title] as [string, string]] : []), ...more], hash: "" };
  return writeBanner(k, title ? autoAlt(k) : T().banner, "auto");
}

/** The template's text. Without a login it uses decorations only, since cards with stats need one. */
export function template(kind: TemplateKind, c: Ctx): string {
  const t = T();
  const stats = !!c.login;
  const intro = c.other ? t.introOther : t.intro(c.name || c.login);
  const parts: string[] = [];
  const add = (...xs: (string | false)[]) => xs.forEach((x) => x !== false && parts.push(x));

  if (kind === "project") {
    const p = t.project;
    add(
      deco(c, "castle-sky", p.name, [["title_size", "huge"], ["note", p.line]]),
      p.intro,
      deco(c, "castle", p.install, [["code", p.command]]),
      `\`\`\`sh\n${p.command}\n\`\`\``,
      deco(c, "castle-aurora", p.features, [["note", p.featuresLine]]),
      p.featuresText,
      deco(c, "castle-storm", p.roadmap),
      p.roadmapText,
      deco(c, "guild-hall", p.contributing, [["note", p.contributingLine]]),
      p.contributingText,
      deco(c, "forest-divider", p.license),
      p.licenseText,
    );
  } else if (kind === "simple") {
    add(deco(c, "reading-nook", t.about), intro, stats && card(c, "stats", "forest"), deco(c, "forest-footer"));
  } else if (kind === "details") {
    add(
      deco(c, "reading-nook", t.about),
      intro,
      stats && card(c, "stats", "forest"),
      deco(c, "workbench", t.skills),
      stats ? card(c, "languages", "forest") : t.skillsText,
      deco(c, "raven-moon", t.projects),
      t.projectsText,
      stats && card(c, "streak", "forest", [["fire", "themed"]]),
      deco(c, "enchanted-clearing", t.contact),
      t.contactText,
      deco(c, "forest-footer"),
    );
  } else {
    add(
      deco(c, "reading-nook", t.about),
      intro,
      stats && card(c, "stats", "forest"),
      deco(c, "forest-divider"),
      deco(c, "workbench", t.skills),
      stats ? card(c, "languages", "forest") : t.skillsText,
      deco(c, "crystal-owl", t.learning),
      t.learningText,
      deco(c, "raven-moon", t.projects),
      stats && card(c, "quests", ""),
      t.projectsText,
      stats && card(c, "streak", "forest", [["fire", "themed"]]),
      stats && card(c, "forest", ""),
      deco(c, "enchanted-clearing", t.contact),
      t.contactText,
      deco(c, "forest-footer"),
    );
  }
  return parts.join("\n\n") + "\n";
}
