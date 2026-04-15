# Newsletters & Feed Sources

Investigation into newsletter platforms, feed sources, and the broader question of
what "subscribing to knowledge" means in Atlas.

## Platform Landscape

| Platform       | Access method         | Auth needed?                        |
|----------------|-----------------------|-------------------------------------|
| Substack       | RSS (free content)    | No                                  |
| Substack       | RSS (paid content)    | Token in URL (per-subscriber)       |
| Ghost          | RSS                   | No (mostly)                         |
| Beehiiv        | RSS                   | No                                  |
| Buttondown     | RSS                   | No                                  |
| Mailchimp      | No RSS                | —                                   |
| ConvertKit     | No RSS                | —                                   |
| Any email      | IMAP                  | Yes (OAuth2 or app password)        |
| YouTube        | RSS (hidden)          | No (transcripts need extra step)    |
| Podcasts       | RSS + `<enclosure>`   | No (transcripts need extra step)    |

## Implementation Tiers

```
Tier 1 — RSS-native (already covered by feed-reader)
─────────────────────────────────────────────────────
Substack (free)   → authorname.substack.com/feed
Ghost             → example.com/rss/
Beehiiv           → newsletters.beehiiv.com/feeds/<id>
Buttondown        → buttondown.com/<username>/rss
Any blog          → autodiscovery via <link rel="alternate">

Tier 2 — Auth-gated RSS (minor extension)
──────────────────────────────────────────
Substack (paid)   → RSS URL contains a secret token
                    atlas feeds add <url-with-token>
                    No new auth flow — just store the token in the URL.
                    Open question: do tokens rotate or expire?

Tier 3 — Email inbox (new integration)
───────────────────────────────────────
Gmail / any IMAP  → IMAP connection + OAuth2 or app password
                    Filter by sender or label, extract HTML body → ABF
                    Highest effort, captures newsletters with no RSS.
                    Requires: async-imap crate, credential storage in config.

Tier 3 alternative — Kill.the.Newsletter
─────────────────────────────────────────
killthe.newsletter gives you an email address that forwards to an RSS feed.
User subscribes to newsletters with that address.
Zero code on our side — it becomes a Tier 1 feed automatically.
Worth documenting this as the recommended path for email-only newsletters.
```

## Content Quality Problem

Every platform sends different HTML. Even Tier 1 needs sanitization.

```
Source              What we receive                    Quality
──────────────────  ─────────────────────────────────  ───────
Substack RSS        full HTML in <content:encoded>     good
Ghost RSS           full HTML                          good
Beehiiv RSS         full HTML + sponsor divs           needs filtering
Email (IMAP)        MIME multipart, inline styles      messy
Paywalled RSS       truncated HTML + "read more"       useless
YouTube RSS         title + description only           no body
Podcast RSS         title + description + <enclosure>  no transcript
```

Current extractor (`extractor.rs`) tries `<article>` then `<main>` — designed
for web pages, not RSS HTML bodies. Gap: RSS content arrives pre-extracted but
may contain sponsor blocks, tracking pixels, footer cruft.

Questions:
- Do we want dumb pass-through or smart per-platform sanitization?
- Should we strip known sponsor/ad patterns (e.g. Beehiiv sponsor divs)?
- How do we handle truncated paywall content — error, stub, or fetch full page?

## Feed Autodiscovery

Most users know a newsletter by name or homepage URL, not its feed URL.

```
What user knows           How to find the feed
──────────────────────    ──────────────────────────────────────────
Substack homepage URL     append /feed  (predictable pattern)
Ghost / blog URL          fetch page → parse <link rel="alternate">
Beehiiv URL               fetch page → parse <link rel="alternate">
"Morning Brew"            no standard protocol — search?
Email sender address      no RSS equivalent
```

`atlas feeds add <homepage-url>` could autodiscover the feed automatically.
Small feature, high daily value — users paste what they have, not what we need.

## Sync and Fetch Strategy

```
Manual:     atlas feeds fetch            ← current model
On-open:    fetch when user opens atlas  ← simple, good UX
Scheduled:  OS cron / launchd           ← not our problem, document it
Daemon:     atlas serve                  ← new complexity, skip for now
```

HTTP optimizations not yet in fetcher:
- `ETag` / `Last-Modified` headers — avoid re-fetching unchanged feeds
- Conditional GET (`If-None-Match`, `If-Modified-Since`)
- Rate limiting / backoff per feed

## Read State and Portability

Currently: `metadata.json` per feed, local only.

```
Single machine    → local file is fine
Two machines      → diverge immediately
Phone + laptop    → impossible without sync
```

Sync options:
- **iCloud / Dropbox / Syncthing** — put `~/.atlas` in a synced folder, zero code
- **OPML** — standard import/export for subscription lists (no read state)
- **Fever API** — existing sync protocol used by Reeder, ReadKit, etc.
- **Atlas cloud sync** — big product decision, not for now

OPML is table stakes for any feed reader. Users expect to import from and export
to other readers. Worth its own investigation or spec.

## YouTube as Text

YouTube exposes a hidden RSS feed per channel:
```
https://www.youtube.com/feeds/videos.xml?channel_id=<id>
```

Each item has title, URL, published date, description — but no transcript.
Transcript path:
- Some videos have auto-generated captions fetchable via YouTube's API
- `yt-dlp --write-subs` can extract subtitles locally
- Could convert transcript → ABF chapter (same pipeline as articles)

This makes YouTube viable as a knowledge source if we treat it as a transcript
reader, not a video player.

## Podcasts as Text

Every podcast is an RSS feed. `<enclosure>` points to the audio file — we
currently ignore it.

Transcript path:
- `<podcast:transcript>` is a real RSS extension (Podcast Index namespace)
  — some major podcasts already publish transcripts this way
- Whisper (local, free) or Deepgram/AssemblyAI (cloud, paid) for the rest
- Same ABF pipeline as articles once we have text

Worth checking: what percentage of top podcasts include `<podcast:transcript>`?

## Open Questions

1. **Reader or inbox?** Is Atlas a text reader that happens to support feeds,
   or an inbox for all knowledge sources? This framing changes scope significantly.

2. **Content cleaning** — pass-through vs. smart per-platform sanitization?

3. **IMAP path** — do we want it, or is the right answer "use Kill.the.Newsletter"?

4. **Autodiscovery** — should `atlas feeds add <url>` resolve homepage URLs to feeds?

5. **OPML** — import/export as table stakes for the feed reader?

6. **Paid RSS tokens** — do Substack tokens rotate or expire?

7. **Transcript sources** — local Whisper vs. cloud API? License implications?

8. **YouTube channel discovery** — channel IDs are not user-friendly. How does
   the user add a YouTube channel? (URL parsing from youtube.com/@handle?)
