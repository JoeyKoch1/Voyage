# Contributing

Thanks for helping Voyage support more Fortnite versions!

## One branch per version

Version-specific fixes live on branches named after the version:

```
version/<x.yy>          e.g. version/28.30, version/12.41
```

- Want a fix for your version? Create it off `main`:
  `git checkout -b version/28.30 main`
- Keep the shared protocol crates (`ue-bits`, `ue-net`, `ue-rep`) changes
  version-gated - never break another version to fix yours.
- Open the PR against `main` (or against the version branch if you are
  coordinating with others on the same version).
- The Support chart in [docs/SUPPORT.md](docs/SUPPORT.md) lists every version
  and its status - update the row you worked on.

## Ground rules

- Every layout change must be justified by the engine source or a capture
  fixture (`captures/`), and covered by a test.
- Do not commit game assets, SDK dumps (huge), or anything proprietary.
  `schema-28.30.json` is generated - regenerate it with
  `cargo run -p schema-gen --bin export`.
- Keep `cargo test` green.

## AI disclosure

Voyage is heavily supported by AI: much of the code, the reverse engineering
notes and the tests were produced with AI assistance, reviewed by a human.
Contributions written with AI tools are welcome - please say so in the PR.
