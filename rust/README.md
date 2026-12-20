# Rust port

`rust/doom` is the c2rust transpilation of the headless build (`Makefile.headless`).

Regenerate (overwrites hand fixes!):

    python3 rust/gen_compile_commands.py
    cd doomgeneric/doomgeneric && c2rust transpile compile_commands.json -e -o ../../rust/doom

Build/run: `cd rust && cargo build --release && ./target/release/doomgeneric_headless -iwad DOOM1.WAD`
(needs the nightly toolchain pinned in `rust/rust-toolchain.toml`).

Hand edits on top of the raw c2rust output: `main.rs` + `[[bin]]` in `doom/Cargo.toml`;
`patch_t.columnofs` / `visplane_t.top|bottom` accesses beyond the declared array
length (C flexible-array / padding-byte tricks) rewritten as raw-pointer accesses.
