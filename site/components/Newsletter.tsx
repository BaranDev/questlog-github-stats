"use client";

import { useEffect, useId, useRef, useState } from "react";
import { m, rich } from "@/i18n";
import s from "./Newsletter.module.css";

const N = m.newsletter;
const F = N.form;
const LOOKS_RIGHT = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

/** The page a form is on, kept with the address so the admin page can show where readers come from. */
type Where = "home" | "builder" | "cards" | "wiki" | "guide" | "newsletter";

/** The sign-up form. The address counts only once the button in the confirmation email is pressed. */
export function SignUp({ place }: { place: Where }) {
  const id = useId();
  const [email, setEmail] = useState("");
  const [trap, setTrap] = useState("");
  const [state, setState] = useState<"" | "sending" | "sent">("");
  const [wrong, setWrong] = useState("");
  const field = useRef<HTMLInputElement>(null);
  const said = useRef<HTMLDivElement>(null);

  // the form is gone once it is sent, so whoever used it with a keyboard or a screen reader lands on what replaced it
  useEffect(() => {
    if (state === "sent") said.current?.focus();
  }, [state]);

  const fail = (why: string) => {
    setState("");
    setWrong(why);
    field.current?.focus();
  };
  const send = async (e: React.FormEvent) => {
    e.preventDefault();
    if (state === "sending") return;
    const address = email.trim();
    if (!LOOKS_RIGHT.test(address)) return fail(address ? F.invalid : F.empty);
    setWrong("");
    setState("sending");
    try {
      const r = await fetch("/api/newsletter/subscribe", { method: "POST", body: JSON.stringify({ email: address, place, website: trap }) });
      if (r.ok) return setState("sent");
      const why = await r.json().catch(() => null);
      fail(why?.error ?? F.failed);
    } catch {
      fail(F.offline);
    }
  };

  if (state === "sent") {
    return (
      <div ref={said} tabIndex={-1} className={s.sent} role="status">
        <h3>{F.sentTitle}</h3>
        <p>{rich(F.sent, { b: () => <strong>{email.trim()}</strong> })}</p>
        <p>{F.spam}</p>
        <button
          type="button"
          className="btn btn-ghost"
          onClick={() => {
            setEmail("");
            setState("");
          }}
        >
          {F.another}
        </button>
      </div>
    );
  }
  return (
    <form className={s.form} onSubmit={send} noValidate>
      <label htmlFor={`${id}-email`}>{F.email}</label>
      <div className={s.ask}>
        <input
          ref={field}
          id={`${id}-email`}
          className="well"
          type="email"
          name="email"
          autoComplete="email"
          value={email}
          onChange={(e) => {
            setEmail(e.target.value);
            setWrong("");
          }}
          aria-invalid={wrong ? true : undefined}
          aria-describedby={`${id}-said`}
        />
        <button type="submit" className="btn" disabled={state === "sending"}>
          {state === "sending" ? F.sending : F.button}
        </button>
      </div>
      <p id={`${id}-said`} className={s.wrong} role="alert">
        {wrong}
      </p>
      <div className={s.trap} aria-hidden="true">
        <label htmlFor={`${id}-website`}>{F.trap}</label>
        <input id={`${id}-website`} name="website" tabIndex={-1} autoComplete="off" value={trap} onChange={(e) => setTrap(e.target.value)} />
      </div>
      <p className={s.fine}>{rich(F.fine, { privacy: (c) => <a href="/privacy#newsletter">{c}</a> })}</p>
    </form>
  );
}

/** The forest's post office with the sign-up form in front of it, at the end of a page. */
export default function Newsletter({ place }: { place: Where }) {
  return (
    <section className={s.band} id="newsletter" aria-labelledby="newsletter-title">
      <PostOffice className={s.art} />
      <div className={s.in}>
        <h2 id="newsletter-title" className="sign">
          {F.title}
        </h2>
        <p>{F.line}</p>
        <SignUp place={place} />
      </div>
    </section>
  );
}

const DARK = "(prefers-color-scheme: dark)";
const STILL = "(prefers-reduced-motion: reduce)";

function PostOffice({ className }: { className: string }) {
  return (
    <picture className={`pix ${className}`}>
      <source media={`${STILL} and ${DARK}`} srcSet="/static/post/night-still.webp" suppressHydrationWarning />
      <source media={STILL} srcSet="/static/post/day-still.webp" />
      <source media={DARK} srcSet="/static/post/night.webp" suppressHydrationWarning />
      <img src="/static/post/day.webp" width={320} height={128} alt="" loading="lazy" />
    </picture>
  );
}

/** What the buttons in the emails open: one more button, because mail scanners open every link in an email and must not
 * confirm or unsubscribe anyone. The key is behind the # of the address, which no server ever sees. */
export function KeyPage({ what }: { what: "confirm" | "unsubscribe" }) {
  const W = N[what];
  const [key, setKey] = useState<string | null>(null);
  const [state, setState] = useState<"" | "working" | "done" | "gone">("");
  const [email, setEmail] = useState("");
  const [wrong, setWrong] = useState("");
  const title = useRef<HTMLHeadingElement>(null);

  useEffect(() => setKey(new URLSearchParams(location.hash.slice(1)).get("t") ?? ""), []);
  useEffect(() => {
    if (state === "done" || state === "gone") title.current?.focus();
  }, [state]);

  const press = async () => {
    setWrong("");
    setState("working");
    try {
      const r = await fetch(`/api/newsletter/${what}`, { method: "POST", body: JSON.stringify({ key }) });
      if (r.status === 410) return setState("gone");
      if (!r.ok) throw new Error(String(r.status));
      setEmail((await r.json()).email ?? "");
      history.replaceState(null, "", location.pathname);
      setState("done");
    } catch {
      setState("");
      setWrong(F.failed);
    }
  };
  const again = { again: (c?: React.ReactNode) => <a href="/newsletter">{c}</a> };

  return (
    <main id="top" className={`page ${s.key}`}>
      <h2 ref={title} tabIndex={-1}>
        {state === "done" ? W.doneTitle : W.title}
      </h2>
      {state === "done" ? (
        <p className="lede">{typeof W.done === "string" ? rich(W.done, again) : W.done(email)}</p>
      ) : state === "gone" ? (
        <p className="lede">{rich(N.confirm.gone, again)}</p>
      ) : key === "" ? (
        <p className="lede">{N.noKey}</p>
      ) : (
        <>
          <p className="lede">{W.lede}</p>
          <button type="button" className="btn" onClick={press} disabled={key === null || state === "working"}>
            {state === "working" ? N.working : W.button}
          </button>
          <p className={s.wrong} role="alert">
            {wrong}
          </p>
        </>
      )}
      <p>
        <a href="/">{N.home}</a>
      </p>
    </main>
  );
}
