//! Drawing things, and the weapon in front of the view (C: r_things.c).
use crate::play::info::BRIGHT;
use crate::play::mobj::TRANSLATION_SHIFT;
use crate::prelude::*;
use crate::render::assets::{SpriteLump, rd_i16, rd_i32};
use crate::render::draw::{Column, ColumnStyle, Light, Src};
use crate::render::scene::Scene;
use crate::render::view::ViewWindow;
use crate::render::walls::{Clip, WallSegment};

/// Vanilla draws no more things than this in a frame.
const MAX_SPRITES: usize = 128;
/// Nearer things are not drawn.
const MIN_DISTANCE: Fixed = Fixed::from_int(4);
/// The first colors of the suits of the second to the fourth player: gray, brown and red.
const SUIT_COLORS: [u8; 3] = [0x60, 0x40, 0x20];

/// The columns of the view that a picture covers.
struct PictureColumns {
    first: i32,
    last: i32,
    /// The column of the picture that is seen in the first one, and how far to go in the picture for
    /// each column.
    start: Fixed,
    step: Fixed,
}

impl PictureColumns {
    /// Places a picture `x` to the right of the middle of the view. None if it is beside the view.
    fn new(
        window: &ViewWindow,
        picture: &SpriteLump,
        is_flipped: bool,
        x: Fixed,
        scale: Fixed,
        step: Fixed,
    ) -> Option<Self> {
        let left = x - picture.offset;
        let first = (window.center_x + left * scale) >> FRACBITS;
        let end = (window.center_x + (left + picture.width) * scale) >> FRACBITS;
        if first > window.columns || end < 1 {
            return None;
        }
        let (start, step) = if is_flipped {
            (picture.width - Fixed(1), -step)
        } else {
            (Fixed(0), step)
        };
        let hidden = (-first).max(0);
        Some(Self {
            first: first.max(0),
            last: (end - 1).min(window.columns - 1),
            start: start + step * hidden,
            step,
        })
    }
}

/// How a picture is drawn.
struct Picture {
    /// Counted from the first sprite lump.
    number: usize,
    columns: PictureColumns,
    /// The row of the picture at the height of the eye.
    texture_mid: Fixed,
    scale: Fixed,
    style: ColumnStyle,
}

/// A thing in the view.
pub struct VisibleSprite {
    x: Fixed,
    y: Fixed,
    top: Fixed,
    bottom: Fixed,
    picture: Picture,
}

/// The rows that hide a sprite: in each column the last one above and the first one below what can be
/// seen of it.
struct SpriteClips {
    top: Vec<i16>,
    bottom: Vec<i16>,
}

impl SpriteClips {
    /// Not clipped by a wall yet. As in vanilla, a wall whose own clip has this value does not hide
    /// anything.
    const OPEN: i16 = -2;

    fn new(columns: i32, top: i16, bottom: i16) -> Self {
        Self {
            top: vec![top; columns as usize],
            bottom: vec![bottom; columns as usize],
        }
    }

    /// Sets the clips of some columns where no nearer wall has done so.
    fn close(rows: &mut [i16], clip: impl Fn(i32) -> i16) {
        for (column, row) in rows.iter_mut().enumerate() {
            if *row == Self::OPEN {
                *row = clip(column as i32);
            }
        }
    }
}

impl Scene<'_> {
    /// Collects the things in a sector, if this was not done yet in this frame.
    pub fn add_sprites(&mut self, sector: SectorRef) {
        let valid_count = self.level.valid_count;
        let sector = &mut self.level[sector];
        if sector.valid_count == valid_count {
            return;
        }
        sector.valid_count = valid_count;
        let light_level = self.view.pov.light_level(sector.light_level, 0);
        let mut next = sector.things;
        while let Some(thing) = next {
            let thing = &self.thinkers[thing];
            if self.view.sprites.len() < self.view.limit(MAX_SPRITES)
                && let Some(sprite) = self.project_thing(thing, light_level)
            {
                self.view.sprites.push(sprite);
            }
            next = thing.sector_next;
        }
    }

    /// Where and how a thing is drawn, if it is in the view.
    fn project_thing(&self, thing: &Mobj, light_level: i32) -> Option<VisibleSprite> {
        let pov = &self.view.pov;
        let window = &self.view.window;
        let (dx, dy) = (thing.x - pov.x, thing.y - pov.y);
        let (sin, cos) = (pov.angle.sin(), pov.angle.cos());
        let depth = dx * cos + dy * sin;
        let to_right = dx * sin - dy * cos;
        // behind the eye, or far beside the view
        if depth < MIN_DISTANCE || to_right.abs() > depth << 2 {
            return None;
        }

        let frame = self.assets.sprite_frame(thing.sprite, thing.frame);
        let direction = if frame.rotate {
            // 0 is seen from the front; each covers an eighth of a circle around its own angle
            let angle = pov.angle_to(thing.x, thing.y) - thing.angle;
            ((angle + ANG45 / 2 * 9) >> 29) as usize
        } else {
            0
        };
        let number = frame.lump[direction];
        let picture = &self.assets.sprite_lumps[number];
        let scale = window.center_x / depth;
        let columns = PictureColumns::new(
            window,
            picture,
            frame.flip[direction],
            to_right,
            scale,
            FRACUNIT / scale,
        )?;
        let scale = scale << window.detail_shift;
        let top = thing.z + picture.top_offset;
        let style = if thing.has(MobjFlags::SHADOW) {
            ColumnStyle::Fuzz
        } else {
            let light = self.picture_light(thing.frame, light_level, scale);
            match (thing.flags & MobjFlags::TRANSLATION).bits() >> TRANSLATION_SHIFT {
                0 => ColumnStyle::Lit(light),
                player => ColumnStyle::Suit(light, SUIT_COLORS[player as usize - 1]),
            }
        };
        Some(VisibleSprite {
            x: thing.x,
            y: thing.y,
            top,
            bottom: thing.z,
            picture: Picture {
                number,
                columns,
                texture_mid: top - pov.z,
                scale,
                style,
            },
        })
    }

    /// The light of a picture; some frames are always bright.
    fn picture_light(&self, frame: i32, light_level: i32, scale: Fixed) -> Light {
        if frame & BRIGHT != 0 {
            self.view.pov.fixed_light.unwrap_or(Light::FULL)
        } else {
            self.view.light(light_level, scale)
        }
    }

    /// Draws the things and see-through walls from far to near, and then the weapon.
    pub fn draw_masked(&mut self) {
        let mut sprites = core::mem::take(&mut self.view.sprites);
        let walls = core::mem::take(&mut self.view.walls.wall_segments);
        // keeps the order of things that are equally far away, as vanilla does
        sprites.sort_by_key(|sprite| sprite.picture.scale);
        for sprite in &sprites {
            self.draw_sprite(sprite, &walls);
        }
        // what is left of the see-through walls
        for wall in walls.iter().rev() {
            self.draw_masked_wall(wall, wall.first, wall.last);
        }
        // both keep their memory for the next frame
        self.view.sprites = sprites;
        self.view.walls.wall_segments = walls;
        self.draw_weapon();
    }

    /// Draws a sprite where the walls in front of it leave it to be seen. See-through walls behind it
    /// are drawn first.
    fn draw_sprite(&mut self, sprite: &VisibleSprite, walls: &[WallSegment]) {
        let columns = self.view.window.columns;
        let mut clips = SpriteClips::new(columns, SpriteClips::OPEN, SpriteClips::OPEN);
        let picture = &sprite.picture;
        for wall in walls.iter().rev() {
            let first = wall.first.max(picture.columns.first);
            let last = wall.last.min(picture.columns.last);
            if first > last {
                continue;
            }
            let near = wall.scale.start.max(wall.last_scale);
            let far = wall.scale.start.min(wall.last_scale);
            let is_behind = near < picture.scale
                || far < picture.scale
                    && self.level.is_in_front_of_seg(sprite.x, sprite.y, wall.seg);
            if is_behind {
                self.draw_masked_wall(wall, first, last);
                continue;
            }
            let columns = first as usize..=last as usize;
            let row = |clip: Clip| {
                let openings = &self.view.walls.openings;
                move |column| clip.row(openings, first - wall.first + column)
            };
            if let Some(bottom) = wall.bottom
                && sprite.bottom < bottom.height
            {
                SpriteClips::close(&mut clips.bottom[columns.clone()], row(bottom.clip));
            }
            if let Some(top) = wall.top
                && sprite.top > top.height
            {
                SpriteClips::close(&mut clips.top[columns], row(top.clip));
            }
        }
        let rows = self.view.window.rows as i16;
        SpriteClips::close(&mut clips.top, |_| -1);
        SpriteClips::close(&mut clips.bottom, |_| rows);
        self.draw_picture(picture, &clips);
    }

    /// Draws the weapon of the player, and the flash when it fires.
    fn draw_weapon(&mut self) {
        let player = &self.roster.players[self.view.pov.player];
        let sector = self.level.sector_at(self.thinkers[player.mobj()].subsector);
        let light_level = self.view.pov.light_level(sector.light_level, 0);
        let window = &self.view.window;
        let clips = SpriteClips::new(window.columns, -1, window.rows as i16);
        let is_invisible = player.shows_power(PowerType::Invisibility);
        let scale = self.view.window.weapon_scale();
        let step = self.view.window.weapon_step();
        for sprite in &player.sprites {
            let Some(state) = sprite.state else { continue };
            let state = state.info();
            let frame = self.assets.sprite_frame(state.sprite, state.frame);
            let number = frame.lump[0];
            let picture = &self.assets.sprite_lumps[number];
            // positions are those on a screen of 320 by 200 pixels
            let x = sprite.sx - Fixed::from_int(SCREEN_WIDTH / 2);
            let window = &self.view.window;
            let Some(columns) = PictureColumns::new(window, picture, frame.flip[0], x, scale, step)
            else {
                continue;
            };
            // half a row below the middle
            let middle = Fixed::from_int(SCREEN_HEIGHT / 2) + FRACUNIT / 2 / window.scale;
            let style = if is_invisible {
                ColumnStyle::Fuzz
            } else {
                // as light as something very near
                ColumnStyle::Lit(self.picture_light(state.frame, light_level, Fixed::MAX))
            };
            let picture = Picture {
                number,
                columns,
                texture_mid: middle - (sprite.sy - picture.top_offset),
                scale: scale << window.detail_shift,
                style,
            };
            self.draw_picture(&picture, &clips);
        }
    }

    fn draw_picture(&mut self, picture: &Picture, clips: &SpriteClips) {
        let lump = self.assets.first_sprite_lump + picture.number;
        let patch = &self.lumps[lump].data;
        let width = rd_i16(patch, 0) as i32;
        let columns = &picture.columns;
        let step = columns.step.abs().sar(self.view.window.detail_shift);
        for x in columns.first..=columns.last {
            let column = (columns.start + columns.step * (x - columns.first)) >> FRACBITS;
            if !(0..width).contains(&column) {
                panic!("R_DrawSpriteRange: bad texturecolumn");
            }
            let column = Column {
                x,
                top: clips.top[x as usize] as i32 + 1,
                bottom: clips.bottom[x as usize] as i32 - 1,
                source: Src::Lump(lump),
                start: rd_i32(patch, 8 + 4 * column as usize) as usize,
                texture_mid: picture.texture_mid,
                step,
                style: picture.style,
            };
            self.draw_masked_column(column, picture.scale);
        }
    }

    /// Draws a column with gaps, a post at a time: `column` starts at the first one, and its rows are
    /// those that can be seen. Bytes outside the source end the column.
    ///
    /// A post is: the row it starts at, its length, a padding byte, the pixels, a padding byte.
    pub fn draw_masked_column(&mut self, column: Column, scale: Fixed) {
        let window = &self.view.window;
        let above_middle = (column.texture_mid.0 as i64 * scale.0 as i64) >> FRACBITS;
        let screen_top = window.center_y.0 as i64 - above_middle;
        // Very near things can be too far above or below the view for the numbers. In vanilla they come
        // back at the other end; a larger scale would show that more often.
        let end = Fixed::from_int(window.rows).0 as i64;
        if window.scale > 1 && !(i32::MIN as i64..end).contains(&screen_top) {
            return;
        }
        let screen_top = Fixed(screen_top as i32);
        let mut at = column.start;
        loop {
            let posts = column.source.pixels(self.lumps, &self.assets.textures);
            let row = match posts.get(at) {
                None | Some(0xff) => break,
                Some(&row) => row as i32,
            };
            let length = posts.get(at + 1).copied().unwrap_or(0);
            let top = screen_top + scale * row;
            let bottom = top + scale * length as i32;
            let post = Column {
                top: ((top + FRACUNIT - Fixed(1)) >> FRACBITS).max(column.top),
                bottom: ((bottom - Fixed(1)) >> FRACBITS).min(column.bottom),
                start: at + 3,
                texture_mid: column.texture_mid - Fixed::from_int(row),
                ..column
            };
            if post.top <= post.bottom {
                self.draw_column(post);
            }
            at += length as usize + 4;
        }
    }
}
