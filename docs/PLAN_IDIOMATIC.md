# Making the port idiomatic

The port has no `unsafe`, Rust names, enums and bitflags. What still reads as C is how state is reached
(`g.world.thinkers[mo].x` in every line) and where behaviour lives (free functions on the whole state).
This file is the plan and the rules for the work; delete it when all steps are done.

## Rules

- **Behaviour stays identical.** The oracle decides. Order of random numbers, sounds, list insertions and
  thinkers matters; so do the emulated vanilla bugs (`docs/DEVIATIONS.md`). Fields marked `#[deprecated]`
  exist for that; do not remove one without proof that nothing reads it.
- No `from`/`into`/`try_from` to replace an `as` cast. Fix the declared type instead. Casts that state a
  width on purpose (fixed point, renderer `i16` clip arrays, savegame/demo bytes) stay.
- Keep parameters and fields that multiplayer needs (player index, `consoleplayer`, ticcmds, chat).
- No new dependencies, no `unsafe`, `no_std` stays. No unit tests; the oracle is the test.
- One topic per commit, small enough to read. No warnings, `cargo fmt`.
- A change to a type that `game/savegame.rs` stores needs a new `FORMAT` number.
- Comments say what the code does or why. No comments about C types, c2rust or what the code used to be,
  except the first line `(C: x.c)` of a module and vanilla quirks that are kept on purpose.
- Every behaviour change that cannot be avoided goes into `docs/DEVIATIONS.md`.

## Checking

- Every commit: `cargo build --release` in `rust/` without warnings, `oracle/run.sh quick rust`, and the two or
  three scenarios that cover the change, e.g. `SCEN="levels monsters" oracle/run.sh full rust`:
  - monsters, combat, movers, line specials: `levels`, `monsters`, `demos`, `doom2_viles`
  - pickups, weapons, cheats: `weapons`, `cheats`
  - menu, automap, HUD, status bar: `ui`; intermission, finale: `finale`; savegames: `saveload`, `saveload2`
- `rust` runs also compare the sound commands. "Same frames, but other sounds" is a failure like any other; never
  use `update-sound` to get rid of it.
- Before a merge: the whole `oracle/run.sh full rust`, at most once an hour.
- `cargo build -p doom-wasm -p doom-audio` (or `cargo check`) when the public API of the engine changes.

## Steps

1. **Leftovers.** Unused locals, raw pointer helpers, `DummyState`, debug counters, outdated comments, the
   migration scripts in `rust/tools`; `Engine` owns its state in a `Box`; edition 2024; workspace lints.
2. **Behaviour on the types.** See the patterns below. File by file.
3. **Subsystems.** The simulation returns events (sounds, messages, exits) instead of holding sound, WAD and
   host state; menu, automap, status bar and intermission have private fields and return actions.
4. **Types.** `Option<MobjRef>` instead of `NONE`; enums for states, sounds and music; no `Count`/`Nochange`
   variants; fewer casts.
5. **Constant data.** `states` and `mobjinfo` are statics with compact rows, fast monsters are an override;
   cheats and menus are built from constants.
6. **Errors.** Loading WADs, levels and savegames returns `Result<_, DoomError>`; panics mean broken invariants.
7. **Modules.** Folders `play/`, `render/`, `ui/`, `game/`, `sound/`, `wad/`; `types.rs` split up; `pub(crate)` or
   private instead of `pub`; long functions split.

## Patterns for step 2

`play/doors.rs` and `play/mobj.rs` are the worked examples.

**Handles index the world.** `g.world[mo]`, `g.world[player]`, `g.world[line]`; `g.world.level` and
`g.world.thinkers` directly only where another part of the world is borrowed at the same time.

**Borrow once.** Bind the object, then use its fields. Copy what is needed after a call that takes `g`.

```rust
// before
g.world.thinkers.door_mut(door).direction = Direction::Down;
s_start_sound(g, SoundOrigin::sector(g.world.thinkers.door(door).sector), SFX_DORCLS);
// after
let door = g.world.thinkers.door_mut(r);
door.direction = Direction::Down;
let sector = door.sector;
s_start_sound(g, SoundOrigin::sector(sector), SFX_DORCLS);
```

Do not hold a copy of a field across a call that may change it: `try_move`, `set_mobj_state`, `damage_mobj`,
`p_change_sector` and every action function can change any mobj. Read it again after the call.

**Questions and changes that need one object are methods of it.** `Mobj::stop()`, `Mobj::is_moving()`,
`Player::has_key(Key::Blue)`. A method borrows only what it uses; it does not take `g`.

**Decide, then act.** Split a function into a pure part that returns a value (an enum or struct) and the part
that applies it.

**Build a value whole.** `Door { sector, kind, direction, .. }` in one expression, then add it, instead of
adding a zeroed one and assigning its fields.

**`Option` in signatures.** `let Some(player) = mo.player() else { return };` instead of `is_none()` checks.
