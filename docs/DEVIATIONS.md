# Deviations from vanilla / C reference behaviour

One bullet per deviation: file/function, what changed, why. Oracle scenarios stay bit-identical.

- `m_misc.rs::M_FileExists`: uses `File::open` / `is_dir` instead of `fopen("r")` + `errno == EISDIR` (same result for files and directories; no errno global).
- `m_misc.rs::M_ReadFile`: reads the whole file with `std::fs::read` (no `ftell`/`fread` size race); error path is unchanged (`I_Error`).
- `m_misc.rs::M_MakeDirectory`: `create_dir` (mode follows umask default 0o777 instead of explicit 0o755).
- `m_fixed.rs`, `g_game.rs`: `abs()` -> `wrapping_abs()`; C `abs(INT_MIN)` is undefined behaviour, now it wraps.
- `cstr.rs::strtol`: saturates like C; no `errno` is set.
- `i_system.rs`/`d_main.rs`: `printf` output is written via Rust `print!` (stdout is line buffered by std rather than fully buffered by libc when redirected); text unchanged.
