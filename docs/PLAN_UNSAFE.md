# Remaining unsafe / libc blockers (platform & strings layer)

| Area | Blocker | Proposed approach |
|------|---------|-------------------|
| Zone allocator (`z_zone.rs`) lump memory, `Z_Malloc` users | All lump/patch/thinker memory is raw zone blocks addressed by pointer | Data-model rewrite: typed `Vec`/arena-with-indices per tag; lumps as `Vec<u8>` owned by a lump cache |
| `patch_t`/`column_t` pointers into lump memory | Pointer arithmetic over byte blobs | Parse into slices + offsets; render code reads `&[u8]` |
| `*const c_char` APIs (`M_CheckParm`, config, deh strings) | C strings flow through many signatures | Convert leaf APIs to `&str`/`String`, then outward; `cstr.rs` helpers go away last |
| `w_wad.rs` lump infos / `wad_file_t` in zone memory | struct is zone-allocated with C layout | Replace with `Vec<WadFile>` in GameState (File handles already live in `GameState.w_file_stdc`) |
| Thinkers (p_tick) | thinkers are raw `*mut thinker_t` stored in `g.p_tick.thinkers` (a Vec in insertion order); every special/mobj embeds a `thinker_t` header with a fn-pointer union and is cast back from it | struct-embedded header + `Z_Malloc` allocation | 1) done: intrusive list -> Vec (order identical). 2) specials become owned `Box` values in an enum `Thinker` (door/floor/ceiling/plat/lights), dispatch by `match`. 3) mobjs into the arena, raw `*mut mobj_t` -> `MobjId`. 4) `actionf_t` -> `Action` enum for `states[]`. |

Note (thinkers): `thinker_s._links` is a 16-byte placeholder for the removed prev/next pointers. It keeps mobj/special sizes identical to C so zone fragmentation matches; the frame hash is sensitive to uninitialised memory (a single texture/sprite pixel differed at demos tic 2217 otherwise). Real fix: zero-initialise composite texture / zone memory (a deviation, document in DEVIATIONS.md) and then drop the padding.
