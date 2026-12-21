# Rust port

Cargo workspace:

- `engine/` (`doom-engine`): the game. `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, no I/O of its own.
  Everything it needs from the outside (files, console, clock, input, video, sound) goes through the
  `Host` trait in `engine/src/host.rs`. Entry point: `Engine::new(host, args)` then `Engine::tick()`.
  Originally the c2rust transpilation of the headless C build, since hand-converted to safe Rust.
- `headless/` (`doom-headless`): oracle runner, a `Host` with scripted input and frame/state hashing
  (`DG_TICS`, `DG_INPUT`, `DG_TRACE`, `DG_DUMP`).

Build/run: `cd rust && cargo build --release && ./target/release/doomgeneric_headless -iwad Doom1.WAD`
(stable Rust).
