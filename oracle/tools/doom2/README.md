# Tools of the Doom II playthrough

What was used to find and check the recordings in `oracle/doom2/`. They are working tools: they need `~/Downloads/DOOM2.WAD`, a built bot
(see [../../BOT.md](../../BOT.md)), and Python with numpy and Pillow for the pictures.

**Folder of a part.** The shell scripts run in the folder of a part, which holds the bots (`bot_b`; another one with `BOT=bot_i`), `run/`,
`done/`, `base/`, `dbg/plans/`, and `part.env` with the start of the part: nothing for part 1, `DG_WARP=12` and `DG_START_HEALTH=20` for part 2,
`DG_WARP=21` and `DG_START_HEALTH=20` for part 3.

| Script | What it does |
|---|---|
| `check.sh MAP RECORDING` | replays in the plain game and in the bot, compares both, draws the path map |
| `geo.sh MAP REC TIC TICS PLAN TAG` | resumes a recording with a plan; the quickest way to test an idea |
| `full.sh`, `cont.sh`, `round.sh`, `window.sh` | search a level, its rest, or parts of it, and improve the fastest runs |
| `first.sh`, `try.sh`, `branch.sh`, `level.sh`, `redo.sh` | single attempts and single levels |
| `plan.sh PART NAME` | one plan out of `oracle/doom2/plans_partN.txt` |
| `balance.py` | shares free CPU threads between searches (`CPUS` next to the folders of the parts) |
| `best.py`, `besttry.py`, `miles.py`, `late.py`, `untouched.py` | pick runs and find lost time |
| `box.py`, `secat.py`, `sectors.py`, `specs.py`, `lines.py`, `nb.py`, `nbr.py`, `adj.py`, `near.py`, `secinfo.py`, `levers.py` | look things up in a level |
| `reach.py`, `front.py`, `chain.py`, `sectorgraph.py` | where one can walk |
| `pathmap.py`, `mapdraw.py`, `zoom.py`, `overlay.py`, `planmap.py`, `routemap.py`, `wadmap.py` | pictures |

`once/` holds scripts written for a single problem of one level, with its numbers in them.
