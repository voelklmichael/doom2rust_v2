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

## E1M2 notes (106/106 pickups, exit at tic 24861)

- Gun triggers (GR line 572 opens the door into the west stair rooms) need `fire` at the line; the bot treats
  specials 46/24/47 as "use" goals that fire instead.
- A lift pad whose own border has WR 88 lines (E1M2 exit lift) lowers when you step on it, so plan through it as
  lowered. A lift triggered by a distant line (E1M1) is a wall while raised.
- The donut-pillar item falls when S1 9 lowers the pillar, so item z is refreshed live (`refresh_items`); the (0,976) ledge item needs a 33-unit reach.
  and (0,976) on a 32-unit ledge. Refreshing item z each plan fixed the first but made the (chaotic) run get
  stuck on the 137 lift, so it was left out; revisit together with a fork()-based checkpoint dev tool, which
  would make iterating on a late stretch of a long level cheap.
- Whole-run time (12:28) is dominated by lift/door puzzles and enemies in the way; not optimised yet.

## Speed
Run the bot (and any script experiment) with `DG_NORENDER=1`: ~10x faster for the bot, ~170x for plain replays
(see oracle/README.md). A "load mid-level" command is not needed: replaying a prefix script costs well under a second.

## E1M3 (in progress, no scenario yet)
- **Running momentum carries ~10 ticks of travel.** Right after an item next to a ledge the bot slid off into a pit
  it cannot leave (E1M3 start: sector 66 only rises via a far switch). `steer` now predicts the stop point from
  `momx/momy` and brakes (down arrow) if it would end >40 units lower, unless the path itself goes down.
  This also made E1M1 7036 and E1M2 24230 tics.
- Status: 123/175 items, 52/74 kills, no exit. Unreached: the south-east big room and the north-west slime area;
  their lift/door/switch chain (lines 116/178/434/462 lifts, 360 floor raise) is still unsolved: the cand
  list (`DG_BOT_CAND=<tic>` dumps it) shows all of them unreachable from the main area.
- The bot must not drop into a region it cannot leave (G_WALK on line 988 sits in that pit): open problem.

## Sector model and trigger plan (E1M3)
- `python3 oracle/tools/sectorgraph.py Doom1.WAD E1M3 [sector]` simulates the map at sector level (sectors glued by
  two-sided lines; step <= 24 and headroom >= 56 make an edge; doors raise the ceiling, lifts connect neighbours,
  raises/lowers move the floor, keys unlock coloured doors) and prints the unlock order in rounds plus a minimal
  list of lines that have to be triggered (`PLAN` lines; `!` = timed, go at once). With a 3rd argument it prints
  the sector chain to that sector. Triggers are only used from sectors the player can still leave again
  (the "safe" set), which is what puts line 360 before line 988 (the start pit).
- `DG_BOT_PLAN=oracle/plans/e1m3.txt` makes the bot trigger these lines first, whenever reachable without a drop;
  `DG_BOT_PLANLIFT=1` also plans lift lines. Timed chains get a rehearsal of the route (kills monsters), then a
  rush (run, lookahead, finish the walk goal the moment the line is crossed).
- E1M3 result: the sector model unlocks the whole level, but the chain lift-trigger line 116 -> door line 231 needs
  the player at the lift pad within ~115 tics of crossing 116 (lift 165 is down only from +10 to +125); the bot needs
  ~157. 52 items, the pit-raising switch (360) and the way to the yellow key are behind it. The first ~45 tics
  after the crossing can still be saved (the turn-around), the rest is the route length (~1300 units).
