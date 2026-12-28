import { HOST } from "./data";
import { m } from "@/i18n";

/** Structured data (schema.org) for search engines, as a script tag. */
export default function JsonLd({ data }: { data: Record<string, unknown> }) {
  const json = JSON.stringify({ "@context": "https://schema.org", ...data }).replace(/</g, "\\u003c");
  return <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: json }} />;
}

export const faqPage = (items: { q: string; a: string }[]) => ({
  "@type": "FAQPage",
  mainEntity: items.map(({ q, a }) => ({ "@type": "Question", name: q, acceptedAnswer: { "@type": "Answer", text: a } })),
});

export const AUTHOR = { "@type": "Person", "@id": `${HOST}/#author`, name: m.blog.author, url: "https://github.com/BaranDev" };

/** Where a page sits on the site, from the front page down. */
export const crumbs = (...path: [name: string, href: string][]) => ({
  "@type": "BreadcrumbList",
  itemListElement: [[m.meta.home.siteName, "/"], ...path].map(([name, href], i) => ({ "@type": "ListItem", position: i + 1, name, item: HOST + href })),
});
