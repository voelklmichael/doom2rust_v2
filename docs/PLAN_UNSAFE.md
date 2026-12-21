# Remaining unsafe / libc blockers (platform & strings layer)

Status: the `libc` crate and `#![feature(c_variadic)]` are gone; stdio, file I/O, malloc, mem*/str*, printf-family, time/env
all use `std`. What is left in the platform/strings layer is listed here. Helper `src/cstr.rs` is the only home of C-string
emulation and shrinks with every consumer converted (`rust/tools/str_arg.py`, `snprintf_local.py`, `libc_simple.py` automate the
usual rewrites).

| Area | Blocker | Proposed approach |
|------|---------|-------------------|
| Zone allocator (`z_zone.rs`), `Z_Malloc` users, `cstr::malloc/calloc/realloc/free` (w_wad lumpinfo, w_checksum, i_system zone/atexit list, doomgeneric framebuffer) | All lump/patch/thinker memory is raw zone blocks addressed by pointer | Data-model rewrite: typed `Vec`/arena-with-indices per tag; lumps as `Vec<u8>` owned by a lump cache; atexit list -> `Vec<fn>` in GameState; framebuffer -> `Vec<u32>` |
| `patch_t`/`column_t` pointers into lump memory | Pointer arithmetic over byte blobs | Parse into slices + offsets; render code reads `&[u8]` |
| `*const c_char` APIs (`M_CheckParm`, config, deh strings) | C strings flow through many signatures | Convert leaf APIs to `&str`/`String`, then outward; `cstr.rs` helpers go away last |
| `w_wad.rs` lump infos / `wad_file_t` in zone memory | struct is zone-allocated with C layout | Replace with `Vec<WadFile>` in GameState (File handles already live in `GameState.w_file_stdc`) |
| Thinkers (p_tick) | thinkers are raw `*mut thinker_t` stored in `g.p_tick.thinkers` (a Vec in insertion order); every special/mobj embeds a `thinker_t` header with a fn-pointer union and is cast back from it | struct-embedded header + `Z_Malloc` allocation | 1) done: intrusive list -> Vec (order identical). 2) done: specials are owned `Box` values in `p_tick::Thinker` (door/floor/ceiling/plat/lights), dispatched by `match`; `sector.specialdata`/`activeceilings`/`activeplats` still raw pointers to the Box contents, each special keeps a same-size zone shadow block (`P_AddSpecial`, `THINKER_HDR`) to preserve zone layout until the zone allocator is replaced. 3) partly done: mobjs are heap `Box<mobj_t>` entries of the arena `g.p_tick.mobjs` (`Thinker::Mobj(MobjId)`, ids never reused in a level, removed mobjs stay readable, previous level's arena kept one more level; same-size zone shadow block); still to do: raw `*mut mobj_t` fields/params -> `MobjId` one family per PR (target/tracer, snext/sprev, bnext/bprev, player.mo, sector.thinglist), then drop the `thinker_t` header of `mobj_t`. 4) done: `Action` enum for `states[]` (src/action.rs); `actionf_t`/`actionf_p*` are gone: the mobj `thinker_t` header is 24 bytes of padding plus a `removed` flag (it must stay a 24 byte prefix shared with `degenmobj_t`; goes when soundorg stops being cast to mobj). |

Note (thinkers): `thinker_s._links` is a 16-byte placeholder for the removed prev/next pointers. It keeps mobj/special sizes identical to C so zone fragmentation matches; the frame hash is sensitive to uninitialised memory (a single texture/sprite pixel differed at demos tic 2217 otherwise). Real fix: zero-initialise composite texture / zone memory (a deviation, document in DEVIATIONS.md) and then drop the padding.
| `lumpinfo_t.name`, texture/flat/sprite names, `maptexture_t`, `mapsidedef_t` (`[c_char; 8]` in repr(C) on-disk structs) | Raw `repr(C)` structs cast from lump memory; callers use `cstr::as_str(&raw mut name as *mut c_char)` | Parse on-disk structs into Rust structs with `[u8; 8]`/`String` names while the lump reader is rewritten; then `W_LumpNameHash`/`lumpname_matches` take `&[u8; 8]` |
| `w_wad.rs` lumpinfo / `wad_file_t` in zone memory | struct is zone-allocated with C layout, `wad_file_class_t` has function-pointer vtable | Replace with `Vec<WadFile>` + `Vec<LumpInfo>` in GameState (File handles already live in `GameState.w_file_stdc`); drop the `OpenFile`/`Read` vtable |
| `hu_lib.rs` text lines (`hu_textline_t.l: [c_char; 81]`), `HU_queueChatChar`, `w_chat` | repr(C) buffers + `*mut` widgets passed around | Make `hu_textline_t` a `String`-backed struct once widgets are owned by `GameState` (they are `*mut` into GameState fields today) |
| `cheatseq_t` + `cht_CheckCheat`/`cht_GetParam` take raw pointers | Callers pass `&raw mut g.st_stuff.cheat_*` | Take `&mut cheatseq_t`; `cht_GetParam` returns `[u8; 5]` |
| `info.rs` `extern "C" { A_* }` block | done: `states[].action` is `action::Action` (plain enum, `call_mobj`/`call_weapon` dispatch by `match`); the extern block is gone | `thinker_t.function: actionf_t` (mobj header) remains until the header is removed |
| `I_AtExit`/`atexit_func_t` transmute, `main_0` pointer plumbing | function pointers cast through `*mut c_void` | `Vec<Box<dyn FnOnce(&mut GameState)>>` |
| `M_snprintf_str` / `cstr::copy_str` / `cstr::as_str` users (`savegamestrings` no longer, but `hu_textline_t`, `lumpinfo` names, deh strings still) | They bridge raw buffers to `&str` | Disappear with the three rows above |
| `static mut` in `m_menu.rs` (menu tables), `am_map.rs`, `m_controls.rs`, `wi_stuff.rs` | Not string related (tables/state) | Move into GameState sub-structs (data-model/GameState agents) |

Done in this area (for reference): printf family -> `print!`/`eprint!`/`format!`; fopen/fread/fwrite -> `std::fs` (`WFileStdcState`,
`SaveStream`); `M_argv`, `d_iwad`, `m_config` safe Rust; `W_*` name APIs, `R_*NumForName`, `M_StartMessage`/`M_WriteText`,
`G_*Demo`, `W_AddFile`/`W_OpenFile`/`M_WriteFile`/`M_FileExists` take `&str`; string tables (`dstrings`, `hu_stuff`, `f_finale`,
`sounds`, `info.rs::sprnames`) are `&'static str`; fixed lump-name arrays in init tables are `[u8; N]` (no transmute).
