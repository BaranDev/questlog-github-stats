# Running your own questlog

```bash
docker build -t questlog .
docker run -d -p 8080:8080 --env-file .env -v questlog-data:/data questlog
```

A self-hosted instance must credit the paintings as **"questlog by Cevdet Baran Oral"**, linked to https://questlog.cc, on the pages that show the cards and in its README (see [ART-LICENSE.md](ART-LICENSE.md)). It can run under its own address. A commercial instance needs written permission: contact@cevdetbaran.com.

## Settings

They live in `.env`; [.env.example](.env.example) lists them.

| Setting | What it does |
|---|---|
| `GITHUB_TOKEN` | a fine-grained token that can read public repositories. With your own token, your instance can count your private contributions too |
| `GITHUB_APP_ID`, `GITHUB_APP_KEY` | a GitHub App in place of the token, see below. With both, the token is what is left when the App cannot sign in |
| `NEW_LOGINS_PER_HOUR` | how many logins are fetched for the first time each hour, 1,500 by default. Raise it for a busy day; GitHub's own limit still pauses fetching when it runs low |
| `PORT`, `HOST` | where the server listens, `8080` on all addresses by default |
| `DATA_DIR` | where it keeps its cache, `/data` by default |
| `ACCESS_TEAM_DOMAIN`, `ACCESS_AUD`, `ADMIN_EMAILS` | who may open the admin pages, see below |
| `MAIL_HOST`, `MAIL_PORT`, `MAIL_USERNAME`, `MAIL_PASSWORD`, `MAIL_FROM`, `MAIL_HOURLY_CAP`, `SITE_URL` | the newsletter, see below |

## Asking GitHub as an App

GitHub shows the owner of a fine-grained token only the contributions that token may see, so on an instance that runs on your own token your cards can count fewer contributions than your profile does. Everybody else's are right. A GitHub App is not a person, so it should count everybody the same way:

1. On GitHub, open Settings, Developer settings, GitHub Apps, New GitHub App. Give it any name and homepage, untick Active under Webhook, leave every permission at No access and create it.
2. Note the App ID, and press Generate a private key. A `.pem` file downloads.
3. Press Install App and install it on your account, for one public repository of your choice.
4. Put the ID in `GITHUB_APP_ID` and the key in `GITHUB_APP_KEY`, in one line with `\n` for its line breaks: `awk '{printf "%s\\n", $0}' the-key.pem`.
5. Restart. The log says "signed in as the GitHub App" at the next fetch. Years that are over are kept for 30 days; delete `years/<login>.json` in `DATA_DIR` to count them again now.

## Watching it

The server writes one plain line per request and per background event to stderr (`docker logs questlog`): what was asked, whether the card came from the memory cache, the disk cache or was drawn (and how long that took), each GitHub fetch with the quota left, queue decisions, and a status line every 15 minutes. Client IPs are never written; the Cloudflare ray id links a line to Cloudflare's own logs.

`/status` and `/health` show the public state: up, whether GitHub fetching runs, whether new users get in, with times in UTC. When GitHub's hourly limit is reached, cards say how many minutes the wait is.

`/admin/status` and `/admin/health` show every count and capacity, the last hour's traffic and the latest log lines. Put them behind a Cloudflare Access app and set `ACCESS_TEAM_DOMAIN`, `ACCESS_AUD` and `ADMIN_EMAILS`: the server then checks the login token Access signs on every request, so the pages stay closed even if someone reaches the server another way. Without those settings they open only for a local run. The log marks every request of a signed-in admin with their address and the time they signed in, and a login it sees for the first time gets a warning line.

## Newsletter

With the `MAIL_*` settings the form on the pages is open. An address is on the list as soon as it signs up, and gets a welcome email. At most half of `MAIL_HOURLY_CAP` can sign up in an hour. Every email has an unsubscribe link and the headers mail programs use for their own (RFC 8058), and unsubscribing deletes the address. The list lives in `newsletter.json` in `DATA_DIR`.

Write and send on `/admin/status`: pick a letter to start from, change the words, send yourself a test, then send it to everyone. A letter uses half of `MAIL_HOURLY_CAP`, so 100 readers take an hour at the default 200, and goes on after a restart where it was. It stops by itself when the mail server refuses several addresses in a row. The words of the welcome email are in `letters/`.

The mail server can be a provider's, or your own in the same Docker network: give `MAIL_HOST` its container name and `MAIL_PORT` its port, and leave the username and password out. Either way the domain in `MAIL_FROM` needs SPF, DKIM and DMARC records that name the server that sends, or the emails land in spam.

## People

The admin page also lists who has used the instance: each GitHub login whose card a person's browser or GitHub's image proxy received, with its saved stats and the card addresses it used. Decorations made without a login are only counted. Bots, the owner and the example logins are left out, and no IPs are saved. The list lives in `people.json` in `DATA_DIR` and forgets a login 12 months after its last visit. The visitors cards keep their counts in `visitors.json` there: one number per login, saved every hour and at shutdown.

**Remove** deletes a login's saved stats and visits, empties the card cache, stops fetching the login, and makes its cards say they're not shown. **Allow** undoes that.
