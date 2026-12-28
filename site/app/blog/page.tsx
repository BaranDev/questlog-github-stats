import type { Metadata } from "next";
import Footer from "@/components/Footer";
import JsonLd, { AUTHOR, crumbs } from "@/components/JsonLd";
import Newsletter from "@/components/Newsletter";
import Place from "@/components/Place";
import { Posts, posting } from "@/components/Post";
import { HOST, ogImages } from "@/components/data";
import { m } from "@/i18n";

const B = m.blog;

export const metadata: Metadata = {
  title: B.meta.title,
  description: B.meta.description,
  alternates: { canonical: "/blog", types: { "application/rss+xml": "/blog/feed.xml" } },
  openGraph: {
    type: "website",
    url: "/blog",
    siteName: m.meta.home.siteName,
    title: B.meta.ogTitle,
    description: B.meta.description,
    images: ogImages("blog", B.meta.ogImageAlt),
  },
};

export default function BlogPage() {
  const blog = { "@type": "Blog", "@id": `${HOST}/blog#blog`, url: `${HOST}/blog`, name: B.title, description: B.meta.description, author: AUTHOR, blogPost: B.newest.map(posting) };
  return (
    <>
      <a className="skip" href="#top">
        {m.site.skip}
      </a>
      <Place scene="observatory" title={B.title} at="/blog" />
      <main id="top" className="page">
        <JsonLd data={{ "@graph": [blog, crumbs([B.label, "/blog"])] }} />
        <div className="opening">
          <p className="lede">{B.lede}</p>
        </div>
        <Posts posts={B.newest} lead />
      </main>
      <Newsletter place="guide" />
      <Footer />
    </>
  );
}
