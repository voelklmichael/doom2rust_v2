# Remaining unsafe / libc blockers (platform & strings layer)

| Area | Blocker | Proposed approach |
|------|---------|-------------------|
| Zone allocator (`z_zone.rs`) lump memory, `Z_Malloc` users | All lump/patch/thinker memory is raw zone blocks addressed by pointer | Data-model rewrite: typed `Vec`/arena-with-indices per tag; lumps as `Vec<u8>` owned by a lump cache |
| `patch_t`/`column_t` pointers into lump memory | Pointer arithmetic over byte blobs | Parse into slices + offsets; render code reads `&[u8]` |
| `*const c_char` APIs (`M_CheckParm`, config, deh strings) | C strings flow through many signatures | Convert leaf APIs to `&str`/`String`, then outward; `cstr.rs` helpers go away last |
| `w_wad.rs` lump infos / `wad_file_t` in zone memory | struct is zone-allocated with C layout | Replace with `Vec<WadFile>` in GameState (File handles already live in `GameState.w_file_stdc`) |
