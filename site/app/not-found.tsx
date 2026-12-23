import type { Metadata } from "next";
import Place from "@/components/Place";
import Footer from "@/components/Footer";
import { m } from "@/i18n";

export const metadata: Metadata = { title: m.meta.notFound.title };

const N = m.site.notFound;

/** The server sends this page, as a 404, to a browser that opens a wrong address. */
export default function NotFound() {
  return (
    <>
      <Place scene="forest-misty" title={N.title} />
      <main id="top" className="page">
        <div className="opening">
          <p className="lede">{N.lede}</p>
          <p className="buttons">
            <a className="btn btn-primary" href="/builder">
              {m.site.nav.makeCards}
            </a>
            <a className="btn btn-ghost" href="/cards">
              {m.site.nav.allCards}
            </a>
            <a className="btn btn-ghost" href="/wiki">
              {m.site.nav.wiki}
            </a>
          </p>
        </div>
      </main>
      <Footer />
    </>
  );
}
