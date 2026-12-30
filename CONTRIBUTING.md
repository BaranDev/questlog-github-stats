# Contributing

Thanks for wanting to help. Bug reports, ideas and pull requests are all welcome.

## Before you start

- **Small fixes** (a typo, a wrong number, a broken link): open a pull request directly.
- **Anything bigger** (a new option, a change to how a card looks, a new scene): open an issue first, so we can agree on it before you spend time on it.
- **Security problems:** see [SECURITY.md](SECURITY.md) and report them privately.

Pull requests target `main`. Run the tests below before opening one: CI runs only on release branches. Every pull request is reviewed by the maintainer before it is merged.

## Running it locally

You need Rust (stable), Node 22 and a GitHub token that can read public repositories.

```bash
cd site && npm ci && npm run build && cd ..   # the pages, written to static/
cargo test --release                          # the server's tests and the pixel goldens
GITHUB_TOKEN=... DATA_DIR=./tmp-data PORT=8080 HOST=127.0.0.1 cargo run --release
```

Then open http://127.0.0.1:8080. Every `/demo/...` card works without a token.

- `src/` is the card server (Rust, axum): `server/` answers requests (`admin.rs` checks the admin login), `widgets/` places the words of the cards, `card.rs` and `letters.rs` draw them (the alphabet is `alphabet.txt`, the icons `icons.txt`), `scene.rs` holds the pictures behind them, `encode.rs` and `vp8l.rs` write the WebP files, `decorations.rs` draws the banners, `text.rs` and `raster.rs` draw letters that alphabet does not have, `github.rs` and `queue.rs` fetch stats, `log.rs` writes the log lines. `newsletter.rs` keeps the newsletter's list and sends it, `letter.rs` turns a letter into an email.
- `site/` is the website (Next.js static export): the home page, the wiki, the profile builder and the status pages.
- `art/` has one folder per scene. A picture is all of its frames one under the other, 320x128 each, without words: 8 frames, or 48 in the `-move` files. `scene.json` says where the words may stand, and where the small questlog.cc goes on each card: on calm ground where nobody stands or walks. Nothing may change from frame to frame under them, because every card with the same picture shares its frames. `art/own/` has the paintings of the cards that look the same in every scene: the board of `/quests` and its three notices, and for `/forest` the ground of a year for each month it can end with, where creatures and falling leaves have alpha 128 because they pass in front of the trees, and a sheet with every tree in every size (`widgets/forest.rs` says where each one stands). `art/decorations/` has the banners the same way, `day.webp` and `night.webp`, with the height of a frame and the place of the title in `decoration.json`.
- `letters/` has the words of the newsletter's emails, and the layout they share. `art/decorations/post/` is the painting at their top.
- `tests/goldens/` holds the expected pixels of every card's first frame.

## Changing how cards look

Cards are compared pixel by pixel with `tests/goldens/`. When you change the drawing or the art on purpose:

1. Re-record the goldens: `UPDATE_GOLDENS=1 cargo test --release --test goldens`, then look at the changed images.
2. Draw the site's own card copies again: with a local server of your build running, `python site/scripts/snap_cards.py http://127.0.0.1:8080`, then `npm run build` in `site/` once more.
3. If a painting changed, draw the scenery beside the pages again: `uv run site/scripts/grounds.py`.
4. Put before and after screenshots in the pull request, by day and by night.

## Releasing

questlog.cc runs a release branch, never `main`. All work reaches `main` first, through squash-merged pull requests.

1. In a pull request into `main`, set the version in `Cargo.toml` and name its section in `CHANGELOG.md`.
2. Cut `release/<version>`, for example `release/1.3.0`, from `main` and push it.
3. Run CI on it: `gh workflow run CI --ref release/<version>`. Anything the release still needs goes in through a pull request into its branch, where CI runs by itself, and into `main` too.
4. Once CI passes, switch the server to the branch and rebuild it.

Release branches stay after the release. A fix after a release is a new version on a new release branch.

## Style

- Rust: `cargo fmt`, and comments that say why, not what.
- Site copy: plain, short sentences that someone new to GitHub profiles understands.
- Keep pull requests focused on one change.

## Art

The paintings are under CC BY-NC 4.0 (see [ART-LICENSE.md](ART-LICENSE.md)), separate from the MIT code. By contributing art you agree to license it the same way.
