"use client";

import { ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";
import { m, rich } from "@/i18n";
import { CloseButton, Sheet } from "./builder/ui";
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
  list: { open: boolean; from: string | null; readers: Reader[]; issues: Issue[] };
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

/** Who reads the newsletter and what went out, folded up until it is opened. `stamp` changes with every health check. */
export default function NewsletterAdmin({ stamp }: { stamp: number }) {
  const [state, setState] = useState<State | null>(null);
  const [failed, setFailed] = useState(false);
  const [writing, setWriting] = useState(false);
  const [said, setSaid] = useState<Said>(null);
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

  if (!state) {
    return failed ? (
      <section className={`${h.panel} ${h.wide}`} aria-label={A.aria}>
        <h2>{A.title}</h2>
        <p className={h.warn}>{A.failed}</p>
      </section>
    ) : (
      <div className={`${h.panel} ${h.wide} ${h.shimmer} ${s.folded}`} />
    );
  }
  const { list } = state;
  const steer = async (what: string) => {
    setSaid(null);
    try {
      await ask(what);
      await load();
    } catch (e) {
      setSaid(sorry(e));
    }
  };
  const shown = list.readers.filter((r) => r.email.toLowerCase().includes(find.trim().toLowerCase()));
  const going = list.issues.find((i) => !i.done);

  return (
    <section className={`${h.panel} ${h.wide}`} aria-label={A.aria}>
      <details className={s.fold}>
        <summary>
          <h2>{A.title}</h2>
          <span className={h.peak}>{A.readers(list.readers.length)}</span>
          {!list.open && <span className={h.warn}>{A.closed}</span>}
          {going && <span className={going.paused ? h.warn : h.peak}>{progress(going)}</span>}
          <ChevronRight aria-hidden="true" />
        </summary>
        <div className={s.inside}>
          <div className={h.tools}>
            <button type="button" className="btn" disabled={!list.open} onClick={() => setWriting(true)}>
              {A.write}
            </button>
            {list.readers.length > FEW && (
              <label className={h.search}>
                <span className="visually-hidden">{A.find}</span>
                <input type="search" autoComplete="off" placeholder={A.find} value={find} onChange={(e) => setFind(e.target.value)} />
              </label>
            )}
          </div>
          <p className={said?.bad ? h.warn : undefined} role="status">
            {said?.text ?? (failed ? A.failed : "")}
          </p>
          {shown.length > 0 ? (
            <ul className={s.readers} aria-label={A.list} tabIndex={0}>
              {shown.map((r) => (
                <ReaderRow key={r.email} r={r} reload={load} />
              ))}
            </ul>
          ) : (
            <p className={h.notes}>{list.readers.length ? A.noMatch(find.trim()) : A.nobody}</p>
          )}
          {list.issues.length > 0 && (
            <>
              <h3 className={h.subhead}>{A.sentTitle}</h3>
              <ul className={h.removed}>
                {list.issues.map((i) => (
                  <li key={i.id}>
                    <strong>{i.letter.subject}</strong>
                    <span className={i.paused && !i.done ? h.warn : h.peak}>{progress(i)}</span>
                    {!i.done &&
                      ([i.paused ? "continue" : "stop", "end"] as const).map((what) => (
                        <button key={what} type="button" className={h.toggle} onClick={() => steer(what)}>
                          {A.issue[what]}
                        </button>
                      ))}
                  </li>
                ))}
              </ul>
            </>
          )}
        </div>
      </details>
      <Sheet open={writing} onClose={() => setWriting(false)} label={A.write} className={s.sheet}>
        <Writer
          state={state}
          onClose={() => setWriting(false)}
          onSent={(readers) => {
            setWriting(false);
            setSaid({ text: A.started(readers) });
            load();
          }}
        />
      </Sheet>
    </section>
  );
}

const progress = (i: Issue) =>
  i.done
    ? A.issue.done(new Date(i.id * 1000).toISOString().slice(0, 10), i.sent, i.failed)
    : i.paused
      ? A.issue.paused(i.sent, i.paused)
      : A.issue.going(i.sent);

type Said = { text: string; bad?: boolean } | null;
const sorry = (e: unknown): Said => ({ text: e instanceof TypeError ? A.wrong : (e as Error).message, bad: true });

/** Writing an email, seeing it as readers get it, trying it out and sending it. */
function Writer({ state, onClose, onSent }: { state: State; onClose: () => void; onSent: (readers: number) => void }) {
  const [kind, setKind] = useState<Kind>("version");
  /** What is being written; kept in this browser until it is sent. */
  const [drafts, setDrafts] = useState<Partial<Record<Kind, Letter>>>(() => {
    try {
      return JSON.parse(localStorage.getItem(DRAFT) ?? "{}");
    } catch {
      return {};
    }
  });
  const [look, setLook] = useState<{ html: string; problem: string | null } | null>(null);
  const [busy, setBusy] = useState("");
  const [said, setSaid] = useState<Said>(null);
  const [sure, setSure] = useState(false);

  const readers = state.list.readers.length;
  const mine = kind !== "welcome";
  const letter = (mine && drafts[kind]) || state.letters[kind];
  const words = JSON.stringify(letter);
  // the preview follows the typing, a moment behind
  useEffect(() => {
    const id = setTimeout(() => ask("preview", { letter }).then(setLook, () => {}), 300);
    return () => clearTimeout(id);
  }, [words]);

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
  const act = async (what: string, done: (v: any) => void) => {
    setBusy(what);
    setSaid(null);
    try {
      done(await ask(what, { letter }));
    } catch (e) {
      setSaid(sorry(e));
      setSure(false);
    } finally {
      setBusy("");
    }
  };
  const field = (key: keyof Letter, wide = false) => (
    <label className={wide ? s.wide : undefined}>
      {(A.fields as Record<string, string>)[key]}
      {key === "text" ? (
        <textarea className="well" rows={12} value={letter.text} readOnly={!mine} onChange={(e) => write({ text: e.target.value })} />
      ) : (
        <input className="well" value={letter[key]} readOnly={!mine} onChange={(e) => write({ [key]: e.target.value })} />
      )}
    </label>
  );

  return (
    <div className={s.writer}>
      <header className={s.top}>
        <div>
          <h2>{A.write}</h2>
          <p className={h.peak}>{A.open(state.list.from ?? "")}</p>
        </div>
        <CloseButton onClick={onClose} label={A.close} />
      </header>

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
            {A.kinds[k]}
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

      <footer className={s.bottom}>
        {sure ? (
          <>
            <p>{A.ask(letter.subject, readers)}</p>
            <button
              type="button"
              className="btn"
              disabled={busy !== ""}
              onClick={() =>
                act("send", (v) => {
                  keep({ ...drafts, [kind]: undefined });
                  onSent(v.readers);
                })
              }
            >
              {busy === "send" ? A.testing : A.yes}
            </button>
            <button type="button" className="btn btn-ghost" disabled={busy !== ""} onClick={() => setSure(false)}>
              {A.cancel}
            </button>
          </>
        ) : (
          <>
            <button type="button" className="btn btn-ghost" disabled={busy !== ""} onClick={() => act("test", (v) => setSaid({ text: A.tested(v.to) }))}>
              {busy === "test" ? A.testing : A.test}
            </button>
            {mine && (
              <button type="button" className="btn" disabled={!look || !!look.problem || !readers || busy !== ""} onClick={() => setSure(true)}>
                {A.send(readers)}
              </button>
            )}
            <p className={said?.bad ? h.warn : undefined} role="status">
              {said?.text ?? (mine ? look?.problem : "")}
            </p>
          </>
        )}
      </footer>
    </div>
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
      <details className={s.fold}>
        <summary>
          <strong>{r.email}</strong>
          <span className={h.peak}>{A.brief(when(r.since).slice(0, 10), r.mails.length)}</span>
          <ChevronRight aria-hidden="true" />
        </summary>
        <div className={s.reader}>
          <p className={h.peak}>{A.since(when(r.since), r.place)}</p>
          {r.mails.length > 0 ? (
            <ul className={s.mails}>
              {[...r.mails].reverse().map((e, i) => (
                <li key={i}>
                  {e.subject} <span className={h.peak}>{A.mailAt(when(e.at))}</span>
                </li>
              ))}
            </ul>
          ) : (
            <p className={h.peak}>{A.noMails}</p>
          )}
          {!sure && (
            <button type="button" className={h.toggle} aria-label={A.removeOne(r.email)} onClick={() => setSure(true)}>
              {A.remove}
            </button>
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
        </div>
      </details>
    </li>
  );
}
