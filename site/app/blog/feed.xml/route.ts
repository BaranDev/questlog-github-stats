import { HOST } from "@/components/data";
import { m } from "@/i18n";

/** The blog as RSS, for feed readers. */
export const dynamic = "force-static";

const text = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

export function GET() {
  const B = m.blog;
  const items = B.newest.map(
    (p) => `    <item>
      <title>${text(p.title)}</title>
      <link>${HOST}/blog/${p.slug}</link>
      <guid>${HOST}/blog/${p.slug}</guid>
      <pubDate>${new Date(p.published).toUTCString()}</pubDate>
      <description>${text(p.meta.description)}</description>
    </item>`,
  );
  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">
  <channel>
    <title>${text(B.title)}</title>
    <link>${HOST}/blog</link>
    <atom:link href="${HOST}/blog/feed.xml" rel="self" type="application/rss+xml"/>
    <description>${text(B.meta.description)}</description>
    <language>en</language>
${items.join("\n")}
  </channel>
</rss>
`;
  return new Response(xml, { headers: { "content-type": "application/xml; charset=utf-8" } });
}
