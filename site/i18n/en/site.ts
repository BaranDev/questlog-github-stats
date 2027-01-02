// The site's frame (skip link, nav, footer), the page metadata, the home page and the names of scenes, cards and
// decorations that every page uses.

export const site = {
  skip: "Skip to content",
  nav: {
    home: "questlog home",
    label: "Main",
    makeCards: "Profile builder",
    allCards: "All cards",
    year: "Your year",
    wiki: "Wiki",
    github: "GitHub",
    time: "Switch between day and night",
  },
  footer: {
    label: "Footer",
    makeCards: "Profile builder",
    scenes: "Scenes",
    allCards: "All cards",
    year: "Your year as a song",
    wiki: "Wiki",
    newsletter: "Newsletter",
    health: "Health",
    privacy: "Privacy",
    github: "GitHub",
    fine: "<home>questlog</home> by Cevdet Baran Oral. Code under the <mit>MIT license</mit>, paintings under <cc>CC BY-NC 4.0</cc> (commercial use needs permission).",
  },
  notFound: {
    title: "No such page",
    lede: "Nothing lives at this address. Build a card in the profile builder, look through all of them, or read how they work.",
  },
  /** The picture a card that failed to load is swapped for. */
  failedCard: { title: "This card did not load.", hint: "Reload the page to try again." },
  noscript: {
    builder: "The builder needs JavaScript. The <wiki>wiki</wiki> shows how to write the card lines by hand.",
    status: "This page needs JavaScript. The same is at <health>/health</health>.",
  },
};

export const meta = {
  home: {
    title: "Pixel art GitHub stats cards for your README | questlog",
    description:
      "Free pixel art for your GitHub README, profile or project: cards with your stats, languages and streak, and banners with your own words. 16 scenes, no token.",
    siteName: "questlog",
    ogTitle: "questlog: pixel art GitHub profile cards",
    ogDescription: "Pixel art for your GitHub README, profile or project: cards with your stats, languages and streak, and banners with your own words, in 16 living scenes.",
    ogImageAlt: "questlog: pixel art cards for your GitHub profile (or any document), beside a fire in front of a castle",
  },
  builder: {
    title: "GitHub profile README builder with pixel art cards | questlog",
    description:
      "Build your GitHub README with pixel art: cards with your stats and streak, banners with your own words and commands, shown the way GitHub will show it.",
    ogTitle: "questlog profile builder",
    ogDescription: "Your GitHub README with pixel art cards and banners, in four steps.",
    ogImageAlt: "questlog profile builder, in a guild hall",
  },
  cards: {
    title: "All cards: GitHub stats in 16 pixel art scenes | questlog",
    description:
      "Every questlog card in one place: pick a scene and see all of its cards by day and by night, in fine and chunky pixels, with every fire.",
    ogTitle: "All questlog cards",
    ogDescription: "Every card in every scene, time and pixel style.",
    ogImageAlt: "All questlog cards, in the cloud kingdom",
  },
  status: {
    title: "questlog health: is the service up, and how busy is it",
    description:
      "Live health of questlog: whether cards are served, whether stats arrive from GitHub, and whether new users get in right now.",
    ogTitle: "questlog health",
    ogDescription: "Live health of the questlog card service.",
    ogImageAlt: "questlog health, in a war room",
  },
  notFound: { title: "No such page | questlog" },
  adminStatus: { title: "questlog health, every number" },
};

export const home = {
  hero: {
    title: "Pixel art cards for your GitHub profile",
    line: "Your stats, your top languages and your streak, drawn in one of 16 painted scenes. Add them to your README (or any of your documents) with one line: no token, no setup.",
    guest: (login: string) => `The card you clicked is ${login}'s. You can have your own: pick a scene, type your GitHub login and copy the lines into your README (or any of your documents). No token, no setup.`,
    make: "Build my profile",
    see: "See my cards",
    year: "Play my year as a song",
  },
  fix: {
    title: "Stats card not loading?",
    text: "The profile builder reads your README, finds the stats cards that stopped loading and swaps them for these. You copy the finished text back.",
    check: "Check my README",
  },
  map: {
    title: "Pick a scene",
    lede: "This page moves there, and so do your cards.",
  },
  copy: {
    title: "Put them in your README",
    login: "Your GitHub login",
    show: "Show mine",
    empty: "Type your GitHub login first.",
    invalid: "That is not a GitHub login. Use letters, numbers and hyphens, like octocat.",
    status: {
      checking: (login: string) => `Looking for ${login}.`,
      placeholder: (login: string) => `Reading ${login}'s stats from GitHub. This takes a few seconds.`,
      card: (login: string) => `These are ${login}'s cards.`,
      slow: () => "Still waiting for GitHub. This can take a minute or two.",
      unknown: (login: string) => `GitHub has no user named ${login}. Check the spelling. Organizations have no cards.`,
      removed: () => "This person asked not to be shown.",
      busy: () => "Many people are asking right now. Try again in a few minutes.",
      failed: () => "GitHub did not answer. The lines below still work: your cards show up once it does.",
      error: () => "The cards could not be drawn. Try again in a minute.",
      offline: () => "No connection to questlog. Check your internet and try again.",
    },
    guest: (login: string) => `These are ${login}'s cards. Type your login to see yours.`,
    button: "Copy the lines",
    copied: "Copied",
    copyFailed: "Copy failed",
    where: "Paste them into the README of the repository named after you. No such README yet? <readme>Here is how to make one</readme>. To change words, colors or the fire, use the <builder>profile builder</builder>.",
    about: {
      stats: "Your <stats>GitHub stats</stats>: a level from lifetime contributions, with commits, PRs, stars, reviews and more.",
      languages: "Your <languages>top five languages</languages> by code, each with its share.",
      streak: "Your current and best <streak>GitHub streak</streak>, and how far the next fire is.",
      visitors: "How often your README was looked at, and since when. Pick it in the <builder>profile builder</builder>.",
    },
    alt: (user: string, card: string, scene: string) => `${user}'s ${card} card in the ${scene} scene`,
  },
  fire: {
    title: "The fire grows with your streak",
    lede: "Every day with a contribution feeds it. Miss a day and it falls back to ashes.",
    steps: [
      { name: "Ashes", days: "No streak" },
      { name: "Small flame", days: "1 to 6 days" },
      { name: "Steady flame", days: "7 to 29 days" },
      { name: "Bonfire", days: "30 days and more" },
    ],
    alt: (days: number) => `The fire at a streak of ${days} days`,
  },
  own: {
    title: "Two cards with a painting of their own",
    lede: "They look the same whatever scene the others are in.",
    cards: {
      forest: {
        name: "Your year as a forest",
        text: "A tree for each of the last twelve months, in that month's weather. The busier the month, the taller the tree, a lantern for every five days in a row, and somebody lives in the tallest one.",
      },
      quests: {
        name: "What you are working on",
        text: "The three repositories you pushed to last, on a notice board at the edge of the woods. Each is sealed in the color of its language.",
      },
    },
    alt: (user: string, card: string) => `${user}'s ${card} card`,
  },
  banners: {
    title: "Banners for the sections around them",
    lede: "Painted <banners>banners for your README</banners>. Write any title on them, or none.",
    alt: (label: string, title: string) => (title ? `The ${label} banner titled ${title}` : `The ${label} banner`),
  },
  facts: {
    title: "Good to know",
    rows: [
      ["Setup", "None. Your README links to an image and questlog draws it on its own server. No token, no workflow, no Action to schedule."],
      ["Price", "Free, and open source."],
      ["Numbers", "Your public GitHub data, read again every 12 hours."],
      ["Day and night", "Readers on a dark theme get the night painting, through a plain <code><picture></code> tag. The switch at the top of this page shows both."],
      ["Movement", "Add <code>?movement=on</code> and the creatures in the scene walk, hop and fly around. Leave it out and they stay put."],
      ["Your words", "Every title, label and number can say something else. All of it is in <options>the options</options>."],
    ] as [string, string][],
  },
};

export const catalog = {
  themes: {
    forest: { name: "Forest", blurb: "Campfires under old trees, in summer green, autumn, mist and moonlight." },
    castle: { name: "Castle", blurb: "A fire bowl by the castle at sunset, under the aurora, in the sky and in the storm." },
    cozy: { name: "Cozy", blurb: "A fairy ring, a witch's hearth, a kingdom on the clouds and a rose garden." },
    scholarly: { name: "Scholarly", blurb: "A royal library, a war room, a guild hall and an observatory full of brass." },
  },
  scenes: {
    forest: "Forest",
    "forest-autumn": "Forest autumn",
    "forest-misty": "Forest misty",
    "forest-moonlit": "Forest moonlit",
    castle: "Castle",
    "castle-aurora": "Castle aurora",
    "castle-sky": "Castle sky",
    "castle-storm": "Castle storm",
    "fairy-garden": "Fairy garden",
    "witch-cottage": "Witch cottage",
    "cloud-kingdom": "Cloud kingdom",
    "rose-garden": "Rose garden",
    "royal-library": "Royal library",
    "war-room": "War room",
    "guild-hall": "Guild hall",
    observatory: "Observatory",
  },
  cards: { stats: "Stats card", languages: "Languages card", streak: "Streak card", visitors: "Visitors card", forest: "Forest card", quests: "Quests card" },
  /** The same for a README, where the words stand alone. */
  alts: { stats: "GitHub stats", languages: "Top languages", streak: "GitHub streak", visitors: "Visitors", forest: "Contribution forest", quests: "Recent repositories" },
  decorations: {
    "reading-nook": "Reading nook",
    workbench: "Workbench",
    "raven-moon": "Raven and moon",
    "enchanted-clearing": "Enchanted clearing",
    "crystal-owl": "Crystal owl",
    "forest-divider": "Forest divider",
    "forest-footer": "Forest footer",
  },
  combos: {
    looks: {
      dayFine: "Day, fine pixels",
      dayChunky: "Day, chunky pixels",
      nightFine: "Night, fine pixels",
      nightChunky: "Night, chunky pixels",
    },
    fires: {
      ashes: "ashes (no streak)",
      small: "small flame (1 to 6 days)",
      steady: "steady flame (7 to 29 days)",
      bonfire: "bonfire (30 days and more)",
    },
    messages: {
      placeholder: "first visit, stats on the way",
      quota: "waiting for GitHub's hourly limit",
      unknown: "no such GitHub user",
      busy: "too busy right now",
      failed: "GitHub could not be reached",
      error: "a mistake in the address",
    },
    top5: "Top 5 languages",
    top3: "Top 3 languages",
    fireRow: (themed: boolean, label: string) => `${themed ? "Themed" : "Classic"} fire, ${label}`,
    fireNote: "The fire grows with your streak. Classic is the same flame in every scene; themed takes the scene's own colors.",
    movementTitle: "Creatures move around",
    movementNote: "With movement=on the creatures walk, hop and fly in a loop of five seconds. Without it they stay where they are.",
    movementRow: (card: string) => `${card}, creatures moving`,
    counterNote: "How often the card was loaded, and since when. It goes up by one with every look at your README.",
    ownNotes: {
      forest: "Twelve trees for the last twelve months, each in the weather of its month and as tall as the month was busy, with a lantern for every five days in a row. The best month has a door, a chimney and an owl.",
      quests: "The three repositories you pushed to last, each a notice on the board, sealed in the color of its language.",
    },
    messagesTitle: "Messages",
    messagesNote: "What a card shows instead of the stats while they are on the way or when something is wrong.",
    messageRow: (card: string, label: string) => `${card}: ${label}`,
    decorationsTitle: "Decorations",
    decorationsNote: "Painted banners for the sections of a README. The title is yours to choose; these show the examples.",
    placesTitle: "Your words, where you want them",
    placesNote: "The title, two lines of text and up to three commands each have a place and a size. The profile builder has buttons for all of it.",
    places: [
      { name: "The name of a project", address: "castle-sky?title=My%20Project&title_size=huge&note=What%20it%20does%2C%20in%20one%20line" },
      { name: "Commands", address: "witch-cottage?title=Install&code=git%20clone%20https%3A%2F%2Fgithub.com%2Fme%2Fmy-project%0Acd%20my-project%0Anpm%20start" },
      { name: "Title and text apart", address: "observatory?title=Features&place=top-right&text_place=bottom-left&note=Small%20and%20fast%7CNothing%20to%20set%20up" },
      { name: "Big text", address: "cloud-kingdom?title=Roadmap&place=top&text_place=center&text_size=big&note=First%20the%20clouds%7CThen%20the%20moon" },
    ],
    sceneBannersTitle: "Every scene as a banner",
    sceneBannersNote: "The sixteen scenes of the cards, with nothing on them but your own words. No login needed.",
  },
};
