//! Animated floors and walls (C: p_spec.c).
use crate::assets::Assets;
use crate::error::PictureError;
use alloc::vec::Vec;
use doom_wad::Wad;

/// An animated floor or wall: a run of pictures that take turns.
#[derive(Copy, Clone)]
struct Anim {
    is_texture: bool,
    first_picture: usize,
    picture_count: usize,
}

/// The animated floors and walls that this version of the game has.
#[derive(Default)]
pub struct Animations(Vec<Anim>);

impl Animations {
    pub fn load(assets: &Assets, wad: &Wad) -> Result<Self, PictureError> {
        let surfaces = &assets.surfaces;
        let mut animations = Self::default();
        for [first, last] in ANIMATED_FLATS {
            if wad.has(first) {
                let pictures = (surfaces.flat(wad, first)?, surfaces.flat(wad, last)?);
                animations.add(false, [first, last], pictures)?;
            }
        }
        for [first, last] in ANIMATED_TEXTURES {
            if surfaces.check_texture(first).is_some() {
                let pictures = (surfaces.texture(first)?, surfaces.texture(last)?);
                animations.add(true, [first, last], pictures)?;
            }
        }
        Ok(animations)
    }

    fn add(
        &mut self,
        is_texture: bool,
        [first, last]: [&'static str; 2],
        pictures: (usize, usize),
    ) -> Result<(), PictureError> {
        if pictures.1 <= pictures.0 {
            return Err(PictureError::BadAnimation { first, last });
        }
        self.0.push(Anim {
            is_texture,
            first_picture: pictures.0,
            picture_count: pictures.1 - pictures.0 + 1,
        });
        Ok(())
    }

    /// Chooses the pictures for this time in the level.
    pub fn show(&self, level_time: i32, assets: &mut Assets) {
        let step = (level_time / ANIM_SPEED) as usize;
        for anim in &self.0 {
            for i in anim.first_picture..anim.first_picture + anim.picture_count {
                let picture = anim.first_picture + (step + i) % anim.picture_count;
                if anim.is_texture {
                    assets.texture_translation[i] = picture;
                } else {
                    assets.flat_translation[i] = picture;
                }
            }
        }
    }
}

/// How long each picture of an animated floor or wall is shown.
const ANIM_SPEED: i32 = 8;

/// The first and last picture of the animated floors and walls.
static ANIMATED_FLATS: [[&str; 2]; 9] = [
    ["NUKAGE1", "NUKAGE3"],
    ["FWATER1", "FWATER4"],
    ["SWATER1", "SWATER4"],
    ["LAVA1", "LAVA4"],
    ["BLOOD1", "BLOOD3"],
    ["RROCK05", "RROCK08"],
    ["SLIME01", "SLIME04"],
    ["SLIME05", "SLIME08"],
    ["SLIME09", "SLIME12"],
];

static ANIMATED_TEXTURES: [[&str; 2]; 13] = [
    ["BLODGR1", "BLODGR4"],
    ["SLADRIP1", "SLADRIP3"],
    ["BLODRIP1", "BLODRIP4"],
    ["FIREWALA", "FIREWALL"],
    ["GSTFONT1", "GSTFONT3"],
    ["FIRELAV3", "FIRELAVA"],
    ["FIREMAG1", "FIREMAG3"],
    ["FIREBLU1", "FIREBLU2"],
    ["ROCKRED1", "ROCKRED3"],
    ["BFALL1", "BFALL4"],
    ["SFALL1", "SFALL4"],
    ["WFALL1", "WFALL4"],
    ["DBRAIN1", "DBRAIN4"],
];
