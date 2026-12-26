# Deviations from vanilla

Where the Rust port behaves differently from the original C code (doomgeneric, tag `c-reference`), and why. The oracle scenarios were
bit-identical, so all of this is outside of them. Vanilla bugs that are kept are marked in the code with
"vanilla bug, kept".

## Playing

- **Savegames** (`engine/src/game/savegame.rs`, `sim/src/saving.rs`) have a format of their own (a `D2RS` header and the state of the simulation). Files
  from vanilla or from builds with another `FORMAT` show as empty slots. What a savegame keeps and loses is the same as
  in vanilla. There is no limit of 180 KB, a damaged file is rejected before anything is loaded, and descriptions are
  stored as typed.
- **`-loadgame`** with a slot that is empty or cannot be read says so on the console and starts as without it. Vanilla
  skipped the title and crashed.
- **Fast monsters** (`sim/src/info.rs`): the speed follows from the skill and `-fast`. Vanilla edited its tables when a game
  started, and halved the durations of the demon again at every new game with `-fast`.
- **`idmus`** with a number that names no track (such as `idmus00`, or characters that are not digits) says "IMPOSSIBLE
  SELECTION". Vanilla looked outside of its table for some of them. So does a number whose music the WAD lacks: versions
  before Ultimate Doom take the digits for a track of Doom II in Doom as well, and vanilla ended with an error.
- **Shift** counts as held until it is released, even if the front end reports several presses for it.
- **Intermission** (`menus/src/intermission.rs`): the players, the mode and the frags stay as they were at the end of the level.
  Vanilla looks at them in every tic, so a player who leaves vanished from the table, and a net demo that ends there
  showed the table for one player for a moment.
- **Finale**: the monster that is shown last forgets its shots when the finale starts anew.
- **Player's death with the automap open**: the map closes right after the tic, not in the middle of it.
- **`-testcontrols`**: the box with the speed of the mouse is gone (this port has no mouse yet), and quitting ends the
  program. In doomgeneric only the function that shows ENDOOM ends it, and that one does nothing in this mode.
- **`-setmem`**, `-mb`, response files, configuration files and the ENDOOM screen do not exist. The configuration files
  were not read or written by doomgeneric either.
- **Messages** that are longer than vanilla's buffers are cut off between two characters. The last line of a question in
  the menu that is longer than 79 characters is cut off instead of continued on another line; vanilla has none.
- **Console output**: no progress dots and no lines about the frame buffer. Errors in data files have texts of their own.

## Broken or unusual WADs

Vanilla reads whatever is in memory behind an array. The port does this instead:

- Reads past the end of a lump, a texture, a sprite or a flat give 0.
- A map that refers to a vertex, side, sector, line or seg it does not have ends the game with an error. The exception is
  a seg whose back side does not exist: it gets the sector that vanilla read from address 0 of DOS.
- A `REJECT` lump that is too short is padded with the words that followed it in vanilla's memory; past those it rules
  out nothing. A list of the block map that has no end stops at the end of the lump.
- A demo without an end marker stops at its end. A demo that cannot be played is reported by name.
- A WAD without a complete header is "not a WAD"; its directory ends where the file ends.
- Lump names that fill all 8 bytes end there. This only changes texts of errors.
- An animation, a sprite or a texture that is not complete ends the game with an error that names it.

## Limits

- There is no zone memory, so nothing runs out of it, and no lump is thrown out and loaded again.
- A removed thing stays readable until the next level. Vanilla reused its memory, so a `target` could suddenly be another
  thing. Without a target, a Mancubus does not fire, a BFG ball has no rays, the fire of an
  Arch-vile stays where it is, and a cube of the boss brain disappears (after loading a savegame, which does not keep
  targets). Vanilla took a thing at (0, 0, 0) instead.
- Intercepts, special lines crossed in one move, and the spots the boss brain spits at have no limit. Vanilla
  overwrote other variables when there were too many intercepts or special lines; nothing of that happens here.
- The smoke of a revenant's missile always looks the same. In vanilla it looked like that of a punch if the last attack of
  anybody was one.
- The 3D view has no limits for planes, walls, openings, sprites and solid columns. Vanilla left out what was too much, ended
  with an error ("no more visplanes"), or wrote past the end of an array.
- Vanilla's limits for platforms, ceilings, scrolling walls and buttons are kept, as they are part of the game. Where vanilla
  ends with an error, the port panics with a similar message.
- With `-scale 2` or more, things that are too far above or below the view for 32 bits stay where they are; vanilla can
  show them at the wrong end.
  Floors are exact, while vanilla cuts off so much of its steps that the end of a long row is off by some pixels.
- Using a door by hand whose sector is moved by something else: vanilla writes into the mover as if it were a door. The
  port does the same for platforms and ceilings, where this has an effect (`turn_round` in `sim/src/doors.rs`).

## Pictures

- **Walls seen edge-on** (`texture_column` in `first_person/src/walls.rs`): rounding can put a column a bit beyond the end of the
  half turn in front. Vanilla then read past the end of its table of tangents and showed another column of the texture. The
  port takes the last tangent. Four hashes in `oracle/` were made anew for this. They differ from C in a pixel on these tics:
  `levels` 2361, `episode1` 3462, `doom2_part2` 179363, 202148, 202151 and 286987, `doom2_part3` 17786.

## Changes to the C reference

- **Last row of a wall column** (`R_GetColumn`, `R_RenderSegLoop`): rounding can read one byte past a column. For the last
  column of a composite texture that byte is in the header of the next memory block, so a pixel depended on the layout
  of the memory (E1M5 in the title demos, tic 2217, pixel (288,110)). C and Rust both read 0 there now;
  `oracle/demos.sha256` was made with the fixed C program.
