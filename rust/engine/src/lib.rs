//! Doom port: c2rust output of the C sources, hand-converted to safe Rust (`<module>.rs` mirrors `<module>.c`).
#![no_std]
#![forbid(unsafe_code)]
// c2rust declares every local up front (`let mut x: i32 = 0;`) and assigns later: ~880 dead initial values.
// Removing them needs per-function late-initialisation rewrites; kept until locals are restructured.
// Names deliberately match the C identifiers (e.g. `mobj_t`, `p_random`, `MF_SOLID`) so the port stays greppable against the C tree.
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

extern crate alloc;

#[macro_use]
pub mod host;
mod action;
mod am_map;
mod config;
mod cstr;
mod d_event;
mod d_items;
mod d_iwad;
mod d_loop;
mod d_main;
mod d_mode;
mod d_net;
mod demo;
mod doomdef;
mod doomgeneric;
mod doomstat;
mod dstrings;
mod dummy;
mod engine;
mod f_finale;
mod f_wipe;
mod fixed;
mod g_game;
mod game;
mod hu_lib;
mod hu_stuff;
mod i_cdmus;
mod i_input;
mod i_joystick;
mod i_sound;
mod i_system;
mod i_timer;
mod i_video;
mod info;
mod input;
mod m_bbox;
mod m_cheat;
mod m_controls;
mod m_menu;
mod m_misc;
mod m_random;
mod oracle_state;
mod overlay;
mod p_ceilng;
mod p_doors;
mod p_enemy;
mod p_floor;
mod p_inter;
mod p_lights;
mod p_map;
mod p_maputl;
mod p_mobj;
mod p_plats;
mod p_pspr;
mod p_setup;
mod p_sight;
mod p_spec;
mod p_switch;
mod p_telept;
mod p_tick;
mod p_user;
mod prelude;
mod r_bsp;
mod r_data;
mod r_draw;
mod r_main;
mod r_plane;
mod r_segs;
mod r_sky;
mod r_things;
mod renderer;
mod requests;
mod roster;
mod rules;
mod s_sound;
mod savegame;
mod sha1;
mod sim;
mod sounds;
mod st_lib;
mod st_stuff;
mod tables;
mod types;
mod ui;
mod v_video;
mod w_checksum;
mod w_wad;
mod wi_stuff;
mod world;

pub use config::{Config, DemoFile, WadFile};
pub use engine::Engine;
pub use host::{Frame, Host};
pub use types::{
    doom2, exe_chex, exe_doom_1_666, exe_doom_1_7, exe_doom_1_8, exe_doom_1_9, exe_final,
    exe_final2, exe_hacx, exe_ultimate, pack_plut, pack_tnt,
};
/// Constants the front ends need to fill in a [`Config`] and to feed input.
pub use types::{
    skill_t, DOOMGENERIC_RESX, DOOMGENERIC_RESY, KEY_BACKSPACE, KEY_DOWNARROW, KEY_ENTER,
    KEY_ESCAPE, KEY_F1, KEY_F10, KEY_F11, KEY_F12, KEY_F2, KEY_F3, KEY_F4, KEY_F5, KEY_F6, KEY_F7,
    KEY_F8, KEY_F9, KEY_FIRE, KEY_LEFTARROW, KEY_RALT, KEY_RCTRL, KEY_RIGHTARROW, KEY_RSHIFT,
    KEY_STRAFE_L, KEY_STRAFE_R, KEY_TAB, KEY_UPARROW, KEY_USE,
};
