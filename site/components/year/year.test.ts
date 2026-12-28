// node --test components/year/
import assert from "node:assert/strict";
import { test } from "node:test";
import { PICKS, SONGS, chordAt, midi, pick } from "./songs.ts";
import { FPS, dayAt, fireAt, plan, type Year } from "./plan.ts";

const year = (days: number[], languages = ["Rust"]): Year => ({ name: "octocat", from: "2025-12-28", days, languages });
/** 365 days by a rule. */
const by = (f: (i: number) => number) => Array.from({ length: 365 }, (_, i) => f(i));

test("songs are whole bars and loop without a gap", () => {
  assert.equal(midi("A4"), 69);
  for (const s of SONGS) {
    assert.equal(s.steps, s.chords.length * s.bar, s.id);
    for (const [i, n] of s.notes.entries()) assert.ok(n.midi >= 57 - 10 && n.midi <= 88 && n.at >= (s.notes[i - 1]?.at ?? -1), `${s.id} note ${i}`);
    for (let k = 0; k < s.steps; k++) assert.ok(chordAt(s, k), `${s.id} step ${k}`);
  }
  const turkish = SONGS[0];
  assert.deepEqual(turkish.notes.slice(0, 5).map((n) => n.midi), ["B4", "A4", "G#4", "A4", "C5"].map(midi));
});

test("the biggest language picks the song", () => {
  assert.equal(pick(["TypeScript", "Rust"]).id, "turkish-march");
  assert.equal(pick(["Rust"]).id, "mountain-king");
  assert.equal(pick(["GDScript"]).id, "greensleeves");
  assert.equal(pick([]).id, "greensleeves");
  const all = Object.values(PICKS).flat();
  assert.equal(new Set(all).size, all.length, "a language picks one song");
});

test("every active day plays one step, in order, whoever it is", () => {
  const people: Record<string, number[]> = {
    everyDay: by(() => 3), weekdays: by((i) => (i % 7 < 5 ? 2 : 0)), weekly: by((i) => (i % 7 ? 0 : 5)), oneDay: by((i) => (i === 200 ? 1 : 0)),
    lateStart: by((i) => (i > 300 ? 1 : 0)), stopped: by((i) => (i < 60 ? 1 : 0)), random: by((i) => ((i * 7919) % 13 < 5 ? i % 9 : 0)),
  };
  for (const [who, days] of Object.entries(people))
    for (const song of SONGS) {
      const p = plan(year(days), song);
      const steps = p.step.filter((s) => s >= 0);
      assert.deepEqual(steps, steps.map((_, i) => i), who);
      assert.equal(p.played, days.filter((n) => n > 0).length, who);
      for (let i = 1; i < 365; i++) assert.ok(p.at[i] >= p.at[i - 1], `${who} ${song.id}: day ${i} passes after the one before`);
      assert.ok(p.end > p.at[364] && p.end < 60, `${who} ${song.id}: ${p.end} s`);
      assert.ok(Number.isInteger(Math.round(p.end * FPS)), who);
      p.stops.forEach((s, i) => assert.ok(!i || s.at - p.stops[i - 1].at > 0.9, `${who}: a place stays long enough to be seen`));
    }
});

test("weekends do not stop the music, a long break does", () => {
  const p = plan(year(by((i) => (i % 7 < 5 && (i < 100 || i > 130) ? 2 : 0))), SONGS[0]);
  assert.equal(p.breaks.length, 1);
  const [b] = p.breaks;
  assert.equal(fireAt(p, b.at - 0.01), 3, "a bonfire before it");
  assert.equal(fireAt(p, b.until - 0.01), 0, "ashes in it");
  assert.equal(fireAt(p, b.until + 0.05), 1, "and a small flame after it");
  assert.equal(p.run[dayAt(p, b.until + 0.05)], 1);
  const steps = (b.until - b.at) / p.lasts[0];
  assert.ok(Math.abs(steps - Math.round(steps)) < 1e-6, "the beat goes on where it stopped");
});

test("a year with nothing in it still has a plan", () => {
  const p = plan(year(by(() => 0)), SONGS[0]);
  assert.equal(p.played, 0);
  assert.ok(Number.isFinite(p.end));
});
