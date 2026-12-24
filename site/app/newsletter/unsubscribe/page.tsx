import type { Metadata } from "next";
import Footer from "@/components/Footer";
import { KeyPage } from "@/components/Newsletter";
import Place from "@/components/Place";
import { m } from "@/i18n";

// Only the emails lead here.
export const metadata: Metadata = {
  title: `${m.newsletter.unsubscribe.title} | questlog`,
  alternates: { canonical: "/newsletter" },
  robots: { index: false },
};

export default function Page() {
  return (
    <>
      <Place scene="forest" art="/static/post" title={m.newsletter.page.title} />
      <KeyPage what="unsubscribe" />
      <Footer />
    </>
  );
}
