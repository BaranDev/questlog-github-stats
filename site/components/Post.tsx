import Place from "./Place";
import Footer from "./Footer";
import Newsletter from "./Newsletter";
import JsonLd, { AUTHOR, crumbs, faqPage } from "./JsonLd";
import { PreviewLinks } from "./Preview";
import { Code, Faq, Shot } from "./Doc";
import { TAGS } from "./tags";
import { DECORATIONS, HOST, OWN_WIDGETS, SCENES, SCENE_WIDGETS, card, cardAlt, cardName, sceneName, snap } from "./data";
import { FIRES, STATS_ROWS } from "./reference";
import { m, rich } from "@/i18n";
import type { Block, Post as PostText } from "@/i18n/en/blog";
import w from "@/app/wiki/wiki.module.css";
import s from "./Post.module.css";

const B = m.blog;
/** The cards that have a post of their own. */
type Told = (typeof SCENE_WIDGETS)[number];
const NAMES: Record<Told, string> = {
  stats: B.list[0].link,
  streak: B.list[1].link,
  languages: B.list[2].link,
};

/** The place each post is in; its card at the top is of the same scene. */
const TOP: Record<Told, string> = { stats: "castle-sky", streak: "forest-moonlit", languages: "witch-cottage" };
const PLACES: Record<string, string> = { "readme-banners": "rose-garden", "github-profile-readme": "observatory", "github-readme-stats-not-working": "castle-storm" };
const placeOf = (post: PostText) => PLACES[post.slug] ?? TOP[post.widget ?? "stats"];

/** A post's picture: a card, or a banner for the one about banners. `lead`: the first thing on the page to load. */
function Top({ post, lead }: { post: PostText; lead?: boolean }) {
  const widget = post.widget ?? (post.slug === "readme-banners" ? null : "stats");
  const scene = placeOf(post);
  const at = (time: string) =>
    widget
      ? card(widget, scene, `&time=${time}${widget === "streak" ? "&fire=themed" : ""}&scale=2`)
      : `/decorations/reading-nook?title=About%20Me&scale=2${time === "night" ? "&time=night" : ""}`;
  return (
    <picture className={`pix ${w.top}`}>
      <source media="(prefers-color-scheme: dark)" srcSet={snap(at("night"))} />
      <img
        src={snap(at("day"))}
        fetchPriority={lead ? "high" : undefined}
        loading={lead ? undefined : "lazy"}
        width={640}
        height={256}
        alt={widget ? B.sceneAlt(NAMES[widget], sceneName(scene).toLowerCase()) : m.wiki.decorations.alt(DECORATIONS[0].label, "About Me")}
      />
    </picture>
  );
}

const words = ({ answer, blocks, faq }: PostText) =>
  [answer, ...blocks.flatMap((b) => [b.title, ...(b.p ?? []), ...(b.steps ?? []), ...(b.list ?? []), b.after ?? ""]), ...faq.flatMap(({ q, a }) => [q, a])]
    .join(" ")
    .split(/\s+/).length;

/** Who wrote it, when, and how long it takes to read. */
function Byline({ post, author }: { post: PostText; author?: boolean }) {
  return (
    <p className={s.byline}>
      {author && (
        <a href={AUTHOR.url} rel="author">
          {B.by(B.author)}
        </a>
      )}
      <time dateTime={post.published}>{B.day(post.published)}</time>
      {author && post.updated !== post.published && <time dateTime={post.updated}>{B.updated(post.updated)}</time>}
      <span>{B.minutes(Math.max(1, Math.round(words(post) / 220)))}</span>
    </p>
  );
}

/** Posts as a list: picture, title, date and what each is about. */
export function Posts({ posts, level: H = "h2", lead }: { posts: PostText[]; level?: "h2" | "h3"; lead?: boolean }) {
  return (
    <ul className={s.posts}>
      {posts.map((p, i) => (
        <li key={p.slug} className={s.post}>
          <Top post={p} lead={lead && i === 0} />
          <H>
            <a href={`/blog/${p.slug}`}>{p.title}</a>
          </H>
          <Byline post={p} />
          <p>{p.meta.description}</p>
        </li>
      ))}
    </ul>
  );
}

/** What a search engine reads about a post. */
export const posting = (p: PostText) => ({
  "@type": "BlogPosting",
  "@id": `${HOST}/blog/${p.slug}#post`,
  url: `${HOST}/blog/${p.slug}`,
  mainEntityOfPage: `${HOST}/blog/${p.slug}`,
  headline: p.title,
  description: p.meta.description,
  image: `${HOST}/static/og/${p.slug}.png`,
  datePublished: p.published,
  dateModified: p.updated,
  wordCount: words(p),
  inLanguage: "en",
  author: AUTHOR,
  publisher: AUTHOR,
});

/** A demo card by day that turns to night for readers in dark mode. */
function Themed({ widget, scene }: { widget: Told; scene: string }) {
  const at = (time: string) => card(widget, scene, `&time=${time}${widget === "streak" ? "&fire=themed" : ""}`);
  return <Shot src={at("day")} dark={at("night")} alt={B.sceneAlt(NAMES[widget], sceneName(scene).toLowerCase())} />;
}

function Show({ show, widget = "stats" }: { show: NonNullable<Block["show"]>; widget?: Told }) {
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
                alt={`${B.sceneAlt(NAMES[widget], "forest")}, ${time}`}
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

export default function Post({ post }: { post: PostText }) {
  const toc = [...post.blocks.map((b) => [b.id, b.title]), ["faq", B.faqTitle]];
  const at = B.newest.indexOf(post);
  const next = [1, 2, 3].map((n) => B.newest[(at + n) % B.newest.length]);
  return (
    <>
      <a className="skip" href="#doc">
        {m.site.skip}
      </a>
      <Place scene={placeOf(post)} title={post.title} at="/blog" />
      <main className="page">
        <JsonLd data={{ "@graph": [posting(post), crumbs([B.label, "/blog"], [post.title, `/blog/${post.slug}`]), faqPage(post.faq)] }} />
        <header className={`opening ${w.withTop}`}>
          <div className={w.intro}>
            <Byline post={post} author />
            <p className="lede">{post.answer}</p>
            <a className="btn" href="/builder">
              {B.make}
            </a>
          </div>
          <Top post={post} lead />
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
            {post.blocks.map((b) => (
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
                {b.show && <Show show={b.show} widget={post.widget} />}
              </section>
            ))}
            <section id="faq" className={w.section}>
              <h2>{B.faqTitle}</h2>
              <Faq items={post.faq} />
            </section>
          </div>
        </div>

        <section aria-labelledby="next" className={s.next}>
          <h2 id="next">{B.more}</h2>
          <Posts posts={next} level="h3" />
          <a className="btn btn-ghost" href="/blog">
            {B.all}
          </a>
        </section>
      </main>
      <PreviewLinks place={post.link} />
      <Newsletter place="guide" />
      <Footer />
    </>
  );
}
