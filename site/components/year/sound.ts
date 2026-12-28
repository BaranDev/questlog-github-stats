// The film's sound, made note by note: no recording, no samples. A lone music box plays the tune; the longer somebody
// keeps going, the more join in: bass, chords, drums, bells. A break leaves only the wind and the crickets.
import { dayAt, fireAt, type Plan } from "./plan";
import { chordAt, type Chord, type Song } from "./songs";

const RATE = 48000;
/** Tones and the hall hold nothing above 9 kHz, so half the rate is enough for them, and takes half the time. */
const HALF = RATE / 2;
/** Active days in a row (short gaps aside) until each of them joins in. */
const JOIN = { bass: 3, chords: 7, drums: 14, bells: 24 };
const hz = (midi: number) => 440 * 2 ** ((midi - 69) / 12);

/** Always the same noise, so the same year always sounds the same. */
function random(seed: number) {
  let s = seed;
  return () => (s = (s * 48271) % 2147483647) / 2147483647;
}

const TABLE = 4096;
/** One turn of a tone with these overtones. */
function tone(...harmonics: number[]): Float32Array {
  const out = new Float32Array(TABLE);
  for (let i = 0; i < TABLE; i++) harmonics.forEach((h, k) => (out[i] += h * Math.sin((2 * Math.PI * (k + 1) * i) / TABLE)));
  return out;
}
const SINE = tone(1);
const BOX = tone(1, 0.32, 0.12, 0.16, 0.03, 0.05);
const REED = tone(1, 0, 0.42, 0, 0.2, 0, 0.1);
const STRING = tone(1, 0.46, 0.27, 0.15, 0.08, 0.04);
const WOOD = tone(1, 0, -0.11, 0, 0.04);

/** A place in the stereo picture, and how much of it goes into the hall. */
type Seat = { left: number; right: number; send: number };
const seat = (pan: number, send: number): Seat => ({ left: Math.cos(((pan + 1) * Math.PI) / 4), right: Math.sin(((pan + 1) * Math.PI) / 4), send });
type Voice = { wave?: Float32Array; fade: number; attack?: number; to: Seat; from?: number };

/** What has been played so far: the tones and what the hall hears at half the rate, the noises at the full one. Every
 * note is added as it is worked out, because a browser's own oscillators, a few thousand of them, take it longer than
 * the film lasts. */
class Tape {
  readonly hall: Float32Array;
  private tones: [Float32Array, Float32Array];
  private air: [Float32Array, Float32Array];
  private noise = new Float32Array(RATE * 2);

  constructor(readonly length: number, private rnd: () => number) {
    const half = Math.ceil(length / 2) + 1;
    this.hall = new Float32Array(half);
    this.tones = [new Float32Array(half), new Float32Array(half)];
    this.air = [new Float32Array(length), new Float32Array(length)];
    for (let i = 0; i < this.noise.length; i++) this.noise[i] = rnd() * 2 - 1;
  }

  /** One side of everything played, at the full rate: between two values of a tone goes the curve through its neighbours. */
  side(c: 0 | 1): Float32Array {
    const [x, out] = [this.tones[c], this.air[c]];
    for (let i = 0; i < out.length; i++) {
      const k = i >> 1;
      out[i] += i % 2 ? (9 * (x[k] + x[k + 1]) - (x[k - 1] ?? 0) - (x[k + 2] ?? 0)) / 16 : x[k];
    }
    return out;
  }

  /** One note that rings out. `from`: the pitch it falls from, like a drum's skin. */
  ring(freq: number, at: number, loud: number, { wave = SINE, fade, attack = 0.002, to, from }: Voice) {
    const { hall, tones: [left, right] } = this;
    const start = Math.round(at * HALF);
    const n = Math.min(hall.length - start, Math.round((attack + fade * 5.5) * HALF));
    const rise = Math.max(1, attack * HALF);
    const fall = Math.exp(-1 / (fade * HALF));
    const pace = (freq / HALF) * TABLE;
    const drop = from ? ((from - freq) / HALF) * TABLE : 0;
    const { left: l, right: r, send: h } = to;
    let env = loud;
    let turn = 0;
    for (let i = 0; i < n; i++) {
      turn += drop ? pace + drop * Math.exp(-i / (0.016 * HALF)) : pace;
      if (turn >= TABLE) turn -= TABLE;
      if (i >= rise) env *= fall;
      const v = wave[turn | 0] * (i < rise ? (loud * i) / rise : env);
      left[start + i] += v * l;
      right[start + i] += v * r;
      hall[start + i] += v * h;
    }
  }

  private blow(i: number, v: number, to: Seat) {
    this.air[0][i] += v * to.left;
    this.air[1][i] += v * to.right;
    this.hall[i >> 1] += (v * to.send) / 2;
  }

  /** A piece of noise between two pitches. */
  hiss(at: number, loud: number, fade: number, low: number, high: number, to: Seat) {
    const start = Math.round(at * RATE);
    const n = Math.min(this.length - start, Math.round(fade * 5.5 * RATE) + 8);
    const fall = Math.exp(-1 / (fade * RATE));
    const [a, b] = [1 - Math.exp((-2 * Math.PI * low) / RATE), 1 - Math.exp((-2 * Math.PI * high) / RATE)];
    const skip = Math.floor(this.rnd() * RATE);
    let [env, slow, quick] = [loud, 0, 0];
    for (let i = 0; i < n; i++) {
      const v = this.noise[(skip + i) % this.noise.length];
      quick += (v - quick) * b;
      slow += (quick - slow) * a;
      this.blow(start + i, (quick - slow) * env, to);
      env *= fall;
    }
  }

  /** Wind for the whole film, as strong as `how` says at each time. */
  wind(how: (t: number) => number) {
    const to = seat(0, 0.05);
    let [strong, dark, darker] = [0, 0, 0];
    for (let i = 0; i < this.length; i++) {
      if (i % 480 === 0) strong += (how(i / RATE) - strong) * 0.07;
      dark += (this.noise[i % this.noise.length] - dark) * 0.045;
      darker += (dark - darker) * 0.045;
      this.blow(i, darker * strong, to);
    }
  }
}

const breathe = () => new Promise((r) => setTimeout(r, 0));

export async function sound(p: Plan, song: Song): Promise<AudioBuffer> {
  const rnd = random(8);
  const tape = new Tape(Math.ceil(p.end * RATE), rnd);
  const ring = tape.ring.bind(tape);
  const seats = [-0.45, -0.3, -0.15, 0, 0.15, 0.3, 0.45].map((pan) => seat(pan, 0.17));
  const middle = seat(0, 0.06);
  const [left, right] = [seat(-0.35, 0.2), seat(0.35, 0.2)];
  const kit = seat(0.05, 0.09);

  const melody = (midi: number, at: number, len: number, loud: number, to: Seat, bells: boolean) => {
    const fade = Math.min(0.85, Math.max(0.16, len * 0.8));
    ring(hz(midi), at, 0.3 * loud, { wave: BOX, fade, to });
    ring(hz(midi) * 5.42, at, 0.045 * loud, { fade: 0.03, to });
    ring(hz(midi), at, 0.055 * loud, { wave: REED, fade: fade * 0.7, attack: 0.008, to });
    if (bells) ring(hz(midi + 12), at, 0.075 * loud, { fade: fade * 1.2, to: right });
  };
  const bass = (midi: number, at: number, loud: number, fade = 0.2) => {
    ring(hz(midi), at, 0.27 * loud, { wave: WOOD, fade, attack: 0.005, to: middle });
    ring(hz(midi + 12), at, 0.07 * loud, { wave: REED, fade: fade * 0.6, attack: 0.005, to: middle });
  };
  /** A chord's tones between G3 and F#4, where they leave the tune alone. */
  const close = (c: Chord) => c.tones.map((n) => ((c.root + n - 55 + 120) % 12) + 55);
  const stab = (c: Chord, at: number, loud: number, fade = 0.09) => close(c).forEach((m) => ring(hz(m), at, 0.055 * loud, { wave: STRING, fade, attack: 0.004, to: left }));
  const kick = (at: number, loud: number) => ring(48, at, 0.42 * loud, { fade: 0.09, attack: 0.001, to: kit, from: 130 });
  const snare = (at: number, loud: number) => tape.hiss(at, 0.2 * loud, 0.045, 900, 3600, kit);
  const hat = (at: number, loud: number) => tape.hiss(at, 0.06 * loud, 0.014, 7500, 16000, kit);

  // ---- the days play
  for (const [d, step] of p.step.entries()) {
    if (step < 0) continue;
    if (d % 40 === 0) await breathe();
    const [at, long, run] = [p.at[d], p.lasts[d], p.run[d]];
    const s = step % song.steps;
    const again = Math.floor(step / song.steps) % 2 === 1;
    const loud = 0.62 + 0.11 * p.level[d];
    const beat = (s - song.pickup + song.steps) % song.bar;
    const chord = chordAt(song, s);
    const bells = run >= JOIN.bells || again;
    let sounds = false;
    for (const n of song.notes) {
      if (n.at !== s) continue;
      melody(n.midi, at, n.len * long, loud, seats[p.weekday[d]], bells);
      sounds = true;
    }
    const has = { bass: run >= JOIN.bass, chords: run >= JOIN.chords, drums: run >= JOIN.drums };
    const swell = Math.min(1, 0.7 + run / 60);
    const [root, fifth] = [chord.root, chord.root + 7];
    const low = fifth > 52 ? fifth - 12 : fifth;
    if (song.style === "march") {
      if (has.bass && beat === 0) bass(root, at, 1), (sounds = true);
      if (has.bass && beat === 4) bass(low, at, 0.75), (sounds = true);
      if (has.chords && beat % 2 === 0 && beat) stab(chord, at, 1);
      if (has.drums && beat % 4 === 0) kick(at, swell);
      if (has.drums && beat === 4) snare(at, swell);
      if (has.drums && beat % 2 === 0) hat(at, swell);
    } else if (song.style === "stomp") {
      if (has.bass && beat % 4 === 0) bass(root, at, 1), (sounds = true);
      if (has.bass && beat % 4 === 2) bass(low, at, 0.8), (sounds = true);
      if (has.chords && beat % 2 === 1) stab(chord, at, 0.8 + run / 90, 0.06);
      if (has.drums && beat % 4 === 0) kick(at, 1.1 * swell);
      if (has.drums && beat % 4 === 2) snare(at, 1.1 * swell);
      if (has.drums) hat(at, beat % 2 ? 0.6 : 1);
    } else if (song.style === "broken") {
      const arp = [root, low, root + 12, null, null, null][beat];
      if (has.bass && arp != null && s >= song.pickup) bass(arp, at, beat ? 0.55 : 0.95, 0.3), (sounds = true);
      if (has.chords && beat === 3) stab(chord, at, 0.7, 0.16);
      if (has.drums && beat === 0) kick(at, 0.7 * swell);
      if (has.drums && beat === 3) hat(at, swell);
    } else if (song.style === "hymn") {
      if (has.bass && beat % 4 === 0) bass(beat ? low : root, at, 1, 0.3), (sounds = true);
      if (has.chords && beat % 2 === 1) stab(chord, at, 1);
      if (has.drums && beat % 4 === 0) kick(at, swell);
      if (has.drums && beat % 4 === 2) snare(at, swell);
      if (has.drums && beat % 2 === 1) hat(at, swell);
    } else if (song.style === "rag") {
      if (has.bass && beat % 4 === 0) bass(beat ? low : root, at, 1, 0.13), (sounds = true);
      if (has.chords && beat % 4 === 2) stab(chord, at, 1.25, 0.07);
      if (has.drums && beat % 4 === 0) kick(at, 0.8 * swell);
      if (has.drums && beat % 4 === 2) snare(at, 0.8 * swell);
      if (has.drums && beat % 2 === 1) hat(at, 0.7 * swell);
    } else {
      const lute = [root, null, low, null, root + 12, null, low, null, root + 12, null, low, null][beat];
      if (has.bass && lute != null) bass(lute, at, beat ? 0.45 : 1, 0.32), (sounds = true);
      if (has.chords && beat % 6 === 0) stab(chord, at, 1, 0.3);
      if (has.drums && beat === 0) kick(at, 0.8 * swell);
      if (has.drums && beat % 6 === 4) snare(at, 0.5 * swell);
    }
    // a day under a held note is still heard: a quiet tone of the chord
    if (!sounds) ring(hz(close(chord)[step % 3]), at, 0.05 * loud, { wave: BOX, fade: 0.16, to: seats[p.weekday[d]] });
  }

  // ---- the last chord
  if (p.played) {
    const before = dayAt(p, p.close - 0.001);
    const warm = p.run[before] ? 1 : 0.45;
    const at = p.close;
    bass(song.home.root, at, warm, 1);
    [...close(song.home), song.home.root + 24, song.home.root + 24 + song.home.tones[2]].forEach((m, i) => ring(hz(m), at + i * 0.045, 0.13 * warm, { wave: BOX, fade: 0.95, to: seats[i % 7] }));
    ring(hz(song.home.root + 36), at + 0.24, 0.1 * warm, { fade: 1.1, to: right });
    if (warm === 1 && p.run[before] >= JOIN.drums) kick(at, 1);
  }

  // ---- the place: the fire crackles as big as it is, the wind blows and crickets sing when it is out
  const first = p.at[p.step.findIndex((s) => s >= 0)] ?? p.end;
  const quiet = [{ at: 0, until: first }, ...p.breaks.map((b) => (b.until >= p.close - 0.01 ? { ...b, until: p.end } : b))];
  tape.wind((t) => (quiet.some((b) => t >= b.at && t < b.until) ? 0.16 : 0.03));
  for (const b of quiet) {
    for (let at = b.at + 0.25; at < b.until - 0.15; at += 0.5 + rnd() * 0.5) for (let k = 0; k < 3; k++) ring(4250, at + k * 0.07, 0.012, { fade: 0.011, attack: 0.012, to: rnd() > 0.5 ? left : right });
    if (b.at > 0) tape.hiss(b.at, 0.1, 0.22, 2600, 12000, middle);
  }
  for (let at = 0.1; at < p.end - 0.2; ) {
    const big = fireAt(p, at);
    if (big) tape.hiss(at, (0.05 + 0.03 * big) * (0.3 + rnd()), 0.002 + 0.005 * rnd(), 1400, 9000, rnd() > 0.5 ? left : right);
    at += -Math.log(1 - rnd()) / (4 + 5 * big);
  }
  await breathe();
  const out = await hall(tape, rnd);
  level(out);
  return out;
}

/** The hall alone. */
async function echo(tape: Tape, rnd: () => number): Promise<AudioBuffer> {
  const ctx = new OfflineAudioContext(2, tape.hall.length, HALF);
  const heard = new AudioBuffer({ numberOfChannels: 1, length: tape.hall.length, sampleRate: HALF });
  heard.getChannelData(0).set(tape.hall);
  const src = new AudioBufferSourceNode(ctx, { buffer: heard });
  src.connect(new ConvolverNode(ctx, { buffer: room(ctx, rnd) })).connect(ctx.destination);
  src.start();
  return ctx.startRendering();
}

/** What was played, with the hall around it, held together the way a mixing desk would. */
async function hall(tape: Tape, rnd: () => number): Promise<AudioBuffer> {
  const around = await echo(tape, rnd);
  const ctx = new OfflineAudioContext(2, tape.length, RATE);
  const glue = new DynamicsCompressorNode(ctx, { threshold: -20, ratio: 3, attack: 0.006, release: 0.18, knee: 12 });
  glue.connect(ctx.destination);
  const played = new AudioBuffer({ numberOfChannels: 2, length: tape.length, sampleRate: RATE });
  played.getChannelData(0).set(tape.side(0));
  played.getChannelData(1).set(tape.side(1));
  const dry = new AudioBufferSourceNode(ctx, { buffer: played });
  const wet = new AudioBufferSourceNode(ctx, { buffer: around });
  dry.connect(glue);
  wet.connect(glue);
  dry.start();
  wet.start();
  return ctx.startRendering();
}

/** The hall: noise that dies away in a second and a half, darker as it goes. */
function room(ctx: BaseAudioContext, rnd: () => number): AudioBuffer {
  const rate = ctx.sampleRate;
  const n = Math.round(1.6 * rate);
  const b = ctx.createBuffer(2, n, rate);
  for (let c = 0; c < 2; c++) {
    const x = b.getChannelData(c);
    let dark = 0;
    for (let i = 0; i < n; i++) {
      const v = (rnd() * 2 - 1) * Math.exp(-i / rate / 0.34);
      dark += (v - dark) * (1 - (0.45 + 0.4 * (i / n)) ** (RATE / rate));
      x[i] = dark;
    }
  }
  return b;
}

/** As loud as other videos: the music's average at -17 dB, and no peak over -1 dB. */
function level(b: AudioBuffer) {
  const ch = [0, 1].map((c) => b.getChannelData(c));
  const win = RATE / 5;
  const loud: number[] = [];
  for (let i = 0; i + win < b.length; i += win) {
    let sum = 0;
    for (const x of ch) for (let j = i; j < i + win; j += 4) sum += x[j] * x[j];
    loud.push(sum / (win / 2));
  }
  const top = loud.sort((a, z) => z - a).slice(0, Math.max(1, Math.round(loud.length * 0.6)));
  const rms = Math.sqrt(top.reduce((a, z) => a + z, 0) / top.length) || 1;
  const gain = 10 ** (-17 / 20) / rms;
  const knee = 0.7;
  const end = b.length - RATE;
  for (const x of ch)
    for (let i = 0; i < x.length; i++) {
      const v = x[i] * gain * (i > end ? 1 - (i - end) / RATE : 1);
      const a = Math.abs(v);
      x[i] = a > knee ? Math.sign(v) * (knee + 0.19 * Math.tanh((a - knee) / 0.19)) : v;
    }
}
