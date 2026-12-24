import Footer from "@/components/Footer";
import Newsletter from "@/components/Newsletter";
import Home from "@/components/home/Home";
import JsonLd from "@/components/JsonLd";
import { HOST, REPO } from "@/components/data";
import { lang, m } from "@/i18n";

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

export default function HomePage() {
  return (
    <>
      <JsonLd data={ABOUT} />
      {/* old /#demo links go to the builder */}
      <script dangerouslySetInnerHTML={{ __html: `if(location.hash==="#demo")location.replace("/builder")` }} />
      <a className="skip" href="#top">
        {m.site.skip}
      </a>
      <Home />
      <Newsletter place="home" />
      <Footer />
    </>
  );
}
