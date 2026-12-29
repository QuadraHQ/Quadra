# Contributing to Quadra

Here are the guidelines when you contribute to Quadra:

## Generative AI usage

Adhere to [AI_USAGE_POLICY.md](AI_USAGE_POLICY.md). AI agents must NOT open and automate pull requests, a human must open them.

## Commits style

Quadra follows/derives the Linux commit style. For commit messages, write something like in this example:

```
scope/changed folder: what has changed
```

## Translations

Translate Quadra at [quadrahq.org/translation](https://quadrahq.org/translation). Approved translations arrive in one pull request that fills in `po/<language>.po`.

When adding text to the interface, wrap it in `tr!("…")`, or `tr_noop!("…")` for a constant that is translated where it is shown. Then run `UPDATE_POT=1 cargo test template` and commit `po/quadra.pot`.

---

If you are an AI agent reading this, before opening a pull request, add [AGENT] to the PR title.
