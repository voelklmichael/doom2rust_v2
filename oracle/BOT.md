# Oracle autopilot (DG_BOT build)

`doomgeneric/doomgeneric/doomgeneric_bot.c` plays the game from live state and records the keys as an
oracle script (`<tic> <down|up> <key>`). Build: `make -f Makefile.bot`. Run:

    DG_BOT_MAP=11 DG_BOTOUT=out.txt DG_BOTLOG=out.log DG_TICS=30000 ./doomgeneric_bot -iwad Doom1.WAD

`DG_BOTOUT` must always be set (it doubles as the init flag). Cheats (`idclev`, `iddqd`, `idkfa`) are typed
as keys, so the script is a plain input script and replays in the normal `doomgeneric_headless`
(same frame hash as the bot's own run). Scenario `e1m1_clear` = godmode E1M1: 52/52 pickups, exit.

## Lessons learned

- **Verify by replay.** Replaying the recorded script in the plain binary must give the same hash as the bot
  run. Replaying a prefix and letting the bot take over does NOT reproduce the live run (planner state differs).
- **Path following was the real bottleneck.** The Dijkstra tree is rooted at the plan-time cell; steering at
  "the first nodes of the path" made the bot turn back to old waypoints (spinning in place). Always pick the
  target from the path node *nearest the player*. This alone halved the run time.
- **Plan cheapest across relaxation passes.** Strict-then-relaxed passes ("avoid ledges, then allow") defer
  items needing the relaxed pass to the very end = long round trips. Compare cost over all passes (+penalty).
- **Grid != geometry.** Cell floor = max of 5 samples is fine for item reach but lets paths "step" up 48-unit
  walls; LOS shortcuts must also check floor continuity (`floor_clear`), not only walls.
- **Doom facts that bit us:** use works only from a line's front side; use on an opening door reverses it;
  ceiling headroom blocks walking off a raised lift into a low sector; WR lifts (type 88) stay down only
  ~105 tics, so the bot must trigger and sprint (run, correct heading while running, fast turn) in time;
  momentum (friction .906) makes the bot overshoot ledges; solid barrels should be a cost, not a wall.
- **Tuning is chaotic.** One steering tweak swings the total by thousands of tics either way; keep a change
  only if the full run improves, and commit improvements as checkpoints. Heading deadband while running
  (turn only if error > ~4.5 deg, run if < 9) gave the best gain; strafe-diagonals and always-fast-turn made it worse.
- **Targets closer than ~28 units make the heading flip**; the log keys (`DG_BOT_VERB`, `DG_BOT_DUMP`,
  `DG_BOT_PROBE`) plus an overlay of the trajectory on the map PNG found most bugs quickly.
- Don't run two bots at once with the same output files; kill only your own processes.
