// The privacy page: what questlog keeps, why, for how long, and how to have it removed.

export const privacy = {
  meta: {
    title: "Privacy: what questlog keeps and why",
    description: "What questlog keeps about the GitHub logins it draws cards for, why, for how long, and how to have it removed.",
    ogTitle: "questlog privacy",
    ogDescription: "What questlog keeps, why, for how long, and how to have it removed.",
    ogImageAlt: "questlog: pixel art cards for your GitHub profile (or any document), beside a fire in front of a castle",
  },
  title: "Privacy",
  updated: "Last updated on 30 December 2026.",
  lede: "questlog draws pixel art cards from public GitHub data. This page says what it keeps, why, for how long, and how to have it removed.",
  sections: [
    {
      id: "who",
      title: "Who runs questlog",
      body: [
        "questlog is run by Cevdet Baran Oral (BaranDev), who decides what is kept and why. Write to <mail>contact@cevdetbaran.com</mail> about anything on this page.",
      ],
    },
    {
      id: "kept",
      title: "What questlog keeps",
      body: [
        "<strong>Public GitHub numbers.</strong> When a card for a login is asked for, questlog reads that login's public numbers from GitHub (commits, pull requests, issues, reviews, stars, followers, languages, contribution days, and how many contributions each of the last 365 days had), and the names, main languages and last push dates of the public repositories it pushed to last. It saves them to draw the card, or to play the film on the year page. They are read again every 12 hours while the card is in use, and deleted after 30 days with no request.",
        "<strong>Who has used it.</strong> A list only the owner sees: each login a card or a year film was asked for, the card addresses asked for, when they were first and last asked for, and whether the card sits in a README or was opened in a browser. Bots are left out. It shows how many people use questlog. Each entry is deleted 12 months after its last request.",
        "<strong>Visits.</strong> For a login whose visitors card is used, one number: how often the card was loaded, with the days it started and was last loaded. Nothing about who looked. It is deleted a year after the last look, or together with the login.",
        "<strong>Decorations.</strong> For banners made without a login, only the banner's address is kept, with no name attached.",
        "<strong>Server logs.</strong> Each request's address, time and answer, the kind of client (such as a browser on Windows, or GitHub's image proxy), the country Cloudflare reports, and Cloudflare's request id. They help keep the service running and find faults. The log has a fixed size, so old lines are overwritten, usually within a few weeks.",
        "<strong>Your IP address</strong> is held in memory for up to an hour, to limit how many new logins, fresh cards, newsletter sign-ups and suggestions one address can send. It is never written to disk or to the log.",
        "<strong>Finished cards.</strong> Drawn card pictures are cached so they need not be drawn again. The cache drops the oldest pictures as it fills, and is emptied when the way cards are drawn changes, and when a login is removed.",
      ],
    },
    {
      id: "newsletter",
      title: "The newsletter",
      body: [
        "Only if you sign up for it. questlog then keeps your email address, the page you signed up on, when you signed up, which version of the sign-up text you saw, and which emails questlog sent you and when. No name, no GitHub login and no IP address is kept with it, and only the owner sees the list.",
        "You are on the list as soon as you sign up. You get a welcome email, then news about questlog, 1 to 3 emails a month, until you leave. If somebody else typed your address, the welcome email is how you find out. You can unsubscribe with one click in any email, and your address is deleted at once. Backup copies of the list are gone within 7 days.",
        "The emails do not track opens or clicks. The picture in them is loaded from questlog.cc, so the server log shows that somebody's mail program asked for it, but not who.",
        "This rests on your consent (Article 6(1)(a) of the GDPR), and unsubscribing takes it back. You can also write to <mail>contact@cevdetbaran.com</mail>.",
      ],
    },
    {
      id: "suggestions",
      title: "Suggestions",
      body: [
        "What you write in the suggestion box is mailed to the owner, with the name of the page you were on and, only if you type it, your email address, which is used to answer you. The mail goes from questlog's own server through Google to the owner's inbox. The questlog server keeps no copy, and nothing of it is written to the log. To have a suggestion deleted from the inbox, write to <mail>contact@cevdetbaran.com</mail>.",
      ],
    },
    {
      id: "not",
      title: "What it does not do",
      body: [
        "No cookies, no analytics or tracking scripts, and no ads. Nothing is sold or shared, and the list of who has used questlog is never used to contact anyone: the newsletter goes only to people who signed up for it. The site's own fonts and pictures come from questlog itself.",
      ],
    },
    {
      id: "browser",
      title: "In your browser",
      body: [
        "The profile builder keeps your draft in your browser's local storage, on your device only. Start over deletes it. If you use the day and night switch, your choice is kept there too.",
        "The video on the year page is made in your browser from those numbers. It is not uploaded.",
        "To look up a login and its profile README, the builder asks GitHub directly from your browser (api.github.com, raw.githubusercontent.com, and github.com for avatars). Those requests are covered by <gh>GitHub's privacy statement</gh>.",
        "The builder's preview shows your README with its pictures. Pictures from other sites, such as badges or the cards of another service, load straight from those sites, so they see your IP address.",
      ],
    },
    {
      id: "others",
      title: "Who else handles it",
      body: [
        "<strong>Cloudflare</strong> sits in front of the site as its network and cache, and sees your IP address as any web host would (<cf>Cloudflare's privacy policy</cf>). It also stores questlog's encrypted backups, each for no more than 7 days.",
        "<strong>netcup</strong> hosts the server, in Germany.",
        "<strong>GitHub</strong> is the source of the numbers, and shows the cards in READMEs through its image proxy.",
        "<strong>Your email provider</strong> receives the newsletter. questlog sends it from its own server, with no newsletter service in between. Answers you write to it pass through Cloudflare and Google on their way to the owner's inbox.",
        "Cloudflare and GitHub are based in the United States and may handle data there, under their own safeguards.",
      ],
    },
    {
      id: "why",
      title: "Why this is allowed",
      body: [
        "questlog relies on legitimate interest (Article 6(1)(f) of the GDPR): drawing the cards people ask for, keeping the service running and safe, and knowing how many people use it. It uses only public data, and no more than it needs.",
      ],
    },
    {
      id: "rights",
      title: "Your rights",
      body: [
        "You can ask what questlog keeps about your login, have it removed, or object to its use. Write to <mail>contact@cevdetbaran.com</mail> with your GitHub login; you may be asked to show that the login is yours.",
        "Removal deletes the saved numbers, the finished cards and the login's entry in the list, and questlog stops drawing cards for that login: a card left in a README then shows a short notice instead. Copies already in caches run out within two days.",
        "You can also complain to a data protection authority, such as the one where you live.",
      ],
    },
    {
      id: "changes",
      title: "Changes",
      body: ["When this page changes, the date at the top changes with it."],
    },
  ],
};
