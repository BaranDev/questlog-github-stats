import type { MetadataRoute } from "next";
import { HOST } from "@/components/data";
import { m } from "@/i18n";

export const dynamic = "force-static";

/** When each page's content last changed. Search engines only trust the date when it is true, so change it with the
 * page, not with every build. */
const PAGES: [path: string, updated: string][] = [
  ["/", "2026-12-25"],
  ["/builder", "2026-12-27"],
  ["/cards", "2026-12-25"],
  ["/wiki", "2026-12-28"],
  ...m.guides.list.map((g): [string, string] => [`/${g.slug}`, ["github-languages-card", "readme-banners"].includes(g.slug) ? "2026-12-27" : "2026-12-28"]),
  ["/newsletter", "2026-12-25"],
  ["/status", "2026-10-28"],
  ["/privacy", "2026-12-28"],
];

export default function sitemap(): MetadataRoute.Sitemap {
  return PAGES.map(([path, lastModified]) => ({ url: HOST + path, lastModified }));
}
