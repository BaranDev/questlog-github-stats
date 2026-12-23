import type { Metadata } from "next";
import Nav from "@/components/Nav";
import Footer from "@/components/Footer";
import { m } from "@/i18n";
import w from "./wiki/wiki.module.css";

export const metadata: Metadata = { title: m.meta.notFound.title };

const N = m.site.notFound;

/** The server sends this page, as a 404, to a browser that opens a wrong address. */
export default function NotFound() {
  return (
    <>
      <Nav />
      <main id="top">
        <header className={w.header}>
          <h1 className={w.h1}>{N.title}</h1>
          <p className="lede">{N.lede}</p>
          <p className={w.links}>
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
        </header>
      </main>
      <Footer />
    </>
  );
}
