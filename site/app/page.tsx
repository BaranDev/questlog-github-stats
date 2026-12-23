import Nav from "@/components/Nav";
import Footer from "@/components/Footer";
import Bento from "@/components/home/Bento";
import Themes from "@/components/home/Themes";
import CardStack from "@/components/home/CardStack";
import Marquee from "@/components/home/Marquee";
import Gallery from "@/components/home/Gallery";
import Decorations from "@/components/home/Decorations";
import JsonLd from "@/components/JsonLd";
import { DEMO_USER, HOST, REPO, snap } from "@/components/data";
import { lang, m } from "@/i18n";
import s from "./page.module.css";

const HERO = "/stats?user=BaranDev&scene=castle&scale=3";

const AUTHOR = { "@type": "Person", "@id": `${HOST}/#author`, name: "Cevdet Baran Oral", url: "https://github.com/BaranDev" };
const ABOUT = {
  "@graph": [
    { "@type": "WebSite", "@id": `${HOST}/#site`, name: m.meta.home.siteName, url: `${HOST}/`, inLanguage: lang, publisher: { "@id": AUTHOR["@id"] } },
    {
      "@type": "WebApplication",
      "@id": `${HOST}/#app`,
      name: m.meta.home.siteName,
      url: `${HOST}/`,
      description: m.meta.home.description,
      image: `${HOST}/static/og/home.png`,
      applicationCategory: "DeveloperApplication",
      operatingSystem: "Any",
      isAccessibleForFree: true,
      offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
      author: { "@id": AUTHOR["@id"] },
      sameAs: REPO,
    },
    { "@type": "SoftwareSourceCode", name: m.meta.home.siteName, codeRepository: REPO, programmingLanguage: "Rust", license: `${REPO}/blob/main/LICENSE`, author: { "@id": AUTHOR["@id"] } },
    AUTHOR,
  ],
};

export default function Home() {
  return (
    <>
      <JsonLd data={ABOUT} />
      {/* old /#demo links go to the builder */}
      <script dangerouslySetInnerHTML={{ __html: `if(location.hash==="#demo")location.replace("/builder")` }} />
      <a className="skip" href="#top">
        {m.site.skip}
      </a>
      <Nav />
      <main id="top" style={{ overflowX: "clip" }}>
        <section className={s.hero}>
          <div className={s.heroCopy}>
            <h1 className={s.h1}>{m.home.hero.title}</h1>
            <p className={s.heroLine}>{m.home.hero.line}</p>
            <div className={s.ctas}>
              <a className="btn btn-primary" href="/builder">
                {m.home.hero.make}
              </a>
              <a className="btn btn-ghost" href="/wiki">
                {m.home.hero.wiki}
              </a>
            </div>
          </div>
          <div className={s.heroArt}>
            <picture className="pix">
              <source media="(prefers-color-scheme: dark)" srcSet={snap(`${HERO}&time=night`)} />
              <img src={snap(HERO)} fetchPriority="high" width={960} height={384} alt={m.home.hero.alt(DEMO_USER)} />
            </picture>
          </div>
        </section>

        <Bento />
        <Themes />
        <CardStack />
        <Decorations />
        <Marquee />
        <Gallery />
      </main>
      <Footer />
    </>
  );
}
