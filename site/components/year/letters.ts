// The cards' own pixel letters (src/letters.rs) for the film. The page hands over src/alphabet.txt at build time, so
// both draw from the same hand-drawn alphabet.

type Mask = { w: number; h: number; on: Uint8Array };
export type Size = "line" | "bold" | "big" | "huge";
export type Ink = "title" | "flame" | "text" | "soft";

const ABOVE = 2;
const ROWS = ABOVE + 7 + 2;
export const EDGE = "#160b08";
const TONES: Record<Ink, string[]> = {
  title: ["#fffbe0", "#ffeb9c", "#ffcf5c", "#f0a23c"],
  flame: ["#fff8d0", "#ffe07a", "#ffb044", "#f0702c"],
  text: ["#fff6dc"],
  soft: ["#c9bfa6"],
};
/** Height of the capitals, before the zoom. */
export const CAPS: Record<Size, number> = { line: 7, bold: 7, big: 14, huge: 28 };

const mask = (w: number, h: number): Mask => ({ w, h, on: new Uint8Array(w * h) });
const at = (m: Mask, x: number, y: number) => x >= 0 && y >= 0 && x < m.w && y < m.h && m.on[y * m.w + x] === 1;

function heavier(m: Mask): Mask {
  const out = mask(m.w + 1, m.h);
  for (let y = 0; y < m.h; y++) for (let x = 0; x < out.w; x++) if (at(m, x, y) || at(m, x - 1, y)) out.on[y * out.w + x] = 1;
  return out;
}

/** Twice the size; the inner corners of diagonal steps fill in, square corners stay square. */
function twice(m: Mask): Mask {
  const out = mask(m.w * 2, m.h * 2);
  for (let y = 0; y < m.h; y++)
    for (let x = 0; x < m.w; x++) {
      const [up, down, left, right] = [at(m, x, y - 1), at(m, x, y + 1), at(m, x - 1, y), at(m, x + 1, y)];
      const slope = up !== down && left !== right;
      const corner = (side: boolean, row: boolean) => at(m, x, y) || (slope && side === row && side);
      for (const [dx, dy, on] of [[0, 0, corner(left, up)], [1, 0, corner(right, up)], [0, 1, corner(left, down)], [1, 1, corner(right, down)]] as const)
        if (on) out.on[(2 * y + dy) * out.w + 2 * x + dx] = 1;
    }
  return out;
}

export class Letters {
  private glyphs = new Map<string, Mask>();
  private drawn = new Map<string, HTMLCanvasElement>();

  constructor(alphabet: string) {
    for (const row of alphabet.split(/\r?\n/).filter(Boolean)) {
      const [c, ...rows] = row.split(" ");
      this.glyphs.set(c, this.glyph(rows));
    }
    this.glyphs.set(" ", mask(2, ROWS));
    const u = this.glyphs.get("u")!;
    const dotted: Mask = { ...u, on: u.on.slice() };
    dotted.on[ABOVE * u.w] = dotted.on[ABOVE * u.w + u.w - 1] = 1;
    this.glyphs.set("ü", dotted);
  }

  private glyph(rows: string[]): Mask {
    const m = mask(rows[0].length, ROWS);
    rows.forEach((r, y) => [...r].forEach((b, x) => b === "#" && (m.on[(ABOVE + y) * m.w + x] = 1)));
    return m;
  }

  private set(s: string, size: Size): Mask {
    const shape = { line: (g: Mask) => g, bold: heavier, big: (g: Mask) => heavier(twice(g)), huge: (g: Mask) => twice(heavier(twice(g))) }[size];
    const gap = { line: 1, bold: 1, big: 2, huge: 3 }[size];
    const glyphs = [...s].map((c) => shape(this.glyphs.get(c) ?? this.glyphs.get("?")!));
    const out = mask(glyphs.reduce((w, g) => w + g.w + gap, -gap), glyphs[0].h);
    let x = 0;
    for (const g of glyphs) {
      for (let y = 0; y < g.h; y++) for (let gx = 0; gx < g.w; gx++) if (g.on[y * g.w + gx]) out.on[y * out.w + x + gx] = 1;
      x += g.w + gap;
    }
    return out;
  }

  width(s: string, size: Size): number {
    const gap = { line: 1, bold: 1, big: 2, huge: 3 }[size];
    const wide = { line: (w: number) => w, bold: (w: number) => w + 1, big: (w: number) => 2 * w + 1, huge: (w: number) => 4 * w + 2 }[size];
    return [...s].reduce((sum, c) => sum + wide((this.glyphs.get(c) ?? this.glyphs.get("?")!).w) + gap, -gap);
  }

  /** `s` with its capitals' top left corner at x, y; every pixel of a letter is `zoom` pixels of the picture. */
  draw(ctx: CanvasRenderingContext2D, s: string, x: number, y: number, size: Size, ink: Ink, zoom = 1, edged = true) {
    if (!s) return;
    const key = `${size} ${ink} ${zoom} ${edged} ${s}`;
    let pic = this.drawn.get(key);
    if (!pic) {
      pic = this.paint(this.set(s, size), size, ink, zoom, edged);
      if (this.drawn.size > 300) this.drawn.clear(); // the counter goes through a few hundred numbers
      this.drawn.set(key, pic);
    }
    const top = ABOVE * (CAPS[size] / 7);
    ctx.drawImage(pic, x - 2 * zoom, y - (top + 2) * zoom);
  }

  private paint(m: Mask, size: Size, ink: Ink, zoom: number, edged: boolean): HTMLCanvasElement {
    const c = document.createElement("canvas");
    c.width = (m.w + 4) * zoom;
    c.height = (m.h + 6) * zoom;
    const ctx = c.getContext("2d")!;
    const tones = TONES[ink];
    const top = ABOVE * (CAPS[size] / 7);
    const drop = size === "big" || size === "huge" ? 2 : 1;
    const each = (f: (x: number, y: number) => void) => {
      for (let y = 0; y < m.h; y++) for (let x = 0; x < m.w; x++) if (m.on[y * m.w + x]) f(x, y);
    };
    if (edged) {
      ctx.fillStyle = EDGE;
      each((x, y) => ctx.fillRect((x + 1) * zoom, (y + 1) * zoom, 3 * zoom, (3 + drop) * zoom));
    }
    each((x, y) => {
      ctx.fillStyle = tones[Math.min(tones.length - 1, Math.max(0, Math.floor(((y - top) * tones.length) / CAPS[size])))];
      ctx.fillRect((x + 2) * zoom, (y + 2) * zoom, zoom, zoom);
    });
    return c;
  }
}
