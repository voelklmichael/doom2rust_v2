# Plan: removing `unsafe` (zero unsafe, stable Rust)

| Area | Remaining unsafe | Blocker | Approach |
|---|---|---|---|
| Thinkers (p_tick) | thinkers are raw `*mut thinker_t` stored in `g.p_tick.thinkers` (a Vec in insertion order); every special/mobj embeds a `thinker_t` header with a fn-pointer union and is cast back from it | struct-embedded header + `Z_Malloc` allocation | 1) done: intrusive list -> Vec (order identical). 2) specials become owned `Box` values in an enum `Thinker` (door/floor/ceiling/plat/lights), dispatch by `match`. 3) mobjs into the arena, raw `*mut mobj_t` -> `MobjId`. 4) `actionf_t` -> `Action` enum for `states[]`. |
