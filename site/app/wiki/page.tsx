import type { Metadata } from "next";
import Place from "@/components/Place";
import Footer from "@/components/Footer";
import Newsletter from "@/components/Newsletter";
import JsonLd, { faqPage } from "@/components/JsonLd";
import { Code, Faq, Shot } from "@/components/Doc";
import { TAGS } from "@/components/tags";
import { FIRES, OPTIONS, STATS_ROWS, TREES } from "@/components/reference";
import { PreviewLinks } from "@/components/Preview";
import { THEMES, REPO, HOST, ogImages, card, cardLine, cardName, DECORATIONS, SCENE_WIDGETS, sceneName, snap, type Widget } from "@/components/data";
import { m, rich } from "@/i18n";
import w from "./wiki.module.css";

export const metadata: Metadata = {
  title: m.wiki.meta.title,
  description: m.wiki.meta.description,
  alternates: { canonical: "/wiki" },
  openGraph: {
    url: "/wiki",
    title: m.wiki.meta.ogTitle,
    description: m.wiki.meta.ogDescription,
    images: ogImages("wiki", m.wiki.meta.ogImageAlt),
  },
};

const TOC = [
  ["getting-started", m.wiki.toc.gettingStarted],
  ["cards", m.wiki.toc.cards],
  ["fire", m.wiki.toc.fire],
  ["scenes", m.wiki.toc.scenes],
  ["decorations", m.wiki.toc.decorations],
  ["options", m.wiki.toc.options],
  ["messages", m.wiki.toc.messages],
  ["limits", m.wiki.toc.limits],
  ["self-hosting", m.wiki.toc.selfHosting],
  ["faq", m.wiki.toc.faq],
];

const SNIPPET = cardLine("My GitHub stats", `${HOST}/you/stats/forest`);
const PICTURE = `<a href="${HOST}">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="${HOST}/you/stats/forest/night">
    <img alt="My GitHub stats" src="${HOST}/you/stats/forest">
  </picture>
</a>`;
const DECO_PICTURE = `<a href="${HOST}">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="${HOST}/decorations/raven-moon?title=Connect&time=night">
    <img alt="Connect" src="${HOST}/decorations/raven-moon?title=Connect">
  </picture>
</a>`;

const LEVELS = [2, 3, 4, 5, 10, 15, 20, 30, 50];

const EXAMPLES: [string, Widget, string, string][] = [
  ["title=My Journey", "stats", "&title=My%20Journey", m.wiki.options.examples.title],
  ["subtitle=Full Stack Developer", "stats", "&subtitle=Full%20Stack%20Developer", m.wiki.options.examples.subtitle],
  ["labels=commits:Saves,prs:Pulls", "stats", "&labels=commits:Saves,prs:Pulls", m.wiki.options.examples.labels],
  ["hide=prs,stars", "stats", "&hide=prs,stars", m.wiki.options.examples.hide],
  ["hide=html,css", "languages", "&hide=html,css", m.wiki.options.examples.hideLangs],
  ["movement=on", "streak", "&movement=on", m.wiki.options.examples.movement],
  ["mark=off", "stats", "&mark=off", m.wiki.options.examples.mark],
  ["animate=false", "streak", "&animate=false", m.wiki.options.examples.animate],
  ["pixels=chunky", "stats", "&pixels=chunky", m.wiki.options.examples.pixels],
  ["labels=typescript:TS,python:Py", "languages", "&labels=typescript:TS,python:Py", m.wiki.options.examples.labelsLangs],
  ["values=level:Archmage,commits:Lots", "stats", "&values=level:Archmage,commits:Lots", m.wiki.options.examples.values],
  ["values=current:Forever", "streak", "&values=current:Forever", m.wiki.options.examples.valuesStreak],
  ["note=Open to work|DMs open", "stats", "&note=Open%20to%20work|DMs%20open", m.wiki.options.examples.note],
  ["title_color=FF6B35", "streak", "&title_color=FF6B35", m.wiki.options.examples.titleColor],
  ["text_color=9BE7FF", "stats", "&text_color=9BE7FF", m.wiki.options.examples.textColor],
  ["outline_color=3B1F5C", "streak", "&outline_color=3B1F5C", m.wiki.options.examples.outlineColor],
];

const MESSAGES = (["placeholder", "quota", "unknown", "busy", "failed", "error"] as const).map((kind) => [kind, m.wiki.messages[kind]]);

export default function Wiki() {
  return (
    <>
      <a className="skip" href="#doc">
        {m.wiki.skip}
      </a>
      <Place scene="royal-library" title={m.wiki.title} at="/wiki" />
      <main className="page">
        <JsonLd data={faqPage(m.wiki.faq.items)} />
        <p className="lede opening">{m.wiki.lede}</p>

        <div className={w.layout}>
          <nav className={w.toc} aria-label={m.wiki.onThisPage}>
            <p className={w.tocTitle}>{m.wiki.onThisPage}</p>
            <ol>
              {TOC.map(([id, name]) => (
                <li key={id}>
                  <a href={`#${id}`}>{name}</a>
                </li>
              ))}
            </ol>
          </nav>

          <div className={w.doc} id="doc">
            <section id="getting-started" className={w.section}>
              <h2>{m.wiki.gettingStarted.title}</h2>
              <p>{rich(m.wiki.gettingStarted.paste, TAGS)}</p>
              <Code>{SNIPPET}</Code>
              <p>{rich(m.wiki.gettingStarted.address, TAGS)}</p>
              <h3>{m.wiki.gettingStarted.brokenTitle}</h3>
              <p>{rich(m.wiki.gettingStarted.broken, TAGS)}</p>
              <h3>{m.wiki.gettingStarted.nightTitle}</h3>
              <p>{rich(m.wiki.gettingStarted.night, TAGS)}</p>
              <Code>{PICTURE}</Code>
              <div className={w.pair}>
                <figure>
                  <Shot src={card("stats", "forest", "&time=day")} alt={m.wiki.gettingStarted.dayAlt} />
                  <figcaption>{m.wiki.lightTheme}</figcaption>
                </figure>
                <figure>
                  <Shot src={card("stats", "forest", "&time=night")} alt={m.wiki.gettingStarted.nightAlt} />
                  <figcaption>{m.wiki.darkTheme}</figcaption>
                </figure>
              </div>
              <p className={w.note}>
                {rich(m.wiki.gettingStarted.note, {
                  ...TAGS,
                  md: () => <code>{cardLine("My stats", `${HOST}/you/stats`)}</code>,
                })}
              </p>
            </section>

            <section id="cards" className={w.section}>
              <h2>{m.wiki.cards.title}</h2>
              <h3>{m.wiki.cards.statsTitle}</h3>
              <Shot src={card("stats", "castle")} alt={m.wiki.cards.statsAlt} />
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

              <h3>{m.wiki.cards.levelsTitle}</h3>
              <p>{rich(m.wiki.cards.levels, TAGS)}</p>
              <div className={w.levels}>
                {LEVELS.map((l) => (
                  <div key={l}>
                    <span>{m.wiki.cards.levelLabel(l)}</span>
                    <strong>{(25 * (l - 1) * l).toLocaleString("en-US")}</strong>
                  </div>
                ))}
              </div>

              <h3>{m.wiki.cards.languagesTitle}</h3>
              <Shot src={card("languages", "fairy-garden")} alt={m.wiki.cards.languagesAlt} />
              <p>{m.wiki.cards.languages}</p>

              <h3>{m.wiki.cards.fireTitle}</h3>
              <Shot src={card("streak", "forest")} alt={m.wiki.cards.fireAlt} />
              <ul className={w.list}>
                <li>{rich(m.wiki.cards.fireCurrent, TAGS)}</li>
                <li>{rich(m.wiki.cards.fireBest, TAGS)}</li>
                <li>{rich(m.wiki.cards.fireTotal, TAGS)}</li>
              </ul>

              <h3>{m.wiki.cards.visitorsTitle}</h3>
              <Shot src="/demo/visitors?scene=war-room" alt={m.wiki.cards.visitorsAlt} />
              <p>{m.wiki.cards.visitors}</p>

              <h3>{m.wiki.cards.forestTitle}</h3>
              <Shot src={card("forest", "")} dark={card("forest", "", "&time=night")} alt={m.wiki.cards.forestAlt} />
              <p>{m.wiki.cards.forest}</p>
              <table className={w.table}>
                <thead>
                  <tr>
                    {m.wiki.cards.treeAndShare.map((t) => (
                      <th key={t}>{t}</th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {TREES.map(([tree, share]) => (
                    <tr key={tree}>
                      <td>{tree}</td>
                      <td>{share}</td>
                    </tr>
                  ))}
                </tbody>
              </table>

              <h3>{m.wiki.cards.questsTitle}</h3>
              <Shot src={card("quests", "")} dark={card("quests", "", "&time=night")} alt={m.wiki.cards.questsAlt} />
              <p>{rich(m.wiki.cards.quests, TAGS)}</p>
              <p className={w.note}>{rich(m.wiki.cards.ownPainting, TAGS)}</p>
            </section>

            <section id="fire" className={w.section}>
              <h2>{m.wiki.fire.title}</h2>
              <p>{m.wiki.fire.intro}</p>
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
            </section>

            <section id="scenes" className={w.section}>
              <h2>{m.wiki.scenes.title}</h2>
              <p>{m.wiki.scenes.intro}</p>
              {THEMES.map((t) => (
                <div key={t.name} className={w.theme}>
                  <h3>{t.name}</h3>
                  {t.scenes.map((scene) => (
                    <div key={scene} id={`scene-${scene}`} className={w.scene}>
                      <h4>
                        <code>scene={scene}</code>
                        <span>{sceneName(scene)}</span>
                      </h4>
                      <div className={w.variations}>
                        {SCENE_WIDGETS.map((wd) =>
                          (["day", "night"] as const).map((time) => (
                            <Shot
                              key={wd + time}
                              src={card(wd, scene, `&time=${time}${wd === "streak" ? "&fire=themed" : ""}`)}
                              alt={m.wiki.scenes.alt(cardName(wd), sceneName(scene), time)}
                            />
                          )),
                        )}
                      </div>
                    </div>
                  ))}
                </div>
              ))}
            </section>

            <section id="decorations" className={w.section}>
              <h2>{m.wiki.decorations.title}</h2>
              <p>{rich(m.wiki.decorations.intro, TAGS)}</p>
              <Code>{`### ${cardLine("About Me", `${HOST}/decorations/reading-nook?title=About%20Me`)}`}</Code>
              <p>{rich(m.wiki.decorations.words, TAGS)}</p>
              <Code>{cardLine("Install: npm install my-project", `${HOST}/decorations/crystal-owl?title=Install&code=npm%20install%20my-project`)}</Code>
              <div className={w.pair}>
                <figure>
                  <Shot src="/decorations/crystal-owl?title=Install&code=npm%20install%20my-project" alt={m.wiki.decorations.installAlt} />
                  <figcaption>
                    <code>title=Install&amp;code=npm%20install%20my-project</code>
                  </figcaption>
                </figure>
                <figure>
                  <Shot src="/decorations/workbench?title=Features&note=Small%20and%20fast%7CNothing%20to%20set%20up" alt={m.wiki.decorations.featuresAlt} />
                  <figcaption>
                    <code>title=Features&amp;note=Small%20and%20fast%7CNothing%20to%20set%20up</code>
                  </figcaption>
                </figure>
              </div>
              <p>{rich(m.wiki.decorations.places, TAGS)}</p>
              <div className={w.grid2}>
                {m.catalog.combos.places.map((p) => (
                  <figure key={p.name}>
                    <Shot src={`/decorations/${p.address}`} dark={`/decorations/${p.address}&time=night`} alt={m.wiki.decorations.placesAlt(p.name)} />
                    <figcaption>
                      <code>/decorations/{p.address}</code>
                    </figcaption>
                  </figure>
                ))}
              </div>
              <p>{rich(m.wiki.decorations.options, TAGS)}</p>
              <Code>{DECO_PICTURE}</Code>
              <div className={w.pair}>
                <figure>
                  <Shot src="/decorations/raven-moon?title=Connect" alt={m.wiki.decorations.ravenDayAlt} />
                  <figcaption>{m.wiki.lightTheme}</figcaption>
                </figure>
                <figure>
                  <Shot src="/decorations/raven-moon?title=Connect&time=night" alt={m.wiki.decorations.ravenNightAlt} />
                  <figcaption>{m.wiki.darkTheme}</figcaption>
                </figure>
              </div>
              <div className={w.grid2}>
                {DECORATIONS.map(({ name, label, title, h }) => (
                  <figure key={name}>
                    <Shot
                      src={`/decorations/${name}?title=${encodeURIComponent(title)}`}
                      dark={`/decorations/${name}?title=${encodeURIComponent(title)}&time=night`}
                      alt={m.wiki.decorations.alt(label, title)}
                      h={h}
                    />
                    <figcaption>
                      <code>/decorations/{name}</code> {m.wiki.decorations.caption(title)}
                    </figcaption>
                  </figure>
                ))}
              </div>
            </section>

            <section id="options" className={w.section}>
              <h2>{m.wiki.options.title}</h2>
              <p>{rich(m.wiki.options.intro, TAGS)}</p>
              <table className={w.table}>
                <thead>
                  <tr>
                    <th>{m.wiki.options.parameter}</th>
                    <th>{m.wiki.options.values}</th>
                    <th>{m.wiki.options.default}</th>
                  </tr>
                </thead>
                <tbody>
                  {OPTIONS.map(([k, v, d]) => (
                    <tr key={k}>
                      <td>
                        <code>{k}</code>
                      </td>
                      <td>{v}</td>
                      <td>{d}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
              <p className={w.note}>{rich(m.wiki.options.note, TAGS)}</p>
              <div className={w.examples}>
                {EXAMPLES.map(([label, wd, extra, text]) => (
                  <figure key={label} className={w.example}>
                    <figcaption>
                      <code>{label}</code>
                      <span>{text}</span>
                      <small>{`/you/${wd}?${extra.slice(1)}`.replace(/%20/g, " ")}</small>
                    </figcaption>
                    <Shot src={`/${wd}?user=BaranDev${extra}`} alt={m.wiki.options.exampleAlt(cardName(wd), label)} />
                  </figure>
                ))}
                <figure className={w.example}>
                  <figcaption>
                    <code>scale=1</code>
                    <span>{m.wiki.options.examples.scale}</span>
                    <small>/you/stats?scale=1</small>
                  </figcaption>
                  <Shot src="/stats?user=BaranDev" alt={m.wiki.options.scaleAlt} scale={1} />
                </figure>
              </div>
            </section>

            <section id="messages" className={w.section}>
              <h2>{m.wiki.messages.title}</h2>
              <p>{m.wiki.messages.intro}</p>
              <div className={w.messages}>
                {MESSAGES.map(([kind, text]) => (
                  <figure key={kind}>
                    <Shot src={`/demo/message?kind=${kind}`} alt={m.wiki.messages.alt(kind)} />
                    <figcaption>
                      <code>{kind}</code>
                      <span>{text}</span>
                    </figcaption>
                  </figure>
                ))}
              </div>
            </section>

            <section id="limits" className={w.section}>
              <h2>{m.wiki.limits.title}</h2>
              <ul className={w.list}>
                <li>{rich(m.wiki.limits.every12, TAGS)}</li>
                <li>{rich(m.wiki.limits.first, TAGS)}</li>
                <li>{rich(m.wiki.limits.hourly, TAGS)}</li>
                <li>{rich(m.wiki.limits.private, TAGS)}</li>
              </ul>
            </section>

            <section id="self-hosting" className={w.section}>
              <h2>{m.wiki.selfHosting.title}</h2>
              <p>{rich(m.wiki.selfHosting.intro, TAGS)}</p>
              <Code>{`git clone ${REPO}
cd questlog-github-stats
docker build -t questlog .
docker run -d -p 8080:8080 --env-file .env -v questlog-data:/data questlog`}</Code>
              <p>{rich(m.wiki.selfHosting.env, TAGS)}</p>
              <Code>{`GITHUB_TOKEN=github_pat_...`}</Code>
              <p className={w.note}>{rich(m.wiki.selfHosting.note, TAGS)}</p>
            </section>

            <section id="faq" className={w.section}>
              <h2>{m.wiki.faq.title}</h2>
              <Faq items={m.wiki.faq.items} />
            </section>
          </div>
        </div>
      </main>
      <PreviewLinks place={m.allCards.wikiPlace} />
      <Newsletter place="wiki" />
      <Footer />
    </>
  );
}
