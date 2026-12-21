# Rust port

Cargo workspace:

- `engine/` (`doom-engine`): the game. `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, no I/O of its own.
  Everything it needs from the outside (files, console, clock, input, video, sound) goes through the
  `Host` trait in `engine/src/host.rs`. Entry point: `Engine::new(host, config)` (`Config` holds the WAD bytes and game options; `doom-cli` builds one from a command line) then `Engine::tick()`.
  Originally the c2rust transpilation of the headless C build, since hand-converted to safe Rust.
- `headless/` (`doom-headless`): oracle runner, a `Host` with scripted input and frame/state hashing
  (`DG_TICS`, `DG_INPUT`, `DG_TRACE`, `DG_DUMP`).

Build/run: `cd rust && cargo build --release && ./target/release/doomgeneric_headless -iwad Doom1.WAD`
(stable Rust).
- `audio/` (`doom-audio`): `no_std` sound backend for the engine's `SoundCmd`s: sfx mixer plus a MUS player
  driving an OPL2 emulator (`oplon`) with the WAD's `GENMIDI` bank. `examples/mus2wav.rs` renders a lump to a WAV.
- `sdl/` (`doom-sdl`): playable front end (SDL2 window, keyboard, audio). Needs libsdl2-dev.

Play: `cd rust && cargo run --release -p doom-sdl -- -iwad Doom1.WAD`
Keys: arrows move/turn, Ctrl fire, Space use, Shift run, Alt (or `,` `.`) strafe, Esc menu. No mouse yet.
- `wasm/` (`doom-wasm`): the engine and audio in the browser. `wasm/build.sh` builds `wasm/web/pkg`; serve `wasm/web`
  (e.g. `python3 -m http.server -d wasm/web`) and pick a WAD, or open `index.html?wad=doom1.wad`.
