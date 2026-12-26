//! The simulation of Doom: what happens in a level, tic by tic.
//!
//! It takes the commands of the players and changes the [`world`]. It knows no files, clock, screen or sound: what
//! others have to do is left in [`requests`] and [`cues`].
#![no_std]
extern crate alloc;

pub mod action;
pub mod attacks;
pub mod blockmap;
pub mod bosses;
pub mod ceilings;
pub mod command;
pub mod cues;
pub mod damage;
pub mod doors;
pub mod edition;
pub mod error;
pub mod floors;
pub mod info;
pub mod level;
pub mod level_loading;
pub mod lights;
pub mod math;
pub mod missiles;
pub mod mobj;
pub mod monsters;
pub mod movement;
pub mod pickups;
pub mod platforms;
pub mod player;
pub mod player_start;
pub mod player_think;
pub mod prelude;
pub mod random;
pub mod requests;
pub mod roster;
pub mod rules;
pub mod saving;
pub mod shooting;
pub mod sight;
pub mod sim;
pub mod sounds;
pub mod spawning;
pub mod special_kinds;
pub mod specials;
pub mod steering;
pub mod surfaces;
pub mod surroundings;
pub mod switches;
pub mod teleport;
pub mod thinkers;
pub mod weapon_info;
pub mod weapons;
pub mod world;
