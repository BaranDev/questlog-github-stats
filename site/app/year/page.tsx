import fs from "node:fs";
import path from "node:path";
import type { Metadata } from "next";
import Footer from "@/components/Footer";
import Newsletter from "@/components/Newsletter";
import JsonLd from "@/components/JsonLd";
import Place from "@/components/Place";
import { HOST, ogImages } from "@/components/data";
import Year from "@/components/year/Year";
import { m } from "@/i18n";

const Y = m.year;

export const metadata: Metadata = {
  title: Y.meta.title,
  description: Y.meta.description,
  alternates: { canonical: "/year" },
  openGraph: { url: "/year", title: Y.meta.ogTitle, description: Y.meta.ogDescription, images: ogImages("year", Y.meta.ogImageAlt) },
};

const APP = {
  "@type": "WebApplication",
  name: Y.meta.ogTitle,
  url: `${HOST}/year`,
  description: Y.meta.description,
  applicationCategory: "MultimediaApplication",
  operatingSystem: "Any",
  isAccessibleForFree: true,
  offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
};

export default function YearPage() {
  // the cards' own letters, so the film writes with the same hand
  const alphabet = fs.readFileSync(path.join(process.cwd(), "../src/alphabet.txt"), "utf8");
  return (
    <>
      <JsonLd data={APP} />
      <a className="skip" href="#top">
        {m.site.skip}
      </a>
      <Place scene="castle-aurora" title={Y.title} at="/year" />
      <main id="top" className="page">
        <Year alphabet={alphabet} />
      </main>
      <Newsletter place="year" />
      <Footer />
    </>
  );
}
