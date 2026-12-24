//! Sprite and player-weapon rendering (C: r_things.c).
use crate::prelude::*;
use crate::r_data::{rd_i16, rd_i32};
use crate::r_draw::{Column, ColumnStyle, Light, Src};
use crate::r_segs::{Clip, Drawseg};
use crate::renderer::Scene;
use crate::types::SectorRef;
use crate::types::*;
/// Index of a new vissprite; at the limit the extra overflow slot (index MAXVISSPRITES) is reused.
pub fn new_vis_sprite(s: &mut Scene) -> usize {
    if s.view.things.vissprite_p == MAXVISSPRITES {
        return MAXVISSPRITES;
    }
    s.view.things.vissprite_p += 1;
    s.view.things.vissprite_p - 1
}
/// Draws a column with gaps, a post at a time: `column` starts at the first one, and its rows are
/// those that can be seen. Bytes outside the source end the column.
///
/// A post is: the row it starts at, its length, a padding byte, the pixels, a padding byte.
pub fn draw_masked_column(s: &mut Scene, column: Column, scale: Fixed) {
    let screen_top = s.view.window.center_y - column.texture_mid * scale;
    let mut at = column.start;
    loop {
        let posts = column.source.pixels(s.lumps, &s.assets.textures);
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
            s.draw_column(post);
        }
        at += length as usize + 4;
    }
}
pub fn draw_vis_sprite(s: &mut Scene, vis: Vissprite, clips: &SpriteClips) {
    let lump = vis.patch + s.assets.firstspritelump;
    let patch = &s.lumps[lump].data;
    let width = rd_i16(patch, 0) as i32;
    let mut frac = vis.startfrac;
    for x in vis.x1..=vis.x2 {
        let texturecolumn = frac >> FRACBITS;
        if !(0..width).contains(&texturecolumn) {
            panic!("R_DrawSpriteRange: bad texturecolumn");
        }
        let column = Column {
            x,
            top: clips.top[x as usize] as i32 + 1,
            bottom: clips.bottom[x as usize] as i32 - 1,
            source: Src::Lump(lump),
            start: rd_i32(patch, 8 + 4 * texturecolumn as usize) as usize,
            texture_mid: vis.texturemid,
            step: vis.xiscale.wrapping_abs().sar(s.view.window.detail_shift),
            style: vis.style,
        };
        draw_masked_column(s, column, vis.scale);
        frac += vis.xiscale;
    }
}
pub fn project_sprite(s: &mut Scene, thing_ref: MobjRef) {
    let thing = s.thinkers[thing_ref];

    let lump: usize;
    let flip: bool;

    let tr_x: Fixed = thing.x - s.view.pov.x;
    let tr_y: Fixed = thing.y - s.view.pov.y;
    let mut gxt: Fixed = tr_x * s.view.pov.angle.cos();
    let mut gyt: Fixed = -(tr_y * s.view.pov.angle.sin());
    let tz: Fixed = gxt - gyt;
    if tz < MINZ {
        return;
    }
    let xscale: Fixed = s.view.window.center_x / tz;
    gxt = -(tr_x * s.view.pov.angle.sin());
    gyt = tr_y * s.view.pov.angle.cos();
    let mut tx: Fixed = -(gyt + gxt);
    if tx.0.wrapping_abs() > (tz << 2).0 {
        return;
    }
    let sprframe = s.assets.sprite_frame(thing.sprite, thing.frame);
    if sprframe.rotate {
        let ang: Angle = s.view.pov.angle_to(thing.x, thing.y);
        let rot: u32 = ang
            .wrapping_sub(thing.angle)
            .wrapping_add((ANG45 / 2).wrapping_mul(Angle(9)))
            >> 29;
        lump = sprframe.lump[rot as usize];
        flip = sprframe.flip[rot as usize];
    } else {
        lump = sprframe.lump[0];
        flip = sprframe.flip[0];
    }
    let picture = s.assets.sprite_lumps[lump];
    tx -= picture.offset;
    let x1: i32 = (s.view.window.center_x + (tx * xscale)) >> FRACBITS;
    if x1 > s.view.window.columns {
        return;
    }
    tx += picture.width;
    let x2: i32 = ((s.view.window.center_x + (tx * xscale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    let vis: usize = new_vis_sprite(s);
    s.view.things.vissprites[vis].scale = xscale << s.view.window.detail_shift;
    s.view.things.vissprites[vis].gx = thing.x;
    s.view.things.vissprites[vis].gy = thing.y;
    s.view.things.vissprites[vis].gz = thing.z;
    s.view.things.vissprites[vis].gzt = thing.z + picture.top_offset;
    s.view.things.vissprites[vis].texturemid = s.view.things.vissprites[vis].gzt - s.view.pov.z;
    s.view.things.vissprites[vis].x1 = if x1 < 0 { 0 } else { x1 };
    s.view.things.vissprites[vis].x2 = if x2 >= s.view.window.columns {
        s.view.window.columns - 1
    } else {
        x2
    };
    let iscale: Fixed = FRACUNIT / xscale;
    if flip {
        s.view.things.vissprites[vis].startfrac = picture.width - Fixed(1);
        s.view.things.vissprites[vis].xiscale = -iscale;
    } else {
        s.view.things.vissprites[vis].startfrac = Fixed(0);
        s.view.things.vissprites[vis].xiscale = iscale;
    }
    if s.view.things.vissprites[vis].x1 > x1 {
        s.view.things.vissprites[vis].startfrac +=
            s.view.things.vissprites[vis].xiscale * (s.view.things.vissprites[vis].x1 - x1);
    }
    s.view.things.vissprites[vis].patch = lump;
    s.view.things.vissprites[vis].style = if thing.has(MobjFlags::SHADOW) {
        ColumnStyle::Fuzz
    } else {
        let light = if thing.frame & crate::info::BRIGHT != 0 {
            s.view.pov.fixed_light.unwrap_or(Light::FULL)
        } else {
            let scale = s.view.things.vissprites[vis].scale;
            s.view.light(s.view.things.light_level, scale)
        };
        match (thing.flags & MobjFlags::TRANSLATION).bits() >> MF_TRANSSHIFT {
            0 => ColumnStyle::Lit(light),
            player => ColumnStyle::Suit(light, SUIT_COLORS[player as usize - 1]),
        }
    };
}
pub fn add_sprites(s: &mut Scene, sec: SectorRef) {
    if s.level[sec].validcount == s.level.validcount {
        return;
    }
    s.level[sec].validcount = s.level.validcount;
    s.view.things.light_level = s.view.pov.light_level(s.level[sec].lightlevel, 0);
    let mut next = s.level[sec].thinglist;
    while let Some(thing) = next {
        project_sprite(s, thing);
        next = s.thinkers[thing].snext;
    }
}
pub fn draw_p_sprite(s: &mut Scene, psp: Pspdef, state: &State, clips: &SpriteClips) {
    let mut vis: Vissprite = Vissprite {
        x1: 0,
        x2: 0,
        gx: Fixed(0),
        gy: Fixed(0),
        gz: Fixed(0),
        gzt: Fixed(0),
        startfrac: Fixed(0),
        scale: Fixed(0),
        xiscale: Fixed(0),
        texturemid: Fixed(0),
        patch: 0,
        style: ColumnStyle::Fuzz,
    };
    let sprframe = s.assets.sprite_frame(state.sprite, state.frame);
    let lump = sprframe.lump[0];
    let flip = sprframe.flip[0];
    let mut tx: Fixed = psp.sx - 160 * FRACUNIT;
    let picture = s.assets.sprite_lumps[lump];
    tx -= picture.offset;
    let x1: i32 = (s.view.window.center_x + (tx * s.view.window.weapon_scale())) >> FRACBITS;
    if x1 > s.view.window.columns {
        return;
    }
    tx += picture.width;
    let x2: i32 = ((s.view.window.center_x + (tx * s.view.window.weapon_scale())) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    vis.texturemid = Fixed(BASEYCENTER << FRACBITS) + FRACUNIT / 2 - (psp.sy - picture.top_offset);
    vis.x1 = if x1 < 0 { 0 } else { x1 };
    vis.x2 = if x2 >= s.view.window.columns {
        s.view.window.columns - 1
    } else {
        x2
    };
    vis.scale = s.view.window.weapon_scale() << s.view.window.detail_shift;
    if flip {
        vis.xiscale = -s.view.window.weapon_step();
        vis.startfrac = picture.width - Fixed(1);
    } else {
        vis.xiscale = s.view.window.weapon_step();
        vis.startfrac = Fixed(0);
    }
    if vis.x1 > x1 {
        vis.startfrac += vis.xiscale * (vis.x1 - x1);
    }
    vis.patch = lump;
    let player = &s.roster.players[s.view.pov.player];
    vis.style = if player.shows_power(PowerType::Invisibility) {
        ColumnStyle::Fuzz
    } else {
        ColumnStyle::Lit(if state.frame & crate::info::BRIGHT != 0 {
            s.view.pov.fixed_light.unwrap_or(Light::FULL)
        } else {
            // as light as something very near
            s.view.light(s.view.things.light_level, Fixed::MAX)
        })
    };
    draw_vis_sprite(s, vis, clips);
}
pub fn draw_player_sprites(s: &mut Scene) {
    let mo = s.roster.players[s.view.pov.player].mobj();
    let sub = s.thinkers[mo].subsector;
    let sector = s.level[sub].sector;
    s.view.things.light_level = s.view.pov.light_level(s.level[sector].lightlevel, 0);
    let clips = SpriteClips::new(-1, s.view.window.height as i16);
    for psp in s.roster.players[s.view.pov.player].psprites {
        if let Some(state) = psp.state {
            draw_p_sprite(s, psp, state.info(), &clips);
        }
    }
}
/// Sorts the vissprites back to front (ascending scale, stable like vanilla's list selection sort).
pub fn sort_vis_sprites(s: &mut Scene) {
    let count = s.view.things.vissprite_p;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| s.view.things.vissprites[i].scale);
    s.view.things.vsprsorted = order;
}

/// The rows that hide a sprite: in each column the last one above and the first one below what can be
/// seen of it.
pub struct SpriteClips {
    top: [i16; SCREENWIDTH as usize],
    bottom: [i16; SCREENWIDTH as usize],
}

impl SpriteClips {
    /// Not clipped by a wall yet. As in vanilla, a wall whose own clip has this value does not hide
    /// anything.
    const OPEN: i16 = -2;

    fn new(top: i16, bottom: i16) -> Self {
        Self {
            top: [top; SCREENWIDTH as usize],
            bottom: [bottom; SCREENWIDTH as usize],
        }
    }

    /// Replaces the clips of some columns where no nearer wall has set them.
    fn close(rows: &mut [i16], mut clip: impl FnMut(i32) -> i16) {
        for (column, row) in rows.iter_mut().enumerate() {
            if *row == Self::OPEN {
                *row = clip(column as i32);
            }
        }
    }
}

/// Draws a sprite where the walls in front of it leave it to be seen. See-through walls behind it are
/// drawn first.
fn draw_sprite(s: &mut Scene, spr: Vissprite, walls: &[Drawseg]) {
    let mut clips = SpriteClips::new(SpriteClips::OPEN, SpriteClips::OPEN);
    for wall in walls.iter().rev() {
        let first = wall.first.max(spr.x1);
        let last = wall.last.min(spr.x2);
        if first > last {
            continue;
        }
        let near = wall.scale.start.max(wall.last_scale);
        let far = wall.scale.start.min(wall.last_scale);
        let is_behind = near < spr.scale
            || far < spr.scale && s.level.is_in_front_of_seg(spr.gx, spr.gy, wall.seg);
        if is_behind {
            s.draw_masked_wall(wall, first, last);
            continue;
        }
        let columns = first as usize..=last as usize;
        let row = |clip: Clip| {
            let openings = &s.view.walls.openings;
            move |column| clip.row(openings, column + first - wall.first)
        };
        if let Some(bottom) = wall.bottom
            && spr.gz < bottom.height
        {
            SpriteClips::close(&mut clips.bottom[columns.clone()], row(bottom.clip));
        }
        if let Some(top) = wall.top
            && spr.gzt > top.height
        {
            SpriteClips::close(&mut clips.top[columns], row(top.clip));
        }
    }
    let height = s.view.window.height as i16;
    SpriteClips::close(&mut clips.bottom, |_| height);
    SpriteClips::close(&mut clips.top, |_| -1);
    draw_vis_sprite(s, spr, &clips);
}
pub fn draw_masked(s: &mut Scene) {
    sort_vis_sprites(s);
    let walls = core::mem::take(&mut s.view.walls.drawsegs);
    for k in 0..s.view.things.vsprsorted.len() {
        let spr = s.view.things.vsprsorted[k];
        draw_sprite(s, s.view.things.vissprites[spr], &walls);
    }
    // what is left of the see-through walls
    for wall in walls.iter().rev() {
        s.draw_masked_wall(wall, wall.first, wall.last);
    }
    // keeps its memory for the next frame
    s.view.walls.drawsegs = walls;
    draw_player_sprites(s);
}

pub struct SpriteState {
    pub light_level: i32,
    pub vissprites: [Vissprite; 129],
    pub vissprite_p: usize,
    pub vsprsorted: Vec<usize>,
}
impl SpriteState {
    pub const fn new() -> Self {
        Self {
            light_level: 0,
            vissprites: [Vissprite {
                x1: 0,
                x2: 0,
                gx: Fixed(0),
                gy: Fixed(0),
                gz: Fixed(0),
                gzt: Fixed(0),
                startfrac: Fixed(0),
                scale: Fixed(0),
                xiscale: Fixed(0),
                texturemid: Fixed(0),
                patch: 0,
                style: ColumnStyle::Fuzz,
            }; 129],
            vissprite_p: 0,
            vsprsorted: Vec::new(),
        }
    }
}

#[derive(Copy, Clone)]
pub struct Vissprite {
    pub x1: i32,
    pub x2: i32,
    pub gx: Fixed,
    pub gy: Fixed,
    pub gz: Fixed,
    pub gzt: Fixed,
    pub startfrac: Fixed,
    pub scale: Fixed,
    pub xiscale: Fixed,
    pub texturemid: Fixed,
    pub patch: usize,
    pub style: ColumnStyle,
}
/// The first colors of the suits of the second to the fourth player: gray, brown and red.
const SUIT_COLORS: [u8; 3] = [0x60, 0x40, 0x20];
pub const MAXVISSPRITES: usize = 128;
pub const MINZ: Fixed = Fixed::from_int(4);
pub const BASEYCENTER: i32 = 100;
