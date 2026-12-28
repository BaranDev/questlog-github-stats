// The film's picture: the place of the month with its fire, the days flying into it as squares, the song's notes rising
// out of it, and under it the year as GitHub shows it. Drawn at a third of the video's size, so every pixel is one of
// the painting's.
import { FPS, dayAt, fireAt, type Plan, type Year } from "./plan";
import type { Song } from "./songs";
import { EDGE, Letters } from "./letters";

export const SHAPES = {
  phone: { w: 360, h: 640, zoom: 3, lean: 0.52, top: 0, pic: 384, halves: true, name: 393, bar: 426, months: 435, squares: 445, pitch: 12 },
  post: { w: 360, h: 450, zoom: 2, lean: 0.64, top: 10, pic: 228, halves: true, name: 234, bar: 247, months: 255, squares: 264, pitch: 12 },
  wide: { w: 640, h: 360, zoom: 2, lean: 0.5, top: 4, pic: 240, halves: false, name: 247, bar: 260, months: 268, squares: 278, pitch: 10 },
} as const;
export type Shape = keyof typeof SHAPES;
/** Pixels of the video for each pixel of the picture. */
export const SCALE = 3;

const PW = 320;
const PH = 128;
/** A painting's 48 moments, and how long each lasts. */
const MOMENTS = 48;
const MOMENT = 0.11;
const FIRES = ["none", "small", "steady", "bonfire"];
/** Where each place's fire burns. */
const HEARTH: Record<string, [x: number, y: number]> = {
  "war-room": [145, 76], "forest-misty": [172, 91], castle: [146, 69], "rose-garden": [154, 85], "fairy-garden": [149, 78], forest: [172, 92],
  "cloud-kingdom": [124, 78], "castle-sky": [171, 68], "forest-moonlit": [172, 91], "forest-autumn": [174, 92], "castle-storm": [161, 68], "castle-aurora": [158, 74],
};
const BACK = "#0d1117";
const GREEN = ["#1a2028", "#0e4429", "#006d32", "#26a641", "#39d353"];
const AHEAD = "#12171e";
const HOT = ["#fff6d0", "#ffe27a", "#ffbe3e", "#f68a20", "#de5818", "#a62c16", "#601818"];
const MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");
const LONG = "January February March April May June July August September October November December".split(" ");
const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map((v) => (v + 0.5) / 16);
/** How long a change of place and a square's flight take. */
const SWEEP = 0.5;
const FLIGHT = 0.28;
const NOTE = ["..##.", "..###", "..#.#", "..#..", ".##..", "###..", "###.."];

type Spark = { x: number; y: number; vx: number; vy: number; age: number; life: number; turn: number; kind: "spark" | "smoke" | "note" };

/** The paintings a film needs, a few of them unpacked at a time: one is 8 MB in memory. */
class Paintings {
  private kept = new Map<string, Promise<ImageBitmap>>();
  private ready = new Map<string, ImageBitmap>();

  get(key: string): Promise<ImageBitmap> {
    let p = this.kept.get(key);
    if (!p) {
      p = fetch(`/art/${key}-move.webp`)
        .then((r) => (r.ok ? r.blob() : Promise.reject(new Error(`${key}: ${r.status}`))))
        .then((b) => createImageBitmap(b));
      p.then((b) => this.kept.get(key) === p && this.ready.set(key, b), () => this.kept.delete(key));
    }
    this.kept.delete(key); // to the end of the line
    this.kept.set(key, p);
    while (this.kept.size > 9) {
      const [old] = this.kept.keys();
      this.kept.delete(old);
      this.ready.get(old)?.close();
      this.ready.delete(old);
    }
    return p;
  }

  now = (key: string) => this.ready.get(key);
}

const paintings = new Paintings();

export class Film {
  readonly canvas = document.createElement("canvas");
  readonly frames: number;
  readonly shape: (typeof SHAPES)[Shape];
  private ctx: CanvasRenderingContext2D;
  private art = [0, 1].map(() => Object.assign(document.createElement("canvas"), { width: PW, height: PH }));
  private veil = Object.assign(document.createElement("canvas"), { width: PW, height: PH });
  private sparks: Spark[] = [];
  private next = 0;
  private seed = 12;
  private sums: number[];
  private last?: ImageBitmap;

  constructor(readonly plan: Plan, readonly year: Year, readonly song: Song, shape: Shape, readonly letters: Letters) {
    this.shape = SHAPES[shape];
    this.canvas.width = this.shape.w;
    this.canvas.height = this.shape.h;
    this.ctx = this.canvas.getContext("2d")!;
    this.frames = Math.round(plan.end * FPS);
    let sum = 0;
    this.sums = plan.days.map((n) => (sum += n));
  }

  private rnd = () => {
    this.seed = (this.seed * 48271) % 2147483647;
    return this.seed / 2147483647;
  };
  private between = (a: number, b: number) => a + (b - a) * this.rnd();

  private stop(t: number): number {
    let i = this.plan.stops.length - 1;
    while (i > 0 && this.plan.stops[i].at > t) i--;
    return i;
  }

  private key(stop: number, fire: number): string {
    const { place, night } = this.plan.stops[stop];
    return `${place}/streak-${FIRES[fire]}${night ? "-night" : ""}`;
  }

  /** The paintings frame `n` is made of. */
  private needs(n: number): string[] {
    const t = n / FPS;
    const i = this.stop(t);
    const keys = [this.key(i, fireAt(this.plan, t))];
    if (i && t - this.plan.stops[i].at < SWEEP) keys.push(this.key(i - 1, fireAt(this.plan, t)));
    return keys;
  }

  /** Loads what the film needs from frame `n` on, up to `count` paintings. */
  async load(n: number, count = 1): Promise<void> {
    const keys = new Set<string>();
    for (let f = n; f < this.frames && keys.size < count; f++) this.needs(f).forEach((k) => keys.add(k));
    await Promise.all([...keys].map((k) => paintings.get(k)));
  }

  /** Waits for exactly what frame `n` shows, for the video. */
  async exact(n: number): Promise<void> {
    await Promise.all(this.needs(n).map((k) => paintings.get(k)));
  }

  /** The left column of a place's painting that the picture shows: the fire stands clear of the number. */
  private left(place: string): number {
    const seen = this.shape.w / this.shape.zoom;
    return Math.round(Math.min(PW - seen, Math.max(0, HEARTH[place][0] - seen * this.shape.lean)));
  }

  /** Where the fire burns in the picture. */
  private hearth(t: number): [number, number] {
    const { place } = this.plan.stops[this.stop(t)];
    const [x, y] = HEARTH[place];
    return [(x - this.left(place)) * this.shape.zoom, (y - this.shape.top) * this.shape.zoom];
  }

  private cell(i: number): [number, number] {
    const { halves, pitch, squares, w } = this.shape;
    const col = Math.floor((i + this.plan.weekday[0]) / 7);
    const half = halves ? 27 : 53;
    const x0 = Math.floor((w - half * pitch) / 2) + 1;
    return [x0 + (col % half) * pitch, squares + this.plan.weekday[i] * pitch + (col >= half ? 7 * pitch + 14 : 0)];
  }

  /** Everything that moves by itself, one frame further. */
  private advance(n: number) {
    const p = this.plan;
    const [t, before] = [n / FPS, (n - 1) / FPS];
    const [x, y] = this.hearth(t);
    const z = this.shape.zoom;
    const add = (s: Omit<Spark, "age" | "turn">) => this.sparks.push({ ...s, age: 0, turn: this.rnd() * 6.28 });
    for (let d = dayAt(p, before) + 1; d <= dayAt(p, t); d++) {
      if (p.step[d] < 0) continue;
      const burst = 2 + p.level[d] + Math.min(6, p.run[d] / 6);
      for (let k = 0; k < burst; k++) {
        const [turn, fast] = [this.between(-2.6, -0.5), this.between(25, 55 + 3 * Math.min(20, p.run[d]))];
        add({ x, y: y - 3 * z, vx: Math.cos(turn) * fast * (z / 2), vy: Math.sin(turn) * fast * (z / 2), life: this.between(0.35, 0.95), kind: "spark" });
      }
      const step = p.step[d] % this.song.steps;
      for (const note of this.song.notes.filter((o) => o.at === step))
        add({ x: x + (note.midi - 72) * 2.2 * z, y: y - 14 * z, vx: 0, vy: -26 * (z / 2) - (note.midi - 60), life: 1.25, kind: "note" });
    }
    for (const b of p.breaks) if (b.at > before && b.at <= t) for (let k = 0; k < 26; k++) add({ x: x + this.between(-6, 6) * z, y: y - this.between(0, 6) * z, vx: this.between(-6, 6), vy: this.between(-42, -16) * (z / 2), life: this.between(0.7, 1.7), kind: "smoke" });
    const big = fireAt(p, t);
    if (big > 1 && this.rnd() < big * 0.16) add({ x: x + this.between(-7, 7) * z, y: y - 5 * z, vx: this.between(-10, 10), vy: this.between(-90, -35) * (z / 2), life: this.between(0.5, 1.2), kind: "spark" });
    for (const s of this.sparks) {
      s.age += 1 / FPS;
      if (s.kind === "spark") s.vy += (30 * z) / FPS;
      s.x += (s.vx + (s.kind === "spark" ? 0 : 9 * Math.sin(s.age * 3 + s.turn))) / FPS;
      s.y += s.vy / FPS;
    }
    this.sparks = this.sparks.filter((s) => s.age < s.life);
  }

  /** Draws frame `n`. Going back starts over from the first frame, quietly. */
  draw(n: number) {
    if (n < this.next) {
      this.sparks = [];
      this.next = 0;
      this.seed = 12;
    }
    while (this.next <= n) this.advance(this.next++);
    this.paint(n / FPS);
  }

  private moment(on: HTMLCanvasElement, key: string, t: number) {
    const sheet = paintings.now(key) ?? this.last;
    if (!sheet) return;
    this.last = paintings.now(key) ?? this.last;
    on.getContext("2d")!.drawImage(sheet, 0, (Math.floor(t / MOMENT) % MOMENTS) * PH, PW, PH, 0, 0, PW, PH);
  }

  private paint(t: number) {
    const { ctx, plan: p, letters } = this;
    const { w, h, zoom: z, top, pic, halves, name, bar, months, pitch } = this.shape;
    ctx.imageSmoothingEnabled = false;
    ctx.fillStyle = BACK;
    ctx.fillRect(0, 0, w, h);
    const box = (c: string, x: number, y: number, bw: number, bh = bw) => {
      ctx.fillStyle = c;
      ctx.fillRect(Math.round(x), Math.round(y), bw, bh);
    };

    // the place, and the one before it while it is still being left
    const i = this.stop(t);
    const big = fireAt(p, t);
    const show = (on: HTMLCanvasElement, stop: number) => ctx.drawImage(on, this.left(p.stops[stop].place), top, w / z, pic / z, 0, 0, w, pic);
    this.moment(this.art[0], this.key(i, big), t);
    show(this.art[0], i);
    const u = (t - p.stops[i].at) / SWEEP;
    if (i && u < 1) {
      this.moment(this.art[1], this.key(i - 1, big), t);
      const vc = this.veil.getContext("2d")!;
      const data = vc.createImageData(PW, PH);
      for (let y = 0; y < PH; y++) for (let x = 0; x < PW; x++) if (u * 1.5 - (x + y * 0.8) / 422 - BAYER[(y % 4) * 4 + (x % 4)] * 0.32 < 0) data.data[(y * PW + x) * 4 + 3] = 255;
      vc.putImageData(data, 0, 0);
      const old = this.art[1].getContext("2d")!;
      old.globalCompositeOperation = "destination-in";
      old.drawImage(this.veil, 0, 0);
      old.globalCompositeOperation = "source-over";
      show(this.art[1], i - 1);
    }

    // what flies about in the place
    ctx.save();
    ctx.beginPath();
    ctx.rect(0, 0, w, pic);
    ctx.clip();
    for (const s of this.sparks) {
      const a = s.age / s.life;
      if (s.kind === "spark") box(HOT[Math.min(6, 1 + Math.floor(a * 5.5))], Math.round(s.x / z) * z, Math.round(s.y / z) * z, z);
      else if (s.kind === "smoke") {
        const g = Math.round(150 - 60 * a);
        const [gx, gy] = [Math.round(s.x / z), Math.round(s.y / z)];
        for (let dy = 0; dy < (a < 0.5 ? 1 : 2); dy++) for (let dx = 0; dx < (a < 0.5 ? 1 : 2); dx++) if (BAYER[((gy + dy) & 3) * 4 + ((gx + dx) & 3)] > a * 1.05) box(`rgb(${g},${g},${g})`, (gx + dx) * z, (gy + dy) * z, z);
      } else if (a < 0.7 || Math.floor(s.age * 14) % 2) {
        const [nx, ny] = [Math.round(s.x / z), Math.round(s.y / z)];
        const cells = NOTE.flatMap((r, y) => [...r].flatMap((c, x) => (c === "#" ? [[x, y]] : [])));
        cells.forEach(([x, y]) => box(EDGE, (nx + x - 1) * z, (ny + y - 1) * z, 3 * z));
        cells.forEach(([x, y]) => box(y < 3 ? "#fffbe0" : "#ffcf5c", (nx + x) * z, (ny + y) * z, z));
      }
    }
    ctx.restore();

    // the words on it
    const d = dayAt(p, t);
    const count = (d < 0 ? 0 : this.sums[d]).toLocaleString("en-US");
    const seen = w / z;
    const size = letters.width(count, "huge") <= seen - 10 ? "huge" : "big";
    letters.draw(ctx, count, 5 * z, 6 * z, size, "flame", z);
    letters.draw(ctx, "contributions", 5 * z, (size === "huge" ? 39 : 25) * z, "bold", "text", z);
    letters.draw(ctx, LONG[p.month[Math.max(0, d)]], 5 * z, pic - 12 * z, "bold", "text", z);
    letters.draw(ctx, "questlog.cc", w - (letters.width("questlog.cc", "line") + 5) * z, pic - 12 * z, "line", "text", z);

    // who and which song, and how much of the song the days have played
    const tall = this.shape === SHAPES.phone;
    const tune = `${this.song.short}, ${this.song.by.split(",")[0]}`;
    const room = tall ? w - 32 : w - 40 - letters.width(tune, "line");
    const who = letters.width(this.year.name, tall ? "big" : "bold") <= room ? (tall ? "big" : "bold") : "line";
    letters.draw(ctx, this.year.name, 17, name, who, "title", 1, false);
    if (tall) letters.draw(ctx, tune, 17, name + 19, "line", "soft", 1, false);
    else letters.draw(ctx, tune, w - 17 - letters.width(tune, "line"), name, "line", "soft", 1, false);
    const k = d < 0 ? 0 : p.step.slice(0, d + 1).reduce((most, s) => Math.max(most, s + 1), 0);
    const done = k > 0 && k % this.song.steps === 0 ? 1 : (k % this.song.steps) / this.song.steps;
    box("#241d1c", 17, bar, w - 34, 4);
    if (k > this.song.steps) box("#7a4a20", 17, bar, w - 34, 4);
    box("#ffcf5c", 17, bar, Math.round((w - 34) * done), 2);
    box("#f0a23c", 17, bar + 2, Math.round((w - 34) * done), 2);

    // the year
    const label = (col: number, m: number) => {
      const half = halves ? 27 : 53;
      letters.draw(ctx, MONTHS[m], Math.floor((w - half * pitch) / 2) + 1 + (col % half) * pitch, months + (col >= half ? 7 * pitch + 14 : 0), "line", "soft", 1, false);
    };
    for (let j = 1; j < p.days.length; j++) if (p.month[j] !== p.month[j - 1]) label(Math.ceil((j + p.weekday[0]) / 7), p.month[j]);
    const side = pitch - 2;
    for (let j = 0; j < p.days.length; j++) {
      const [x, y] = this.cell(j);
      const age = t - p.at[j];
      const grown = j <= d && p.level[j] > 0 && age < 0.1 ? 1 : 0;
      box(j > d ? AHEAD : p.level[j] && age < 0.12 ? "#ffecaa" : p.level[j] && age < 0.28 ? "#9ad48a" : GREEN[p.level[j]], x - grown, y - grown, side + 2 * grown);
    }
    if (d >= 0 && !p.level[d] && t < p.close) {
      const [x, y] = this.cell(d);
      box("#ebf0f6", x, y, side);
      box(BACK, x + 1, y + 1, side - 2);
    }

    // every day that plays throws its square into the fire
    const [fx, fy] = this.hearth(t);
    for (let j = Math.max(0, d - 12); j <= d; j++) {
      const v = (t - p.at[j]) / FLIGHT;
      if (p.step[j] < 0 || v >= 1) continue;
      const [x, y] = this.cell(j);
      for (let b = 4; b >= 0; b--) {
        const s = v - b * 0.045;
        if (s <= 0) continue;
        const r = b === 0 ? 6 : b < 3 ? 4 : 2;
        box(HOT[Math.min(6, b + (b ? 1 : 0))], x + side / 2 + (fx - x - side / 2) * s - r / 2, y + side / 2 + (fy - y - side / 2) * s - Math.sin(Math.PI * s) * 46 - r / 2, r);
      }
    }
  }
}
