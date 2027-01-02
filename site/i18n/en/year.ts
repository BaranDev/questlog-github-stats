// The page at /year: somebody's last twelve months on GitHub, played as a song and shown as a film.

export const year = {
  meta: {
    title: "Your GitHub year, played as a song | questlog",
    description:
      "Type your GitHub login and watch your year: every day you contributed plays the next bit of a famous tune by a pixel art campfire. Save it as a video, free.",
    ogTitle: "Your GitHub year, played as a song",
    ogDescription: "Every day you contributed plays the next bit of a famous tune. Save it as a video.",
    ogImageAlt: "questlog: your GitHub year, played as a song, beside a fire under the aurora",
  },
  title: "Your GitHub year, played as a song",
  lede: "Every day you contributed plays the next bit of a famous tune. Keep going and more instruments join in. Take a week off and the music stops until you are back.",
  form: {
    login: "Your GitHub login",
    play: "Play my year",
    empty: "Type your GitHub login first.",
    first: "Press Play my year first.",
    invalid: "That is not a GitHub login. Use letters, numbers and hyphens, like octocat.",
  },
  status: {
    checking: (login: string) => `Looking for ${login}.`,
    placeholder: (login: string) => `Reading ${login}'s year from GitHub. This takes a few seconds.`,
    slow: () => "Still waiting for GitHub. This can take a minute or two.",
    unknown: (login: string) => `GitHub has no user named ${login}. Check the spelling. Organizations have no year here.`,
    busy: () => "Many people are asking right now. Try again in a few minutes.",
    failed: () => "GitHub did not answer. Try again in a minute.",
    removed: () => "This person asked not to be shown.",
    offline: () => "No connection to questlog. Check your internet and try again.",
    silent: (login: string) => `${login} has no public contributions in the last twelve months, so there is nothing to play yet.`,
    broken: () => "Your browser could not play this. Try another one.",
  },
  film: {
    label: (name: string) => `${name}'s year on GitHub as a film`,
    play: "Play",
    pause: "Pause",
    again: "Play again",
    tuning: "Getting the music ready",
    sample: (name: string) => `This is the year of ${name}, who made questlog.`,
    done: (name: string, days: number, percent: number, song: string) =>
      percent < 100
        ? `${name} contributed on ${days} ${days === 1 ? "day" : "days"} and played ${percent}% of ${song}.`
        : `${name} contributed on ${days} days and played ${song} ${(percent / 100).toFixed(1)} times.`,
    left: (days: number) => `${days} more ${days === 1 ? "day" : "days"} to finish it.`,
  },
  song: {
    legend: "Song",
    why: (language: string) => `Picked by your top language, ${language}. You can play any of them.`,
    whyNone: "Picked for you. You can play any of them.",
    line: (title: string, by: string) => `${title}, ${by}`,
  },
  shape: {
    legend: "Video shape",
    options: { phone: "Phone, 9:16", post: "Post, 4:5", wide: "Wide, 16:9" },
  },
  save: {
    button: "Save the video",
    working: (percent: number) => `Making the video, ${percent}%`,
    stop: "Cancel",
    done: "Saved to your downloads",
    failed: "Your browser could not make the video. Try Chrome, Edge or Safari on a computer.",
    note: "The video is made on your device. Nothing is uploaded.",
    link: "Copy the link to this year",
    copied: "Copied",
    copyFailed: "Copy failed",
    share: "Share",
    shareVideo: "Share the video",
    shareTitle: (name: string) => `${name}'s GitHub year, played as a song`,
    shareText: (name: string, contributions: string, days: number, song: string) =>
      `${name}'s GitHub year, played as ${song}: ${contributions} contributions on ${days} ${days === 1 ? "day" : "days"}.`,
  },
  how: {
    title: "How it plays",
    rows: [
      ["A day", "Each day with a contribution plays the next step of the song. The busier the day, the louder it plays."],
      ["Keeping going", "First the tune alone. After three days the bass joins, then chords, drums and bells, and the fire grows with them. Weekends do not break it."],
      ["A break", "A week or more without a contribution, and the fire goes out and the music stops. The next one picks the song up where it stopped."],
      ["The places", "Every month is somewhere else, from the war room in January to the aurora in December."],
    ] as [string, string][],
    songs: "Which language plays what",
    others: "Every other language",
  },
  noscript: "The film needs JavaScript.",
};
