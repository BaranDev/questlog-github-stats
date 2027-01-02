"use client";

import { useEffect, useRef, useState } from "react";
import { Check, Copy, Music } from "lucide-react";
import Pic from "../Pic";
import Place from "../Place";
import { LOGIN, loginIn } from "../builder/cards";
import { probe, type Status } from "../probe";
import { COUNTER, DECORATIONS, DEMO_USER, HOST, OWN_WIDGETS, SCENES, SCENE_WIDGETS, card, cardAlt, cardLine, cardName, hasOwnPainting, sceneName, siteLink, snap, type Widget } from "../data";
import { TAGS } from "../tags";
import { m, rich } from "@/i18n";
import s from "./home.module.css";

const H = m.home;
const FIRES = [0, 3, 14, 60] as const;

const banner = (name: string, title: string, night = false) =>
  `/decorations/${name}?${title ? `title=${encodeURIComponent(title)}&` : ""}scale=2${night ? "&time=night" : ""}`;

/** The home page is one place at a time: the scene picked on the map paints the top of the page, colors the rest of it
 * and holds every card on it. */
export default function Home() {
  const [scene, setScene] = useState("forest");
  const [typed, setTyped] = useState("");
  /** The login whose real cards are on the page; the demo profile's until someone asks for their own. */
  const [login, setLogin] = useState("");
  /** Goes up with every ask, so asking for the same login again looks again. */
  const [asked, setAsked] = useState(0);
  const [slow, setSlow] = useState(false);
  const [status, setStatus] = useState<Status | "idle">("idle");
  const [wrong, setWrong] = useState("");
  const [copied, setCopied] = useState<"" | "yes" | "no">("");
  /** Whose card the visitor clicked to get here. */
  const [guest, setGuest] = useState("");
  const field = useRef<HTMLInputElement>(null);

  // a click on somebody's card opens the page with their cards on it
  useEffect(() => {
    const u = new URLSearchParams(window.location.search).get("u") ?? "";
    if (!LOGIN.test(u)) return;
    setGuest(u);
    setLogin(u);
    setStatus("checking");
    setAsked(1);
  }, []);

  // a first visit's stats take a few seconds: look again until they are in, for up to two minutes
  useEffect(() => {
    if (!login || (status !== "checking" && status !== "placeholder")) return;
    let stop = false;
    setSlow(false);
    const late = window.setTimeout(() => setSlow(true), 10_000);
    (async () => {
      for (let n = 0; n < 30 && !stop; n++) {
        const kind = await probe(login);
        if (stop) return;
        setStatus(kind);
        if (kind !== "placeholder") return;
        await new Promise((r) => window.setTimeout(r, 4000));
      }
      if (!stop) setStatus("failed");
    })();
    return () => {
      stop = true;
      window.clearTimeout(late);
    };
    // only a new ask starts a new look
  }, [asked]);

  const name = loginIn(typed);
  const known = LOGIN.test(name);
  const ask = (e: React.FormEvent) => {
    e.preventDefault();
    if (!known) return setWrong(name ? H.copy.invalid : H.copy.empty);
    setWrong("");
    setGuest("");
    setStatus("checking");
    setLogin(name);
    setAsked((n) => n + 1);
  };

  const mine = login !== "" && status === "card";
  // someone's own cards use the very address their README will, so the server draws each of them once
  const src = (w: Widget, time: "day" | "night") =>
    mine ? `/${login}/${w}${hasOwnPainting(w) ? "" : `/${scene}`}${time === "night" ? "/night" : ""}` : snap(card(w, scene, `${time === "night" ? "&time=night" : ""}&scale=2`));
  const who = mine ? login : DEMO_USER;
  // until there is a login the lines hold a word that can't be one, so nobody ends up with a stranger's cards
  const line = (w: Widget) => cardLine(cardAlt(w), `${HOST}/${known ? name : "YOUR_LOGIN"}/${w}${hasOwnPainting(w) ? "" : `/${scene}`}`, siteLink(known ? name : ""));
  const lines = SCENE_WIDGETS.map(line).join("\n");

  const copy = async () => {
    if (!known) {
      setWrong(name ? H.copy.invalid : H.copy.empty);
      field.current?.focus();
      return;
    }
    try {
      await navigator.clipboard.writeText(lines);
      setCopied("yes");
    } catch {
      setCopied("no");
    }
    window.setTimeout(() => setCopied(""), 2200);
  };

  const waiting = status === "checking" || status === "placeholder";
  // whoever came by a card asked for nothing yet, so they only hear whose cards these are
  const said = wrong || (guest ? (mine ? H.copy.guest(guest) : "") : login && status !== "idle" ? H.copy.status[waiting && slow ? "slow" : status](login) : "");

  return (
    <>
      <Place scene={scene} title={H.hero.title} className={s.hero} />
      <main id="top" className={`page ${s.main}`}>
        <section className={s.offer}>
          <p className="lede">{guest ? H.hero.guest(guest) : H.hero.line}</p>
          <p className={s.ctas}>
            <a className="btn" href="/builder">
              {H.hero.make}
            </a>
            <a className="btn btn-ghost" href="#yours">
              {H.hero.see}
            </a>
            <a className="btn btn-ghost" href="/year">
              <Music aria-hidden="true" />
              {H.hero.year}
            </a>
          </p>
        </section>

        <section className={s.fix} aria-labelledby="fix-title">
          <div>
            <h2 id="fix-title">{H.fix.title}</h2>
            <p>{H.fix.text}</p>
          </div>
          <form action="/builder">
            <label htmlFor="fix-login">{H.copy.login}</label>
            <div className={s.ask}>
              <input id="fix-login" name="u" className="well" required maxLength={80} autoComplete="username" autoCapitalize="none" spellCheck={false} />
              <button type="submit" className="btn">
                {H.fix.check}
              </button>
            </div>
          </form>
        </section>

        <fieldset className={s.scenes} id="scenes">
          <legend>
            <h2>{H.map.title}</h2>
            <span>{H.map.lede}</span>
          </legend>
          <div className={s.map}>
            {SCENES.map((sc) => (
              <label key={sc} className={s.spot}>
                <input type="radio" name="scene" value={sc} checked={sc === scene} onChange={() => setScene(sc)} />
                <Pic day={`/art/${sc}/streak-steady.webp`} night={`/art/${sc}/streak-steady-night.webp`} w={320} h={128} alt="" />
                <span className="sign">{sceneName(sc)}</span>
              </label>
            ))}
          </div>
        </fieldset>

        <section className={s.yours} id="yours" aria-labelledby="yours-title">
          <div className={s.stack}>
            {SCENE_WIDGETS.map((w) => (
              <Pic
                key={w}
                day={src(w, "day")}
                night={src(w, "night")}
                alt={H.copy.alt(who, cardAlt(w), sceneName(scene).toLowerCase())}
              />
            ))}
          </div>
          <div className={s.take}>
            <h2 id="yours-title">{H.copy.title}</h2>
            <form onSubmit={ask} noValidate>
              <label htmlFor="login">{H.copy.login}</label>
              <div className={s.ask}>
                <input
                  id="login"
                  ref={field}
                  className="well"
                  value={typed}
                  onChange={(e) => {
                    setTyped(e.target.value);
                    setWrong("");
                  }}
                  autoComplete="username"
                  autoCapitalize="none"
                  spellCheck={false}
                  aria-invalid={wrong ? true : undefined}
                  aria-describedby="login-said"
                />
                <button type="submit" className="btn btn-ghost" disabled={status === "checking"}>
                  {H.copy.show}
                </button>
              </div>
              <p id="login-said" className={s.said} role="status" data-wrong={wrong || (!guest && ["unknown", "failed", "removed", "offline", "error"].includes(status)) ? "" : undefined}>
                {said}
              </p>
            </form>
            <pre className={`well ${s.lines}`} tabIndex={0}>
              <code>{lines}</code>
            </pre>
            <button type="button" className="btn" onClick={copy} aria-live="polite">
              {copied === "yes" ? <Check aria-hidden="true" /> : <Copy aria-hidden="true" />}
              {copied === "yes" ? H.copy.copied : copied === "no" ? H.copy.copyFailed : H.copy.button}
            </button>
            <p>{rich(H.copy.where, TAGS)}</p>
            <dl className={s.rows}>
              {([...SCENE_WIDGETS, COUNTER] as const).map((w) => (
                <div key={w}>
                  <dt>{cardName(w)}</dt>
                  <dd>{rich(H.copy.about[w], TAGS)}</dd>
                </div>
              ))}
            </dl>
          </div>
        </section>

        <section aria-labelledby="fire-title">
          <h2 id="fire-title">{H.fire.title}</h2>
          <p className={`lede ${s.under}`}>{H.fire.lede}</p>
          <ol className={s.fires}>
            {FIRES.map((n, i) => {
              const at = (time: string) => snap(`/demo/streak?scene=${scene}&streak=${n}&time=${time}&scale=2`);
              return (
                <li key={n}>
                  <Pic day={at("day")} night={at("night")} alt={H.fire.alt(n)} />
                  <strong>{H.fire.steps[i].name}</strong> {H.fire.steps[i].days}
                </li>
              );
            })}
          </ol>
        </section>

        <section aria-labelledby="own-title">
          <h2 id="own-title">{H.own.title}</h2>
          <p className={`lede ${s.under}`}>{H.own.lede}</p>
          <div className={s.own}>
            {OWN_WIDGETS.map((w) => (
              <figure key={w}>
                <Pic day={src(w, "day")} night={src(w, "night")} alt={H.own.alt(who, cardAlt(w).toLowerCase())} />
                <figcaption>
                  <strong>{H.own.cards[w].name}</strong> {H.own.cards[w].text}
                  <pre className={`well ${s.lines}`} tabIndex={0}>
                    <code>{line(w)}</code>
                  </pre>
                </figcaption>
              </figure>
            ))}
          </div>
        </section>

        <section aria-labelledby="banners-title">
          <h2 id="banners-title">{H.banners.title}</h2>
          <p className={`lede ${s.under}`}>{rich(H.banners.lede, TAGS)}</p>
          <div className={s.banners}>
            {DECORATIONS.map((d) => (
              <Pic
                key={d.name}
                day={snap(banner(d.name, d.title))}
                night={snap(banner(d.name, d.title, true))}
                h={d.h * 2}
                alt={H.banners.alt(d.label, d.title)}
              />
            ))}
          </div>
        </section>

        <section className={s.facts} aria-labelledby="facts-title">
          <h2 id="facts-title">{H.facts.title}</h2>
          <dl className={s.rows}>
            {H.facts.rows.map(([label, text]) => (
              <div key={label}>
                <dt>{label}</dt>
                <dd>{rich(text, TAGS)}</dd>
              </div>
            ))}
          </dl>
        </section>
      </main>
    </>
  );
}
