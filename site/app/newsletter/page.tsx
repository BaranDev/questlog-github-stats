import type { Metadata } from "next";
import Footer from "@/components/Footer";
import { SignUp } from "@/components/Newsletter";
import Place from "@/components/Place";
import { ogImages } from "@/components/data";
import { m } from "@/i18n";
import home from "@/components/home/home.module.css";
import s from "@/components/Newsletter.module.css";

const N = m.newsletter;

export const metadata: Metadata = {
  title: N.meta.title,
  description: N.meta.description,
  alternates: { canonical: "/newsletter" },
  openGraph: {
    url: "/newsletter",
    title: N.meta.ogTitle,
    description: N.meta.ogDescription,
    images: ogImages("home", N.meta.ogImageAlt),
  },
};

export default function NewsletterPage() {
  return (
    <>
      <a className="skip" href="#top">
        {m.site.skip}
      </a>
      <Place scene="forest" art="/static/post" title={N.page.title} />
      <main id="top" className={`page opening ${s.page}`}>
        <div>
          <p className="lede">{N.form.line}</p>
          <SignUp place="newsletter" />
        </div>
        <section aria-labelledby="what-title">
          <h2 id="what-title">{N.page.whatTitle}</h2>
          <dl className={home.rows}>
            {N.page.rows.map(([label, text]) => (
              <div key={label}>
                <dt>{label}</dt>
                <dd>{text}</dd>
              </div>
            ))}
          </dl>
        </section>
      </main>
      <Footer />
    </>
  );
}
