# Oracle findings (Rust vs C)

## 1. `levels`: panic in `render/walls.rs:162` (finetangent index >= 4096) — open
Scenario `levels`, tic 2361 (E1M3, trace line 4817; the first 4816 lines are identical):
`thread 'main' panicked at doom/src/r_segs.rs:162:59: index out of bounds: the len is 4096 but the index is 4096`.
`R_RenderSegLoop` computes `angle = (rw_centerangle + xtoviewangle[rw_x]) >> ANGLETOFINESHIFT` (0..8191) and reads
`finetangent[angle]` without masking; `finetangent` only has 4096 entries. In the C build the read continues into the
next array in `.rodata`: `nm` shows `finesine` exactly 4096 ints (0x4000 bytes) after `finetangent`, so C reads
`finesine[angle - 4096]` (deterministic, which is why the C oracle is stable). Suggested fix (not done, the task was
not to touch rust/): index `finetangent[angle]` for `angle < 4096`, else `finesine[angle - 4096]`.
Maps E1M1-E1M2 and E1M4-E1M9 (separate 800-tic sweeps of the same kind, scratch scenarios not committed) are
identical to C, so this is the only difference found so far; maps after E1M3 in `levels` itself are not checked
until this is fixed.

## Passing
`finale`, `cheats`, `saveload2`, `monsters` are identical to C (sha256 of the trace equal), run by hand on
2026-12-21 (Rust times: saveload2 6 s, cheats 9 s, finale 13 s, monsters 24 s, levels crashes at 5 s).
