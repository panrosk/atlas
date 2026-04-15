# Knowledge Sources

Survey of knowledge consumption formats Atlas could support.

## Taxonomy

```
PULL (you fetch it)          PUSH (comes to you)
────────────────────         ───────────────────
Books (EPUB, ABF)  ✓         RSS/Atom feeds     ~wip
PDFs                         Email newsletters
Web articles                 Podcast feeds
Markdown/Org files           YouTube channels
Academic papers              GitHub release notes
Wikipedia pages              Mastodon/ActivityPub
```

```
LINEAR (start → end)         REFERENCE (jump around)
─────────────────────        ──────────────────────
Books, articles              Docs, wikis, manuals
Podcasts                     Markdown/Org notes
Video                        Flashcards
```

## Effort vs Value

```
              LOW effort                HIGH effort
              ──────────                ───────────
HIGH value    Web articles (URL→read)   Podcasts (audio)
              PDFs                      Video
              Markdown/Org files        Email newsletters

LOW value     Wikipedia fetch           Anki sync
              GitHub release feeds      ActivityPub stream
```

## Candidates

### Web articles
Fetch a URL, strip to readable content, save as ABF. Pocket/Instapaper style.
Very low effort, very high daily value.

### PDFs
Large overlap with books. A lot of academic and work knowledge lives here.
Conversion to ABF is natural — already have the book pipeline.

### Markdown / Org files
Personal notes as a knowledge source. Atlas already reads books — why not local notes?
Zero network dependency.

### Email newsletters
Most newsletters also have RSS feeds. Could be covered without email integration.
If not, requires IMAP fetching — higher complexity.

### Podcasts
Different modality (audio). Only interesting if paired with transcription.
Depends on whether Atlas is a *reader* or a broader *consumption* tool.

### Video (YouTube etc.)
Transcript-only makes sense. High effort, unclear value over a plain browser.

## Open Questions

- Is Atlas a *reader* (text only) or a broader *consumption* tracker (audio, video)?
- Can ABF serve as the universal container for all text-based sources?
- How do we handle sources that update (feeds, newsletters) vs static (books, PDFs)?
