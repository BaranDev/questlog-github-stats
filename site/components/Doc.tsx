// The parts the wiki and the guides share.
import { PreviewHint } from "./Preview";
import { snap } from "./data";
import w from "@/app/wiki/wiki.module.css";

/** A live card that links to its full size; with `dark`, readers in dark mode see that address instead. The link is
 * nofollow: it leads to an image drawn on demand, not to a page a search engine should index. */
export function Shot({ src, alt, scale = 2, h = 128, dark }: { src: string; alt: string; scale?: number; h?: number; dark?: string }) {
  const img = <img className="pix" src={snap(`${src}&scale=${scale}`)} width={320 * scale} height={h * scale} alt={alt} loading="lazy" />;
  return (
    <a className={w.shot} href={src} rel="nofollow" data-preview="" data-name={alt} data-h={h}>
      {dark ? (
        <picture>
          <source media="(prefers-color-scheme: dark)" srcSet={snap(`${dark}&scale=${scale}`)} />
          {img}
        </picture>
      ) : (
        img
      )}
      <PreviewHint />
    </a>
  );
}

export function Code({ children }: { children: string }) {
  return (
    <pre className={w.code} tabIndex={0}>
      <code>{children}</code>
    </pre>
  );
}

export function Faq({ items }: { items: { q: string; a: string }[] }) {
  return (
    <div className={w.faq}>
      {items.map(({ q, a }) => (
        <details key={q}>
          <summary>{q}</summary>
          <p>{a}</p>
        </details>
      ))}
    </div>
  );
}
