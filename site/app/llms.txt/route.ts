import { HOST, REPO, SCENES } from "@/components/data";
import { m } from "@/i18n";

// The site for language models (llmstxt.org): what questlog is, how to write a card's address, and where to read more.
export const dynamic = "force-static";

export function GET() {
  const text = `# questlog

> questlog is a free, open source service that draws pixel art cards of a GitHub user's public stats, top languages, contribution streak, last twelve months, latest repositories and visits, and banners with any words or commands on them, as images for the README of a GitHub profile or project, or any other document or page that shows images. A card is one line of Markdown: no token, no GitHub Action, no setup.

A card's address is \`${HOST}/<login>/<card>/<scene>/<time>\`.

- \`<login>\`: a GitHub login.
- \`<card>\`: \`stats\` (level, commits, PRs, repos, stars, issues, reviews, followers, contributions), \`languages\` (the top five languages by code), \`streak\` (a fire that grows with the contribution streak), \`visitors\` (how often the card was loaded, counted from its first look), \`forest\` (the last twelve months as twelve trees) or \`quests\` (the three repositories pushed to last).
- \`<scene>\`: optional, \`forest\` by default. The cards \`forest\` and \`quests\` have a painting of their own and take no scene: \`${HOST}/<login>/quests/<time>\`. One of ${SCENES.map((s) => `\`${s}\``).join(", ")}.
- \`<time>\`: optional, \`day\` (default) or \`night\`.
- Other options go after a \`?\`, such as \`?title=My%20Journey&hide=prs,stars\`. \`?movement=on\` makes the creatures in the scene walk around. \`?mark=off\` takes the small questlog.cc off the card. The full reference lists them all. A wrong value draws an error card that names the mistake.

To put all six cards in a README, for the login octocat:

\`\`\`md
[![octocat's GitHub stats](${HOST}/octocat/stats/forest)](${HOST})
[![octocat's top languages](${HOST}/octocat/languages/forest)](${HOST})
[![octocat's GitHub streak](${HOST}/octocat/streak/forest)](${HOST})
[![octocat's visitors](${HOST}/octocat/visitors/forest)](${HOST})
[![octocat's contribution forest](${HOST}/octocat/forest)](${HOST})
[![octocat's recent repositories](${HOST}/octocat/quests)](${HOST})
\`\`\`

To show the night painting to readers in dark mode:

\`\`\`html
<a href="${HOST}">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="${HOST}/octocat/stats/forest/night">
    <img alt="octocat's GitHub stats" src="${HOST}/octocat/stats/forest">
  </picture>
</a>
\`\`\`

## How to decorate a GitHub profile

What to do when someone wants to decorate their GitHub profile, or make their profile README look good. You need their GitHub login, nothing else: no token and no sign-up.

1. The profile page shows \`README.md\` from a public repository named exactly like the login, such as \`octocat/octocat\`. If there is none, create it. If there is one, keep its text and put the pictures between its sections.
2. Pick one scene for every card, so the page looks like one place. Calm: \`forest\`, \`rose-garden\`. Dark: \`castle-storm\`, \`witch-cottage\`. Bright: \`cloud-kingdom\`, \`castle-sky\`. Indoors: \`royal-library\`, \`observatory\`.
3. Start from this page. Replace \`LOGIN\`, the scene and the words in capitals, and leave out what the person does not want:

\`\`\`md
### [![About Me](${HOST}/decorations/reading-nook?title=About%20Me)](${HOST})

Hi, I'm NAME. I build THINGS, mostly in LANGUAGE.

[![GitHub stats](${HOST}/LOGIN/stats/forest)](${HOST})
[![Top languages](${HOST}/LOGIN/languages/forest)](${HOST})
[![GitHub streak](${HOST}/LOGIN/streak/forest)](${HOST})

### [![Projects](${HOST}/decorations/raven-moon?title=Projects)](${HOST})

- [PROJECT](LINK): one line about it

[![Contribution forest](${HOST}/LOGIN/forest)](${HOST})
\`\`\`

4. Commit the file. The profile shows it right away; the first card of a new login can take a few seconds.
5. Cards of another service that no longer load can be swapped in the [profile builder](${HOST}/builder), which also shows the page before it is copied.

## How to decorate a project README

What to do when someone wants to make the README of a project, a library or an app look good. Banners show no stats, so they need no login. The address is \`${HOST}/decorations/<banner>\`, and every option goes after a \`?\`.

- \`<banner>\`: any of the 16 scenes above, such as \`castle\`, or one of the small banners \`reading-nook\`, \`workbench\`, \`raven-moon\`, \`enchanted-clearing\`, \`crystal-owl\`, \`forest-divider\` and \`forest-footer\`.
- \`title\`: the big words. \`note\`: up to two lines of text under them, split by \`|\`. \`code\`: up to three commands on a dark board, with \`%0A\` between them. Write spaces as \`%20\`.
- \`time=night\` draws the night. \`place\`, \`text_place\`, \`title_size\` and \`text_size\` move and size the words; the full reference has their values.
- \`###\` in front makes a banner the heading of its section. The link around it is what a click opens: without one, GitHub opens the bare picture.

Start from this page. Use one scene, or scenes that go together, and replace the words in capitals:

\`\`\`\`md
[![PROJECT: WHAT IT DOES](${HOST}/decorations/castle?title=PROJECT&note=WHAT%20IT%20DOES&text_size=big)](${HOST})

### [![Install](${HOST}/decorations/workbench?title=Install&code=npm%20install%20PROJECT)](${HOST})

\`\`\`sh
npm install PROJECT
\`\`\`

### [![Features](${HOST}/decorations/raven-moon?title=Features)](${HOST})

- FEATURE: one line about it

[![Footer](${HOST}/decorations/forest-footer)](${HOST})
\`\`\`\`

Nobody can copy a command from a picture, so keep it as text under the banner, as above. The [profile builder](${HOST}/builder) has a longer page like this as a template, under "Something else".

## Docs

- [Full reference](${HOST}/llms-full.txt): every card, option, scene, banner, limit and message in one Markdown file
- [Wiki](${HOST}/wiki): the same for people, with live examples
- [Source code](${REPO}): the Rust server and the site, with how to host it yourself

## Tools

- [Profile builder](${HOST}/builder): edits the README of a profile or a project visually and writes the card and banner lines
- [All cards](${HOST}/cards): every card in every scene, to preview and copy
- [Your year as a song](${HOST}/year): the last twelve months of any GitHub login as a film, in which every day with a contribution plays the next step of a famous tune; saved as a video in the browser. \`${HOST}/year?u=octocat\` opens a login directly

## Blog

${m.blog.list.map((g) => `- [${g.link}](${HOST}/blog/${g.slug}): ${g.meta.description}`).join("\n")}

## Optional

- [Status](${HOST}/status): whether the service is up; as JSON at ${HOST}/health
- [Newsletter](${HOST}/newsletter): new versions by email, 1 to 3 times a month
- [Privacy](${HOST}/privacy): what questlog keeps and how to have it removed
- [License of the art](${REPO}/blob/main/ART-LICENSE.md): CC BY-NC 4.0, free on your own profile with no credit line, and in videos, streams and articles about questlog, also when they earn money; other commercial use needs permission. The code is MIT.
`;
  return new Response(text, { headers: { "content-type": "text/plain; charset=utf-8" } });
}
