# /// script
# dependencies = ["pillow", "numpy"]
# ///
"""Draws what stands beside the words on every page: pieces of the scene's own paintings at the left and right edge of
the window, like the wings of a stage, in a few shades of the page's ground.

Each side is one tall strip of five different pieces: the left and right of the two boards, which the painting at the
top of the page doesn't show, and one of the painting itself. The strips have different lengths, so the two sides never
line up the same way twice. Every piece dissolves into the plain ground through a dither pattern.

The tone a piece has most of is left out, so its sky or wall is the ground itself and the things in it stand free:
lighter ones in parchment, darker ones in black, a few steps each. MOST keeps the words readable: light words (most
places) allow little parchment, dark words (-day: the four places that are bright by day) allow little black.
dissolve.webp is the same pattern for the lower edge of the painting at the top of a page.
After a painting changes: uv run site/scripts/grounds.py
"""
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
ART, OUT = ROOT / "art", ROOT / "site" / "public" / "ground"
BRIGHT = {"castle-sky", "fairy-garden", "witch-cottage", "cloud-kingdom"}
WIDTH, LEVELS = 96, 5
# the strongest parchment and the strongest black
MOST = {False: (0.2, 0.42), True: (0.7, 0.1)}
# the free ground above each piece, in pixels of the painting
GAPS = {"left": (26, 74, 112, 58, 96), "right": (120, 88, 60, 124, 82)}
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 + 1 / 32


def side(painting: Path, right: bool) -> np.ndarray:
    """One side of a painting, up to its board if it has one, with its outer edge at x = 0: -1 is its darkest, 0 the tone
    it has most of, 1 its lightest."""
    rgb = np.asarray(Image.open(painting).convert("RGB"), dtype=float)
    if right:
        rgb = rgb[:, ::-1]
    h, w, _ = rgb.shape
    width = WIDTH
    if "streak" not in painting.name:
        board = np.abs(rgb[24:-24] - np.median(rgb[40:-40, 120:200], axis=(0, 1))).max(axis=2) < 28
        # the observatory's boards have the color of its sky, so they can't be found this way
        width = min(WIDTH, int(np.argmax(board.mean(axis=0)[24:] > 0.6)) + 24)
        width = width if width > 36 else 52
    x, y = np.arange(width), np.arange(h)
    across = np.clip((width - x) / (width * 0.45), 0, 1)
    down = np.clip(np.minimum(y + 1, h - y) / 26, 0, 1)
    dither = np.tile(BAYER, (h // 4 + 1, width // 4 + 1))[:h, :width]
    lum = rgb[:, :width] @ (0.299, 0.587, 0.114)
    lo, most, hi = np.percentile(lum, (3, 45, 97))
    tone = np.where(lum > most, (lum - most) / max(hi - most, 1), (lum - most) / max(most - lo, 1))
    piece = np.zeros((h, WIDTH))
    piece[:, :width] = np.round(np.clip(tone, -1, 1) * LEVELS) / LEVELS * (down[:, None] * across[None] > dither)
    return piece


def strip(scene: str, where: str, light: bool) -> Image.Image:
    art = ART / scene
    night = "-night" if scene in BRIGHT and not light else ""
    order = [("stats", False), ("languages", True), ("streak", False), ("languages", False), ("stats", True)]
    if where == "right":
        order = [("languages", True), ("stats", True), ("streak", True), ("stats", False), ("languages", False)]
    rows = []
    for (kind, right), gap in zip(order, GAPS[where]):
        rows += [np.zeros((gap, WIDTH)), side(art / f"{kind}{night}.webp", right)]
    a = np.vstack(rows)
    a = a[:, ::-1] if where == "right" else a
    out = np.zeros((*a.shape, 4), dtype=np.uint8)
    out[a > 0, :3] = (255, 255, 255) if light else (247, 236, 208)
    up, dark = MOST[light]
    out[..., 3] = np.round(np.where(a > 0, a * up, -a * dark) * 255)
    return Image.fromarray(out)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for old in OUT.glob("*.webp"):
        old.unlink()
    for scene in sorted(p.parent.name for p in ART.glob("*/scene.json")):
        for where in GAPS:
            strip(scene, where, False).save(OUT / f"{scene}-{where}.webp", lossless=True, method=6)
            if scene in BRIGHT:
                strip(scene, where, True).save(OUT / f"{scene}-day-{where}.webp", lossless=True, method=6)
    rows = 12
    edge = (np.tile(BAYER, (rows // 4, 2)) < (np.arange(rows)[:, None] + 1) / rows).astype(np.uint8) * 255
    edge = np.kron(edge, np.ones((4, 4), dtype=np.uint8))
    Image.merge("RGBA", [Image.new("L", edge.shape[::-1], 0)] * 3 + [Image.fromarray(edge)]).save(OUT / "dissolve.webp", lossless=True)
    print(f"{len(list(OUT.glob('*.webp')))} files, {sum(p.stat().st_size for p in OUT.glob('*.webp')) / 1024:.0f} KB")


if __name__ == "__main__":
    main()
