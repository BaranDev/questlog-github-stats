import Place from "./Place";
import Footer from "./Footer";
import Newsletter from "./Newsletter";
import JsonLd, { faqPage } from "./JsonLd";
import { PreviewLinks } from "./Preview";
import { Code, Faq, Shot } from "./Doc";
import { TAGS } from "./tags";
import { DECORATIONS, OWN_WIDGETS, SCENES, SCENE_WIDGETS, card, cardAlt, cardName, sceneName, snap } from "./data";
import { FIRES, STATS_ROWS } from "./reference";
import { m, rich } from "@/i18n";
import type { Block, Guide as GuideText } from "@/i18n/en/guides";
import w from "@/app/wiki/wiki.module.css";

const G = m.guides;
/** The cards that have a guide of their own. */
type Guided = (typeof SCENE_WIDGETS)[number];
const NAMES: Record<Guided, string> = {
  stats: G.list[0].link,
  streak: G.list[1].link,
  languages: G.list[2].link,
};

/** The place each kind of guide is in; its card at the top is of the same scene. */
const TOP: Record<Guided, string> = { stats: "castle-sky", streak: "forest-moonlit", languages: "witch-cottage" };
const PLACES: Record<string, string> = { "readme-banners": "rose-garden", "github-profile-readme": "observatory", "github-readme-stats-not-working": "castle-storm" };

function Top({ guide }: { guide: GuideText }) {
  const widget = guide.widget ?? (guide.slug === "readme-banners" ? null : "stats");
  const at = (time: string) =>
    widget
      ? card(widget, TOP[widget], `&time=${time}${widget === "streak" ? "&fire=themed" : ""}&scale=2`)
      : `/decorations/reading-nook?title=About%20Me&scale=2${time === "night" ? "&time=night" : ""}`;
  return (
    <picture className={`pix ${w.top}`}>
      <source media="(prefers-color-scheme: dark)" srcSet={snap(at("night"))} />
      <img
        src={snap(at("day"))}
        fetchPriority="high"
        width={640}
        height={256}
        alt={widget ? G.sceneAlt(NAMES[widget], sceneName(TOP[widget]).toLowerCase()) : m.wiki.decorations.alt(DECORATIONS[0].label, "About Me")}
      />
    </picture>
  );
}

/** A demo card by day that turns to night for readers in dark mode. */
function Themed({ widget, scene }: { widget: Guided; scene: string }) {
  const at = (time: string) => card(widget, scene, `&time=${time}${widget === "streak" ? "&fire=themed" : ""}`);
  return <Shot src={at("day")} dark={at("night")} alt={G.sceneAlt(NAMES[widget], sceneName(scene).toLowerCase())} />;
}

function Show({ show, widget = "stats" }: { show: NonNullable<Block["show"]>; widget?: Guided }) {
  switch (show) {
    case "rows":
      return (
        <table className={w.table}>
          <thead>
            <tr>
              <th>{m.wiki.cards.rowAndKey}</th>
              <th>{m.wiki.cards.whatItCounts}</th>
            </tr>
          </thead>
          <tbody>
            {STATS_ROWS.map(([row, key, text]) => (
              <tr key={key}>
                <td className={w.rowKey}>
                  {row}
                  <code>{key}</code>
                </td>
                <td>{text}</td>
              </tr>
            ))}
          </tbody>
        </table>
      );
    case "dayNight":
      return (
        <div className={w.pair}>
          {(["day", "night"] as const).map((time) => (
            <figure key={time}>
              <Shot
                src={card(widget, "forest", `&time=${time}${widget === "streak" ? "&fire=themed" : ""}`)}
                alt={`${G.sceneAlt(NAMES[widget], "forest")}, ${time}`}
              />
              <figcaption>{time === "day" ? m.wiki.lightTheme : m.wiki.darkTheme}</figcaption>
            </figure>
          ))}
        </div>
      );
    case "fires":
      return (
        <div className={w.grid2}>
          {FIRES.map(([n, name, range]) => (
            <figure key={n}>
              <Shot src={`/demo/streak?streak=${n}&scene=castle`} alt={m.wiki.fire.alt(name, n)} />
              <figcaption>
                <strong>{name}</strong> {range}
              </figcaption>
            </figure>
          ))}
        </div>
      );
    case "scenes":
      return (
        <div className={w.grid2}>
          {SCENES.map((scene) => (
            <figure key={scene}>
              <Themed widget={widget} scene={scene} />
              <figcaption>
                <strong>{sceneName(scene)}</strong> <code>{scene}</code>
              </figcaption>
            </figure>
          ))}
        </div>
      );
    case "banners":
      return (
        <div className={w.grid2}>
          {DECORATIONS.map(({ name, label, title, h }) => {
            const src = `/decorations/${name}?title=${encodeURIComponent(title)}`;
            return (
              <figure key={name}>
                <Shot src={src} dark={`${src}&time=night`} alt={m.wiki.decorations.alt(label, title)} h={h} />
                <figcaption>
                  <strong>{label}</strong> <code>{name}</code>
                </figcaption>
              </figure>
            );
          })}
        </div>
      );
    case "cards":
      return (
        <div className={w.grid2}>
          {(["stats", "languages", "streak"] as const).map((wd) => (
            <figure key={wd}>
              <Themed widget={wd} scene="forest" />
              <figcaption>{NAMES[wd]}</figcaption>
            </figure>
          ))}
          {OWN_WIDGETS.map((wd) => (
            <figure key={wd}>
              <Shot src={card(wd, "")} dark={card(wd, "", "&time=night")} alt={cardAlt(wd)} />
              <figcaption>{cardName(wd)}</figcaption>
            </figure>
          ))}
        </div>
      );
  }
}

export default function Guide({ guide }: { guide: GuideText }) {
  const toc = [...guide.blocks.map((b) => [b.id, b.title]), ["faq", G.faqTitle]];
  return (
    <>
      <a className="skip" href="#doc">
        {m.site.skip}
      </a>
      <Place scene={PLACES[guide.slug] ?? TOP[guide.widget ?? "stats"]} title={guide.title} />
      <main className="page">
        <JsonLd data={faqPage(guide.faq)} />
        <header className={`opening ${w.withTop}`}>
          <div className={w.intro}>
            <p className="lede">{guide.answer}</p>
            <a className="btn" href="/builder">
              {G.make}
            </a>
          </div>
          <Top guide={guide} />
        </header>

        <div className={w.layout}>
          <nav className={w.toc} aria-label={m.wiki.onThisPage}>
            <p className={w.tocTitle}>{m.wiki.onThisPage}</p>
            <ol>
              {toc.map(([id, name]) => (
                <li key={id}>
                  <a href={`#${id}`}>{name}</a>
                </li>
              ))}
            </ol>
          </nav>

          <div className={w.doc} id="doc">
            {guide.blocks.map((b) => (
              <section key={b.id} id={b.id} className={w.section}>
                <h2>{b.title}</h2>
                {b.p?.map((t) => <p key={t}>{rich(t, TAGS)}</p>)}
                {b.steps && (
                  <ol className={w.list}>
                    {b.steps.map((t) => (
                      <li key={t}>{rich(t, TAGS)}</li>
                    ))}
                  </ol>
                )}
                {b.list && (
                  <ul className={w.list}>
                    {b.list.map((t) => (
                      <li key={t}>{rich(t, TAGS)}</li>
                    ))}
                  </ul>
                )}
                {b.code && <Code>{b.code}</Code>}
                {b.after && <p>{rich(b.after, TAGS)}</p>}
                {b.show && <Show show={b.show} widget={guide.widget} />}
              </section>
            ))}
            <section id="faq" className={w.section}>
              <h2>{G.faqTitle}</h2>
              <Faq items={guide.faq} />
            </section>
          </div>
        </div>
      </main>
      <PreviewLinks place={guide.link} />
      <Newsletter place="guide" />
      <Footer />
    </>
  );
}
