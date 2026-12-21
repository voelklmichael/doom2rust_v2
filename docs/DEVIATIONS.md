# Deviations from vanilla / C reference behaviour

One bullet per deviation: file/function, what changed, why. Oracle scenarios stay bit-identical.

- `m_misc.rs::M_FileExists`: uses `File::open` / `is_dir` instead of `fopen("r")` + `errno == EISDIR` (same result for files and directories; no errno global).
- `m_misc.rs::M_ReadFile`: reads the whole file with `std::fs::read` (no `ftell`/`fread` size race); error path is unchanged (`I_Error`).
- `m_misc.rs::M_MakeDirectory`: `create_dir` (mode follows umask default 0o777 instead of explicit 0o755).
- `m_fixed.rs`, `g_game.rs`: `abs()` -> `wrapping_abs()`; C `abs(INT_MIN)` is undefined behaviour, now it wraps.
- `cstr.rs::strtol`: saturates like C; no `errno` is set.
- `i_system.rs`/`d_main.rs`: `printf` output is written via Rust `print!` (stdout is line buffered by std rather than fully buffered by libc when redirected); text unchanged.
- `p_saveg.rs::SaveStream` / `g_game.rs::G_DoSaveGame,G_DoLoadGame`: save games are read fully into memory and written from a memory buffer on close (instead of per-byte `fread`/`fwrite`); on-disk format identical. A failed write mid-save is no longer detected per byte.
- `m_menu.rs::M_ReadSaveStrings`: reads via `std::fs`; same partial-read behaviour for short files.
- `doomgeneric_headless.rs` (`DG_INPUT` parser, `DG_TRACE`, `DG_DUMP`): script lines are tokenised with `split_ascii_whitespace` instead of `sscanf("%ld %15s %63s")` (lines over 255 bytes are no longer split); file-open errors are printed as `path: <io error>` instead of `perror` text; the trace file is line-buffered.
- `i_system.rs::I_Error`: now `fn I_Error(g, &str) -> !` (call sites use `format!`); popup runs `/usr/bin/zenity --error --text=<msg>` via `std::process::Command` (no shell, so the shell-escaping helper is gone); stdout is flushed before exit; exit status is still 255 (`-1`).
- `g_game.rs::G_CheckDemoStatus`: timedemo `%f` printed as `{:.6}` (identical to C `%f`).
- `m_config.rs::ParseIntParameter`, `m_misc.rs::M_StrToInt`, `cstr.rs::atof/sscanf_int`: hand-written scanners replace `sscanf`/`strtod` (decimal floats only; no hex-float/inf/nan; integer overflow wraps instead of the libc behaviour).
- `m_misc.rs::M_StringJoin`: takes a slice instead of NULL-terminated varargs.
- `v_video.rs::V_ScreenShot`, `d_main.rs::D_GetGameName`: data-driven printf formats are evaluated by `cstr::format_c` (supports `%d %i %s %%`, `-`/`0` flags, width) instead of libc `snprintf`.
- Cargo: the `libc` crate dependency is removed (`intptr_t` -> `isize`, allocator on `std::alloc`).
- `d_iwad.rs`: rewritten in safe Rust (`String`/`&str`); IWAD search dirs are `['.']` as before; `D_FindAllIWADs` (unused) and the DOS/Windows dir lists were dropped.
- `m_config.rs`, `m_controls.rs`, `i_joystick.rs`, `i_sound.rs`, `i_video.rs`, `d_main.rs::D_BindVariables`: the configuration-variable binding table (`M_BindVariable`, ~145 calls, default_t tables) was removed. In this port `M_LoadDefaults`/`M_SaveDefaults` were already no-ops, so the table had no observable effect; variables keep their built-in defaults. Config file names and the savegame directory logic are kept (config dir join keeps the original no-separator behaviour).
- Dead code: 66 never-called functions (cdmus, memio, V_Load*Table, Z_DumpHeap, M_StrCaseStr, ...) were deleted (rust/tools/rm_dead_fns.py); no behaviour change.
- `d_main.rs`: removed the dehacked banner substitution (`GetGameName`, `PrintDehackedBanners`, `banners` tables): their guard compared a pointer with itself and never fired in this port.
- `i_system.rs::I_Error`: the zenity popup is skipped when the headless harness variables (`DG_TICS`/`DG_INPUT`/`DG_TRACE`) are set, so automated runs cannot block on a dialog.
- `p_saveg.rs` (player_t.message): the player HUD message is `Option<&'static str>`; vanilla wrote the raw `char*` into the savegame (meaningless across runs). The save slot now stores a 0 pointer and ignores the value on load (messages are cleared on load anyway).
- `m_menu.rs::M_Drawer` (message boxes): lines are drawn with `split_terminator('\n')`; a final line longer than 79 characters is truncated instead of wrapping into an extra line (vanilla used an 80 byte buffer). No vanilla message is that long.
- `m_menu.rs` (`M_ReadSaveStrings`, savegame description editing): slot descriptions are `String`s. Bytes >= 128 read from a savegame header are shown as `?` (vanilla kept the raw byte; only reachable with hand-edited saves). The quickload confirmation text is still truncated to 79 bytes like vanilla's 80 byte buffer.
- Dynamic player HUD messages (turbo, "Player N left the game", map marks, chat, `idmypos`) go through `cstr::intern`, which leaks each *distinct* message once; vanilla reused static buffers. Chat messages are truncated at 80 bytes like the vanilla 81 byte buffer.
- `p_tick.rs` / `p_doors.rs` etc. (specials as `Thinker` enum): doors, floors, ceilings, plats and light effects are owned `Box` values in `g.p_tick.thinkers` (no `thinker_t` header, no function-pointer dispatch; pause = `Sched::Stasis`, removal = `Sched::Removed`, freed when `P_RunThinkers` reaches the slot, as before). Each still holds a same-sized zone "shadow" block so zone layout is unchanged. `EV_VerticalDoor` on a sector whose `specialdata` is not a door: vanilla type-punned it as a `vldoor_t`; now the word at that offset is emulated for plats (`count`) and ceilings (`speed`) and treated as "not -1" for floors (vanilla read uninitialised padding bytes there).
- `doomgeneric.rs`: the 32-bit screen buffer is a zero-initialised `Vec` (vanilla `malloc`, uninitialised). Every frame fully overwrites it, so output is unchanged.
- Unterminated 8 byte lump/texture/flat names (`mapsector_t.floorpic`, `mapsidedef_t.*texture`, `lumpinfo_t.name`) are read with a bounded `cstr::name8` instead of C string reads that continued into the neighbouring field (vanilla UB); only the text of a "not found" error message can differ.
- `i_system.rs::I_ZoneBase`: the zone memory is a zero-initialised, 16 byte aligned `Vec<u128>` owned by `GameState` instead of an uninitialised `malloc` block (only matters for reads of uninitialised zone memory, i.e. vanilla bugs).
