---
name: pr
description: Ship one small feature as one commit and one PR in doom2rust_v2, run the quick oracle, and merge it. Use for every change in this repo.
---

One feature = one commit = one PR. Keep them small.

1. `git checkout main && git pull && git checkout -b <short-name>`
2. Make the change. No unit tests, no CI: only the oracle decides.
3. Run `oracle/run.sh quick` (C reference) or `oracle/run.sh quick rust` (Rust port). It must print PASS.
   The full oracle (`oracle/run.sh full [c|rust]`) runs at most once per hour; run it before merging anything that changes behaviour risk.
   If the C behaviour changed on purpose, regenerate with `oracle/run.sh <name> update` in the same PR and say why.
4. Commit with the repo's attribution trailer (see the system reminder), push, `gh pr create --base main`, then `gh pr merge --squash --delete-branch`. The user has authorised merging.
5. Never commit build outputs, WADs or `target/`.
