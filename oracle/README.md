# Oracle scenarios

Key scripts that are played by `doom-headless`. A script (`<name>.txt`) runs for `<name>.tics` tics, and the sha256 of
what happens has to stay the same:

| file | hash of |
|---|---|
| `<name>.sha256` | every frame: tic, hash of the picture, hash of the reduced state of the game |
| `<name>.play.sha256` | the same without the pictures |
| `<name>.sound.sha256` | every sound and music command with its time |

`oracle/run.sh play` checks states and sounds of all scenarios without drawing the 3D view: 9 hours of game in about a
minute. Run it for every change. `oracle/run.sh full` draws, and is for changes to pictures; `superfull` and `playthrough` draw
the long recordings too. `SCEN="levels cheats" oracle/run.sh full` runs only some scenarios of a set, and
`oracle/diff.sh <name> [commit]` shows the first frame that differs from an older version.

The pictures and states were identical to the original C code (since then a pixel changed on seven tics, see
[DEVIATIONS](../docs/DEVIATIONS.md)), which is in the tag `c-reference`, with the bot that played
the long recordings, its tools and its plans. The sounds were never compared with C: their hashes find changes, not old mistakes.

The reduced state (`engine/src/game/oracle.rs`) is a small stable subset: game state, map, level time, RNG
indices, number of live mobjs, and per player the mobj position/momentum, health, armor, weapons, ammo, powers,
cards and counters. It deliberately does not walk every mobj, so the engine may store mobjs any way it likes.

`run.sh ... 2x` (`3x`, `4x`) runs with and without `-scale 2`. States and sounds have to be the same; the pictures are not compared.

## Key scripts
Lines of `<tic> <down|up> <key>`, sorted by tic; `#` starts a comment. An event is delivered before the command for `<tic>` is
built. `<key>` is a name (up, down, left, right, fire, use, strafel, strafer, enter, escape, tab, space, backspace, shift, ctrl,
alt, f1 to f12), a single character, or a number (decimal or 0x..). `rust/headless/src/main.rs` lists the environment variables.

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
The scripts of `levels` and `saveload2` are older than a fixed order of the keys released in the same tic. The game takes one
released key in each tic, so with the order of today they play differently and need new hashes: only make them anew for a reason.

`gen.py` writes `<name>.txt/.tics`; afterwards `SCEN="<name>" oracle/run.sh full update` and `... play update` write the hashes.
`finale` plays with `doom-headless` while it is made, so build that first (`cargo build --release` in `rust/`).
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
* **finale** (5914 tics): `idclev18`, god+all weapons+noclip, closed-loop flight (gen.py plays the script so far to read the real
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
