import type { Metadata } from "next";
import Post from "@/components/Post";
import { ogImages } from "@/components/data";
import { m } from "@/i18n";

// One page per post in the dictionary: /blog/github-stats-card and so on.
export const dynamicParams = false;
export const generateStaticParams = () => m.blog.list.map((p) => ({ post: p.slug }));

type Props = { params: Promise<{ post: string }> };
const find = async ({ params }: Props) => {
  const { post } = await params;
  return m.blog.list.find((p) => p.slug === post)!;
};

export async function generateMetadata(props: Props): Promise<Metadata> {
  const { slug, meta, published, updated } = await find(props);
  return {
    title: meta.title,
    description: meta.description,
    authors: { name: m.blog.author },
    alternates: { canonical: `/blog/${slug}`, types: { "application/rss+xml": "/blog/feed.xml" } },
    openGraph: {
      type: "article",
      url: `/blog/${slug}`,
      siteName: m.meta.home.siteName,
      title: meta.ogTitle,
      description: meta.description,
      publishedTime: published,
      modifiedTime: updated,
      authors: m.blog.author,
      images: ogImages(slug, m.blog.ogImageAlt(meta.ogTitle)),
    },
  };
}

export default async function PostPage(props: Props) {
  return <Post post={await find(props)} />;
}
