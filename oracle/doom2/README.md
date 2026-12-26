# Doom II recordings (medium, no cheats)

Key events for `DG_INPUT` of the plain headless game (`DOOM2.WAD` is not in the repo). Every monster is killed; how they
were made is in [../BOT.md](../BOT.md). They are the oracle scenarios
`doom2_part1` to `doom2_part3` (`oracle/run.sh playthrough`).

| File | Levels | Time | Kills | Counted items |
|---|---|---|---|---|
| `part1_map01-11.txt` | MAP01 to MAP11, one run | 1:52, 2:54, 4:05, 3:49, 7:35, 9:04, 2:03, 10:00, 19:44, 15:19, 13:39 | 19, 70, 56, 38, 89, 90, 12, 109, 123, 152, 49 (all) | 9, 20, 9, 34, 3, 17, 6, 6, 47, 100, 21 |
| `part2_map12-20.txt` | MAP12 to MAP20, one run from the MAP12 start (order MAP12, 13, 14, 15, 31, 32, 16, 17, 18, 19, 20; complete) | 17:19, 21:34, 11:30, 33:34, 7:05, 2:27, 12:38, 20:28, 12:13, 25:10, 14:54 | 65/65, 84/84, 72/72, 152/152, 74/74, 15/15, 118/118, 87/87, 127/127, 164/164, 51/51 | 5/5, 61/61, 3/3, 8/8, 64/64, 3/3, 5/5, 112/112, 182/182, 58/58, 51/51 |
| `part3_map21-30.txt` | MAP21 to MAP30, one run from the MAP21 start (complete) | 8:45, 5:12, 8:14, 24:49, 11:01, 18:56, 28:14, 12:13, 17:26, 1:34 | 84/84, 41/41, 77/77, 100/100, 91/89, 53/53, 126/115, 78/78, 86/86, 6/0 | 18/18, 7/7, 20/20, 49/49, 2/2, 58/58, 92/93, 25/25, 25/25, 6/6 |

`part2_map12-20.txt` starts with a pistol and 20 health (MAP12); `part3_map21-30.txt` starts with a pistol, 50 bullets and 20 health (MAP21), and only replays with that start:

    DG_WARP=12 DG_START_HEALTH=20 DG_NORENDER=1 DG_TICS=375688 DG_INPUT=part2_map12-20.txt DG_POS=pos.txt doomgeneric_headless -iwad DOOM2.WAD

These are the best versions of 2026-12-25. MAP12 ends at tic 36366 and MAP13 at tic 81678 (21:34 on MAP13), MAP14 at tic 105834 (11:30 on MAP14), MAP15 at tic 176350 (33:34 on MAP15), MAP31 at tic 191242 (7:05 on MAP31, the secret exit to MAP32), MAP32 at tic 196374 (2:27 on MAP32), MAP16 at tic 222918 (12:38 on MAP16), MAP17 at tic 265890 (20:28 on MAP17; untouched 0, owed 0), MAP18 at tic 291534 (12:13 on MAP18), MAP19 at tic 344382 (25:10 on MAP19, 164/164, 58/58, untouched 0, owed 0, 186 health), 59 health, owed 0; the exit block is reached by a long run-up through the south door after the Keens are dead; 12 pickups are left untouched: (2256,-2784), (1824,-2704), (1792,-2768), (-336,-3392), (1376,-3808), (-624,-208), (-624,-160), (-816,-2704), (-896,-2704), (160,-128), (16,-160), (-416,-288); the reasons were not tested one by one), in the same run. MAP20 ends at tic 375682 (14:54, 51/51, 51/51, untouched 0, owed 0, 177 health). MAP21 to MAP23 are in the part3 run (replay with DG_WARP=21; MAP22 ends at tic 29310, MAP23 at 46650).

`plans_part1.txt` to `plans_part3.txt` hold every plan tried on the way, good or not; the tools are in [../tools/doom2](../tools/doom2/README.md).
