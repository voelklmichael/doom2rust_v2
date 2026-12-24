//! The pictures of the things: which lump shows a sprite in a frame, seen from a direction.
use crate::error::DoomError;
use crate::prelude::SpriteNum;
use crate::prelude::*;
use crate::wad::{Wad, name8};
use core::ops::Range;

const MAX_SPRITE_FRAMES: usize = 29;

#[derive(Copy, Clone)]
pub struct SpriteFrame {
    /// Whether the frame looks different from each of 8 directions.
    pub rotate: bool,
    /// Lump of each direction, counted from the first sprite lump.
    pub lump: [usize; 8],
    pub flip: [bool; 8],
}

pub struct SpriteDefinition {
    pub sprite_frames: Vec<SpriteFrame>,
}

/// A frame while its lumps are being collected.
#[derive(Copy, Clone)]
struct FrameLumps {
    /// Unknown until the first lump of the frame is seen.
    rotates: Option<bool>,
    lump: [Option<usize>; 8],
    flip: [bool; 8],
}

/// The frames of one sprite, gathered from the lumps named after it.
struct SpriteBuilder {
    name: &'static str,
    frames: [FrameLumps; MAX_SPRITE_FRAMES],
    /// One more than the highest frame seen.
    count: usize,
}

impl SpriteBuilder {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            frames: [FrameLumps {
                rotates: None,
                lump: [None; 8],
                flip: [false; 8],
            }; MAX_SPRITE_FRAMES],
            count: 0,
        }
    }

    fn error(&self, frame: usize, problem: &'static str) -> DoomError {
        DoomError::BadSprite {
            sprite: self.name,
            frame: char::from(b'A' + frame as u8),
            problem,
        }
    }

    /// Records sprite lump `lump` for `frame` seen from `rotation` (0: from every direction).
    fn install(
        &mut self,
        lump: usize,
        frame: usize,
        rotation: usize,
        flipped: bool,
    ) -> Result<(), DoomError> {
        if frame >= MAX_SPRITE_FRAMES || rotation > 8 {
            return Err(DoomError::BadSpriteLump(lump));
        }
        self.count = self.count.max(frame + 1);
        let mut entry = self.frames[frame];
        match (rotation, entry.rotates) {
            (0, Some(false)) => return Err(self.error(frame, "has multip rot=0 lump")),
            (0, Some(true)) | (1.., Some(false)) => {
                return Err(self.error(frame, "has rotations and a rot=0 lump"));
            }
            (0, None) => {
                entry.lump = [Some(lump); 8];
                entry.flip = [flipped; 8];
            }
            (1.., _) => {
                let direction = rotation - 1;
                if entry.lump[direction].is_some() {
                    return Err(self.error(frame, "has two lumps mapped to one rotation"));
                }
                entry.lump[direction] = Some(lump);
                entry.flip[direction] = flipped;
            }
        }
        entry.rotates = Some(rotation != 0);
        self.frames[frame] = entry;
        Ok(())
    }

    /// The finished sprite; every frame up to the highest must be complete.
    fn finish(&self) -> Result<SpriteDefinition, DoomError> {
        let mut sprite_frames = Vec::with_capacity(self.count);
        for (frame, entry) in self.frames[..self.count].iter().enumerate() {
            let rotate = entry
                .rotates
                .ok_or_else(|| self.error(frame, "has no patches"))?;
            let mut lump = [0; 8];
            for (to, from) in lump.iter_mut().zip(entry.lump) {
                *to = from.ok_or_else(|| self.error(frame, "is missing rotations"))?;
            }
            sprite_frames.push(SpriteFrame {
                rotate,
                lump,
                flip: entry.flip,
            });
        }
        Ok(SpriteDefinition { sprite_frames })
    }
}

/// Collects the frames of the sprite `name` from all sprite lumps. In a modified game a later
/// lump with the same name takes the place of one of the original ones.
fn load_sprite(
    wad: &Wad,
    lumps: Range<usize>,
    modified: bool,
    name: &'static str,
) -> Result<SpriteDefinition, DoomError> {
    let mut sprite = SpriteBuilder::new(name);
    for number in lumps.clone() {
        let lump_name = wad.lumps[number].name;
        if !lump_name[..4].eq_ignore_ascii_case(name.as_bytes()) {
            continue;
        }
        // frame letter and rotation digit; characters before 'A' or '0' wrap to a bad value
        let part = |at: usize, zero: u8| lump_name[at].wrapping_sub(zero) as usize;
        let shown = if modified {
            wad.find(&name8(&lump_name))?
        } else {
            number
        };
        sprite.install(shown - lumps.start, part(4, b'A'), part(5, b'0'), false)?;
        // the same picture may also show another frame or direction, mirrored
        if lump_name[6] != 0 {
            sprite.install(number - lumps.start, part(6, b'A'), part(7, b'0'), true)?;
        }
    }
    sprite.finish()
}

/// All sprites of the game, in the order of `SpriteNum`.
pub fn load_sprites(
    wad: &Wad,
    lumps: Range<usize>,
    modified: bool,
) -> Result<Vec<SpriteDefinition>, DoomError> {
    SpriteNum::NAMES
        .iter()
        .map(|name| load_sprite(wad, lumps.clone(), modified, name))
        .collect()
}
