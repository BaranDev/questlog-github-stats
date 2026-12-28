// The film as a video file, made in the visitor's own browser. Where the browser can encode video by itself this is
// faster than watching it; elsewhere the film is recorded while it plays.
import type { Film } from "./film";
import { SCALE } from "./film";
import { FPS } from "./plan";

export type Saved = { blob: Blob; ext: "mp4" | "webm" };
type Told = (share: number) => void;

function big(film: Film) {
  const c = document.createElement("canvas");
  c.width = film.canvas.width * SCALE;
  c.height = film.canvas.height * SCALE;
  const ctx = c.getContext("2d", { alpha: false })!;
  ctx.imageSmoothingEnabled = false;
  return { c, show: () => ctx.drawImage(film.canvas, 0, 0, c.width, c.height) };
}

export async function save(film: Film, music: AudioBuffer, told: Told, stop: AbortSignal): Promise<Saved> {
  return (await encoded(film, music, told, stop)) ?? recorded(film, music, told, stop);
}

/** An MP4 with H.264 and AAC, which every phone and site plays. Null where the browser cannot write one. */
async function encoded(film: Film, music: AudioBuffer, told: Told, stop: AbortSignal): Promise<Saved | null> {
  if (!("VideoEncoder" in window) || !("AudioEncoder" in window)) return null;
  const { AudioBufferSource, BufferTarget, CanvasSource, Mp4OutputFormat, Output, Quality, canEncodeAudio, canEncodeVideo } = await import("mediabunny");
  const { c, show } = big(film);
  const quality = new Quality({ bitrate: 8_000_000 });
  if (!(await canEncodeVideo("avc", { width: c.width, height: c.height, frameRate: FPS, quality }))) return null;
  const voice = new Quality({ bitrate: 192_000 });
  const audio = (await canEncodeAudio("aac", { numberOfChannels: 2, sampleRate: music.sampleRate, quality: voice })) ? "aac" : (await canEncodeAudio("opus", { numberOfChannels: 2, sampleRate: music.sampleRate, quality: voice })) ? "opus" : null;
  if (!audio) return null;
  const out = new Output({ format: new Mp4OutputFormat({ fastStart: "in-memory" }), target: new BufferTarget() });
  const picture = new CanvasSource(c, { codec: "avc", quality, keyFrameInterval: 2 });
  const sound = new AudioBufferSource({ codec: audio, quality: voice });
  out.addVideoTrack(picture, { frameRate: FPS });
  out.addAudioTrack(sound);
  out.setMetadataTags({ title: `${film.year.name}'s GitHub year, played as ${film.song.title}`, comment: "https://questlog.cc/year" });
  await out.start();
  try {
    const heard = sound.add(music);
    for (let n = 0; n < film.frames; n++) {
      stop.throwIfAborted();
      await film.exact(n);
      film.draw(n);
      show();
      await picture.add(n / FPS, 1 / FPS);
      if (n % 10 === 0) {
        told(n / film.frames);
        void film.load(n + 45, 2).catch(() => {});
      }
    }
    await heard;
    await out.finalize();
  } catch (e) {
    await out.cancel().catch(() => {});
    throw e;
  }
  return { blob: new Blob([out.target.buffer!], { type: "video/mp4" }), ext: "mp4" };
}

/** The film recorded in real time. */
async function recorded(film: Film, music: AudioBuffer, told: Told, stop: AbortSignal): Promise<Saved> {
  const type = ["video/mp4;codecs=avc1.42E028,mp4a.40.2", "video/mp4", "video/webm;codecs=vp9,opus", "video/webm"].find((t) => window.MediaRecorder?.isTypeSupported(t));
  if (!type) throw new Error("this browser cannot make videos");
  const { c, show } = big(film);
  const ctx = new AudioContext();
  const into = ctx.createMediaStreamDestination();
  const src = new AudioBufferSourceNode(ctx, { buffer: music });
  src.connect(into);
  await film.exact(0);
  film.draw(0);
  show();
  const stream = c.captureStream(FPS);
  into.stream.getAudioTracks().forEach((t) => stream.addTrack(t));
  const rec = new MediaRecorder(stream, { mimeType: type, videoBitsPerSecond: 8_000_000, audioBitsPerSecond: 192_000 });
  const parts: Blob[] = [];
  rec.ondataavailable = (e) => parts.push(e.data);
  const done = new Promise<void>((ok, no) => {
    rec.onstop = () => ok();
    rec.onerror = () => no(new Error("the recording failed"));
  });
  rec.start(1000);
  const from = ctx.currentTime + 0.05;
  src.start(from);
  try {
    for (let n = 0; n < film.frames - 1; ) {
      stop.throwIfAborted();
      await new Promise(requestAnimationFrame);
      n = Math.min(film.frames - 1, Math.max(0, Math.floor((ctx.currentTime - from) * FPS)));
      void film.load(n, 3).catch(() => {});
      film.draw(n);
      show();
      told(n / film.frames);
    }
  } finally {
    if (rec.state !== "inactive") rec.stop();
    await done.catch(() => {});
    await ctx.close();
  }
  return { blob: new Blob(parts, { type: type.split(";")[0] }), ext: type.startsWith("video/mp4") ? "mp4" : "webm" };
}
