"use client";

import { useEffect, useState } from "react";
import { m, rich } from "@/i18n";
import { sceneName } from "./data";
import h from "./Health.module.css";
import s from "./NewsletterAdmin.module.css";

const A = m.newsletterAdmin;
const DRAFT = "questlog-letter";
/** Up to this many readers the list needs no search. */
const FEW = 8;

type Letter = { subject: string; preview: string; picture: string; title: string; text: string; button: string; link: string };
type Kind = "version" | "news" | "welcome";
type Issue = { id: number; letter: Letter; sent: number; failed: number; done: number | null; paused: string | null };
type Reader = { email: string; place: string; since: number; mails: { at: number; subject: string }[] };
/** What /admin/newsletter answers. */
type State = {
  list: { open: boolean; from: string | null; readers: Reader[]; places: Record<string, number>; issues: Issue[] };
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
  const [find, setFind] = useState("");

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
  const shown = list.readers.filter((r) => r.email.toLowerCase().includes(find.trim().toLowerCase()));
  const places = Object.entries(list.places).sort((a, b) => b[1] - a[1]);

  return (
    <section className={`${h.panel} ${h.wide}`} aria-label={A.aria}>
      <header className={h.panelHead}>
        <h2>{A.title}</h2>
        <span className={h.peak}>{list.open ? A.open(list.from ?? "") : A.closed}</span>
      </header>
      <div className={h.counts}>
        <p className={h.value}>
          {list.readers.length}
          <span className={h.of}> {A.readers(list.readers.length)}</span>
        </p>
      </div>
      <div className={h.notes}>
        {places.length > 0 && <p>{A.places(places.map(([k, n]) => `${k} ${n}`).join(", "))}</p>}
        {failed && <p className={h.warn}>{A.failed}</p>}
        {list.readers.length === 0 && <p>{A.nobody}</p>}
      </div>
      {list.readers.length > FEW && (
        <label className={h.search}>
          <span className="visually-hidden">{A.find}</span>
          <input type="search" autoComplete="off" placeholder={A.find} value={find} onChange={(e) => setFind(e.target.value)} />
        </label>
      )}
      {shown.length > 0 ? (
        <ul className={s.readers} aria-label={A.list} tabIndex={0}>
          {shown.map((r) => (
            <ReaderRow key={r.email} r={r} reload={load} />
          ))}
        </ul>
      ) : (
        find && <p className={h.notes}>{A.noMatch(find.trim())}</p>
      )}

      <div className={h.tools} role="group" aria-label={A.start}>
        {(["version", "news", "welcome"] as const).map((k) => (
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
          <p>{A.ask(letter.subject, list.readers.length)}</p>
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
            <button type="button" className="btn" disabled={!list.open || !look || !!look.problem || !list.readers.length || busy !== ""} onClick={() => setSure(true)}>
              {A.send(list.readers.length)}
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
    </section>
  );
}

const when = (secs: number) => new Date(secs * 1000).toISOString().slice(0, 16).replace("T", " ");

/** One address on the list, the emails it was sent, and the button that takes it off. */
function ReaderRow({ r, reload }: { r: Reader; reload: () => Promise<void> }) {
  const [sure, setSure] = useState(false);
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const remove = async () => {
    setBusy(true);
    setFailed(false);
    try {
      await ask("remove", { email: r.email });
      await reload();
    } catch {
      setFailed(true);
      setBusy(false);
    }
  };
  return (
    <li>
      <div className={s.reader}>
        <strong>{r.email}</strong>
        <span className={h.peak}>{A.since(when(r.since), r.place)}</span>
        {!sure && (
          <button type="button" className={h.toggle} aria-label={A.removeOne(r.email)} onClick={() => setSure(true)}>
            {A.remove}
          </button>
        )}
      </div>
      {r.mails.length > 0 ? (
        <details className={h.made}>
          <summary>{A.mails(r.mails.length)}</summary>
          <ul className={s.mails}>
            {[...r.mails].reverse().map((e, i) => (
              <li key={i}>
                {e.subject} <span className={h.peak}>{A.mailAt(when(e.at))}</span>
              </li>
            ))}
          </ul>
        </details>
      ) : (
        <span className={h.peak}>{A.noMails}</span>
      )}
      {sure && (
        <div className={h.confirm} role="group" aria-label={A.removeOne(r.email)}>
          <p>{A.removeAsk(r.email)}</p>
          <div className={h.tools}>
            <button type="button" className={`${h.toggle} ${h.danger}`} onClick={remove} disabled={busy}>
              {busy ? A.removing : A.removeYes}
            </button>
            <button type="button" className={h.toggle} onClick={() => setSure(false)} disabled={busy}>
              {A.cancel}
            </button>
          </div>
          {failed && (
            <p className={h.warn} role="alert">
              {A.wrong}
            </p>
          )}
        </div>
      )}
    </li>
  );
}
