# Doom II recordings (medium, no cheats)

Key events for `DG_INPUT` of the plain headless game (`DOOM2.WAD` is not in the repo). Every monster is killed; how they
were made is in [../BOT.md](../BOT.md). They are not oracle scenarios yet.

| File | Levels | Time | Kills | Counted items |
|---|---|---|---|---|
| `part1_map01-09.txt` | MAP01 to MAP09, one run | 1:52, 2:54, 4:05, 3:49, 7:35, 9:04, 2:03, 10:00, 19:32 | 19, 70, 56, 38, 89, 90, 12, 109, 123 (all) | 9, 20, 9, 34, 3, 17, 6, 6, 47 |
| `map12.txt` | MAP12, own start | 17:19 | 65/65 | 5/5 |
| `part3_map21-23.txt` | MAP21 to MAP23, one run from the MAP21 start | 8:45, 5:12, 8:14 | 84/84, 41/41, 77/77 | 18/18, 7/7, 20/20 |

`map12.txt` starts with a pistol and 20 health; `part3_map21-23.txt` starts with a pistol, 50 bullets and 20 health (MAP21), and only replays with that start:

    DG_WARP=12 DG_START_HEALTH=20 DG_NORENDER=1 DG_TICS=36500 DG_INPUT=map12.txt DG_POS=pos.txt doomgeneric_headless -iwad DOOM2.WAD

These are the best versions of 2026-12-25. MAP09 is not recorded yet, MAP12 ends at tic 36366 with the pit item (54) left in the sealed pit, as the only item not taken. MAP21 to MAP23 are in the part3 run (replay with DG_WARP=21; MAP22 ends at tic 29310, MAP23 at 46650).
