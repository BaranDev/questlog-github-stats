"use client";

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Check, Copy, Download, Pause, Play, RotateCcw, Share2, X } from "lucide-react";
import { LOGIN, loginIn } from "../builder/cards";
import { DEMO_USER, HOST } from "../data";
import { m } from "@/i18n";
import { FPS, plan, type Year as Data } from "./plan";
import { PICKS, SONGS, pick, songById, type SongId } from "./songs";
import { Film, SHAPES, type Shape } from "./film";
import { Letters } from "./letters";
import { sound } from "./sound";
import { save } from "./save";
import s from "./year.module.css";

const Y = m.year;
type Status = "idle" | keyof typeof Y.status;
const WRONG: Status[] = ["unknown", "busy", "failed", "removed", "offline", "silent", "broken"];

/** The still that waits for the first press: a good way into the year. */
const still = (film: Film) => Math.round(film.frames * 0.72);

export default function Year({ alphabet }: { alphabet: string }) {
  const [typed, setTyped] = useState("");
  const [wrong, setWrong] = useState("");
  const [status, setStatus] = useState<Status>("idle");
  const [login, setLogin] = useState("");
  const [data, setData] = useState<Data | null>(null);
  const [songId, setSongId] = useState<SongId>("turkish-march");
  const [shape, setShape] = useState<Shape>("phone");
  const [state, setState] = useState<"still" | "tuning" | "playing" | "paused" | "over">("still");
  const [saving, setSaving] = useState<number | null>(null);
  const [saved, setSaved] = useState<"" | "yes" | "no">("");
  const [copied, setCopied] = useState<"" | "yes" | "no">("");
  /** The browser has a share sheet. */
  const [sheet, setSheet] = useState(false);
  /** The film on the screen as a file, once somebody saved it. */
  const [file, setFile] = useState<File | null>(null);
  useEffect(() => setSheet("share" in navigator), []);

  const screen = useRef<HTMLCanvasElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const audio = useRef<AudioContext | null>(null);
  const music = useRef<{ key: string; buffer: Promise<AudioBuffer> } | null>(null);
  const playing = useRef<{ src: AudioBufferSourceNode; stop: () => void } | null>(null);
  const frame = useRef(0);
  const ask = useRef(0);
  const stopSaving = useRef<AbortController | null>(null);

  const song = songById(songId)!;
  const letters = useMemo(() => (typeof document === "undefined" ? null : new Letters(alphabet)), [alphabet]);
  const timing = useMemo(() => (data ? plan(data, song) : null), [data, song]);
  const film = useMemo(() => (data && timing && letters ? new Film(timing, data, song, shape, letters) : null), [data, timing, song, shape, letters]);
  const own = data !== null && data.name.toLowerCase() !== DEMO_USER.toLowerCase();

  const show = useCallback((f: Film, n: number) => {
    f.draw(n);
    screen.current?.getContext("2d")?.drawImage(f.canvas, 0, 0);
  }, []);

  const halt = useCallback(() => {
    playing.current?.stop();
    playing.current = null;
  }, []);

  const begin = useCallback(
    async (f: Film, from: number) => {
      halt();
      const turn = ++ask.current;
      const ctx = (audio.current ??= new AudioContext());
      void ctx.resume();
      setState("tuning");
      try {
        const key = `${f.year.name} ${f.year.from} ${f.song.id}`;
        if (music.current?.key !== key) music.current = { key, buffer: sound(f.plan, f.song) };
        const [buffer] = await Promise.all([music.current.buffer, f.load(from, 6)]);
        if (turn !== ask.current) return;
        const src = new AudioBufferSourceNode(ctx, { buffer });
        src.connect(ctx.destination);
        const start = ctx.currentTime + 0.06;
        src.start(start, from / FPS);
        let raf = 0;
        const tick = () => {
          // what is heard now left the browser a moment ago
          const n = Math.floor((ctx.currentTime - start - (ctx.outputLatency || 0)) * FPS) + from;
          if (n >= f.frames - 1) {
            frame.current = f.frames - 1;
            show(f, frame.current);
            playing.current = null;
            setState("over");
            return;
          }
          if (n > frame.current || n <= from) {
            frame.current = Math.max(from, n);
            show(f, frame.current);
            if (frame.current % 12 === 0) void f.load(frame.current + 20, 4).catch(() => {});
          }
          raf = requestAnimationFrame(tick);
        };
        frame.current = from;
        playing.current = {
          src,
          stop: () => {
            cancelAnimationFrame(raf);
            src.stop();
          },
        };
        setState("playing");
        tick();
      } catch {
        if (turn !== ask.current) return;
        music.current = null;
        setState("still");
        setStatus("broken");
      }
    },
    [halt, show],
  );

  /** Set when the next film should start by itself: somebody pressed for it. */
  const wanted = useRef(false);

  // a new film: another person, song or shape
  const before = useRef<Film | null>(null);
  useEffect(() => {
    if (!film) return;
    const old = before.current;
    before.current = film;
    const sameTime = old !== null && old.plan === film.plan;
    const running = playing.current !== null;
    const at = sameTime ? frame.current : 0;
    halt();
    ask.current++;
    setSaved("");
    setFile(null);
    if (wanted.current || (running && !sameTime)) {
      wanted.current = false;
      void begin(film, 0);
      return;
    }
    if (running) {
      void begin(film, at);
      return;
    }
    const n = sameTime && at > 0 ? at : still(film);
    film.load(n, 1).then(() => before.current === film && !playing.current && show(film, n), () => {});
    if (!sameTime) {
      frame.current = 0;
      setState("still");
    }
  }, [film, begin, halt, show]);

  useEffect(() => () => (halt(), stopSaving.current?.abort(), void audio.current?.close()), [halt]);

  /** Asks for somebody's year until GitHub has answered, for up to two minutes. */
  const look = useCallback(async (who: string, how: "show" | "play" | "quiet" = "show") => {
    const turn = ++looking.current;
    const say = (st: Status) => turn === looking.current && how !== "quiet" && setStatus(st);
    setLogin(who);
    say("checking");
    const since = Date.now();
    while (Date.now() - since < 120_000) {
      let kind = "offline";
      let body: Data | null = null;
      try {
        const r = await fetch(`/api/year/${encodeURIComponent(who)}`, { cache: "no-store" });
        kind = r.headers.get("x-questlog") ?? "failed";
        if (kind === "year") body = await r.json();
      } catch {
        kind = "offline";
      }
      if (turn !== looking.current) return;
      if (body) {
        if (!body.days.some((n) => n > 0)) return say("silent");
        wanted.current = how === "play";
        setSongId(pick(body.languages).id);
        setData(body);
        return say("idle");
      }
      if (kind !== "placeholder") return say(kind in Y.status ? (kind as Status) : "failed");
      say(Date.now() - since > 12_000 ? "slow" : "placeholder");
      await new Promise((r) => window.setTimeout(r, 3000));
    }
    say("failed");
  }, []);
  const looking = useRef(0);

  // a link to somebody's year opens it; without one the page shows the demo profile's
  useEffect(() => {
    const u = new URLSearchParams(window.location.search).get("u") ?? "";
    if (LOGIN.test(u)) {
      setTyped(u);
      void look(u);
    } else void look(DEMO_USER, "quiet");
  }, [look]);

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    const name = loginIn(typed);
    if (!LOGIN.test(name)) return setWrong(name ? Y.form.invalid : Y.form.empty);
    setWrong("");
    // browsers let a page play sound only from a press, and this is one
    void (audio.current ??= new AudioContext()).resume();
    window.history.replaceState(null, "", `?u=${encodeURIComponent(name)}`);
    if (film && data?.name.toLowerCase() === name.toLowerCase()) return void begin(film, 0);
    halt();
    void look(name, "play");
  };

  const press = () => {
    if (!film || state === "tuning") return;
    if (state === "playing") {
      ask.current++;
      halt();
      return setState("paused");
    }
    void begin(film, state === "paused" ? frame.current : 0);
  };

  /** The demo is on until somebody asks for a year, and nobody wants to keep that one: asks for a login instead. */
  const theirs = () => {
    const name = loginIn(typed);
    if (own || name.toLowerCase() === DEMO_USER.toLowerCase()) return true;
    // asked for already: the line under the field says how that is going
    const asked = name.toLowerCase() === login.toLowerCase();
    setWrong(!name ? Y.form.empty : !LOGIN.test(name) ? Y.form.invalid : asked ? "" : Y.form.first);
    field.current?.focus();
    return false;
  };

  const make = async () => {
    if (!film || !timing || !data || !letters || !theirs()) return;
    if (state === "playing") press();
    const stop = (stopSaving.current = new AbortController());
    setSaving(0);
    setSaved("");
    try {
      const key = `${data.name} ${data.from} ${song.id}`;
      if (music.current?.key !== key) music.current = { key, buffer: sound(timing, song) };
      const { blob, ext } = await save(new Film(timing, data, song, shape, letters), await music.current.buffer, (v) => setSaving(v), stop.signal);
      const made = new File([blob], `${data.name}-year-${shape}.${ext}`, { type: blob.type });
      const a = Object.assign(document.createElement("a"), { href: URL.createObjectURL(made), download: made.name });
      a.click();
      window.setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
      setSaved("yes");
      setFile(navigator.canShare?.({ files: [made] }) ? made : null);
    } catch {
      if (!stop.signal.aborted) setSaved("no");
    } finally {
      setSaving(null);
    }
  };

  const link = `${HOST}/year?u=${data?.name}`;
  const share = async () => {
    if (!data || !timing || !theirs()) return;
    const text = Y.save.shareText(data.name, timing.total.toLocaleString("en-US"), timing.played, song.title);
    try {
      // apps that take a file often drop the address beside it, so the text has it too
      await navigator.share(file ? { files: [file], text: `${text} ${link}` } : { title: Y.save.shareTitle(data.name), text, url: link });
    } catch {
      // closed without sharing
    }
  };

  const copy = async () => {
    if (!theirs()) return;
    try {
      await navigator.clipboard.writeText(link);
      setCopied("yes");
    } catch {
      setCopied("no");
    }
    window.setTimeout(() => setCopied(""), 2200);
  };

  const said = wrong || (status === "idle" ? "" : Y.status[status](login));
  const { w, h } = SHAPES[shape];
  const picked = data ? pick(data.languages).id : null;
  const language = data?.languages[0];
  const named = language !== undefined && Object.values(PICKS).some((l) => l.includes(language));
  const label = state === "playing" ? Y.film.pause : state === "over" ? Y.film.again : state === "tuning" ? Y.film.tuning : Y.film.play;
  const Icon = state === "playing" ? Pause : state === "over" ? RotateCcw : Play;
  const percent = timing ? Math.round(timing.through * 100) : 0;
  const left = timing ? song.steps - (timing.played % song.steps) : 0;

  return (
    <>
      <div className={s.top} data-shape={shape}>
        <div className={s.ask}>
          <p className="lede">{Y.lede}</p>
          <form onSubmit={submit} noValidate>
            <label htmlFor="year-login">{Y.form.login}</label>
            <div className={s.row}>
              <input
                id="year-login"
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
                aria-describedby="year-said"
              />
              <button type="submit" className="btn">
                {Y.form.play}
              </button>
            </div>
            <p id="year-said" className={s.said} role="status" data-wrong={wrong || WRONG.includes(status) ? "" : undefined}>
              {said}
            </p>
          </form>
        </div>

        <figure className={s.stage}>
          <button type="button" className={s.screen} style={{ aspectRatio: `${w} / ${h}` }} onClick={press} disabled={!film} aria-label={`${label}: ${Y.film.label(data?.name ?? DEMO_USER)}`} data-state={state}>
            <canvas ref={screen} width={w} height={h} />
            <span className={`btn ${s.big}`} aria-hidden="true">
              <Icon />
              {label}
            </span>
          </button>
          <figcaption>
            {timing && data && (
              <>
                {!own && `${Y.film.sample(data.name)} `}
                {Y.film.done(data.name, timing.played, percent, song.title)} {percent < 100 && Y.film.left(left)}
              </>
            )}
          </figcaption>
        </figure>

        <div className={s.choices}>
          <fieldset>
            <legend>{Y.song.legend}</legend>
            <p>{named ? Y.song.why(language) : Y.song.whyNone}</p>
            {SONGS.map((o) => (
              <label key={o.id} className={s.pick}>
                <input type="radio" name="song" checked={o.id === songId} disabled={saving !== null} onChange={() => setSongId(o.id)} />
                <span>
                  <strong>{o.title}</strong> {o.by}
                  {o.id === picked && <Check aria-hidden="true" />}
                </span>
              </label>
            ))}
          </fieldset>
          <fieldset>
            <legend>{Y.shape.legend}</legend>
            <div className={s.shapes}>
              {(Object.keys(SHAPES) as Shape[]).map((o) => (
                <label key={o} className={s.pick}>
                  <input type="radio" name="shape" checked={o === shape} disabled={saving !== null} onChange={() => setShape(o)} />
                  <span>{Y.shape.options[o]}</span>
                </label>
              ))}
            </div>
          </fieldset>
          <div className={s.keep}>
            <button type="button" className="btn" onClick={make} disabled={!film || saving !== null}>
              {saved === "yes" ? <Check aria-hidden="true" /> : <Download aria-hidden="true" />}
              {saving !== null ? Y.save.working(Math.round(saving * 100)) : saved === "yes" ? Y.save.done : Y.save.button}
            </button>
            {saving !== null && (
              <button type="button" className="btn btn-ghost" onClick={() => stopSaving.current?.abort()}>
                <X aria-hidden="true" />
                {Y.save.stop}
              </button>
            )}
            {sheet && (
              <button type="button" className="btn btn-ghost" onClick={share} disabled={!data || saving !== null}>
                <Share2 aria-hidden="true" />
                {file ? Y.save.shareVideo : Y.save.share}
              </button>
            )}
            <button type="button" className="btn btn-ghost" onClick={copy} disabled={!data} aria-live="polite">
              {copied === "yes" ? <Check aria-hidden="true" /> : <Copy aria-hidden="true" />}
              {copied === "yes" ? Y.save.copied : copied === "no" ? Y.save.copyFailed : Y.save.link}
            </button>
          </div>
          <p role="status" data-wrong={saved === "no" ? "" : undefined} className={s.said}>
            {saved === "no" ? Y.save.failed : Y.save.note}
          </p>
        </div>
        <noscript>{Y.noscript}</noscript>
      </div>

      <section className={s.how} aria-labelledby="how-title">
        <h2 id="how-title">{Y.how.title}</h2>
        <dl>
          {Y.how.rows.map(([k, v]) => (
            <div key={k}>
              <dt>{k}</dt>
              <dd>{v}</dd>
            </div>
          ))}
        </dl>
        <h3>{Y.how.songs}</h3>
        <dl>
          {SONGS.map((o) => (
            <div key={o.id}>
              <dt>{Y.song.line(o.title, o.by)}</dt>
              <dd>{PICKS[o.id]?.slice(0, 7).join(", ") ?? Y.how.others}</dd>
            </div>
          ))}
        </dl>
      </section>
    </>
  );
}
