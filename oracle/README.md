# Oracle scenarios

`oracle/run.sh <quick|full|superfull|episodes|playthrough> [c|rust|rust2x|rust3x|rust4x|update]` runs input scripts (`oracle/<name>.txt`, format in the header of
`doomgeneric/doomgeneric/doomgeneric_headless.c`) for `oracle/<name>.tics` tics and compares the sha256 of the
per-frame trace (frame hash + reduced game-state hash) with `oracle/<name>.sha256` (generated from the C reference).
`SCEN="levels cheats" oracle/run.sh full rust` runs only some scenarios of the set.

`run.sh play` plays all of these in the Rust port without drawing the 3D view (`DG_NORENDER=1`): 9 hours of game time in about
a minute. It compares the states with `<name>.play.sha256`, which was made from runs with pictures that matched C, and the
sounds with `<name>.sound.sha256`. Run it for every change.

`superfull` is `full` plus `episodes`: the three episodes played from start to end without cheats (every monster, every
counted item, 134 minutes of game time; see [BOT.md](BOT.md)). Use it for big changes, `full` for everything else.

The reduced state (`oracle_state.c` / `game/oracle.rs`) is a small stable subset: game state, map, level time, RNG
indices, number of live mobjs, and per player the mobj position/momentum, health, armor, weapons, ammo, powers,
cards and counters. It deliberately does not walk every mobj, so the engine may store mobjs any way it likes.

Sound is not part of that trace. The Rust runner writes every sound and music command with its time to `DG_SOUND=f`,
and `run.sh ... rust` compares it with `<name>.sound.sha256`. The C reference has no such trace: the hash is from the
Rust port itself (`run.sh ... update-sound`), so it finds changes, not old mistakes.

`run.sh ... rust2x` runs the Rust port with and without `-scale 2`, `rust3x` and `rust4x` with 3 and 4. The hashes of the state and the sounds have to be the
same; the pictures are not compared.

Authoring aids: `DG_EVENTS=f` (map changes, damage, kills, death), `DG_POS=f` (per frame: tic, x, y, angle, health,
kills, items, secrets of the console player), `DG_DUMP=f.ppm` (last frame). `oracle/probe.sh <scenario> [c|rust]` runs
one scenario in a scratch dir with all of them (outputs in `$PROBE`, default `/tmp/probe`).

## Recorded / hand written
| name | tics | covers |
|---|---|---|
| quick | 900 | first part of the recorded run |
| full | 11600 | user recording E1M1 -> E1M2 -> death |
| saveload | 4300 | menu save, walk, load |
| weapons | 900 | idkfa/iddqd, every weapon |
| demos | 1200 | the three attract-mode demos |
| ui | 952 | options/help screens, automap, HUD toggles, quit prompt |

## Generated (`oracle/gen.py [name...]`, deterministic, seeded)
`gen.py` writes `<name>.txt/.tics`; afterwards `SCEN="<name>" oracle/run.sh full update` writes the sha256 from C.
All of them start with a new game (4x enter in the menu), type cheats key by key (3 tics per char), and run
under 25 s of C time each.

* **levels** (8512 tics): `idclev1<m>` for E1M1..E1M9, each with `iddqd`+`idkfa`, then an 800 tic seeded random
  walk (forward/run, turn, strafe, fire, weapon changes 2-5, use pulses every ~25 tics) with real clipping, so doors,
  lifts, switches, line/sector specials, damaging floors and the monsters near the path are exercised.
  C events: 9 map loads, 16 kills in total (god mode, so no damage lines).
* **monsters** (11147 tics): per map `idclev`, `iddqd`, `idkfa`, `idspispopd` (noclip), then a tour from monster to
  monster (positions from the map's THINGS lump, skill 3): turn, fly (physics simulated in gen.py), rocket launcher
  and chaingun bursts while turning. Noclip means no line crossing; that is what `levels` is for. 3/1/2/5/3/10/2/5/11
  kills per map (E1M1..E1M9, 42 total): the noise wakes distant monsters only partly, more would need real
  navigation.
* **finale** (5914 tics): `idclev18`, god+all weapons+noclip, closed-loop flight (gen.py re-runs C to read the real
  position, see `real_state`) to the Barons' arena, clipping back on, walk over the W1 lines that open the Baron
  closets, rockets + chaingun until both Barons die (`A_BossDeath`, floor tag 666 lowers), stairs switch (S1 build
  stairs), then noclip into the exit sector (special 11: removes god mode, damages, exits when health <= 10), the
  episode-1 end text (typed out, enter skips pages) and the shareware order screen.
* **cheats** (4468 tics): `idspispopd` x2, `idclip` (not in shareware), `iddqd` x3, `idfa`, `idkfa`, `idchoppers`,
  `idbehold` + `v s i r a l` and an invalid letter, `idbehold` alone (menu text), `iddt` x3 (automap), `idmypos`,
  `idmus` with illegal numbers, partial/aborted/interleaved codes, `idclev` 15, 29, 10, 00, 19, 11. Valid `idmus`
  numbers are not used: with the Doom 1.9 emulation the cheat loads Doom II music (`D_RUNNIN`...) and the shareware WAD
  has none, so C stops with `W_GetNumForName: d_runnin not found!` (vanilla 1.9 bug).
* **saveload2** (2748 tics): E1M4 with monsters, no god mode: F6 quicksave (slot picker + name), F6 overwrite, F9
  quickload, F9+n, F2/F3 menu save and load in slot 3, F7 end game (n and y -> title), new game on skill 2, F9.

## Doom II (need DOOM2.WAD, not in the repo)
* **doom2_demos**: the attract-mode demos of Doom II (no input).
* **doom2_viles** (`gen.py doom2_viles`): MAP14 and MAP16, Arch-viles raising the monsters just killed.
* **doom2_part1** to **doom2_part3** (`oracle/run.sh playthrough`, not in `full`): all 32 levels without cheats on "Hurt me
  plenty", every monster and every item. Parts 2 and 3 start on MAP12 and MAP21 with a pistol and 20 health (`DG_WARP`,
  `DG_START_HEALTH`). The recordings are in `oracle/doom2/`.
  The five tics in `doom2_part2.garbage` are compared without the picture: C draws one pixel there from memory behind a texture.

## Rust status
All scenarios are identical to C. `docs/DEVIATIONS.md` lists what differs outside of them.

## Fast authoring: `DG_NORENDER=1`
The C headless build (and the `DG_BOT` autopilot build) skips all drawing and the per-frame screen hash when
`DG_NORENDER` is set. Gameplay is bit-identical to a normal run (compare `DG_POS` tic by tic), but the state hash in
`DG_TRACE` differs (the screen melt and other drawing consume `M_Random`, which is part of the hash), so never use
it to generate or check `.sha256` files. Speed: a 26300 tic E1M2 run takes 23.5 s normally and 0.14 s with
`DG_NORENDER`; the E1M2 bot run drops from ~100 s to ~10 s with an identical recorded script. Replaying a recorded
prefix is therefore as cheap as loading a savegame (use `DG_BOT_REPLAY`/`DG_BOT_FROM` to hand over to the bot at a
tic); vanilla savegames are not exact anyway (they drop monster targets and the RNG index).
