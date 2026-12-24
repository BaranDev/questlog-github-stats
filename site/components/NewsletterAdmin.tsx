"use client";

import { useEffect, useState } from "react";
import { m, rich } from "@/i18n";
import { sceneName } from "./data";
import h from "./Health.module.css";
import s from "./NewsletterAdmin.module.css";

const A = m.newsletterAdmin;
const DRAFT = "questlog-letter";

type Letter = { subject: string; preview: string; picture: string; title: string; text: string; button: string; link: string };
type Kind = "version" | "news" | "welcome" | "confirm";
type Issue = { id: number; letter: Letter; sent: number; failed: number; done: number | null; paused: string | null };
/** What /admin/newsletter answers. */
type State = {
  list: { open: boolean; from: string | null; confirmed: number; waiting: number; places: Record<string, number>; issues: Issue[] };
  pictures: string[];
  letters: Record<Kind, Letter>;
};

/** A change or a question to the server; the header is one a form on another site can't send. Throws the server's own words. */
async function ask(what: string, body: { letter?: Letter; email?: string } = {}) {
  const r = await fetch(`/admin/newsletter/${what}`, { method: "POST", headers: { "x-questlog-admin": "1" }, body: JSON.stringify(body) });
  const answer = await r.json().catch(() => null);
  if (!r.ok) throw new Error(answer?.error ?? A.wrong);
  return answer;
}

/** Who reads the newsletter, a place to write one, and the ones that went out. `stamp` changes with every health check. */
export default function NewsletterAdmin({ stamp }: { stamp: number }) {
  const [state, setState] = useState<State | null>(null);
  const [failed, setFailed] = useState(false);
  const [kind, setKind] = useState<Kind>("version");
  /** What is being written; kept in this browser until it is sent. */
  const [drafts, setDrafts] = useState<Partial<Record<Kind, Letter>>>({});
  const [look, setLook] = useState<{ html: string; problem: string | null } | null>(null);
  const [busy, setBusy] = useState("");
  const [said, setSaid] = useState<{ text: string; bad?: boolean } | null>(null);
  const [sure, setSure] = useState(false);
  const [gone, setGone] = useState("");

  const load = () =>
    fetch("/admin/newsletter", { cache: "no-store" })
      .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
      .then((v: State) => {
        setState(v);
        setFailed(false);
      })
      .catch(() => setFailed(true));
  useEffect(() => {
    load();
  }, [stamp]);
  useEffect(() => {
    try {
      setDrafts(JSON.parse(localStorage.getItem(DRAFT) ?? "{}"));
    } catch {}
  }, []);

  const mine = kind === "version" || kind === "news";
  const letter = (mine && drafts[kind]) || state?.letters[kind];
  const words = JSON.stringify(letter);
  // the preview follows the typing, a moment behind
  useEffect(() => {
    if (!letter) return;
    const id = setTimeout(() => ask("preview", { letter }).then(setLook, () => {}), 300);
    return () => clearTimeout(id);
  }, [words]);

  if (!state || !letter) {
    return failed ? (
      <section className={`${h.panel} ${h.wide}`} aria-label={A.aria}>
        <h2>{A.title}</h2>
        <p className={h.warn}>{A.failed}</p>
      </section>
    ) : (
      <div className={`${h.panel} ${h.wide} ${h.shimmer}`} />
    );
  }
  const { list } = state;

  const keep = (next: typeof drafts) => {
    setDrafts(next);
    try {
      localStorage.setItem(DRAFT, JSON.stringify(next));
    } catch {}
  };
  const write = (part: Partial<Letter>) => {
    keep({ ...drafts, [kind]: { ...letter, ...part } });
    setSure(false);
    setSaid(null);
  };
  const act = async (what: string, body: Parameters<typeof ask>[1], done: (v: any) => string) => {
    setBusy(what);
    setSaid(null);
    try {
      setSaid({ text: done(await ask(what, body)) });
      await load();
    } catch (e) {
      setSaid({ text: e instanceof TypeError ? A.wrong : (e as Error).message, bad: true });
    } finally {
      setBusy("");
      setSure(false);
    }
  };
  const field = (key: keyof Letter, wide = false) => (
    <label className={wide ? s.wide : undefined}>
      {(A.fields as Record<string, string>)[key]}
      {key === "text" ? (
        <textarea className="well" rows={14} value={letter.text} readOnly={!mine} onChange={(e) => write({ text: e.target.value })} />
      ) : (
        <input className="well" value={letter[key]} readOnly={!mine} onChange={(e) => write({ [key]: e.target.value })} />
      )}
    </label>
  );
  const places = Object.entries(list.places).sort((a, b) => b[1] - a[1]);

  return (
    <section className={`${h.panel} ${h.wide}`} aria-label={A.aria}>
      <header className={h.panelHead}>
        <h2>{A.title}</h2>
        <span className={h.peak}>{list.open ? A.open(list.from ?? "") : A.closed}</span>
      </header>
      <div className={h.counts}>
        <p className={h.value}>
          {list.confirmed}
          <span className={h.of}> {A.readers(list.confirmed)}</span>
        </p>
        <p className={h.value}>
          {list.waiting}
          <span className={h.of}> {A.waiting(list.waiting)}</span>
        </p>
      </div>
      <div className={h.notes}>
        {places.length > 0 && <p>{A.places(places.map(([k, n]) => `${k} ${n}`).join(", "))}</p>}
        {failed && <p className={h.warn}>{A.failed}</p>}
      </div>

      <div className={h.tools} role="group" aria-label={A.start}>
        {(["version", "news", "welcome", "confirm"] as const).map((k) => (
          <button
            key={k}
            type="button"
            className={h.toggle}
            aria-pressed={k === kind}
            onClick={() => {
              setKind(k);
              setSure(false);
              setSaid(null);
            }}
          >
            {({ ...A.kinds, ...A.auto } as Record<Kind, string>)[k]}
          </button>
        ))}
      </div>

      <div className={s.desk}>
        <div className={s.fields}>
          {!mine && (
            <div className={`${h.notes} ${s.wide}`}>
              <p>{rich(A.autoNote, { code: (c) => <code>{c}</code> })}</p>
            </div>
          )}
          {field("subject", true)}
          {field("preview", true)}
          {field("title")}
          <label>
            {A.fields.picture}
            <select className="well" value={letter.picture} disabled={!mine} onChange={(e) => write({ picture: e.target.value })}>
              {state.pictures.map((p) => (
                <option key={p} value={p}>
                  {p === "post" ? A.fields.post : sceneName(p)}
                </option>
              ))}
            </select>
          </label>
          {field("text", true)}
          {mine && (
            <div className={`${h.notes} ${s.wide}`}>
              <p>{rich(A.fields.textHint, { code: (c) => <code>{c}</code> })}</p>
            </div>
          )}
          {field("button")}
          {field("link")}
        </div>
        <iframe className={s.look} title={A.look} sandbox="allow-popups" srcDoc={look?.html ?? ""} />
      </div>

      {sure ? (
        <div className={h.confirm} role="group">
          <p>{A.ask(letter.subject, list.confirmed)}</p>
          <div className={h.tools}>
            <button
              type="button"
              className={h.toggle}
              aria-pressed="true"
              disabled={busy !== ""}
              onClick={() =>
                act("send", { letter }, (v) => {
                  keep({ ...drafts, [kind]: undefined });
                  return A.started(v.readers);
                })
              }
            >
              {A.yes}
            </button>
            <button type="button" className={h.toggle} onClick={() => setSure(false)}>
              {A.cancel}
            </button>
          </div>
        </div>
      ) : (
        <div className={h.tools}>
          <button type="button" className="btn btn-ghost" disabled={!list.open || busy !== ""} onClick={() => act("test", { letter }, (v) => A.tested(v.to))}>
            {busy === "test" ? A.testing : A.test}
          </button>
          {mine && (
            <button type="button" className="btn" disabled={!list.open || !look || !!look.problem || !list.confirmed || busy !== ""} onClick={() => setSure(true)}>
              {A.send(list.confirmed)}
            </button>
          )}
        </div>
      )}
      <p className={said?.bad ? h.warn : undefined} role="status">
        {said?.text ?? (mine ? look?.problem : "")}
      </p>

      <h3 className={h.subhead}>{A.sentTitle}</h3>
      {list.issues.length === 0 && <p className={h.notes}>{A.none}</p>}
      <ul className={h.removed}>
        {list.issues.map((i) => (
          <li key={i.id}>
            <strong>{i.letter.subject}</strong>
            <span className={i.paused && !i.done ? h.warn : h.peak}>
              {i.done
                ? A.issue.done(new Date(i.id * 1000).toISOString().slice(0, 10), i.sent, i.failed)
                : i.paused
                  ? A.issue.paused(i.sent, i.paused)
                  : A.issue.going(i.sent)}
            </span>
            {!i.done &&
              ([i.paused ? "continue" : "stop", "end"] as const).map((what) => (
                <button key={what} type="button" className={h.toggle} disabled={busy !== ""} onClick={() => act(what, {}, () => "")}>
                  {A.issue[what]}
                </button>
              ))}
          </li>
        ))}
      </ul>

      <form
        className={`${h.tools} ${h.search}`}
        onSubmit={(e) => {
          e.preventDefault();
          if (gone.trim()) act("remove", { email: gone.trim() }, (v) => (v.removed ? A.removed : A.notFound));
        }}
      >
        <label className={s.gone}>
          {A.remove} <span className={h.peak}>{A.removeHint}</span>
          <input type="email" autoComplete="off" value={gone} onChange={(e) => setGone(e.target.value)} />
        </label>
        <button type="submit" className={`${h.toggle} ${s.low}`} disabled={busy !== ""}>
          {A.removeButton}
        </button>
      </form>
    </section>
  );
}
