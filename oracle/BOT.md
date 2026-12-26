# Oracle autopilot (DG_BOT build)

`doomgeneric/doomgeneric/doomgeneric_bot.c` plays the game from live state and records the keys as an
oracle script (`<tic> <down|up> <key>`). Build: `make -f Makefile.bot`. Run (E1M3, everything):

    DG_BOT_FAST=1 DG_BOT_KILL=1 DG_BOT_PLAN=oracle/plans/e1m3.txt DG_NORENDER=1 \
    DG_BOT_MAP=13 DG_BOTOUT=out.txt DG_BOTLOG=out.log DG_TICS=30000 ./doomgeneric_bot -iwad Doom1.WAD

- `DG_BOT_FAST` run/strafe controller, shoots while moving. Without it: the old turn-then-walk controller.
- `DG_BOT_KILL` hunts every monster; without it only items and the exit.
- `DG_BOT_PLAN` triggers and scripted manoeuvres for the level (below).
- `Y<line>` (Doom II): the line is kept off for the bot's own goals, forced lift triggers and lift_out; explicit `u<line>` steps still use it. `X<line>` only marks it tried.
- `a<x>,<y>` (Doom II): shoot the barrel nearest to x,y (within 48 units) from where the bot stands; the aim is held until it is gone (or 350 tics). No barrel there ends the op.
- `i<line>` (Doom II): shoot the line `line` (its midpoint) with bullets or shells from where the bot stands, until the line's tagged sector moves or 150 tics pass. Use it on shot switches (special 24, 46, 47); it does not need a barrel.
- A step starts first when the bot stands at its start, even with a few monsters left (before, a kill goal always won with 3 or fewer monsters left).
- `DG_NORENDER` ~10x faster, same gameplay.

Cheats (`idclev`, `iddqd`, `idkfa`) are typed as keys, so the script is a plain input script and replays in the
normal `doomgeneric_headless`.

## Results (scenarios `e1m1_clear` .. `e1m9_clear`)

| Level | Items | Kills | Exit tic | Time | Settings |
|---|---|---|---|---|---|
| E1M1 | 52/52 | 6/6 | 3433 | 1:38 | P_RLOOK=140 P_DIV=5 P_LEDGE=5 P_RELAX=600 P_PLAN=35 |
| E1M2 | 106/106 | 41/41 | 10565 | 5:01 | P_RLOOK=220 P_DIV=3 P_LEDGE=7 P_PLAN=20 P_HOLD=500 P_KPREF=1.5 |
| E1M3 | 175/175 | 74/74 | 13348 | 6:21 | P_DIV=4 P_LEDGE=12 P_RELAX=600 P_PLAN=20 P_HOLD=900 |
| E1M4 | 89/89 | 54/54 | 8264 | 3:56 | P_RLOOK=260 P_DIV=3 P_LEDGE=9 P_RELAX=0 P_HOLD=200 |
| E1M5 | 93/93 | 91/91 | 14756 | 7:01 | P_DIV=4 P_LEDGE=12 P_RELAX=100 P_HOLD=200 P_KPREF=0.4 |
| E1M6 | 214/214 | 118/118 | 16256 | 7:44 | P_LEDGE=7 P_RELAX=0 P_PLAN=140 P_HOLD=200 P_KPREF=0.7 |
| E1M7 | 146/146 | 84/84 | 16290 | 7:45 | P_LEDGE=12 P_RELAX=0 P_PLAN=105 P_HOLD=200 P_KPREF=0.7 |
| E1M8 | 36/36 | 27/27 | 5967 | 2:50 | P_DIV=5 P_LEDGE=16 |
| E1M9 | 79/79 | 72/72 | 11129 | 5:17 | P_RLOOK=140 P_RELAX=600 P_PLAN=140 P_KPREF=0.7 |

Times count from program start, so they include ~200-300 tics of menu and cheat typing. E1M1 was run without
`DG_BOT_KILL` (it kills all 6 anyway) and, like E1M2, needs no plan file.

"Items" means every pickup in the level was touched. With `idkfa` ammo is full, and Doom leaves clips, shells,
medikits etc. on the floor when they would do nothing; the game's own item counter (bonuses, powerups) and
kill counter are at 100% in all nine levels. Items dropped by monsters are not counted.

`oracle/tools/botsearch.py MAP N KILL` runs N random settings of the `P_*` tunables in parallel and keeps the
fastest complete run; the scenarios are the winners.

## Episodes 2 and 3 (registered `DOOM.WAD`, scenarios `e2m1_clear` .. `e3m9_clear`)

All 27 `e?m?_clear` runs are frozen: `oracle/run.sh cheat [c|rust]` runs them, `full` does not (3:50 h of game time).
Episodes 2 and 3 need the registered `DOOM.WAD`
(`DG_FULLWAD`, default `~/Downloads/DOOM.WAD`) and are skipped without it.

| Level | Items | Kills | Exit tic | Time |
|---|---|---|---|---|
| E2M1 | 40/40 | 39/39 | 7540 | 3:35 |
| E2M2 | 147/147 | 75/75 | 34205 | 16:17 |
| E2M3 | 82/82 | 66/66 | 10851 | 5:10 |
| E2M4 | 103/103 | 65/65 | 31481 | 14:59 |
| E2M5 | 102/102 | 86/86 | 26248 | 12:29 |
| E2M6 | 123/123 | 81/81 | 32150 | 15:18 |
| E2M7 | 96/96 | 78/78 | 22671 | 10:47 |
| E2M8 | 34/34 | 1/1 | 5671 | 2:42 |
| E2M9 | 22/22 | 14/14 | 3800 | 1:48 |
| E3M1 | 23/23 | 16/16 | 2847 | 1:21 |
| E3M2 | 73/73 | 35/35 | 15917 | 7:34 |
| E3M3 | 78/78 | 44/44 | 15532 | 7:23 |
| E3M4 | 149/149 | 90/90 | 69223 | 32:57 |
| E3M5 | 120/120 | 63/63 | 34962 | 16:38 |
| E3M6 | 91/91 | 76/76 | 33683 | 16:02 |
| E3M7 | 72/72 | 32/32 | 13079 | 6:13 |
| E3M8 | 26/26 | 4/4 | 3733 | 1:46 |
| E3M9 | 65/65 | 74/74 | 16130 | 7:40 |

These runs are complete but, unlike episode 1, hardly optimised. They were recorded with successive versions of the
bot, so running today's bot with the same plan gives another (maybe incomplete) run; the scripts are what counts.

What episodes 2 and 3 taught the bot:

- The C renderer reads past the end of short wall textures (undefined memory), the Rust port draws black: a script that
  hits such a pixel is no fair reference (E3M3), record another run.
- Teleporters are edges of the path graph (front side only) with a high cost: they may be one way, finish the area first.
- Before a drop, search the way back; one way drops come last.
- Walk-over exits (52/124) are walls until everything is done. Crusher triggers too: once a crusher ran, its sector can
  never be moved by a floor switch again (E3M4).
- A switch line on its own door (63 etc. with the tag of its back sector) is a door, not a remote lever.
- A lift whose trigger is on its upper edge cannot be called from below; without a reachable trigger it is a wall.
- Another special line in front of a switch swallows `use`; use reaches 64 units, so stand closer than ~50.
- Monsters block at any height: a demon under a ledge stops you from dropping down.
- Give up on goals by total time spent, not per attempt, and sweep again before leaving.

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
  (turn only if error > ~4.5 deg, run if < 9) gave the best gain; strafe-diagonals and always-fast-turn made it worse
  (this is about the old controller; see `DG_BOT_FAST`).
- **Targets closer than ~28 units make the heading flip**; the log keys (`DG_BOT_VERB`, `DG_BOT_DUMP`,
  `DG_BOT_PROBE`) plus an overlay of the trajectory on the map PNG found most bugs quickly.
- Don't run two bots at once with the same output files; kill only your own processes.

## Plan files (`oracle/plans/`)

Whitespace separated tokens. `python3 oracle/tools/sectorgraph.py Doom1.WAD E1M3 [sector]` simulates the map at
sector level (sectors glued by two-sided lines; step <= 24 and headroom >= 56 make an edge; doors, lifts, moving
floors, keys) and prints the lines that must be triggered, in order (`PLAN` lines). The rest is written by hand.

- `N` trigger line N as soon as it is reachable without a drop.
- `T<trigger>:<line>:<x>,<y>:<tx>,<ty>` timed lift: from the staging point x,y run over the trigger line onto the
  lift behind `<line>` while it is down, on to tx,ty. Start *behind* the trigger so that it is crossed at full speed.
- `S@x,y;op;op..` walk to x,y, then do the ops (`S+` = only after items and monsters in reach are done):
  `gX,Y` drive, `rX,Y` run at full speed, `hX,Y` running jump onto a pillar, `uN` use line N,
  `w` wait until the floor stops, `fN` wait until the floor is >= N, `eN` wait until the floor is <= N, `zN` wait N tics.

| Level | What needed a manoeuvre |
|---|---|
| E1M3 | two secret lifts (165, 133) that only stay down ~115 tics after line 116, ~1200 units away |
| E1M4 | switch 614 raises a floor to a ledge: press, then be on it within ~24 tics |
| E1M5 | ledges at -32: lower the two cabinets (line 98), ride one up, hop off at -45; a 40 unit wide secret passage |
| E1M7 | the river: lower the pillar (line 187), ride it up, run off over the 80 ledge; hop to the 122 ledge |
| E1M8 | floor 2 rises when stepped on; the end room clears god mode, so `idbeholdv` is typed before the teleporter |
| E1M9 | five powerups on pillars: lift 3, then five running jumps |

## More lessons (E1M3 - E1M9)

- `mo->angle * 2 * M_PI` overflows 32 bits: every heading -> vector conversion was wrong for half of all angles.
- Run speed is 16.7 units/tic, the old controller averaged 3-7 because it stopped to turn. Choosing the
  forward/strafe key pair that best matches the wanted *velocity* needs no stop and brakes by itself.
- A monster within reach of a cell is not killable from it: ask for a line of sight (closed doors).
- Teleporter lines are obstacles, otherwise the path to something else ends in them.
- Repeatable lifts must be allowed again when nothing is reachable (`line_tried` is reset for them).
- Hold `use` for a few tics; a one tic press can be lost.
- Any other key event breaks a cheat sequence, stand still while typing.
- `DG_BOT_SECSTAT=<sectors> DG_BOT_WHY=<tic>` prints which sectors the grid search reaches.

## Whole episodes without cheats (`DG_BOT_NOCHEAT`, scenarios `episode1` .. `episode3`)

`oracle/run.sh episodes [c|rust]`, also part of `oracle/run.sh superfull`. One continuous recording per episode on "Hurt me plenty", from the pistol start of the
first level, secret level included, no key of any cheat. Every monster is killed and the game's item counter is full on
every level. Things the game refuses (health, armour or ammo is full) may stay behind.

| Episode | Monsters | Counted items | Tics | Time | First recording |
|---|---|---|---|---|---|
| 1 | 567/567 | 477/477 | 84531 | 40:15 | 64:46 |
| 2 | 505/505 | 243/243 | 109211 | 52:00 | 94:52 |
| 3 | 434/434 | 155/155 | 89250 | 42:30 | 72:24 |

Time per level (min:s, in playing order, with the screen between the levels):

- Episode 1: E1M1 1:58, E1M2 4:47, E1M3 5:18, E1M9 4:14, E1M4 4:06, E1M5 4:21, E1M6 7:02, E1M7 6:29, E1M8 1:56
- Episode 2: E2M1 3:29, E2M2 8:35, E2M3 4:17, E2M4 8:17, E2M5 8:05, E2M9 2:32, E2M6 7:38, E2M7 7:27, E2M8 1:35
- Episode 3: E3M1 1:25, E3M2 4:09, E3M3 4:49, E3M4 8:04, E3M5 6:45, E3M6 6:06, E3M9 4:55, E3M7 4:53, E3M8 1:20

Left behind although the game would have accepted it when the level ended: E2M5 3, E3M7 7. Nothing on the other levels.

Recording: `oracle/tools/episode.py EP OUTDIR`. A recording replays in a fraction of a second, so a checkpoint is just "replay
the recording up to here, then let the bot take over" (`DG_BOT_REPLAY`/`DG_BOT_FROM`). Each stretch of ~1000 tics is played
by N variants from each of the BEAM best states; when nearly all die the search goes back. The bot's memory (used lines, given
up items) goes along in a `.state` file: without it every checkpoint repeats the tour of all switches.

The last room of E1M8 (sector special 11: 20 damage per 32 tics, the level ends at 10 health) must be cleared in ~400 tics:
`DG_BOT_STOPEND=1 episode.py` selects for entering with 200/200, `endroom.py` searches in steps of 50 tics over position, target
order and weapon. The rocket launcher is what makes it possible.

What kept killing the bot: barrels beside it, standing in slime while waiting for something, medikits wasted at 95 health,
sliding into teleporters.

Bosses: the BFG and dodging. `shot_cost` predicts for 16 directions how close every shot in the air comes within 24 tics; with
it the cyberdemon of E3M9 died without a scratch. Fights with a boss need short stretches (`SEG=120 N=48 BEAM=8 STALE=40
HIST=300 BACKS=40`), everything else `SEG=1000 N=20 BEAM=5`. E2M8 and E3M8 end when the boss dies, so `boss_later` keeps the bot
from shooting it while there is something to collect.

The secret exit of E3M6 needs a running jump from a ledge onto a pillar: plan step `j<A*100+N>,<B>` runs forward and strafes at
the same time (the fastest Doom allows) in direction A for N tics, then B. Sliding along a wall cancels the speed towards it, so
the run-up must be diagonal.

What stalled the search: levers that can be used again and again (`P_TAIL` limits the time after the last counted item), and a
lever that is always "nearest" only until the next planning step (put it into `oracle/plans/nc_*.txt`).

### Making the runs faster

Every level is improved on its own and the levels are joined at the end.

1. Order: `oracle/tools/route.py` makes a short order for everything in a level from a finished run: the bot measures all
   walking distances and what can be reached before every key and lever. Corrections made by hand are in
   `oracle/plans/hand.json`.
   Playing it: `oracle/tools/slices.py` goes through the level in slices of 10 seconds, tries many ways to fight and move in
   each and goes on from the best few, measured by the lead over the run so far.
2. The way from the last counted thing to the exit: `oracle/tools/tailrand.py MAP N` tries random orders of what is left.
   `BASE=.. START=.. DEAD=..` does the same inside a joined episode, `MIN=health,armour` asks for a healthy end.
3. Joining: `oracle/tools/join.py EP DIR REC OUT BOT=.. SWEEP=1 HA=..`.

A level only replays if it starts in the state it was recorded in: random number position, weapon in hand, health and armour,
and enough ammo. The random numbers carry on from level to level, so each level gets an end that leads to the right position:
some shots into the air before the exit (`DG_BOT_SHOOT=T,N[,A,B]`; `DG_BOT_ENDS=t,count,span,jobs` tries thousands at once).

What went wrong when joining:

- Ammo is not part of the fingerprint. E2M5 came up 4 plasma cells short and lost its last baron, 6 minutes into the level.
  Its end was played again with what the player really has (+22 s), and so was E2M9 (+78 s).
- Keys held over a level change must go up or down 3 tics before the new level. One more event on its first tic delays the
  first step, and everything after it is different.
- The event log (`DG_BOT_EVENTS`, with `DG_BOT_EVHP=1` also ammo) of the level alone and of the joined run shows the first
  kill or item that differs. That is much quicker than looking at positions.

Settings for testing: `DG_BOT_START=MAP,HEALTH,ARMOUR` starts a level with the health it has in the episode, `DG_BOT_SKIP=x,y;..`
leaves items where they are, `DG_BOT_WATCH=SECTOR` logs every change of its ceiling, for doors that do not open.

What cost the most time: exits the bot stood in front of without using them (40 s on one level), ledges it tried to climb from
below, and running jumps without enough run-up.

## Doom II (`DOOM2.WAD`, medium, no cheats)

One continuous recording: MAP01..15, secret levels 31 and 32 (secret exits of 15 and 31), then 16..30. Every monster killed,
every counted item, every other item at least walked over (the bot's end report says `untouched=0`).
Ammunition is kept: the bot fires only when the game's aim trace finds a monster inside what the weapon can hit at that
distance (`d2_fire`), and takes the cheapest weapon that does the job (`d2_weapon`).

Per level, in play order:

1. record: `oracle/tools/episode.py d2 OUT BOT=.. FROM=<index> TO=<index+1>`; manoeuvres go into `oracle/plans/nc_mapNN.txt`;
2. order (when the way is bad): `oracle/tools/route.py mapNN REC START NEXT OUT BOT=.. WRITE=oracle/plans/nc_mapNN.txt`;
3. improve: `oracle/tools/improve.py OUT BOT=.. REC0=REC ONLY=<10+map>`;
   with `AT=from,to` it goes on only from moments between these tics of the level, to work on one bad stretch.
   The bot takes over in the middle of any recording: while it replays, `watch_replay` notes the items stood on (also the
   refused ones), the levers used or crossed and the way walked, and `after_replay` gives them to the bot as its memory;
4. replay in the plain headless binary and look at the path map for detours; remove them before recording the next
   level (everything later depends on where this one ends). Small pickups the route leaves out are the usual cause.
   A weapon or item refused because the player was full is fetched again once the level is clear: that is meant.

| Level | What needed a manoeuvre |
|---|---|
| MAP01 | rocket launcher: walk line 242 on a pillar: ride the lift (126) up and run off onto it |
| MAP02 | the lower south part (red key, secret) is only entered by a running jump from the east walkway into a window; sweep the room behind it before climbing on |
| MAP03 | the BFG stash in the pool is only reached by a strafe-running jump from the east walkway onto the pool ledge; a ledge item by a running drop; out of the pit on lift 40 (switch line 498). Known waste: about four minutes of the run loop at that lift |
| MAP04 | red key pillar: lower the neighbouring pillar by walking line 408, ride it up and walk across the narrow gaps; armour bonuses behind switch door line 216 |
| MAP05 | Blazing lifts; a scripted step for the plasma gun and the east room, and a running jump out of the water room |
| MAP06 | blue key pillar and its switch, then the far lift before it rises; jump from that lift to the ledge with the cells; red key platform; running jump into the north-west room, door line 914, and a walk past all its items (there is no second way in without another ride); super shotgun alcove |
| MAP07 | the four weapon pedestals are lowered by switches in the opposite corners: pressed on the way round once the monsters are dead (route stops used only from the last kill on; from the start they get the bot killed); `Rx` leaves out the BFG and the cells in the multiplayer start room in the far west: its only door (line 169) opens from the inside |
| MAP08 | yellow door: run over the trench to the island, afterwards press switch line 572 to raise it again; east maze: drop into the pit, call the lift (line 258), walk past all items before the teleporter; four backpacks behind blocking lines: push against them; red door: one run over the five sinking pillars, only once a single monster is left (`S=1`) |
| MAP09 | the pit: poison pit 56 and its lift 78 (switch line 19); the west gallery through doors 97/210..216; the rocket (-864,864) on ledge 73; the stimpack on lifts 42 and 35 by teleport line 533; the middle pit once (lift 52 by switch 8; manual doors 550, 587; lift 37 by line 584); the bonuses by line 614; the pain elemental of the NW pit killed by a step at door 360 and the pit items; exit line 609 by 574 and 613. Y list: 609 403 428 442 74 77 76 75 360 4 18 19 |
| MAP10 | the east demon cages: walk-over line 950-953 at (1664..1696,-128..-160) opens the cage (sector 62, tag 3), the demons follow `S@960,250;g960,250;g1400,-60;g1680,-100;r1680,-180;g1680,-100;z150`; lift 59 by walk-over line 946 (`u946,1`, wait, then the items at (0,-880) and (64,-880)); platform 101 via pillar 100 (`S@96,-280`, run to (96,60)); the two side closets by lines 915 (east closet, (-192,640)) and 921 (west closet, (-1024,640)), then the closets at lines 937 and 943; soulsphere: lift via line 590 and the north room by line 855; the east step `u999` at (2000,1600) (the invulnerability pickup) and then the poison basin items (-928,1792) and (-1408,1904) with the poison room lasting about 1050 tics; exit last. Found by a search from 141000 with the plan oracle/plans/nc_map10.txt (plan order: demons, items, poison), 15:19 (32172 tics) |
| MAP11 | start at the north-west bars (-285,1115) after the invisibility ledge (1052,412, run off the edge with `r1000,440;r930,520`); the suit (-208,1104); the rocket room by the red key route; the hall and its gallery: line 615 pressed from the west (168,2288), the bars 516/539 X-listed so the bot stays out of the hall trap; jumps from sector 48 (`j990,2592`); lifts 780 then 777 for the east side; the switch 827 last (`X827` until all is done). Owed items and monsters all taken: 49/49, 21/21. Recorded from joined tested pieces: 13:39 (28648 tics) |
| MAP12 | The Factory, from the MAP12 start with a pistol and 20 health. Plan `oracle/plans/nc_map12.txt`: the pit (item 54 stays in it), the south-west crates and medikit in one visit, the soldier room, the yard; 17:19 (36366 tics). |
| MAP13 | From tic 36366 of the part2 recording to tic 81678 (21:34). Plan `oracle/plans/nc_map13.txt`, resumed from `base/m13_done1.txt` at tic 69900: the tower lift 969 via the north (`l860`), the pyramid with red door 954 and lift 964, the blue door 1077, the roof jump through teleporter 389. |
| MAP14 | From tic 81678 of the part2 recording: the key plan (courtyard, tower window, walkway), the red door 1511 from the north, the bars switch 1500, the gate 1366 and the south, the blue key, the tower items, the blue door 811 and exit 1072 (0 monsters left). Plan `oracle/plans/nc_map14.txt` (= m14_full). 11:30 (24153 tics), from a search that had all kills and items, plus a short finish.
| MAP15 | From the MAP14 end at tic 105834 to tic 176350 of `part2_map12-15.txt` (33:34, 152/152, 8/8, 47 health, the secret exit to MAP31). Plan built from the tested steps: the red and yellow keys (north), the megasphere by a running jump, the spiral and the south-east fights, switch 1095 and the stairs, 1077, 1149, the blue key room (door 1158), the blue door 1560 and lift 8, the north group via 118 and the teleporter, and the exit `S=0@-416,-4200;g-416,-4256`. Untouched pickups (12) are listed in `oracle/doom2/README.md`. |
| MAP31 | From tic 176350 of `part2_map12-31.txt` to tic 191242 (7:05), 74/74, 64/64, 200 health, the secret exit (switch 552, after `X549 Y549 S@-4180,-1216;g-4262,-1216;u552`) to MAP32. Plan `oracle/plans/nc_map31.txt`. |
| MAP32 | From tic 191242 of `part2_map12-32.txt` to tic 196374 (2:27): ammo at (1024,5760), then the four Keens, then the exit block behind the moat by a long run-up through the south door (`S@448,7640;g448,7660;u166;...;u212;z5`, plan `oracle/plans/nc_map32.txt`). 15/15, 3/3, untouched 0, 200 health. |
| MAP16 | Courtyard (the rim monster, 5 pickups), pillars, the switch 230 shot, exit 776. From tic 196374 of `part2_map12-16.txt` to tic 222918 (12:38), 118/118, 5/5, untouched 0. Plan parts in `dbg/plans` (not in repo): `v2.txt`, `C5.txt`, `E1.txt`. |
| MAP17 | From tic 222918 of `part2_map12-17.txt` to tic 265890 (20:28): the blue key via switches 413, 449, 491 and the pit; the yellow key on lift platform 164 (`y2`); the top floor through lift 103 (`u927;l927`) and 119, then the exit over line 1289. 87/87, 112/112, untouched 0, owed 0, 74 health. Plans in `dbg/plans` (not in repo): `keep_c1.txt`, `g1.txt`. |
| MAP18 | From tic 265890 of `part2_map12-20.txt` to tic 291534 (12:13; search m18c 31748 tics, then improve.py from 31788 to 25644 tics). 127/127, 182/182, untouched 0, owed 0, 59 health. Plans in the search (`oracle/plans/nc_map18.txt`, empty). |
| MAP19 | From tic 291534 of `part2_map12-20.txt` to tic 344382 (25:10): the west wing (trees at y=1888/2016/2080, door 82, medikits behind it), the teleporters, blue and yellow keys, the pit (switch 732), the hub and north-east, the exit doors (1176, 1180, 1185). 164/164, 58/58, untouched 0, owed 0, 186 health. The trees at y=1888 were passed by creeping; the route is in the search best try (not in repo). |
| MAP20 | From tic 344382 of `part2_map12-20.txt` to tic 375682 (14:54), 51/51, 51/51, untouched 0, owed 0, 177 health. Searches up to the Cyberdemon and the Spider Mastermind, then steps: the ring and its soulsphere (`keep_m20_va1.txt`), the north-west building by teleporter 612 (`keep_m20_vb5.txt`), its arch-vile behind door 851 (`keep_m20_vc_7.txt`), and the rest in one plan (`nc_map20.txt`): the pit item by dropping in over line 206 and riding the pillar out (`l206`), switch 73 for the south closet, the radiation suit before the green armour (the poison floor would cost armour), four pedestals by running jumps from the catwalk, walking around the torches, and the exit. |
| MAP21 | Nirvana, from tic 16545 of the recording (after the pedestal). Plan `oracle/plans/nc_map21_tour.txt` (run it with `DG_BOT_REPLAY` on the recording up to 16545 and `DG_BOT_FROM=16545`): `Y17 Y18` keep the red-bar lines off so the bot does not walk at the bars, lake pillars 11/12/21/22/26 with `Y` lines kept off, the jump from pillar 26 onto sector 14 (`j32060,320` after `z30`), ledge 40 by the lake strip, ledge 15 by the gap at y 4030, red key lift 16 via line 303, teleporter 60 back to the mainland for the three medikits (walked over, not `Rx`: they are picked up by the bot's own goals), teleporter 42 into sector 29 by the blue and red bars (`u295`, `u206`), exit by `S@4040,5200;g4200,5330`. Result: exit tic 18333, owed 0, untouched 0 |
| MAP22 | The Catacombs, from tic 26200 of the MAP21-22 recording (after the first fights). Plan `oracle/plans/nc_map22.txt`: the middle-platform items (types 70, 54 medikit, 68), the bridge over sector 90 (switch 120), the ledge item 75 (-544,256), the lift 83 and the berserk pack (-560,752) by `u10;l10`, and the south room (`S@-660,-320`) before the exit. Result: exit tic 29310 (5:12), 41/41 kills, 7/7 items, owed 0, untouched 0. Waste: the trip back to the red skull room teleporter 411 at 3:43 to 4:40; shortcut tested (`g775,918;u406;z25;r860,920` from tic 24100) saves about 490 tics but leaves the medikit at (-32,160) owed unless picked up while damaged |
| MAP23 | Barrels o' Fun, from tic 43700 of the part3 recording (exit hall, 98 health). Plan `oracle/plans/nc_map23.txt` (from `base/m23_98.txt` at 43700, `DG_BOT_FROM=43700`): the bot waits beside the south door, then the three barrels at (896/928/960,-416) are shot with `a<x>,<y>` from (928,-240), and the first-aid trip (`S@-1000,3290` on) follows by the bot's own goals. `oracle/plans/nc_map23_exit.txt` (from `base/m23_B1.txt` at 45533): the last barrel at (1184,-320) is shot diagonally through the yellow door, then the exit. Result: exit tic 46606 (next 46650), 77/77 kills, 20/20 items, owed 0, untouched 0, 100 health. Waste: the start hall 2:03 (wandering), the island in the east 4:07 to 6:11 |
| MAP24 | Doom II MAP24 (red key, platforms, chasm), in the part3 recording (run to 98754, 24:49). Plan = the joins of the pieces `oracle/plans/nc_map24_MS1.txt` (megasphere chain from tic 85200), `nc_map24_tr1.txt` (island, south, east trips), `nc_map24_ya.txt` (west trips), `nc_map24_g2.txt` (the four open spots in one step), `nc_map24_i1.txt` (platform back step, (96,-3248), exit). Start states: the replay of `base/m24_done5.txt`; check.sh matches; 100/100, 49/49, untouched 0, 59 health. Not shortened: improve.py gave `levels []` on the recording (not investigated).
| MAP25 | Doom II MAP25 in the part3 recording (98754 to 121902, 11:01). Key route: lift 410 (X410 with the lift step, `dbg/plans/k1.txt`), teleporter 740/741 and the blue key, way out from the key, then m25e's best state, the megasphere north over the pillars (`n1`), exit ring by walking in (`q`). 91/89, 2/2, untouched 0, 128 health; check.sh matches. Plans in `oracle/plans/nc_map25_*.txt`. Not shortened: improve.py gives `levels []` on the recording. Waste left: the stand at (930,619) from 118930 to 119600 and three cave pickups at the end (q3 variant without them is not used). |
| MAP26 | Doom II MAP26 in the part3 recording (121902 to 161682, 18:56). Plan pieces: `oracle/plans/nc_map26_p03x.txt` (from tic 158815) and `nc_map26_af.txt` (from 161056). Start: the search from done/map25.txt at 121902, then the pedestal and pit steps (step A, step P), the teleporter 309 to the pedestal (sector 4) and the rest by geo tests. 53/53, 58/58, untouched 0, no owed item, 150 health; check.sh matches in the plain game. Not shortened: improve.py gives levels []. |
| MAP27 | Doom II MAP27 in the part3 recording (161682 to 220998, 28:14). 126 kills counted (raised monsters count again; 115 real), 92/93 items, 133 health, untouched 0, no monster alive. The one owed=1 item is type 60 at (-1664,1536), a computer area map: P_GivePower refuses a second one while the first is held, and its twin (-2080,-704) was taken, so nothing collectable is left. Built from search B's best try (base/m27_B3.txt), then `base/m27_D.txt`, empty plan (east room, base/m27_E), `keep_x5` (platform 182, ledge by switch 739), `keep_k8` from base/m27_F.txt@217727 (switch 727, open-hall fight). Steps: `Y684 Y685 Y216 Y232`, the hall crossings `keep_l2` (north) and `keep_n1` (south), `i745` (shot switch, bot_i). Not shortened: about 13000 tics of idling at line 684 (453..511,-752) and (455,-849); a re-run from 161700 with the early steps stalls at 34/115 (0/18), so the shortening did not work. |
| MAP28 | Doom II MAP28 in the part3 recording (220998 to 246654, 12:13 = 25656 tics). 78/78 kills, 25/25 items, 200 health and 200 armour at the exit, untouched 0, owed 0. Cut from the first complete MAP28 (28056 tics, base/m28_complete.txt, from m28_A_best) by improve.py (imp_m28, 40 min, W=12, bot_i, REC0 base/m28_complete.txt, accepted try 405). check.sh matches in the plain game. |
| MAP29 | Doom II MAP29 in the part3 recording (`base/m29_fn7.txt`, 246654 to 283266, 17:26, exit 283215, 86/86, 25/25, 79 health, untouched 0, owed 0; check.sh 29 matches). Known waste: about 3900 tics in 255000..258900, and a lap of 3700 tics for the four items that were touched while the bot was full.
| MAP30 | Doom II MAP30 in the part3 recording (`base/m30_final.txt`, 283266 to 286574, 1:34, exit after the brain dies, 6/0 kills (medium has no placed monsters; cube spawns only), 6/6 items, 93 health, untouched 0, owed 0; check.sh 30 matches). Solved as: the start room (no way back, see above), line 88 to (2880,352), the soulsphere (1888,32) on floor 0, line 46 up to floor 128, the soulsphere (3744,96), line 47 up to floor 256, the soulsphere (2720,-224), switch 40 raises the pillar; free fight without steps until the pillar is up; the ride with lines 41 and 43; one rocket at feet z 356..364 (F320..F328) takes about 105 of the brain's 250 hp, so three hits; a ledge jump after the first hit; the second and third ride by random search (`oracle/tools/m30search.py`). Plans: `oracle/plans/keep_m30_qa_6.txt`, `keep_m30_qc_5.txt`, `keep_m30_sb_128.txt`, `keep_m30_sc_43.txt`. |

### Runs that start on a later map

`DG_WARP=12 DG_START_HEALTH=20` (environment, read by `doomgeneric_headless.c`, so the plain game and the bot do the same)
starts on MAP12 on medium skill with a pistol, 50 bullets and 20 health. `episode.py` then begins with that map. A recording of such a
run only replays with the same two variables set. Doom II is played in three such runs: from MAP01, MAP12 and MAP21.

## Rocket op F<z> (MAP30 pillar shots)

`F<z>` fires one rocket with the rocket launcher (key 5, the BFG is 7) when the feet are at z or higher, and z <= 376. The bot holds the angle at the opening in front of the Boss Brain (aim at (2880,1700), tolerance 1.1 degrees (the bot cannot turn more finely than about 1.06 degrees)), does not move, holds KEY_FIRE until the rocket ammo falls by one, then the op is done. Time out after 700 tics. Log lines `rocket op F<z> fired at z=...`, `missed` or `timed out`; `brain hp=` is printed to stderr and at the end of the output. Use F320..F328 on the pillar: one rocket takes about 105 of the brain's 250 hp, so three hits are needed.

MAP30 start room: the start room (around (2848,-928)) has no way back. The only teleporter landing is (2880,352) (line 88), and no lift moves the start room. The four shell boxes (2944,-800) and the weapons (2784,-928), (2912,-928) are therefore not owed, provided the bot was full on leaving.


`oracle/tools/m30search.py`: the random search for the MAP30 rides (second and third hit), used next to `improve.py`.
