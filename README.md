# questlog

Pixel art cards for your GitHub profile (or any of your documents): your stats, your top languages, your streak, your year and what you work on, each in a scene that is alive.

**[Build your profile](https://questlog.cc/builder)** · [All cards](https://questlog.cc/cards) · [Wiki](https://questlog.cc/wiki) · [Blog](https://questlog.cc/blog) · [Status](https://questlog.cc/status)

https://github.com/user-attachments/assets/fdb6a5a2-136f-4d81-b978-d4f526b89959

- **16 living scenes.** Most stats cards are one flat box in other colors. Here every card is a place, by day and by night, and your cards match. Add `?movement=on` and the creatures walk, hop and fly around.
- **A fire that lives on your streak.** Ashes at 0 days, a small flame from day 1, a steady one from day 7, a bonfire from day 30.
- **A year you can walk through.** Twelve trees for twelve months, each in its own weather and as tall as the month was busy, with a lantern for every five days in a row.
- **One line.** No token, no workflow, no server of your own to keep running.

## Use it

Put this in your README, with your login:

```md
[![My stats](https://questlog.cc/octocat/stats)](https://questlog.cc)
```

| Card | Shows |
|---|---|
| `/stats` | your level from lifetime contributions, commits, PRs, reviews, issues, stars, repos, followers and the total |
| `/languages` | your top five languages by code, in one bar drawn to scale |
| `/streak` | current and best streak, and how far the next fire is |
| `/visitors` | how often the card was loaded, and since when |
| `/forest` | your last twelve months as twelve trees, with streak, best and total |
| `/quests` | the three repositories you pushed to last, with language and day |

The address is `/<login>/<card>/<scene>/<time>`, and the last two are optional: `/octocat/streak/forest-misty/night`. The [profile builder](https://questlog.cc/builder) writes it all for you, starting from the README you have.

Stats, languages, streak or activity graph cards of another service in your README that no longer load? The builder finds them and swaps them for questlog cards in one press.

The first visit says "Getting your numbers" for a few seconds while your stats are fetched. After that they refresh every 12 hours.

## Scenes

<table>
  <tr>
    <td width="50%" valign="top"><a href="https://questlog.cc/cards?scene=forest"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/forest-night.webp"><img src="assets/readme/forest.webp" alt="Streak card in the forest"></picture></a><br><b>Forest</b><br><code>forest</code> <code>forest-autumn</code> <code>forest-misty</code> <code>forest-moonlit</code></td>
    <td width="50%" valign="top"><a href="https://questlog.cc/cards?scene=castle-sky"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/castle-night.webp"><img src="assets/readme/castle.webp" alt="Stats card at the castle in the sky"></picture></a><br><b>Castle</b><br><code>castle</code> <code>castle-aurora</code> <code>castle-sky</code> <code>castle-storm</code></td>
  </tr>
  <tr>
    <td valign="top"><a href="https://questlog.cc/cards?scene=fairy-garden"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/cozy-night.webp"><img src="assets/readme/cozy.webp" alt="Languages card in the fairy garden"></picture></a><br><b>Cozy</b><br><code>fairy-garden</code> <code>witch-cottage</code> <code>cloud-kingdom</code> <code>rose-garden</code></td>
    <td valign="top"><a href="https://questlog.cc/cards?scene=observatory"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/scholarly-night.webp"><img src="assets/readme/scholarly.webp" alt="Stats card in the observatory"></picture></a><br><b>Scholarly</b><br><code>royal-library</code> <code>war-room</code> <code>guild-hall</code> <code>observatory</code></td>
  </tr>
</table>

These four follow your light or dark theme. Your cards can too:

```html
<a href="https://questlog.cc">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://questlog.cc/octocat/stats/forest/night">
    <img alt="My stats" src="https://questlog.cc/octocat/stats/forest">
  </picture>
</a>
```

The forest and quests cards have a painting of their own that goes with any scene:

<table>
  <tr>
    <td width="50%" valign="top"><a href="https://questlog.cc/cards?scene=own"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/year-night.webp"><img src="assets/readme/year.webp" alt="Forest card: twelve trees for twelve months"></picture></a><br><b>Forest</b><br><code>/octocat/forest</code></td>
    <td width="50%" valign="top"><a href="https://questlog.cc/cards?scene=own"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/quests-night.webp"><img src="assets/readme/quests.webp" alt="Quests card: three repositories on a notice board"></picture></a><br><b>Quests</b><br><code>/octocat/quests</code></td>
  </tr>
</table>

## Your year as a song

Type your login at [questlog.cc/year](https://questlog.cc/year) and watch your last twelve months: every day you contributed plays the next bit of a famous tune, and the fire grows while you keep going. Your top language picks the song. Save it as a video.

## Make it yours

Options go after a `?`, like `/octocat/languages/castle?langs=3`. The [wiki](https://questlog.cc/wiki) shows each one in pictures. `?mark=off` takes the small questlog.cc off a card; you do not owe a credit on your own profile.

<details>
<summary><b>All options</b></summary>

| Option | Values | Default |
|---|---|---|
| `scene`, `time` | a scene above; `day`, `night` (the long form of the address: `/stats?user=octocat&scene=castle`) | `forest`, `day` |
| `movement` | `on`, `off`: the creatures in the scene walk, hop and fly around | `off` |
| `mark` | `on`, `off`: the small questlog.cc in a corner of the card | `on` |
| `title`, `subtitle` | any text | your login on `/stats`, the card's name on the others, none on `/streak`; no subtitle |
| `labels` | `key:Text,key:Text`, e.g. `commits:Saves` | the usual words |
| `values` | the same, e.g. `level:Archmage`; bars and the fire still follow your real numbers | your numbers |
| `note` | up to 2 lines split by `\|`, e.g. `Open to work\|DMs open` | none |
| `hide` | comma list, e.g. `prs,stars`, `html,css` or `title` | none |
| `title_color`, `text_color`, `outline_color` | hex such as `FFD700`; write `#` as `%23` | gold, cream, dark brown |
| `langs` | `3`, `5` | `5` |
| `fire` | `classic`, `themed` (the scene's own fire colors) | `classic` |
| `pixels` | `fine`, `chunky` (the scene in pixels twice as big) | `fine` |
| `truncate` | `false` draws a long subtitle whole | `true` |
| `animate` | `true`, `false` | `true` |
| `scale` | `1` to `5`, times 320x128 | `5` |

| Card | Keys for `labels`, `values` and `hide` |
|---|---|
| `/stats` | `level`, `commits`, `prs`, `repos`, `stars`, `issues`, `reviews`, `followers`, `contributions`; `goal` (the words over the XP bar) in `values` and `hide` |
| `/languages` | any language name, e.g. `typescript`, `c%23`, `c%2B%2B`; `percent` and `empty` in `labels` |
| `/streak` | `current`, `best`, `total`; `days` in `labels`; `goal` in `values` and `hide` |
| `/visitors` | `visits`, `since` in `labels` and `hide`; `visits` in `values` |
| `/forest` | `current`, `best`, `total`; `jan` to `dec` in `labels` and `values`; `lanterns` in `labels` and `hide`; `counts` and `months` in `hide` |
| `/quests` | language names, `today`, `yesterday`, `days`, `months`, `years`, `empty` in `labels`; `1`, `2`, `3` in `values`; repository names in `hide` |

Texts are up to 60 characters, `labels` and `values` up to 20 pairs. Text that does not fit is trimmed. An option that is not valid draws an error card that says so.

</details>

**Banners with your own words** for the sections of any README, no login needed: all 16 scenes, and `reading-nook`, `workbench`, `raven-moon`, `enchanted-clearing`, `crystal-owl`, `forest-divider` and `forest-footer`. [See them all](https://questlog.cc/cards?scene=decorations), or [start a project README](https://questlog.cc/builder).

```md
### [![About me](https://questlog.cc/decorations/reading-nook?title=About%20Me)](https://questlog.cc)
```

The `###` makes the banner a heading, so search engines and screen readers read its words as the name of the section. The link around it is what a click opens: without one, GitHub opens the bare picture.

`note` puts up to two lines under the title, split by `|`, and `code` shows up to three commands, with `%0A` between them: `/decorations/castle?title=Install&code=npm%20install%20my-project`.

`place` moves the title and `text_place` the rest: `top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`. `title_size` is `small`, `big` or `huge`, `text_size` is `small` or `big`.

They take `title`, `note`, `code`, `place`, `text_place`, `title_size`, `text_size`, `title_color`, `text_color`, `outline_color`, `truncate`, `animate`, `scale`, `time` and `pixels`.

## Good to know

- **Private work** counts if you turn on "Include private contributions" in your GitHub profile settings.
- **Privacy:** no cookies, no analytics, no ads. [What is kept, and how to have it removed](https://questlog.cc/privacy).
- **Newsletter:** hear about new versions by email, 1 to 3 times a month: [questlog.cc/newsletter](https://questlog.cc/newsletter).
- **Run your own:** one Docker container, see [SELF-HOSTING.md](SELF-HOSTING.md).
- **Help out:** bugs, ideas and pull requests are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md). Security problems: [SECURITY.md](SECURITY.md). What changed: [CHANGELOG.md](CHANGELOG.md).

## License

**Code:** [MIT](LICENSE). **Art:** © Cevdet Baran Oral, [CC BY-NC 4.0](ART-LICENSE.md): free on your own profile with no credit line, and in videos, streams and articles about questlog, also when they earn money; other commercial use needs permission from contact@cevdetbaran.com. **Fonts:** [their own licenses](fonts/README.md). **Music in the film:** "The Fall of Arcana" by Matthew Pablo, [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).
