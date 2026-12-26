---
name: pr
description: Ship one small feature as one commit and one PR in doom2rust_v2, run the quick oracle, and merge it. Use for every change in this repo.
---

One feature = one commit = one PR. Keep them small.

1. `git checkout main && git pull && git checkout -b <short-name>`
2. Make the change. No unit tests, no CI: only the oracle decides.
3. Run `oracle/run.sh play`: the gameplay and sounds of all recordings, in about a minute. It must print PASS for all of them.
   For changes to pictures also `oracle/run.sh full` (at most once per hour; `SCEN="levels ui"` picks scenarios at any time).
   If the behaviour changed on purpose, regenerate with `oracle/run.sh <set> update` in the same PR and say why.
4. Commit with the repo's attribution trailer (see the system reminder), push, `gh pr create --base main`, then `gh pr merge --squash --delete-branch`. The user has authorised merging.
5. Never commit build outputs, WADs or `target/`.
