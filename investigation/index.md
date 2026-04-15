# Investigation

This folder is for raw thinking — research, spikes, comparisons, and exploration.
It lives *before* any commitment to build something.

## Lifecycle

```
investigation/          ← thinking lives here
    some-topic.md       ← research, options, tradeoffs
    some-spike/         ← technical experiments

openspec/changes/       ← when you decide to build something
    feature-name/       ← proposal, design, tasks
```

**investigation/** answers: *what is this? what are our options? should we do it?*

**openspec/** answers: *how do we build it? what exactly are we shipping?*

## Contents

- [knowledge-sources.md](./knowledge-sources.md) — survey of knowledge consumption formats Atlas could support
- [newsletters.md](./newsletters.md) — newsletter platforms, feed tiers, autodiscovery, OPML, transcripts, open questions
- [bookmarks.md](./bookmarks.md) — read-it-later feature: data model, fetch lifecycle, ABF manifest extension, pipeline reuse options
- [web-extraction.md](./web-extraction.md) — defuddle analysis, extractor registry pattern, Rust porting strategy for bookmark/clipping feature
- [kms-gap-analysis.md](./kms-gap-analysis.md) — what Atlas has vs. what's missing for a complete local-first markdown KMS; current state per crate, critical gaps (notes, backlinks, collections, export), priority order
- [yoagent.md](./yoagent.md) — yoagent crate evaluation: minimal Rust agent loop with tool execution & event streaming, integration path with Atlas TUI, alternatives comparison
