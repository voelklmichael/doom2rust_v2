# Rust port

Doom in safe Rust, made from the C sources of doomgeneric (tag `c-reference`) and frame-identical to them (`../oracle`).
`../docs/DEVIATIONS.md` lists what differs.

| crate | what it is |
|---|---|
| `wad/` (`doom-wad`) | The data files: a directory of named lumps. |
| `sim/` (`doom-sim`) | The simulation: level, things, monsters, weapons, doors and other movers. Commands of the players go in. It knows no files, clock, screen or sound. |
| `pictures/` (`doom-pictures`) | Textures, flats, sprites and the font, and the canvas for menus and other flat screens. |
| `input/` (`doom-input`) | Keys and other events, which key does what, and codes that are typed. |
| `first_person/` (`doom-first-person`) | The original view: the 3D picture, the status bar and the automap. |
| `menus/` (`doom-menus`) | What is shown over the level or between levels: menu, messages, title, intermission, finale. What they want from the game they return as requests. |
| `engine/` (`doom-engine`) | The program: it runs the simulation, hands out the input, and puts frames together. No I/O of its own. |
| `cli/` (`doom-cli`) | Makes the engine's `Config` from a command line. |
| `headless/` (`doom-headless`) | The runner of the oracle: scripted input, hashes of frames and state (`DG_TICS`, `DG_INPUT`, `DG_TRACE`, `DG_DUMP`). |
| `audio/` (`doom-audio`) | `no_std` sound for the engine's `SoundCmd`s: a mixer, and a MUS player on an emulated OPL2 (`oplon`) with the `GENMIDI` bank of the WAD. `examples/mus2wav.rs` turns a lump into a WAV. |
| `xbrz/` (`doom-xbrz`) | Makes pixel art larger with smooth edges, by the rules of xBRZ. |
| `level_3d/` (`doom-level-3d`) | What the two views in 3D share: the level in handy numbers, textures, shapes, and models that move. |
| `third_person/` (`doom-third-person`) | The level from above, with a HUD and a mouse that walks and shoots. It only reads the simulation, and does not know the engine. |
| `view/` (`doom-view`) | What the window or the canvas shows: the frames of the engine, or a view in 3D with them over it. |
| `first_person_3d/` (`doom-first-person-3d`) | The level through the eyes of the player in real 3D, for the styles other than the original. It only reads the simulation, too. |
| `gl/` (`doom-gl`) | Drawing with OpenGL 3.3. All unsafe code but one line is in here. |
| `sdl/` (`doom-sdl`) | The game in a window, with both views in all three styles (needs libsdl2-dev and OpenGL 3.3). |
| `wasm/` (`doom-wasm`) | The game in the browser. |

## Playing

    cargo run --release -p doom-sdl -- -iwad Doom1.WAD

The window can have any size; the picture is shown in 4:3 and all of its rows are equally high.

Arrows move and turn, Ctrl fires, Space uses, Shift runs, Alt (or `,` `.`) strafes, Tab shows the map, Esc opens the menu.

V switches at any time between the first person and the view from above (`-third` starts there). T switches the style of both:

| `-style` | |
|---|---|
| `original` | The pictures of the WAD with their pixels. In the first person this is the original picture. |
| `upscaled` | The same pictures, made four times larger with xBRZ: walls, floors, monsters, items, weapons, the status bar and the menus. It needs no other files. |
| `hd` | Models of monsters, and new pictures of walls, floors and weapons, as far as the `-textures` folder has them. The rest is upscaled. |

The style at the start is `original`, or `hd` with a `-textures` folder. In the last two, the first person fills wide windows.

In the view from above the mouse plays too:

| | |
|---|---|
| left button | walk to a spot (held: follow the mouse), attack an enemy, select a weapon in the HUD, start again after death |
| right button | turn to the mouse and shoot |
| middle button | drag to turn and tilt the camera, which always looks at the player |
| wheel | move the camera nearer or farther |
| Q, E | turn the camera in steps |

`-textures <folder>` has the pictures and models for `hd`; [third_person/tools](third_person/tools/README.md) builds them. `-fullscreen` does what it says.

`-scale 2` draws the original picture of the level with twice as many pixels in both directions, `3` and `4` with even more. The game stays the same, and so do the menus,
the status bar and the automap. The default is the original picture.

### In the browser

`wasm/build.sh` builds `wasm/web/pkg`. Serve `wasm/web` (e.g. `python3 -m http.server -d wasm/web`), open the page, and give it a
WAD by drag-and-drop or with the button. It plays like the desktop version: both views, all three styles, and the mouse. Also
W and S walk, A and D strafe, and Q and E turn in the first person; keys count by their place, not by the layout.

For `hd`, give it the `-textures` folder as well, or a zip of it: `wasm/pack.sh <folder> <out.zip>` makes one with only what
the game uses. The page reads a file when the game asks for it; nothing is uploaded. It needs WebGL2, a keyboard and, for
`hd`, a computer that has memory to spare; it was tried in Chromium.

`index.html?scale=2` does the same as `-scale 2`.

## The engine

`Engine::new(host, config)`, then `Engine::tick()`. Files, console, clock, input, video and sound go through the `Host`
trait (`engine/src/host.rs`).

| folder | what is in it |
|---|---|
| `game/` | Main loop, what the program is showing, demos, input, savegames, which game it is |
| `ui/` | How a frame is put together, what the menu and the other screens cause, cheats |
| `sound/` | Which sounds play how loud; the front end mixes them |

All crates that `engine` uses are `no_std` + `alloc`, as it is itself. All crates but `gl` and `sdl` have `forbid(unsafe_code)`.

A view that the host draws gets a `LevelScene` from `Engine::level`, and can only read it. The engine's frame is then an overlay: messages and
the menu, and nothing where the level is. What a pointing device wants goes to `Engine::steer`, which turns it into the usual commands.

- `GameState` owns everything. The simulation gets a `Sim`: the `World`, the rules of the game, the
  `cues` for sounds, and `requests` for what others have to do (a new level, a finished one, closing the map).
- Things and parts of the level are named by handles that index the world: `g.world[mo]`, `g.world[player]`,
  `g.world.level[line]`. A handle may be of an earlier level; `Thinkers::get` returns `None` for those.
- Do not keep a copy of a field across a call that may change it. `try_move`, `set_mobj_state`, `damage_mobj`,
  `change_sector` and every action can change any thing.

## Rules for changes

- The behaviour stays identical. The order of random numbers, sounds and thinkers matters, and so do the vanilla bugs
  that are kept. What cannot be avoided goes into `../docs/DEVIATIONS.md`.
- Every commit passes `oracle/run.sh play` (about a minute). Changes to pictures also pass the scenarios that cover it, e.g.
  `SCEN="levels monsters" oracle/run.sh full`; the whole `full` runs before a merge, at most once an hour.
  - monsters, movers, lines: `levels`, `monsters`, `demos`, `doom2_viles`
  - weapons, pickups, cheats: `weapons`, `cheats`
  - menu, automap, status bar: `ui`; intermission and finale: `finale`; savegames: `saveload`, `saveload2`
- `oracle/run.sh full 2x` (or `4x`) checks that `-scale` changes nothing but the picture. It runs after changes to `first_person/`.
- "Same frames, but other sounds" is a failure too. Do not use `update` to get rid of it.
- A change to a type that `sim/src/saving.rs` stores needs a new `FORMAT`.
- No `from`, `into` or `try_from` in place of an `as` cast: fix the declared type.
- Parameters and fields that multiplayer needs stay.
- No `unsafe` outside of `gl/`, no new dependencies, no warnings, `cargo fmt`.
