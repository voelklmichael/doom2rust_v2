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
| Thinkers (p_tick) | thinkers are raw `*mut thinker_t` stored in `g.p_tick.thinkers` (a Vec in insertion order); every special/mobj embeds a `thinker_t` header with a fn-pointer union and is cast back from it | struct-embedded header + `Z_Malloc` allocation | 1) done: intrusive list -> Vec (order identical). 2) done: specials are owned `Box` values in `p_tick::Thinker` (door/floor/ceiling/plat/lights), dispatched by `match`; `sector.specialdata`/`activeceilings`/`activeplats` still raw pointers to the Box contents, each special keeps a same-size zone shadow block (`P_AddSpecial`, `THINKER_HDR`) to preserve zone layout until the zone allocator is replaced. 3) partly done: mobjs are heap `Box<mobj_t>` entries of the arena `g.p_tick.mobjs` (`Thinker::Mobj(MobjId)`, ids never reused in a level, removed mobjs stay readable, previous level's arena kept one more level; same-size zone shadow block); mobj-valued *fields and globals* are `MobjRef` (8 bytes, arena id + generation: target/tracer, snext/sprev/bnext/bprev, sector.thinglist/soundtarget, player.mo/attacker, blocklinks `Vec`, bodyque, tmthing/linetarget/shootthing/usething/bombsource/bombspot/corpsehit/soundtarget); resolved with `g.p_tick.mobj_ptr(r)` / `r.ptr(&g.p_tick)` into raw pointers. Still to do: function parameters/locals `*mut mobj_t` (~270, mostly p_enemy/p_map/p_mobj) -> `MobjRef`/`&mut mobj_t` borrowed from the arena (needs `g.mobjs` split borrows: e.g. take the mobj out of its `Box` slot while its action runs, or `Cell`-style fields), then drop the `thinker_t` padding header of `mobj_t` (needs sector `soundorg` no longer cast to `mobj_t`). 4) done: `Action` enum for `states[]` (src/action.rs); `actionf_t`/`actionf_p*` are gone: the mobj `thinker_t` header is 24 bytes of padding plus a `removed` flag (it must stay a 24 byte prefix shared with `degenmobj_t`; goes when soundorg stops being cast to mobj). |

Note (thinkers): `thinker_s._links` is a 16-byte placeholder for the removed prev/next pointers. It keeps mobj/special sizes identical to C so zone fragmentation matches; the frame hash is sensitive to uninitialised memory (a single texture/sprite pixel differed at demos tic 2217 otherwise). Real fix: zero-initialise composite texture / zone memory (a deviation, document in DEVIATIONS.md) and then drop the padding.
| `lumpinfo_t.name`, texture/flat/sprite names, `maptexture_t`, `mapsidedef_t` (`[c_char; 8]` in repr(C) on-disk structs) | Raw `repr(C)` structs cast from lump memory; callers use `cstr::as_str(&raw mut name as *mut c_char)` | Parse on-disk structs into Rust structs with `[u8; 8]`/`String` names while the lump reader is rewritten; then `W_LumpNameHash`/`lumpname_matches` take `&[u8; 8]` |
| `w_wad.rs` lumpinfo / `wad_file_t` in zone memory | struct is zone-allocated with C layout, `wad_file_class_t` has function-pointer vtable | Replace with `Vec<WadFile>` + `Vec<LumpInfo>` in GameState (File handles already live in `GameState.w_file_stdc`); drop the `OpenFile`/`Read` vtable |
| `hu_lib.rs` text lines | DONE: owned `Vec<u8>` buffers, font/`on` pointers removed; draw functions are still `unsafe` only because of `patch_t` pointers | goes away with the patch rewrite |
| `cheatseq_t` + `cht_CheckCheat`/`cht_GetParam` take raw pointers | Callers pass `&raw mut g.st_stuff.cheat_*` | Take `&mut cheatseq_t`; `cht_GetParam` returns `[u8; 5]` |
| `info.rs` `extern "C" { A_* }` block | done: `states[].action` is `action::Action` (plain enum, `call_mobj`/`call_weapon` dispatch by `match`); the extern block is gone | `thinker_t.function: actionf_t` (mobj header) remains until the header is removed |
| `I_AtExit`/`atexit_func_t` transmute, `main_0` pointer plumbing | function pointers cast through `*mut c_void` | `Vec<Box<dyn FnOnce(&mut GameState)>>` |
| `M_snprintf_str` / `cstr::copy_str` / `cstr::as_str` users (`savegamestrings` no longer, but `hu_textline_t`, `lumpinfo` names, deh strings still) | They bridge raw buffers to `&str` | Disappear with the three rows above |
| `static mut` in `m_menu.rs` (menu tables), `am_map.rs`, `m_controls.rs`, `wi_stuff.rs` | DONE: no `static mut` remains outside playsim files (menus are `GameState.m_menu.menus` indexed by `MENU_*`, local statics are `GameState` fields, read-only tables are `const`) | - |

Done in this area (for reference): printf family -> `print!`/`eprint!`/`format!`; fopen/fread/fwrite -> `std::fs` (`WFileStdcState`,
`SaveStream`); `M_argv`, `d_iwad`, `m_config` safe Rust; `W_*` name APIs, `R_*NumForName`, `M_StartMessage`/`M_WriteText`,
`G_*Demo`, `W_AddFile`/`W_OpenFile`/`M_WriteFile`/`M_FileExists` take `&str`; string tables (`dstrings`, `hu_stuff`, `f_finale`,
`sounds`, `info.rs::sprnames`) are `&'static str`; fixed lump-name arrays in init tables are `[u8; N]` (no transmute).

## Non-playsim files: status (units: `unsafe` keyword count)

Menu/automap/status bar/HUD/intermission/finale/loop code: `static mut` 69 -> 0, `unsafe` 472 -> 320.
Pointer plumbing removed: menu tables (indices), HUD text lines (`Vec<u8>`), status bar widgets (`StVal`/`StOn`/`StFont` enums),
player pointers in am_map/hu_stuff/st_stuff (indices), `wbs`/`plrs` in wi_stuff (read `g.g_game.wminfo`), finale cast state (index),
event queue (`event_t` by reference), loop interface/ticcmd (`&mut ticcmd_t`, `&ticcmd_set_t`), mouse/joy button arrays. Callback types
(`loop_interface_t`, `menuitem_t.routine`, ...) are plain `unsafe fn` pointers (no C ABI); flip to `fn` when their targets are safe.

DONE (zero `unsafe`): d_event, d_items, d_iwad, d_mode, doomdef, doomstat, dstrings, dummy, f_wipe, hu_lib, hu_stuff, i_cdmus, i_endoom, i_input,
i_joystick, i_sound, i_timer, i_video, m_argv, m_cheat, m_config, m_controls, m_fixed, m_misc, m_random, oracle_state, r_data, r_draw, r_sky, sha1,
sounds, statdump, st_lib, v_video, w_checksum, w_main (i_scale and memio were deleted).

Done since: patches are `PatchH` lump handles (`W_Patch`, `patch_width`...; `V_DrawPatch*` take handles); lump copies via `W_LumpVec`/`W_LumpVecName`;
frame buffer is only `g.i_video.video` (the raw `I_VideoBuffer` is gone; `Screen::{Video,Background,StBacking}` selects the V_Draw* target);
f_wipe/I_FinishUpdate/I_SetPaletteBytes on slices; wi_stuff/st_stuff graphics loading without callbacks; sound channels/music by index;
demo buffer is a `Vec<u8>`; SHA-1 safe.

Remaining blockers in the non-playsim files (all are calls into the playsim, or `unsafe` kept at the boundary):
1. `MobjRef::ptr()` raw pointers and playsim callees (`P_GivePower`, `R_PointToAngle2`, `R_RenderPlayerView`, `G_Responder`, `G_InitNew`, `G_WorldDone`,
   `TryRunTics`, `P_Init`, `R_Init`) make the game loop, menu responder, status bar updates, intermission ticker, automap and `I_Quit`'s exit-function chain
   (`atexit_func_t` is `unsafe fn`) unsafe: d_main, g_game, m_menu (`M_QuitResponse/M_Responder/M_Drawer`), st_stuff, wi_stuff, am_map, d_loop, d_net, i_system.
2. Done (#218): `S_StartSound`/`S_StopSound` take `SoundOrigin` (None / Mobj(MobjRef) / Sector(index)).
3. Playsim: DONE. Every `p_*.rs`, `info.rs` and `action.rs` has `#![forbid(unsafe_code)]`. Level geometry is `Vec`s (sectors, vertexes, segs, subsectors, nodes, sides, lines, `sector_lines`, `blockmaplump: Vec<i16>`, `rejectmatrix: Vec<u8>`) addressed by handles (`SectorRef`/`VertexRef`/`LineRef`/`SideRef`/`SubsectorRef`/`SegRef`: `.get(&g.p_setup)`/`.get_mut`, no pointer round trip left); mobjs/players/specials/states/infos are handles (`g.p_tick.mobj()/mobj_mut()`, `PlayerRef`, `SpecialRef` accessors, `StateRef`/`InfoRef`). Map lumps are parsed from `W_LumpVec` byte slices (`rd16`/`rdname`). Callbacks (`PIT_*`, `PTR_*`) are plain `fn` pointers; intercepts are a `Vec<intercept_t>` passed by value; `divline_t` by value; `mapthing_t` by value (`deathmatch_n` replaces `deathmatch_p`); special thinkers/mobjs/sectors/... are built with `Default` (no `mem::zeroed`). Savegame (de)serializers take `&T`/`&mut T`. Two "fake" objects live in the arrays: the vanilla "null sector" (sector index `numsectors`, only created when a seg's back side is out of range) and the `junk` trigger line (`scratch_line`, index `numlines`); the stand-in for a missing target (`P_SubstNullMobj`) is a per-level arena mobj.
   Still outside the playsim: the remaining `unsafe` in `types.rs` callback types, d_main/d_loop/d_net/m_menu/g_game/am_map/st_stuff/i_system/w_wad/cstr (non-playsim agent).

Tools: `rust/tools/localstatic_to_state.py` (function-local `static mut` -> GameState field), `dealias.py` (drop `g.alias()` from statement-level calls),
`ptr_index.py` / `ptr_index_all.py` (`(*(&raw mut A as *mut T).offset(i))` -> `A[i]`), `safe_fns.py` (now also handles plain `unsafe fn`).
