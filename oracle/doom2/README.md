# Doom II recordings (medium, no cheats)

Key events for `DG_INPUT` of the plain headless game (`DOOM2.WAD` is not in the repo). Every monster is killed; how they
were made is in [../BOT.md](../BOT.md). They are not oracle scenarios yet.

| File | Levels | Time | Kills | Counted items |
|---|---|---|---|---|
| `part1_map01-08.txt` | MAP01 to MAP08, one run | 1:52, 2:54, 4:05, 3:49, 7:35, 9:04, 2:03, 10:00 | 19, 70, 56, 38, 89, 90, 12, 109 (all) | 9, 20, 9, 34, 3, 17, 6, 6 |
| `map12.txt` | MAP12, own start | 20:25 | 65/65 | 5/5 |
| `map21.txt` | MAP21, own start | 8:45 | 84/84 | 18/18 |

`map12.txt` and `map21.txt` start with a pistol and 20 health and only replay with that start:

    DG_WARP=12 DG_START_HEALTH=20 DG_NORENDER=1 DG_TICS=43000 DG_INPUT=map12.txt DG_POS=pos.txt doomgeneric_headless -iwad DOOM2.WAD

These are the best versions of 2026-12-25. MAP09 is not recorded yet, and MAP12 and MAP21 are still being optimised.
