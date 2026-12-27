import type { Metadata } from "next";
import Guide from "@/components/Guide";
import { ogImages } from "@/components/data";
import { m } from "@/i18n";

// One page per guide in the dictionary: /github-stats-card, /github-streak-card and so on. The server lists the same
// addresses in PAGES (src/server/mod.rs).
export const dynamicParams = false;
export const generateStaticParams = () => m.guides.list.map((g) => ({ guide: g.slug }));

type Props = { params: Promise<{ guide: string }> };
const find = async ({ params }: Props) => {
  const { guide } = await params;
  return m.guides.list.find((g) => g.slug === guide)!;
};

export async function generateMetadata(props: Props): Promise<Metadata> {
  const { slug, meta } = await find(props);
  return {
    title: meta.title,
    description: meta.description,
    alternates: { canonical: `/${slug}` },
    openGraph: {
      type: "article",
      url: `/${slug}`,
      siteName: m.meta.home.siteName,
      title: meta.ogTitle,
      description: meta.description,
      images: ogImages(slug, m.guides.ogImageAlt(meta.ogTitle)),
    },
  };
}

export default async function GuidePage(props: Props) {
  return <Guide guide={await find(props)} />;
}
