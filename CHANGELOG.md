# Changelog

## 2.11.6

- On phones with a short screen the profile builder opens at the top of the page. It used to open a little scrolled down, with the top of the logo cut off.
- questlog is built with Rust 1.100.

## 2.11.5

**Cards**

- **The percent sign looks like one.** On the languages card it read as a Z. A language with less than half a percent now says <1% instead of 0%, and the one beside it no longer says 100%.
- Jupyter Notebook is written as Jupyter where the whole name has no room, and the stats card no longer cuts Commits or Followers in the witch cottage or beside very big numbers.
- A count of one is written as one: 1 Star, 1 Follower.
- `/you/stats/night` works like `/you/stats/forest/night`. A slash at the end, capitals in the card's name and `&amp;` in place of `&` no longer give a broken or an error card.
- Accounts with more than 1,000 repositories get the stars of their 1,000 most starred ones, not of any 1,000.
- Older GitHub logins with two hyphens in a row, or one at the end, have cards too.

**Profile builder**

- **Banners stay when your numbers arrive.** For a login questlog had not seen before, every banner in the preview turned into an error card after a few seconds. The README you copied was fine.
- A new card never lands inside another card, a table or a block of code.
- When GitHub does not hand over your README, the builder says so and tries again, instead of starting a new one.
- The tour's "Add one for me" keeps what you typed, and its button works on the smallest phones. The builder's title is back on phones.
- A README with Windows line ends, or with `<!--` in code, works like any other.
- An organization is told that cards show a person's numbers, not that it does not exist.

**Service**

- 1,500 new people an hour instead of 600, and half of that is always left for people on the site.
- When GitHub asks for a short break, questlog takes a short break, not one until the end of the hour.

## 2.11.4

- **Letters you can read.** M, W, m and w had gaps so narrow that bold text closed them. They are wider now, on every card, every banner and in the film of your year. G, Q, #, @, & and a few other signs are redrawn too, and wide letters of other alphabets, such as Ш and Ж, stay open in bold. Cards already in a README show the new letters by themselves.
- The stats card no longer cuts words such as Commits and Followers beside big numbers: the columns share their room, and a crowded card writes 1.2k instead of 1,234.
- The log on the admin page marks the owner's own requests, with the time they signed in, and says when a new login appears.

## 2.11.3

- **A click on a banner opens questlog.cc**, like a click on a card. Without a link GitHub opens the bare picture. The profile builder, the templates and every line to copy have the link now, and the builder adds it to the banners already in your README when you copy. A banner that leads somewhere of its own keeps its link.
- On [All cards](https://questlog.cc/cards) and in the wiki, the copy buttons give the line with the link first. The address alone is still there, as the last button.

## 2.11.2

- The search texts of the front page, the profile builder and the wiki now name the banners and project READMEs too.
- [llms.txt](https://questlog.cc/llms.txt) explains how to decorate the README of a project: the banners, your own words, commands, and a page to start from.

## 2.11.1

- **Banners are headings now.** The profile builder and the templates write a banner with a title as a heading (`###`), so search engines and screen readers read its words as the name of the section. The picture stays the same, with a little more space above it. Banners already in a README stay as they are; put `###` and a space in front of one to change it.
- Search engines no longer list the card pictures themselves, only the pages of the site.

## 2.11.0

- **Every scene is a banner now.** All 16, by day and by night, with nothing on them but your own words, for a project's README as much as for your profile. No login needed: `/decorations/castle?title=Install`.
- **Your words go where you want them.** The title and the text each have nine places, the title comes in three sizes and the text in two. In an address they are `place`, `text_place`, `title_size` and `text_size`.
- **Up to three commands** on the dark board, one a line.
- **A project template** in the profile builder, under Something else: name, install, features, roadmap, contributing and license, each with its banner.
- **A suggestion box.** "Suggest something" at the foot of every page sends your idea to me by email. No account needed, and your address only if you want an answer.
- A new site icon: the fire, with eyes.
- In the profile builder, the label "Click to change" no longer covers the titles of cards and banners.
- Clearer words in a few messages.

## 2.10.0

- **Your own words on every banner.** Under the title there is room for two lines of text, and for a command on a dark board, such as `npm install my-project`. In the profile builder both have their own field, and the text gets its own color. In an address they are `note`, `code` and `text_color`.
- Nobody can copy a command from a picture, so keep it in your README as text too.

## 2.9.0

- **A stats card in your README stopped loading?** Type your login on the [front page](https://questlog.cc). The profile builder opens with your README and swaps the cards that no longer load.
- **A link to your year shows your year.** Send `questlog.cc/year?u=` with your login, and the chat or site you send it to shows a picture with your name and your numbers.
- **Share** on [questlog.cc/year](https://questlog.cc/year) opens your phone's share menu with that link, or with the video once you saved it.
- A click on a card you add from now on opens questlog.cc with your cards on it, so visitors see whose card it was and how to get their own. Cards already in a README keep the link they have.
- Fixed: **Copy the lines** on the front page asks for your login first. With an empty field the lines were for a GitHub user called "you".

## 2.8.1

- On [questlog.cc/year](https://questlog.cc/year), **Save the video** and **Copy the link to this year** ask for your login first. With an empty field they gave you the example's.

## 2.8.0

- **Your GitHub year, played as a song: [questlog.cc/year](https://questlog.cc/year).** Type a login and watch the last twelve months. Every day with a contribution plays the next step of a famous tune, throws its square into the fire and moves the year on, through a different place each month. Keep going and bass, chords, drums and bells join in. Take a week off and the music stops until you are back.
- **Six songs, picked by your top language:** Turkish March, In the Hall of the Mountain King, Für Elise, Ode to Joy, The Entertainer and Greensleeves. You can play any of them.
- **Save it as a video** for a phone, a post or a wide screen. It is made in your browser, and nothing is uploaded.
- Smaller share pictures.

## 2.7.0

- **A blog.** The guides moved to [questlog.cc/blog](https://questlog.cc/blog) and became posts, with a date, an author, how long each takes to read, and what to read next. The old addresses lead to the new ones.
- The blog has a feed for feed readers: [questlog.cc/blog/feed.xml](https://questlog.cc/blog/feed.xml).
- The post [GitHub readme stats not showing](https://questlog.cc/blog/github-readme-stats-not-working) is shorter: check what is broken, then swap it for questlog cards.
- Updated the libraries questlog is built with.

## 2.6.4

- **The [privacy page](https://questlog.cc/privacy) is up to date.** It now says that pictures of other sites, in the README you load into the profile builder, come straight from those sites, and when finished cards are deleted.
- Removing a login at its owner's request now also deletes its finished cards at once. Until now they stayed on the server until the cache was full.
- Every page and document read again and corrected: how the fire looks in each scene, where the visitors card fits, what the largest builder template holds, and the list of software questlog is built with.

## 2.6.3

- **New pictures when a link to questlog is shared.** They are drawn from the scenes as they look today, and every page and guide has its own.

## 2.6.2

- [llms.txt](https://questlog.cc/llms.txt) has steps for assistants that are asked to decorate a GitHub profile: where the file goes, which scene fits, and a whole page to start from.
- The guide [How to make a GitHub profile README](https://questlog.cc/github-profile-readme) answers how to decorate one.

## 2.6.1

- Fixed: the guide [GitHub readme stats not showing](https://questlog.cc/github-readme-stats-not-working) said the activity graph service is switched off. It works again.
- The front page, the README and llms.txt say that the cards also work in any of your documents, not only on a GitHub profile.

## 2.6.0

- **A small questlog.cc on every card**, so whoever likes yours can find where to make one, also where the card has no link around it. It stands in a free corner of each scene, clear of your numbers and of everybody who lives there.
- **`mark=off` takes it away.** The profile builder has a switch for it, "Show questlog.cc on the card", for one card or for all of them. You never owe a credit on your own profile. Banners have no mark.
- **The wiki is up to date again:** what a click on a card does, how to replace a card of another service that no longer loads, which options work on which card, and examples with the short addresses.
- **Videos, streams and articles about questlog may show its cards and scenes**, also when they earn money. The [art license](ART-LICENSE.md) says so now.

## 2.5.0

- **Broken stats cards, swapped in one press.** When the README you load into the profile builder has cards of another service that do not load, such as those of github-readme-stats, whose free server is paused, the builder says so and offers to swap them. Stats, top languages, streak and activity graph cards become questlog cards in the same place, with their title and size. Cards that work and the rest of your text stay as they are, and Undo brings the old ones back.
- A new guide, [GitHub readme stats not showing](https://questlog.cc/github-readme-stats-not-working): how to check a broken card, and the ways to get one back.

## 2.4.1

- **A click on a card opens questlog.cc** instead of the bare picture. The profile builder, All cards, the front page and the guides hand out cards with the link. The builder also gives it to the cards your README already has when you copy, in place of a link they were in. Banners stay without one.
- Fixed: removing a card that sits in a link of its own takes the empty link with it, and switching a linked card to dark mode keeps the link.

## 2.4.0

- **The forest card is new.** Your twelve trees are the only trees in it now, so the year reads at a glance.
  - A tree is as tall as its month was busy, in fourteen heights instead of five.
  - **Lanterns:** one at a tree's foot for every five days in a row that month. `hide=lanterns` leaves them out, and `labels=lanterns:...` gives the words beside the first one a new text.
  - Taller trees have more company: an animal beside them, then a bird on top and a lit window. The best month has a door, a smoking chimney and an owl.
  - Behind them are snowy mountains, a lake, a castle, a windmill and a balloon under a big sky, with the Milky Way by night. Every month has something of its own on the ground, from a snowman in January to presents in December.
  - With `movement=on` the animals walk and hop, geese circle and the balloon drifts.

## 2.3.0

- **A new card, `/visitors`**: how often your README was looked at, and since when, in all sixteen scenes. It goes up by one each time the card is loaded, so it counts looks, not people. Bots and the previews on this site do not count, and nothing is kept about who looked: only the number and its first and last day. The [privacy page](https://questlog.cc/privacy) says so too.
- **Profile builder**
  - A color picker of its own, with ready colors, that works the same in every browser and on every screen, from a phone to a wide monitor. The system's picker on Windows did not always pass its color on.
  - Words and colors you type show in the preview when you press Update preview, Enter or Done, not at every key.
  - The tour always starts at its first tip and closes an open card first. It asks before it does when that card has changes the preview does not show yet, and every tip points at its button again.
  - The buttons under a card's options stay in view, and the row above the preview stays one row whatever you pick.
  - "Open the file" under Where do I paste this? opens your README on its branch, so GitHub's pencil works.
- **Accessibility:** the site can be used in Windows high contrast mode, long code lines scroll with the keyboard, headings are in order, and what has the focus is never under a sticky bar.

## 2.2.3

- For whoever runs an instance: the newsletter on the admin page is one line until you open it, and emails are written and sent in a window of their own.

## 2.2.2

- For whoever runs an instance: the admin page lists who reads the newsletter, with the address, the day they joined, the page they came from and the emails they were sent. The [privacy page](https://questlog.cc/privacy#newsletter) says so too. Each one can be deleted there.

## 2.2.1

- **Newsletter:** no more confirmation email. You are on the list as soon as you subscribe, and a welcome email says hello. Leaving still takes one click and deletes your address at once.

## 2.2.0

- **Two new cards**, each with a painting of its own by day and by night:
  - **`/forest`**: your last twelve months as twelve trees. Each stands in the weather of its month, from snow through blossom to red leaves, and is as big as its contributions. The best month has a door, lanterns and an owl, a gardener waters this month, and your streak, best streak and total are at the top.
  - **`/quests`**: the three repositories you pushed to last, as notices on a board at the edge of the woods, sealed in the color of their language. `hide=repository-name` leaves one out and the next one takes the place.
  - They look the same whatever scene your other cards are in, so their address is short: `/octocat/forest`, `/octocat/quests/night`. Titles, words, colors, notes, `movement=on` and the other options work as on every card.
- Both are in the profile builder, on All cards under "Forest and quests", in the wiki and on the front page.
- Fixed: in the profile builder, Add a card took its scene from a banner when the README ended with one, and showed no pictures.
- The [privacy page](https://questlog.cc/privacy) says that the names, languages and dates of the public repositories pushed to last are kept too.
- For whoever runs an instance: it can ask GitHub as a GitHub App (`GITHUB_APP_ID`, `GITHUB_APP_KEY`, see [SELF-HOSTING.md](SELF-HOSTING.md)). With a token of your own, your own cards can miss contributions the token may not see.

## 2.1.0

- **A newsletter.** Leave your email on the front page, under the builder, the cards, the wiki and the guides, or at [questlog.cc/newsletter](https://questlog.cc/newsletter), and hear about new versions, new scenes and a tip now and then, 1 to 3 times a month.
  - Your address counts only after you press the button in the first email, and is deleted after 7 days if you don't.
  - Leave with one click, any time. Your address is deleted at once.
  - No opens or clicks are tracked. The [privacy page](https://questlog.cc/privacy#newsletter) says what is kept.
- **The post office**, a new painting: an owl behind the counter, a raven with the next letter, and a snail who left with the express mail. It moves in the emails too.
- For whoever runs an instance: letters are written, tested and sent on the admin page, and the `MAIL_*` settings are in [SELF-HOSTING.md](SELF-HOSTING.md).

## 2.0.0

- **Every scene is new.** All 16 are redrawn from the ground up, by day and by night, with real light: the fire, the moon and the lamps shine on what is around them. Each one is a place where someone lives: a shepherd over the castle, an old man fishing under the aurora, a guild that never sleeps.
- **`movement=on`:** the creatures walk, hop and fly around in a loop of five seconds, and the storm has real lightning. Off by default: then they stay where they are and only small things move. The profile builder has a switch for it, "Creatures move around".
- **New cards.** The boards are gone and the words stand on the scene itself, so you see all of it.
  - An own pixel alphabet, about a third larger than the old text and with a dark line around every letter, so it reads on any scene. An icon for every number.
  - The stats card has your name on it, with your level, how much XP the next one needs, and eight numbers.
  - The languages card has one bar for all of your code, in GitHub's colors, drawn to scale.
  - The streak card has the days as the biggest number on any card, and more company around the fire the longer it burns.
- **New banners.** All seven are redrawn like the scenes, by day and by night, with a small story in each: an owl who teaches a class, a raven with a letter, half the forest crossing a fallen tree. Their titles are written in the same letters as the cards.
- **Clearer names.** The cards are called Stats, Languages and Streak instead of Character Sheet, Spellbook and Campfire, and the messages say what is going on: "Getting your numbers, ready in about 10 s".
- **Much faster.** Everybody with the same scene shares its picture and its movement, and only the first frame with your words is made for you, by an encoder written for enlarged pixels. A new card is ready about six times sooner (32 ms instead of 204 ms on the same machine), the server needs less than half the memory, and a card is still about 20 KB. With `movement=on` it is about 80 KB.
- **The site** shows the new scenes, alive, at the top of every page. All cards has a section for movement.
- **What changes for a card you already have:** nothing in its address. Every option still works. `title` on `/stats` is now your login unless you set one, `/streak` has a title only if you set one, and there is no class to replace with `subtitle` any more: it is a line of your own under the title.

## 1.3.0

- **A new look for the site:**
  - Every page is a place: it opens in one of the painted scenes with its fire burning, takes its colors from the painting, and has pieces of the scene standing at both sides.
  - Pick a scene on the front page and the whole page moves there, with the cards and the lines to copy. Type your login and the cards are yours.
  - A switch for day and night, kept from page to page. Until you use it, the site follows your system.
  - The front page is less than half as long.
  - Every example card is one ready-made file, the big preview's too, so looking around the site makes the server draw nothing.
  - With "reduce motion" on, the cards on the site stand still.
  - The message cards read the same in every scene, so All cards shows them once, under Messages.
  - Asking for a login that takes long says so after ten seconds, and asking for the same login again looks again.
- **Profile builder:** the pane with the settings no longer slides up and leaves a gap under it after a click on one of its switches.
- **Cards that read at a glance:**
  - The Character Sheet opens with your level as a big number, its XP bar and how many contributions the next level needs. The counts stand in two even columns.
  - A bar on the Spellbook is as long as the language's share of your code: 51% fills about half of it. Before, the top language always filled the whole bar. The empty part is dark, so no language color can be mistaken for it.
  - The Campfire opens with your streak as a big number, seven embers and how many days are left to the next fire, or to your best run.
  - `values=goal:...` replaces the new words over the XP bar and under the streak, and `hide=goal` takes them away. `hide=title` takes the title away on any card.
- **Guides** for the [stats card](https://questlog.cc/github-stats-card), the [streak card](https://questlog.cc/github-streak-card), the [top languages card](https://questlog.cc/github-languages-card), the [banners](https://questlog.cc/readme-banners) and [making a profile README](https://questlog.cc/github-profile-readme).
- **[llms.txt](https://questlog.cc/llms.txt)** and [llms-full.txt](https://questlog.cc/llms-full.txt): how to write a card's address, and the whole wiki as one Markdown file, for language models.
- **A page for wrong addresses** with links onward, and `/wiki/` leads to `/wiki`.
- Structured data, clearer page titles, and pages that no longer draw themselves twice when they open.
- **Subtitles** start after the title on every card.
- **Fresher cards:** caches keep a card only until its stats are 12 hours old, and a card waiting for its refresh for a minute. Before, the hours added up to more than a day.
- **Streaks** no longer drop to 0 on an evening in America, when it is already tomorrow in UTC.
- **Less drawing:** a refresh that changes nothing on a card, or an update of the server alone, keeps the drawings, and drawing one takes about a quarter less time.

## 1.2.0

- **All cards** at [questlog.cc/cards](https://questlog.cc/cards): every card in every scene, every fire size in classic and themed fire, and every decoration, by day and night in fine and chunky pixels. Clicking one opens a preview with copy and open actions.
- **Profile builder:**
  - The first step asks whether it's for a GitHub profile or something else (a website, a blog, any Markdown file). Something else needs no login and offers the decorations.
  - Templates: Simple, Some details and The most detailed. Back to my README restores the README you started from.
  - Start over, next to Undo.
  - "Profile builder" in the nav and footer.
- **Previews on the wiki:** every card and decoration image opens the same preview as the builder.
- **Fine-pixel fires and decorations:** fine cards draw the fire at full detail, and `reading-nook`, `workbench`, `raven-moon` and `enchanted-clearing` are repainted at full detail, by day and by night.
- **Share images** for every page, plus `robots.txt` and a sitemap.
- **Privacy page** at [questlog.cc/privacy](https://questlog.cc/privacy): what is kept, why, for how long, and how to have it removed. It is linked from the footer and the builder.
- **Removal on request:** a removed login's saved stats are deleted, it is never fetched again, and its cards say they're not shown.
- **People on the admin page:** who has used the instance, with their saved stats and card addresses, 5 per page with search. No IPs are kept, and entries are forgotten after 12 months.
- **No credit line needed** on your own profile when you use the cards from questlog.cc.
- Dependency updates: Next.js 16.4.5, tokio, rustls, skrifa, lucide-react, gsap and marked.

## 1.1.0

- **Cards are WebP:** lossless, animated where they move, about a third of the size of the PNGs before, pixel for pixel the same.
- **Decorations** at `/decorations/<name>`: painted banners for README sections, with an optional title (`reading-nook`, `workbench`, `raven-moon`, `enchanted-clearing`, `crystal-owl`, `forest-divider`, `forest-footer`).
- **Chunky pixels:** `pixels=chunky` draws any card's or decoration's painting in pixels twice as big. The profile builder has a Fine / Chunky switch for every card at once, and each card can still have its own (the switch then says Mixed).
- **Guided tour** in the profile builder: once the first card is in, a short, skippable tour points out what each part does.
- **Spellbook runes** keep a 1 px gap between rows, and their sparkles pass behind them.
- **Decorations by night:** every decoration has a night painting (`time=night`), and the profile builder can switch them with dark mode like the cards.
- **Status page** at [questlog.cc/status](https://questlog.cc/status): whether cards are served, whether stats arrive from GitHub, and whether new users get in right now, with times in UTC.
- **Readable logs** for whoever runs an instance: one plain line per request and per background event, and an admin page behind Cloudflare Access (see "Watching it" in the README).

## 1.0.0

The first release.

- **Three cards:** the Character Sheet (`/stats`), the Spellbook (`/languages`, top 3 or 5) and the Campfire (`/streak`), each in 16 painted scenes, by day and by night.
- **Fires** that grow with your streak, in the classic flame or the scene's own colors (`fire=themed`).
- **Short addresses:** `/octocat/stats/forest-misty/night`, beside the long form `/stats?user=octocat&scene=forest-misty&time=night`.
- **Your own words:** title, subtitle, row names, values, a two-line note, colors and hidden rows.
- **Profile builder** at [questlog.cc/builder](https://questlog.cc/builder): starts from your profile README, adds cards at the cursor, changes a card when you click it, and shows the result the way GitHub will.
- **Titles** drawn with pixels half the size of the painting's, so the big letters read cleanly.
- **Built for load:** finished cards kept in memory and on disk, a per-IP limit on new drawings, and a site that ships its own copies of every card it shows.
