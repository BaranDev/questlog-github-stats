// The six songs a year can play. All of them are free of copyright: the youngest is from 1902. A song is a row of short
// steps, and every day with a contribution plays the next one.

export type Note = { at: number; len: number; midi: number };
export type Chord = { root: number; tones: number[] };
type Style = "march" | "broken" | "hymn" | "stomp" | "rag" | "lute";

export type Song = {
  id: SongId;
  title: string;
  /** The title in the film, where there is little room. */
  short: string;
  by: string;
  /** Steps in a bar, and the steps before the first full bar. */
  bar: number;
  pickup: number;
  steps: number;
  notes: Note[];
  chords: Chord[][];
  home: Chord;
  style: Style;
  /** The longest and the shortest a step may last, in seconds. */
  slow: number;
  fast: number;
  /** Starts slower and ends faster by this share. */
  hurry: number;
};

export type SongId = "turkish-march" | "mountain-king" | "fur-elise" | "ode-to-joy" | "entertainer" | "greensleeves";

const LETTER: Record<string, number> = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };

/** "A#4" is 70. */
export function midi(name: string): number {
  const [, letter, sharp, octave] = /^([A-G])(#?)(\d)$/.exec(name) ?? [];
  if (!letter) throw new Error(`not a note: ${name}`);
  return 12 * (Number(octave) + 1) + LETTER[letter] + (sharp ? 1 : 0);
}

/** "Am" or "C#7": a root between F2 and E3 and the tones above it. */
export function chord(name: string): Chord {
  const [, letter, sharp, kind] = /^([A-G])(#?)(m|7|)$/.exec(name) ?? [];
  if (!letter) throw new Error(`not a chord: ${name}`);
  const pitch = LETTER[letter] + (sharp ? 1 : 0);
  const root = pitch < 5 ? 48 + pitch : 36 + pitch;
  return { root, tones: kind === "m" ? [0, 3, 7] : kind === "7" ? [0, 4, 10] : [0, 4, 7] };
}

/** "C5:2 - D5 |": notes with their steps, rests as "-". A bar line in the wrong place is a note written wrong. */
function tune(text: string, bar: number, pickup: number): { notes: Note[]; steps: number } {
  const notes: Note[] = [];
  let at = 0;
  for (const token of text.split(/\s+/).filter(Boolean)) {
    if (token === "|") {
      if ((at - pickup) % bar) throw new Error(`a bar ends at step ${at}: ${text.slice(0, 40)}`);
      continue;
    }
    const [name, len = "1"] = token.split(":");
    if (name !== "-") notes.push({ at, len: Number(len), midi: midi(name) });
    at += Number(len);
  }
  return { notes, steps: at };
}

/** Bars of chords, "Am G,E7": a comma splits a bar in halves. */
const bars = (text: string) => text.split(/\s+/).filter(Boolean).map((b) => b.split(",").map(chord));

type Written = Omit<Song, "notes" | "steps" | "chords" | "home"> & { melody: string; harmony: string; home: string };

function song({ melody, harmony, home, ...rest }: Written): Song {
  return { ...rest, ...tune(melody, rest.bar, rest.pickup), chords: bars(harmony), home: chord(home) };
}

const TURKISH = "C5:2 -:2 D5 C5 B4 C5 | E5:2 -:2 F5 E5 D#5 E5 | B5 A5 G#5 A5 B5 A5 G#5 A5 |";
const TURKISH_A = `${TURKISH} C6:4 A5:2 C6:2 | B5:2 A5:2 G5:2 A5:2 | B5:2 A5:2 G5:2 A5:2 | B5:2 A5:2 G5:2 F#5:2 |`;
const ELISE = "E5 D#5 E5 B4 D5 C5 | A4:3 C4 E4 A4 | B4:3 E4 G#4 B4 | C5:3 E4 E5 D#5 | E5 D#5 E5 B4 D5 C5 | A4:3 C4 E4 A4 | B4:3 E4 C5 B4 |";
const ELISE_HARMONY = "Am Am E Am Am Am E Am";
const JOY = "F#5:2 F#5:2 G5:2 A5:2 | A5:2 G5:2 F#5:2 E5:2 | D5:2 D5:2 E5:2 F#5:2 |";
const JOY_END = `${JOY} E5:3 D5 D5:4 |`;
const JOY_TURN = "E5:2 E5:2 F#5:2 D5:2 | E5:2 F#5 G5 F#5:2 D5:2 | E5:2 F#5 G5 F#5:2 E5:2 | D5:2 E5:2 A4:4 |";
const kingLow = (o: number) =>
  `B${o} C#${o + 1} D${o + 1} E${o + 1} F#${o + 1} D${o + 1} F#${o + 1}:2 | F${o + 1} C#${o + 1} F${o + 1}:2 E${o + 1} C${o + 1} E${o + 1}:2 | B${o} C#${o + 1} D${o + 1} E${o + 1} F#${o + 1} D${o + 1} F#${o + 1} B${o + 1} | A${o + 1} F#${o + 1} D${o + 1} F#${o + 1} A${o + 1}:4 |`;
const KING_HIGH =
  "F#4 G#4 A#4 B4 C#5 A#4 C#5:2 | D5 A#4 D5:2 C#5 A#4 C#5:2 | F#4 G#4 A#4 B4 C#5 A#4 C#5:2 | D5 A#4 D5:2 C#5:4 |";
const KING_LOW_HARMONY = "Bm Bm Bm D";
const KING_HIGH_HARMONY = "F# F# F# F#";
const RAG = "E4 C5:2 E4 C5:2 E4 C5:6 C6 D6 D#6 | E6 C6 D6 E6:2 B5 D6:2 |";
const SLEEVES_1 = "C5:4 D5:2 E5:3 F#5 E5:2 | D5:4 B4:2 G4:3 A4 B4:2 |";
const SLEEVES_3 = "C5:4 A4:2 A4:3 G#4 A4:2 |";
const SLEEVES_7 = "C5:3 B4 A4:2 G#4:3 F#4 G#4:2 |";
const SLEEVES_9 = "G5:6 G5:3 F#5 E5:2 | D5:4 B4:2 G4:3 A4 B4:2 |";

export const SONGS: Song[] = [
  song({
    id: "turkish-march", title: "Turkish March", short: "Turkish March", by: "Mozart",
    bar: 8, pickup: 4, style: "march", slow: 0.14, fast: 0.095, hurry: 0,
    melody: `B4 A4 G#4 A4 | ${TURKISH_A} E5:4 B4 A4 G#4 A4 | ${TURKISH_A} E5:4 E5:2 F5:2 |
      G5:2 G5:2 A5 G5 F5 E5 | D5:4 E5:2 F5:2 | G5:2 G5:2 A5 G5 F5 E5 | D5:4 C5:2 D5:2 |
      E5:2 E5:2 F5 E5 D5 C5 | B4:4 C5:2 D5:2 | E5:2 E5:2 F5 E5 D5 C5 | B4:4 B4 A4 G#4 A4 |
      ${TURKISH} C6:4 A5:2 B5:2 | C6:2 B5:2 A5:2 G#5:2 | A5:2 E5:2 F5:2 D5:2 | C5:4 B4:3 A4 | A4:4`,
    harmony: `Am Am Am Am Em Em Em Em Am Am Am Am Em Em Em Em
      C G C G Am E Am E Am Am Am Am Am,E Am,Dm Am,E Am`,
    home: "Am",
  }),
  song({
    id: "mountain-king", title: "In the Hall of the Mountain King", short: "Mountain King", by: "Grieg",
    bar: 8, pickup: 0, style: "stomp", slow: 0.19, fast: 0.095, hurry: 0.36,
    melody: `${kingLow(3)} ${kingLow(3)} ${KING_HIGH} ${KING_HIGH} ${kingLow(4)} ${kingLow(4)}`,
    harmony: [KING_LOW_HARMONY, KING_LOW_HARMONY, KING_HIGH_HARMONY, KING_HIGH_HARMONY, KING_LOW_HARMONY, KING_LOW_HARMONY].join(" "),
    home: "Bm",
  }),
  song({
    id: "fur-elise", title: "Für Elise", short: "Für Elise", by: "Beethoven",
    bar: 6, pickup: 2, style: "broken", slow: 0.17, fast: 0.1, hurry: 0,
    melody: `E5 D#5 | ${ELISE} A4:4 E5 D#5 | ${ELISE} A4:3 B4 C5 D5 |
      E5:3 G4 F5 E5 | D5:3 F4 E5 D5 | C5:3 E4 D5 C5 | B4:3 E4 E5:2 | - E5 E6:3 D#5 | E5:3 D#5 E5 D#5 |
      ${ELISE} A4:4`,
    harmony: `${ELISE_HARMONY} ${ELISE_HARMONY} C G Am E E E ${ELISE_HARMONY}`,
    home: "Am",
  }),
  song({
    id: "ode-to-joy", title: "Ode to Joy", short: "Ode to Joy", by: "Beethoven",
    bar: 8, pickup: 0, style: "hymn", slow: 0.16, fast: 0.095, hurry: 0,
    melody: `${JOY} F#5:3 E5 E5:4 | ${JOY_END} ${JOY_TURN} ${JOY_END} ${JOY_TURN} ${JOY_END}`,
    harmony: "D A D A D A D A,D A A A E,A D A D A,D A A A E,A D A D A,D",
    home: "D",
  }),
  song({
    id: "entertainer", title: "The Entertainer", short: "The Entertainer", by: "Joplin",
    bar: 8, pickup: 2, style: "rag", slow: 0.15, fast: 0.095, hurry: 0,
    melody: `D4 D#4 | ${RAG} C6:6 D4 D#4 | E4 C5:2 E4 C5:2 E4 C5:7 A5 G5 | F#5 A5 C6 E6:2 D6 C6 A5 | D6:6 D4 D#4 |
      ${RAG} C6:6 C6 D6 | E6 C6 D6 E6:2 C6 D6 C6 | E6 C6 D6 E6:2 C6 D6 C6 | E6 C6 D6 E6:2 B5 D6:2 | C6:6`,
    harmony: "C F C,G7 C C Am D7 G C F C,G7 C C,C7 F,Fm C,G7 C",
    home: "C",
  }),
  song({
    id: "greensleeves", title: "Greensleeves", short: "Greensleeves", by: "England, about 1580",
    bar: 12, pickup: 2, style: "lute", slow: 0.12, fast: 0.085, hurry: 0,
    melody: `A4:2 | ${SLEEVES_1} ${SLEEVES_3} B4:4 G#4:2 E4:4 A4:2 | ${SLEEVES_1} ${SLEEVES_7} A4:12 |
      ${SLEEVES_9} ${SLEEVES_3} B4:4 G#4:2 E4:6 | ${SLEEVES_9} ${SLEEVES_7} A4:10`,
    harmony: "Am G Am E Am G Am,E Am C G Am E C G Am,E Am",
    home: "Am",
  }),
];

export const songById = (id: string) => SONGS.find((s) => s.id === id);

/** Which languages pick which song. Every other language, or none, gets Greensleeves. */
export const PICKS: Partial<Record<SongId, string[]>> = {
  "turkish-march": ["TypeScript", "JavaScript", "HTML", "CSS", "SCSS", "PHP", "Vue", "Svelte", "Astro", "CoffeeScript", "MDX", "EJS", "Less"],
  "mountain-king": ["Rust", "C", "C++", "Go", "Zig", "Assembly", "D", "Nim", "Fortran", "Pascal", "Ada", "VHDL", "Verilog", "SystemVerilog", "CUDA"],
  "fur-elise": ["Python", "Jupyter Notebook", "R", "Julia", "MATLAB", "TeX", "Mathematica", "SAS", "Stata"],
  "ode-to-joy": ["Java", "C#", "Kotlin", "Swift", "Dart", "Objective-C", "Scala", "Groovy", "F#", "Visual Basic .NET", "Apex"],
  entertainer: ["Ruby", "Shell", "PowerShell", "Lua", "Perl", "Haskell", "Elixir", "Clojure", "Erlang", "OCaml", "Emacs Lisp", "Vim Script", "Common Lisp", "Nix", "Makefile", "Dockerfile", "Batchfile"],
};

/** The song for somebody whose languages these are, biggest first. */
export function pick(languages: string[]): Song {
  const id = Object.entries(PICKS).find(([, list]) => list.includes(languages[0]))?.[0] ?? "greensleeves";
  return songById(id)!;
}

/** The chord that sounds at a step of the song. */
export function chordAt(s: Song, step: number): Chord {
  const from = (step - s.pickup + s.steps) % s.steps;
  const bar = s.chords[Math.min(s.chords.length - 1, Math.floor(from / s.bar))];
  return bar[Math.floor(((from % s.bar) / s.bar) * bar.length)];
}
