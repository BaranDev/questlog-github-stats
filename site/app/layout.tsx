import type { Metadata, Viewport } from "next";
import localFont from "next/font/local";
import "./globals.css";
import LessMotion from "@/components/LessMotion";
import { HOST, ogImages } from "@/components/data";
import { lang, m } from "@/i18n";

const scaly = localFont({
  src: [
    { path: "./fonts/ScalySans.woff2", weight: "400" },
    { path: "./fonts/ScalySans-Bold.woff2", weight: "700" },
  ],
  variable: "--font-scaly",
  display: "swap",
});
const nodesto = localFont({ src: "./fonts/NodestoCapsCondensed-Bold.woff2", variable: "--font-nodesto", display: "swap" });
const silk = localFont({ src: "./fonts/Silkscreen-Bold.woff2", weight: "700", variable: "--font-mark", display: "swap" });

const meta = m.meta.home;

export const metadata: Metadata = {
  metadataBase: new URL(HOST),
  alternates: { canonical: "/" },
  openGraph: {
    type: "website",
    url: "/",
    siteName: meta.siteName,
    title: meta.ogTitle,
    description: meta.ogDescription,
    images: ogImages("home", meta.ogImageAlt),
  },
  title: meta.title,
  description: meta.description,
  icons: { icon: "/static/favicon.svg" },
};

const FAILED_SVG = `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 640 256'><rect width='640' height='256' fill='#251a14'/><text x='320' y='120' fill='#f2e6c9' font-family='system-ui,sans-serif' font-size='26' text-anchor='middle'>${m.site.failedCard.title}</text><text x='320' y='158' fill='#f2e6c9' fill-opacity='.7' font-family='system-ui,sans-serif' font-size='22' text-anchor='middle'>${m.site.failedCard.hint}</text></svg>`;
const FAILED_CARD = `document.addEventListener("error",function(e){var i=e.target;if(!i||i.tagName!=="IMG"||i.src.indexOf("data:")===0)return;try{var u=new URL(i.src);if(u.origin!==location.origin||!/\\/(stats|languages|streak|forest|quests)\\/|\\/static\\/cards\\//.test(u.pathname+"/"))return}catch(_){return}i.src="data:image/svg+xml,"+encodeURIComponent(${JSON.stringify(FAILED_SVG)})},true)`;

/** The day and night switch (components/TimeSwitch.tsx). A choice is kept in this browser and rewrites the media of every
 * picture that follows the reader's theme; without one, the theme decides. Runs before the first paint. */
const TIME = `(function(){var r=document.documentElement,D="(prefers-color-scheme: dark)",K="questlog-time",t;
function apply(){document.querySelectorAll("source[media]").forEach(function(s){var m=s.getAttribute("data-m")||s.media;if(m.indexOf(D)<0)return;s.setAttribute("data-m",m);var n=m.replace(D,t==="night"?"(min-width: 0px)":"(max-width: 0px)");if(s.media!==n)s.media=n})}
window.questlogTime=function(v){t=v;r.setAttribute("data-time",t);try{localStorage.setItem(K,t)}catch(e){}apply()};
try{t=localStorage.getItem(K)}catch(e){}
if(t==="day"||t==="night"){r.setAttribute("data-time",t);document.addEventListener("DOMContentLoaded",apply)}})()`;

export const viewport: Viewport = { colorScheme: "light dark" };

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang={lang} className={`${scaly.variable} ${nodesto.variable} ${silk.variable}`} suppressHydrationWarning>
      <body>
        <script dangerouslySetInnerHTML={{ __html: TIME }} />
        {/* a card that fails to load says so in plain words instead of showing a broken image */}
        <script dangerouslySetInnerHTML={{ __html: FAILED_CARD }} />
        {children}
        <LessMotion />
      </body>
    </html>
  );
}
