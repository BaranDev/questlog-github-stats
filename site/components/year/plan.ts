// A year turned into time: when each day passes, which step of the song it plays, how big the fire is and which place
// the film is in. Everything else (picture and sound) reads it from here, so the two never drift apart.
import type { Song } from "./songs";

export type Year = { name: string; from: string; days: number[]; languages: string[] };
export type Break = { at: number; until: number };
export type Stop = { at: number; place: string; night: boolean };

export type Plan = {
  days: number[];
  /** Month 0 to 11 and weekday 0 (Sunday) to 6 of each day. */
  month: number[];
  weekday: number[];
  /** 0 for a day without a contribution, then 1 to 4 by how busy it was for this person. */
  level: number[];
  /** When each day passes, in seconds. */
  at: number[];
  /** The step of the song a day plays, counted on past its end, and how long it lasts; -1 for a day that plays none. */
  step: number[];
  lasts: number[];
  /** Days with a contribution since the music last stopped, this one included. */
  run: number[];
  breaks: Break[];
  stops: Stop[];
  /** Days that played, how often they went through the whole song, and their contributions. */
  played: number;
  through: number;
  total: number;
  /** When the last day has played, and when the film ends. */
  close: number;
  end: number;
};

export const FPS = 30;
const LEAD = 1;
const HOLD = 3.6;
/** How long the days that play should take together, and all breaks together at most. */
const MUSIC = 30;
const SILENCE = 9;

/** A place for each month, by the time of day it looks best in. */
const PLACES: [place: string, night: boolean][] = [
  ["war-room", true], ["forest-misty", false], ["castle", false], ["rose-garden", false], ["fairy-garden", true], ["forest", false],
  ["cloud-kingdom", false], ["castle-sky", false], ["forest-moonlit", true], ["forest-autumn", true], ["castle-storm", false], ["castle-aurora", true],
];
/** No place is left before it has been seen this long. */
const STAY = 0.95;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const median = (v: number[]) => (v.length ? [...v].sort((a, b) => a - b)[v.length >> 1] : 0);

/** How busy each day was, in four even groups of the days that had anything. */
function levels(days: number[]): number[] {
  const busy = days.filter((n) => n > 0).sort((a, b) => a - b);
  const cut = [0.25, 0.5, 0.75].map((q) => busy[Math.floor(q * (busy.length - 1))]);
  return days.map((n) => (n === 0 ? 0 : 1 + cut.filter((c) => n > c).length));
}

export function plan(year: Year, song: Song): Plan {
  const { days } = year;
  const first = Date.parse(`${year.from}T00:00:00Z`);
  const date = days.map((_, i) => new Date(first + i * 86_400_000));
  const active = days.flatMap((n, i) => (n > 0 ? [i] : []));
  const played = active.length;
  // days off after each day that plays; a week or more stops the music, unless this person often takes that long
  const off = active.map((d, k) => (active[k + 1] ?? days.length) - d - 1);
  const usual = Math.max(6, 2 * median(off.filter((n) => n > 0)));
  const base = clamp(MUSIC / Math.max(1, played), song.fast, song.slow);
  const lasting = (k: number) => base * (1 + song.hurry * (1 - (2 * k) / Math.max(1, played - 1)));
  const rest = (n: number) => clamp(0.4 + 0.035 * n, 0.6, 1.8);
  const lead = active[0] ?? days.length;
  const silences = [lead > usual ? rest(lead) : 0, ...off.map((n) => (n > usual ? rest(n) : 0))];
  const squeeze = Math.min(1, SILENCE / Math.max(0.01, silences.reduce((a, b) => a + b, 0)));

  const at = new Array<number>(days.length).fill(0);
  const step = days.map(() => -1);
  const lasts = days.map(() => 0);
  const run = days.map(() => 0);
  const breaks: Break[] = [];
  const pass = (from: number, n: number, start: number, end: number) => {
    for (let j = 0; j < n; j++) at[from + j] = start + ((end - start) * (j + 1)) / (n + 1);
  };

  let t = LEAD;
  const opening = silences[0] * squeeze || Math.min(0.4, 0.05 * lead);
  pass(0, lead, t - 0.4, t + opening);
  t += opening;
  let going = 0;
  active.forEach((d, k) => {
    const long = lasting(k);
    at[d] = t;
    step[d] = k;
    lasts[d] = long;
    run[d] = ++going;
    // a whole number of steps, so the beat goes on where it stopped
    const silence = silences[k + 1] ? Math.max(1, Math.round((silences[k + 1] * squeeze) / long)) * long : 0;
    pass(d + 1, off[k], t + (silence ? long * 0.6 : 0), t + long + silence);
    t += long;
    if (silence) {
      breaks.push({ at: t, until: t + silence });
      t += silence;
      going = 0;
    }
  });
  for (let i = 1; i < days.length; i++) if (!days[i]) run[i] = run[i - 1];
  for (const b of breaks) days.forEach((n, i) => !n && at[i] >= b.at && at[i] < b.until && (run[i] = 0));

  const month = date.map((d) => d.getUTCMonth());
  const stops: Stop[] = [];
  month.forEach((m, i) => {
    if (i && m === month[i - 1]) return;
    const when = i ? at[i] : 0;
    const [place, night] = PLACES[m];
    if (stops.length && when - stops[stops.length - 1].at < STAY) stops[stops.length - 1] = { at: stops[stops.length - 1].at, place, night };
    else stops.push({ at: when, place, night });
  });

  return {
    days, month, weekday: date.map((d) => d.getUTCDay()), level: levels(days), at, step, lasts, run, breaks, stops,
    played, through: played / song.steps, total: days.reduce((a, b) => a + b, 0), close: t, end: Math.ceil((t + HOLD) * FPS) / FPS,
  };
}

/** The last day that has passed at a time, -1 before the first. */
export function dayAt(p: Plan, t: number): number {
  let lo = 0;
  let hi = p.at.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (p.at[mid] <= t + 1e-6) lo = mid + 1;
    else hi = mid;
  }
  return lo - 1;
}

/** The fire for a run of days: ashes, small, steady, bonfire. */
export const fire = (run: number) => (run >= 24 ? 3 : run >= 8 ? 2 : run >= 1 ? 1 : 0);

/** How big the fire is at a time. It burns down one size after the other when the music stops. */
export function fireAt(p: Plan, t: number): number {
  const last = p.breaks.find((b) => t >= b.at && t < b.until);
  if (!last) {
    const d = dayAt(p, t);
    return d < 0 ? 0 : fire(p.run[d]);
  }
  const before = dayAt(p, last.at - 0.001);
  let d = before;
  while (d > 0 && p.step[d] < 0) d--;
  return Math.max(0, fire(p.run[d] ?? 0) - 1 - Math.floor((t - last.at) / 0.16));
}
