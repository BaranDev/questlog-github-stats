// The blog: one post per thing people look for (a stats card, a streak card, a languages card, banners, how to make a
// profile README). Each is a list of blocks that components/Post.tsx draws in order. `show` names the pictures or table a
// block ends with. Tags in the texts: <code>, <strong> and the links listed in components/tags.tsx. The server lists the
// same addresses in PAGES (src/server/mod.rs).

export type Block = {
  id: string;
  title: string;
  p?: string[];
  steps?: string[];
  list?: string[];
  code?: string;
  after?: string;
  show?: "rows" | "dayNight" | "fires" | "scenes" | "banners" | "cards";
};

export type Post = {
  slug: string;
  /** The day it came out, and the day its content last changed. Search engines only trust a date that is true. */
  published: string;
  updated: string;
  /** Its short name, for links. */
  link: string;
  widget?: "stats" | "languages" | "streak";
  meta: { title: string; description: string; ogTitle: string };
  title: string;
  /** The first paragraph: what the thing is, complete on its own, so it can be quoted alone. */
  answer: string;
  blocks: Block[];
  faq: { q: string; a: string }[];
};

const picture = (day: string, night: string, alt: string) => {
  const lines = [
    "<picture>",
    `  <source media="(prefers-color-scheme: dark)" srcset="https://questlog.cc${night}">`,
    `  <img alt="${alt}" src="https://questlog.cc${day}">`,
    "</picture>",
  ];
  // a card opens the site when clicked, a banner does not
  return (day.startsWith("/decorations/") ? lines : ['<a href="https://questlog.cc">', ...lines.map((l) => `  ${l}`), "</a>"]).join("\n");
};

const steps = (what: string) => [
  "Open your profile README: the <code>README.md</code> in the repository named after your login. No profile README yet? <readme>Here is how to make one</readme>.",
  "Paste the line below and change <code>you</code> to your GitHub login.",
  `Commit. The first view shows a short wait message while questlog reads your numbers. Refresh a few seconds later and your ${what} is there.`,
];
const byBuilder =
  "Rather not write it by hand? The <builder>profile builder</builder> edits your README visually and writes the lines for you.";
const darkText =
  "Every scene is painted by day and by night. With GitHub's <code><picture></code> tag, readers in dark mode get the night painting and everyone else gets the day.";

const list: Post[] = [
  {
    slug: "github-stats-card",
    published: "2026-12-23",
    updated: "2026-12-28",
    link: "GitHub stats card",
    widget: "stats",
    meta: {
      title: "How to add a GitHub stats card to your README | questlog",
      description:
        "Show your GitHub stats on your profile README with one line of Markdown: level, commits, PRs, stars and reviews in 16 pixel art scenes. Free, no token.",
      ogTitle: "How to add a GitHub stats card to your README",
    },
    title: "How to add a GitHub stats card to your README",
    answer:
      "The questlog stats card is a free image that shows your public GitHub numbers in a pixel art scene: your level, commits, pull requests, repositories, stars, issues, reviews, followers and total contributions. You add it to a README with one line of Markdown. There is no token to create and no GitHub Action to run, because questlog reads the public numbers and draws the card on its own server. The numbers are refreshed every 12 hours.",
    blocks: [
      {
        id: "add",
        title: "Add it to your README",
        steps: steps("card"),
        code: "[![My GitHub stats](https://questlog.cc/you/stats/forest)](https://questlog.cc)",
        after: byBuilder,
      },
      {
        id: "shows",
        title: "What the card shows",
        p: ["Every number comes from your public GitHub profile. The big number is your level: one contribution is one XP, and the bar shows how far the next level is."],
        show: "rows",
      },
      {
        id: "dark-mode",
        title: "A night version for dark mode",
        p: [darkText],
        code: picture("/you/stats/forest", "/you/stats/forest/night", "My GitHub stats"),
        show: "dayNight",
      },
      {
        id: "change",
        title: "Change what it says",
        p: ["Options go after a <code>?</code> in the address, joined with <code>&</code>. Write a space as <code>%20</code>."],
        list: [
          "<code>title=My%20Journey</code> replaces the title, and <code>subtitle=</code> adds a line under it.",
          "<code>hide=prs,stars</code> leaves rows out.",
          "<code>labels=commits:Saves</code> renames a row.",
          "<code>note=Open%20to%20work</code> adds a line of your own.",
          "<code>movement=on</code> makes the creatures in the scene walk around.",
          "<code>pixels=chunky</code> draws the scene in bigger pixels.",
          "<code>mark=off</code> takes the small questlog.cc off the card.",
        ],
        code: "[![My GitHub stats](https://questlog.cc/you/stats/castle?title=My%20Journey&hide=prs,stars)](https://questlog.cc)",
        after: "Colors, sizes and the rest are in the <options>list of options</options>.",
      },
      {
        id: "scenes",
        title: "The stats card in all 16 scenes",
        p: ["Put a scene's name in the address to use it, as in <code>/you/stats/castle-aurora</code>. Click a card to see it bigger and copy its line."],
        show: "scenes",
      },
    ],
    faq: [
      {
        q: "Do I need a GitHub token or an Action?",
        a: "No. The card is only an image address. questlog reads your public numbers with access of its own, so you never share a token, and nothing runs in your repositories.",
      },
      {
        q: "How is the level worked out?",
        a: "From your lifetime contributions. Level 2 takes 50 of them, level 5 takes 500, level 10 takes 2,250 and level 20 takes 9,500. Each level costs 50 more than the one before.",
      },
      {
        q: "Does the card count private contributions?",
        a: "Only if you turned on “Include private contributions on my profile” in your GitHub profile settings. Otherwise it shows public data only.",
      },
      {
        q: "Can I use the stats card in a repository README or on my website?",
        a: "Yes. It is a plain WebP image, so it works anywhere that shows images from the web.",
      },
    ],
  },
  {
    slug: "github-streak-card",
    published: "2026-12-23",
    updated: "2026-12-28",
    link: "GitHub streak card",
    widget: "streak",
    meta: {
      title: "How to add a GitHub streak card to your README | questlog",
      description:
        "Show your GitHub contribution streak on your README: current streak, best streak and total contributions beside a pixel art fire that grows. Free, no token.",
      ogTitle: "How to add a GitHub streak card to your README",
    },
    title: "How to add a GitHub streak card to your README",
    answer:
      "The questlog streak card is a free image for your README that shows your current GitHub contribution streak, your best streak ever and your total contributions, beside a pixel art fire that grows with the streak. The fire is smoking ashes at 0 days, a small flame from day 1, a steady flame from day 7 and a bonfire from day 30. You add it with one line of Markdown, with no token and no GitHub Action, and it is refreshed every 12 hours.",
    blocks: [
      {
        id: "add",
        title: "Add it to your README",
        steps: steps("streak card"),
        code: "[![My GitHub streak](https://questlog.cc/you/streak/forest)](https://questlog.cc)",
        after: byBuilder,
      },
      {
        id: "fire",
        title: "How the fire grows",
        p: ["The fire follows your current streak, so a longer run burns brighter. The small flames beside the number show how far the next fire is, and the line under it says it in days."],
        show: "fires",
      },
      {
        id: "counts",
        title: "What counts as a streak",
        list: [
          "<strong>Current</strong> is the number of days in a row with at least one contribution, up to today. If you have not contributed yet today, the streak still stands.",
          "<strong>Best</strong> is your longest run ever, over every year of your contribution calendar.",
          "<strong>Total</strong> is every contribution on that calendar.",
        ],
      },
      {
        id: "dark-mode",
        title: "A night version for dark mode",
        p: [darkText],
        code: picture("/you/streak/forest", "/you/streak/forest/night", "My GitHub streak"),
        show: "dayNight",
      },
      {
        id: "scenes",
        title: "The streak card in all 16 scenes",
        p: ["The fire changes with the scene: a campfire in the forest, a stone bowl by the castle, a hearth under a cauldron in the witch's cottage, an iron basket in the war room. These use <code>fire=themed</code>, which gives the flame the scene's own colors."],
        code: "[![My GitHub streak](https://questlog.cc/you/streak/castle-aurora?fire=themed)](https://questlog.cc)",
        show: "scenes",
      },
    ],
    faq: [
      {
        q: "Does a day without a contribution break my streak?",
        a: "Yes, once that day is over. Today never counts against you while it is still going.",
      },
      {
        q: "What counts as a contribution?",
        a: "Whatever GitHub puts on your contribution calendar, such as commits, pull requests, issues and reviews. questlog counts the same days you see there.",
      },
      {
        q: "Why is my streak shorter than I expect?",
        a: "Private work is only counted when your GitHub profile shows private contributions. The card can also be up to 12 hours behind, because that is how often it is refreshed.",
      },
      {
        q: "Can I turn the animation off?",
        a: "Yes. Add ?animate=false to the address and the fire is a still image.",
      },
    ],
  },
  {
    slug: "github-languages-card",
    published: "2026-12-23",
    updated: "2026-12-28",
    link: "GitHub top languages card",
    widget: "languages",
    meta: {
      title: "GitHub top languages card: add it to your README | questlog",
      description:
        "Show your most used languages on your GitHub profile: your top 3 or top 5 by code, each with its color and share, in 16 pixel art scenes. Free, no token.",
      ogTitle: "How to show your top languages on your GitHub README",
    },
    title: "How to show your top languages on your GitHub README",
    answer:
      "The questlog languages card is a free image for your README that lists your top three or top five programming languages in a pixel art scene. Languages are ranked by the amount of code in the public repositories you own, with forks left out. Each one has its GitHub color and its share of all your code, and one bar shows them all to scale. You add it with one line of Markdown, with no token and no GitHub Action, and it is refreshed every 12 hours.",
    blocks: [
      {
        id: "add",
        title: "Add it to your README",
        steps: steps("languages card"),
        code: "[![My top languages](https://questlog.cc/you/languages/forest)](https://questlog.cc)",
        after: byBuilder,
      },
      {
        id: "hide",
        title: "Hide a language, or show only three",
        p: ["<code>hide</code> takes a list of languages to leave out, and the next one takes the place. <code>langs=3</code> shows three rows instead of five."],
        code: "[![My top languages](https://questlog.cc/you/languages/forest?hide=html,css&langs=3)](https://questlog.cc)",
        after: "Write C# as <code>c%23</code> and C++ as <code>c%2B%2B</code>. You can rename a language too, with <code>labels=typescript:TS</code>.",
      },
      {
        id: "bar",
        title: "How to read the bar",
        p: ["The whole bar is all of your code. Every language fills its true share, in the color GitHub uses for it, and the empty end is everything that is not listed."],
      },
      {
        id: "dark-mode",
        title: "A night version for dark mode",
        p: [darkText],
        code: picture("/you/languages/forest", "/you/languages/forest/night", "My top languages"),
        show: "dayNight",
      },
      {
        id: "scenes",
        title: "The languages card in all 16 scenes",
        p: ["Put a scene's name in the address to use it, as in <code>/you/languages/royal-library</code>. Click a card to see it bigger and copy its line."],
        show: "scenes",
      },
    ],
    faq: [
      {
        q: "Why is HTML or Jupyter Notebook my top language?",
        a: "GitHub measures languages by the amount of code, and markup and notebooks take a lot of it. Add ?hide=html or ?hide=jupyter%20notebook to the address and the next language moves up.",
      },
      {
        q: "Do private repositories or forks count?",
        a: "No. Only the public repositories you own are read, and forks are left out.",
      },
      {
        q: "Why don't the percentages add up to 100?",
        a: "Each one is the language's share of all your code, not only of the languages on the card. The rest belongs to languages that are not shown.",
      },
      {
        q: "How often does it change?",
        a: "The numbers are read again every 12 hours, so a new repository shows up within half a day.",
      },
    ],
  },
  {
    slug: "readme-banners",
    published: "2026-12-23",
    updated: "2026-12-28",
    link: "README banners",
    meta: {
      title: "Pixel art banners for your GitHub README | questlog",
      description:
        "Pixel art banners for the sections of a GitHub README, with your own title, text and commands and a night version for dark mode. One line of Markdown, no login.",
      ogTitle: "Pixel art banners for your GitHub README",
    },
    title: "Pixel art banners for your GitHub README",
    answer:
      "questlog has seven free pixel art banners to head the sections of a README or to divide them, and each of its 16 scenes is a banner too. Each one takes a title of your own, such as About Me or Projects, and each is painted by day and by night so it can follow the reader's light or dark theme. You add a banner with one line of Markdown. Banners show no stats, so they need no GitHub login, and they work on any page that shows images.",
    blocks: [
      {
        id: "add",
        title: "Add a banner",
        p: ["Paste this line where the section starts, and change the title. Write a space as <code>%20</code>, or leave <code>title</code> out for the painting alone."],
        code: "### [![About Me](https://questlog.cc/decorations/reading-nook?title=About%20Me)](https://questlog.cc)",
        after: byBuilder,
      },
      {
        id: "banners",
        title: "The seven painted banners",
        p: ["Click one to see it bigger and copy its line."],
        show: "banners",
      },
      {
        id: "dark-mode",
        title: "Follow the reader's theme",
        p: ["Add <code>time=night</code> to the dark source and readers in dark mode get the night painting."],
        code: picture("/decorations/raven-moon?title=Projects", "/decorations/raven-moon?title=Projects&time=night", "Projects"),
      },
      {
        id: "change",
        title: "Change how it looks",
        list: [
          "<code>title_color=FFD700</code> and <code>outline_color=3B1F5C</code> set the colors of the title.",
          "<code>pixels=chunky</code> draws the painting in bigger pixels.",
          "<code>animate=false</code> makes it a still image.",
          "<code>scale=3</code> makes the image smaller; it goes from 1 to 5.",
        ],
      },
    ],
    faq: [
      { q: "How long can a title be?", a: "Up to 60 characters. A title too long for its place is trimmed; ?truncate=false draws it whole." },
      { q: "Can I use the banners outside GitHub?", a: "Yes. They are plain WebP images, so a website, a blog or any Markdown file can show them." },
      {
        q: "Are the banners free?",
        a: "Yes, for noncommercial use such as your own profile, with no credit line needed there. Commercial use needs written permission.",
      },
    ],
  },
  {
    slug: "github-profile-readme",
    published: "2026-12-23",
    updated: "2026-12-28",
    link: "How to make a profile README",
    meta: {
      title: "How to make a GitHub profile README | questlog",
      description:
        "Make and decorate a GitHub profile README in a few minutes: the special repository, a template to copy, and banners and cards with your stats and streak.",
      ogTitle: "How to make a GitHub profile README",
    },
    title: "How to make a GitHub profile README",
    answer:
      "A GitHub profile README is a Markdown file that GitHub shows at the top of your profile page. You get one by creating a public repository with exactly the same name as your GitHub login and putting a README.md in it. Whatever you write there is the first thing people see when they open your profile.",
    blocks: [
      {
        id: "create",
        title: "Create the repository",
        steps: [
          "<new>Make a new repository</new> on GitHub and name it exactly like your login. If your login is <code>octocat</code>, the repository is <code>octocat/octocat</code>.",
          "Make it public, and choose to add a README.",
          "Open <code>README.md</code>, write a line and commit it. Your profile page now shows it.",
        ],
      },
      {
        id: "write",
        title: "What to write",
        p: ["Keep it short. A visitor wants to know who you are and what to look at next."],
        list: [
          "Who you are and what you build, in one or two lines.",
          "What you are working on or learning now.",
          "Two or three projects you are proud of, with links.",
          "The languages and tools you use.",
          "How to reach you.",
        ],
      },
      {
        id: "template",
        title: "A template to copy",
        p: ["Change <code>you</code> to your login and fill in the words in capitals. The banners and cards are free images from questlog and need no setup."],
        code: `### [![About Me](https://questlog.cc/decorations/reading-nook?title=About%20Me)](https://questlog.cc)

Hi, I'm NAME. I build THINGS, mostly in LANGUAGE.

- Working on PROJECT
- Learning SOMETHING
- Reach me at ADDRESS

[![My GitHub stats](https://questlog.cc/you/stats/forest)](https://questlog.cc)

[![My top languages](https://questlog.cc/you/languages/forest)](https://questlog.cc)

### [![Projects](https://questlog.cc/decorations/raven-moon?title=Projects)](https://questlog.cc)

- [PROJECT](LINK): one line about it

[![My GitHub streak](https://questlog.cc/you/streak/forest)](https://questlog.cc)`,
        after: "The <builder>profile builder</builder> starts from the README you already have, or from a ready template, and shows the result the way GitHub will.",
      },
      {
        id: "cards",
        title: "Add your stats, languages and streak",
        p: ["Each card is one line, and all three come in the same 16 scenes: the <stats>stats card</stats>, the <languages>top languages card</languages> and the <streak>streak card</streak>. Two more have a painting of their own: <code>/you/forest</code> draws your last twelve months as trees, and <code>/you/quests</code> hangs the repositories you pushed to last on a notice board. <code>/you/visitors</code> counts the looks at your README, in any of the 16 scenes. <banners>Banners</banners> head the sections."],
        show: "cards",
      },
      {
        id: "dark-mode",
        title: "Make it look right in dark mode",
        p: ["GitHub shows your README on a light or a dark page, whichever the reader uses. The <code><picture></code> tag lets an image follow along: give it one source for dark mode and one for everyone else."],
        code: picture("/you/stats/forest", "/you/stats/forest/night", "My GitHub stats"),
      },
    ],
    faq: [
      {
        q: "How do I decorate my GitHub profile?",
        a: "Put pictures between the sections of your profile README: a banner above each section, and cards with your stats, languages and streak below your text. Use one scene for all of them, so the page looks like one place. The template above has everything in its place, you only change the login and the words.",
      },
      {
        q: "Why is my profile README not showing?",
        a: "Check four things: the repository has exactly the same name as your login, it is public, the file is called README.md and sits at the top of the repository, and it is not empty.",
      },
      {
        q: "Can I use HTML in it?",
        a: "Yes, a safe part of it. Tags such as img, picture, table and details work. GitHub removes scripts and styles.",
      },
      {
        q: "Why do I see an old version of an image?",
        a: "GitHub serves README images through its own proxy, which can keep a copy for a while. questlog cards also refresh their numbers only every 12 hours.",
      },
      {
        q: "Can an organization have one?",
        a: "Yes. An organization uses a public repository named .github with the file at profile/README.md.",
      },
    ],
  },
  {
    slug: "github-readme-stats-not-working",
    published: "2026-12-27",
    updated: "2026-12-28",
    link: "GitHub readme stats not showing",
    meta: {
      title: "GitHub readme stats not showing? How to fix it | questlog",
      description:
        "Is your github-readme-stats card a broken picture or a 503 error? Your README is fine, the server behind the card is off. Swap the card in a few clicks.",
      ogTitle: "GitHub readme stats not showing? How to fix it",
    },
    title: "GitHub readme stats not showing? How to fix it",
    answer:
      "If the stats card in your GitHub profile shows as a broken picture, your README is most likely fine and the server behind the card is not. Cards from github-readme-stats.vercel.app stopped loading because that server is switched off. Swap the card for a questlog card and your profile shows your numbers again. It takes a few clicks, with no token and no setup.",
    blocks: [
      {
        id: "check",
        title: "Check what is broken",
        steps: [
          "Open your profile, right-click the broken picture and open it in a new tab. Or copy its address from your README.",
          "<strong>DEPLOYMENT_PAUSED</strong> or <strong>DEPLOYMENT_DISABLED</strong> means the server is switched off, so swap the card.",
          "A card that says <strong>Something went wrong</strong> means the server runs but could not read your numbers. Wait a while and look again.",
        ],
      },
      {
        id: "swap",
        title: "Swap the cards for questlog cards",
        steps: [
          "Open the <builder>profile builder</builder> and enter your GitHub login. It loads your README.",
          "When it finds stats cards that do not load, it says so. Press <strong>Swap</strong> and each one becomes a questlog card in the same place. The rest of your text stays as it is.",
          "Click a card in the preview to change its scene, title or colors.",
          "Press <strong>Copy README</strong> and paste the text into your README on GitHub.",
        ],
        show: "cards",
      },
      {
        id: "by-hand",
        title: "Or change the address by hand",
        p: ["Replace the old address in your README with the new one and put your login in place of <code>you</code>."],
        code: `github-readme-stats.vercel.app/api?username=you
  -> https://questlog.cc/you/stats

github-readme-stats.vercel.app/api/top-langs/?username=you
  -> https://questlog.cc/you/languages`,
        after: "The look changes: questlog cards are pixel art scenes. The <stats>stats card</stats> and the <languages>languages card</languages> have a page each with everything you can change.",
      },
    ],
    faq: [
      {
        q: "Why does my github-readme-stats card show error 503?",
        a: "The server it comes from, github-readme-stats.vercel.app, is switched off, so every card from that address is a broken picture. Load your README into the profile builder and press Swap, and your stats and top languages show again as questlog cards.",
      },
      {
        q: "Will my numbers be the same?",
        a: "Close, but not always equal. Each service counts in its own way. questlog reads public numbers: lifetime contributions, commits, pull requests, issues, reviews, stars and followers.",
      },
      {
        q: "What about pinned repository cards and trophies?",
        a: "questlog has no match for them, so the swap leaves them alone. The quests card shows the three repositories you pushed to last.",
      },
      {
        q: "What keeps questlog running?",
        a: "A server of its own. The status page shows how it is doing right now, and the code is open source, so you can also run your own copy.",
      },
    ],
  },
];

/** Newest first, as the blog shows them. */
const newest = [...list].sort((a, b) => b.published.localeCompare(a.published));

const day = (iso: string) => new Date(`${iso}T00:00:00Z`).toLocaleDateString("en-US", { dateStyle: "long", timeZone: "UTC" });

export const blog = {
  label: "Blog",
  title: "The questlog blog",
  lede: "How to make a good looking GitHub profile: a README from scratch, cards for your stats, languages and streak, banners, and what to do when a card stops loading.",
  meta: {
    title: "Blog: GitHub profile README tips and how-tos | questlog",
    description:
      "How to make a GitHub profile README, add cards for your stats, top languages and streak, decorate it with banners, and fix stats cards that do not show.",
    ogTitle: "The questlog blog",
    ogImageAlt: "The questlog blog, in an observatory",
  },
  author: "Cevdet Baran Oral",
  by: (author: string) => `By ${author}`,
  day,
  updated: (iso: string) => `updated ${day(iso)}`,
  minutes: (n: number) => `${n} minute read`,
  more: "Read next",
  all: "All posts",
  faqTitle: "Questions",
  make: "Build it in the profile builder",
  ogImageAlt: (title: string) => `questlog: ${title}`,
  sceneAlt: (what: string, scene: string) => `${what} in the ${scene} scene`,
  list,
  newest,
};
