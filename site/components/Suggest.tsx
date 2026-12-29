"use client";

import { useEffect, useId, useRef, useState } from "react";
import { m, rich } from "@/i18n";
import s from "./Suggest.module.css";

const S = m.suggest;
const LOOKS_RIGHT = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
export const SUGGEST = "#suggest";

/** The page's name as the server knows it. */
const place = () => ({ "": "home", blog: "guide" })[location.pathname.split("/")[1]] ?? location.pathname.split("/")[1];

/** The suggestion box: a dialog that any link to #suggest opens, on every page. What is written is mailed to the owner. */
export default function Suggest() {
  const id = useId();
  const dialog = useRef<HTMLDialogElement>(null);
  const area = useRef<HTMLTextAreaElement>(null);
  const mail = useRef<HTMLInputElement>(null);
  const said = useRef<HTMLHeadingElement>(null);
  const [text, setText] = useState("");
  const [email, setEmail] = useState("");
  const [trap, setTrap] = useState("");
  const [state, setState] = useState<"" | "sending" | "sent">("");
  const [wrong, setWrong] = useState<{ field: "text" | "email" | null; why: string } | null>(null);

  useEffect(() => {
    const open = () => {
      if (location.hash !== SUGGEST) return;
      // the address goes back to what it was, so the same link works again and a reload opens nothing
      history.replaceState(history.state, "", location.pathname + location.search);
      setState((x) => (x === "sent" ? "" : x));
      if (!dialog.current?.open) dialog.current?.showModal();
      area.current?.focus();
    };
    open();
    addEventListener("hashchange", open);
    return () => removeEventListener("hashchange", open);
  }, []);
  useEffect(() => {
    if (state === "sent") said.current?.focus();
  }, [state]);

  const fail = (field: "text" | "email" | null, why: string) => {
    setState("");
    setWrong({ field, why });
    (field === "email" ? mail : area).current?.focus();
  };
  const send = async (e: React.FormEvent) => {
    e.preventDefault();
    if (state === "sending") return;
    if (!text.trim()) return fail("text", S.empty);
    if (email.trim() && !LOOKS_RIGHT.test(email.trim())) return fail("email", S.invalid);
    setWrong(null);
    setState("sending");
    try {
      const r = await fetch("/api/suggest", { method: "POST", body: JSON.stringify({ text, email: email.trim(), place: place(), website: trap }) });
      if (r.ok) {
        setText("");
        return setState("sent");
      }
      const why = await r.json().catch(() => null);
      fail(why?.field ?? null, why?.error ?? S.failed);
    } catch {
      fail(null, S.offline);
    }
  };
  const close = () => dialog.current?.close();

  return (
    <dialog
      ref={dialog}
      className={`attributions ${s.box}`}
      aria-labelledby={`${id}-title`}
      onClick={(e) => {
        // a click beside the box closes it; the text stays for the next time
        if (e.target === e.currentTarget) close();
      }}
    >
      <div className="attributions-body">
        <header>
          <h2 id={`${id}-title`} ref={said} tabIndex={-1}>
            {state === "sent" ? S.sentTitle : S.title}
          </h2>
          <button type="button" className="btn btn-ghost" onClick={close}>
            {S.close}
          </button>
        </header>
        {state === "sent" ? (
          <div className={s.form} role="status">
            <p>{email.trim() ? S.sentAnswer : S.sent}</p>
            <button type="button" className="btn btn-ghost" onClick={() => setState("")}>
              {S.another}
            </button>
          </div>
        ) : (
          <form className={s.form} onSubmit={send} noValidate>
            <p>{S.line}</p>
            <label htmlFor={`${id}-text`}>{S.text}</label>
            <textarea
              ref={area}
              id={`${id}-text`}
              className="well"
              rows={5}
              maxLength={2000}
              value={text}
              onChange={(e) => {
                setText(e.target.value);
                setWrong(null);
              }}
              aria-invalid={wrong?.field === "text" || undefined}
              aria-describedby={`${id}-said`}
            />
            <label htmlFor={`${id}-email`}>{S.email}</label>
            <input
              ref={mail}
              id={`${id}-email`}
              className="well"
              type="email"
              autoComplete="email"
              value={email}
              onChange={(e) => {
                setEmail(e.target.value);
                setWrong(null);
              }}
              aria-invalid={wrong?.field === "email" || undefined}
              aria-describedby={`${id}-said`}
            />
            <p id={`${id}-said`} className={s.wrong} role="alert">
              {wrong?.why}
            </p>
            <div className={s.trap} aria-hidden="true">
              <label htmlFor={`${id}-website`}>{S.trap}</label>
              <input id={`${id}-website`} name="website" tabIndex={-1} autoComplete="off" value={trap} onChange={(e) => setTrap(e.target.value)} />
            </div>
            <div className={s.end}>
              <button type="submit" className="btn btn-primary" disabled={state === "sending"}>
                {state === "sending" ? S.sending : S.button}
              </button>
              <small>{rich(S.fine, { privacy: (c) => <a href="/privacy#suggestions">{c}</a> })}</small>
            </div>
          </form>
        )}
      </div>
    </dialog>
  );
}
