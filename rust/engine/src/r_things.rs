//! Sprite and player-weapon rendering (C: r_things.c).
use crate::prelude::*;
use crate::r_data::{rd_i16, rd_i32};
use crate::r_draw::{Column, ColumnStyle, Light, Src};
use crate::r_plane::{CLIP_BOT, CLIP_NEGONE, CLIP_NULL, CLIP_SCREENH, CLIP_TOP};
use crate::r_segs::render_masked_seg_range;
use crate::renderer::Scene;
use crate::types::SectorRef;
use crate::types::*;
pub fn clear_sprites(s: &mut Scene) {
    s.view.things.vissprite_p = 0;
}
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
    let screen_top = s.view.main.centeryfrac - column.texture_mid * scale;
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
pub fn draw_vis_sprite(s: &mut Scene, vis: Vissprite) {
    let lump = vis.patch + s.assets.firstspritelump;
    let patch = &s.lumps[lump].data;
    let width = rd_i16(patch, 0) as i32;
    let mut frac = vis.startfrac;
    for x in vis.x1..=vis.x2 {
        let texturecolumn = frac >> FRACBITS;
        if !(0..width).contains(&texturecolumn) {
            panic!("R_DrawSpriteRange: bad texturecolumn");
        }
        let clip = |array: isize| s.view.plane.clipmem[(array + x as isize) as usize] as i32;
        let column = Column {
            x,
            top: clip(s.view.things.mceilingclip) + 1,
            bottom: clip(s.view.things.mfloorclip) - 1,
            source: Src::Lump(lump),
            start: rd_i32(patch, 8 + 4 * texturecolumn as usize) as usize,
            texture_mid: vis.texturemid,
            step: vis.xiscale.wrapping_abs().sar(s.view.main.detailshift),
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

    let tr_x: Fixed = thing.x - s.view.main.viewx;
    let tr_y: Fixed = thing.y - s.view.main.viewy;
    let mut gxt: Fixed = tr_x * s.view.main.viewcos;
    let mut gyt: Fixed = -(tr_y * s.view.main.viewsin);
    let tz: Fixed = gxt - gyt;
    if tz < MINZ {
        return;
    }
    let xscale: Fixed = s.view.main.projection / tz;
    gxt = -(tr_x * s.view.main.viewsin);
    gyt = tr_y * s.view.main.viewcos;
    let mut tx: Fixed = -(gyt + gxt);
    if tx.0.wrapping_abs() > (tz << 2).0 {
        return;
    }
    let sprframe = s.assets.sprite_frame(thing.sprite, thing.frame);
    if sprframe.rotate {
        let ang: Angle = s.view.main.point_to_angle(thing.x, thing.y);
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
    let x1: i32 = (s.view.main.centerxfrac + (tx * xscale)) >> FRACBITS;
    if x1 > s.view.draw.viewwidth {
        return;
    }
    tx += picture.width;
    let x2: i32 = ((s.view.main.centerxfrac + (tx * xscale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    let vis: usize = new_vis_sprite(s);
    s.view.things.vissprites[vis].scale = xscale << s.view.main.detailshift;
    s.view.things.vissprites[vis].gx = thing.x;
    s.view.things.vissprites[vis].gy = thing.y;
    s.view.things.vissprites[vis].gz = thing.z;
    s.view.things.vissprites[vis].gzt = thing.z + picture.top_offset;
    s.view.things.vissprites[vis].texturemid =
        s.view.things.vissprites[vis].gzt - s.view.main.viewz;
    s.view.things.vissprites[vis].x1 = if x1 < 0 { 0 } else { x1 };
    s.view.things.vissprites[vis].x2 = if x2 >= s.view.draw.viewwidth {
        s.view.draw.viewwidth - 1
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
        let light = s.view.main.fixed_light.unwrap_or_else(|| {
            if thing.frame & crate::info::BRIGHT != 0 {
                return Light::FULL;
            }
            let index = xscale >> (LIGHTSCALESHIFT - s.view.main.detailshift);
            s.view.things.spritelights[index.min(MAXLIGHTSCALE - 1) as usize]
        });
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
    let lightnum: i32 = (s.level[sec].lightlevel >> LIGHTSEGSHIFT) + s.view.main.extralight;
    s.view.things.spritelights =
        s.view.main.scalelight[lightnum.clamp(0, LIGHTLEVELS - 1) as usize];
    let mut next = s.level[sec].thinglist;
    while let Some(thing) = next {
        project_sprite(s, thing);
        next = s.thinkers[thing].snext;
    }
}
pub fn draw_p_sprite(s: &mut Scene, psp: Pspdef, state: &State) {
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
    let x1: i32 = (s.view.main.centerxfrac + (tx * s.view.things.pspritescale)) >> FRACBITS;
    if x1 > s.view.draw.viewwidth {
        return;
    }
    tx += picture.width;
    let x2: i32 = ((s.view.main.centerxfrac + (tx * s.view.things.pspritescale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    vis.texturemid = Fixed(BASEYCENTER << FRACBITS) + FRACUNIT / 2 - (psp.sy - picture.top_offset);
    vis.x1 = if x1 < 0 { 0 } else { x1 };
    vis.x2 = if x2 >= s.view.draw.viewwidth {
        s.view.draw.viewwidth - 1
    } else {
        x2
    };
    vis.scale = s.view.things.pspritescale << s.view.main.detailshift;
    if flip {
        vis.xiscale = -s.view.things.pspriteiscale;
        vis.startfrac = picture.width - Fixed(1);
    } else {
        vis.xiscale = s.view.things.pspriteiscale;
        vis.startfrac = Fixed(0);
    }
    if vis.x1 > x1 {
        vis.startfrac += vis.xiscale * (vis.x1 - x1);
    }
    vis.patch = lump;
    let player = &s.roster.players[s.view.main.viewplayer];
    vis.style = if player.shows_power(PowerType::Invisibility) {
        ColumnStyle::Fuzz
    } else {
        ColumnStyle::Lit(s.view.main.fixed_light.unwrap_or_else(|| {
            if state.frame & crate::info::BRIGHT != 0 {
                return Light::FULL;
            }
            s.view.things.spritelights[(MAXLIGHTSCALE - 1) as usize]
        }))
    };
    draw_vis_sprite(s, vis);
}
pub fn draw_player_sprites(s: &mut Scene) {
    let mo = s.roster.players[s.view.main.viewplayer].mobj();
    let sub = s.thinkers[mo].subsector;
    let sector = s.level[sub].sector;
    let lightnum = (s.level[sector].lightlevel >> LIGHTSEGSHIFT) + s.view.main.extralight;
    s.view.things.spritelights =
        s.view.main.scalelight[lightnum.clamp(0, LIGHTLEVELS - 1) as usize];
    s.view.things.mfloorclip = CLIP_SCREENH;
    s.view.things.mceilingclip = CLIP_NEGONE;
    for psp in s.roster.players[s.view.main.viewplayer].psprites {
        if let Some(state) = psp.state {
            draw_p_sprite(s, psp, state.info());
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
pub fn draw_sprite(s: &mut Scene, spri: usize) {
    let spr = &s.view.things.vissprites[spri].clone();
    let mut x: i32 = spr.x1;
    while x <= spr.x2 {
        s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize] = -2_i16;
        s.view.plane.clipmem[(CLIP_BOT + x as isize) as usize] =
            s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize];
        x += 1;
    }
    let mut ds: isize = s.view.bsp.ds_p as isize - 1;
    while ds >= 0 {
        let dsi = ds as usize;
        if !(s.view.bsp.drawsegs[dsi].x1 > spr.x2
            || s.view.bsp.drawsegs[dsi].x2 < spr.x1
            || s.view.bsp.drawsegs[dsi].silhouette == 0
                && s.view.bsp.drawsegs[dsi].maskedtexturecol == CLIP_NULL)
        {
            let lowscale: Fixed;
            let scale: Fixed;
            let r1: i32 = if s.view.bsp.drawsegs[dsi].x1 < spr.x1 {
                spr.x1
            } else {
                s.view.bsp.drawsegs[dsi].x1
            };
            let r2: i32 = if s.view.bsp.drawsegs[dsi].x2 > spr.x2 {
                spr.x2
            } else {
                s.view.bsp.drawsegs[dsi].x2
            };
            if s.view.bsp.drawsegs[dsi].scale1 > s.view.bsp.drawsegs[dsi].scale2 {
                lowscale = s.view.bsp.drawsegs[dsi].scale2;
                scale = s.view.bsp.drawsegs[dsi].scale1;
            } else {
                lowscale = s.view.bsp.drawsegs[dsi].scale1;
                scale = s.view.bsp.drawsegs[dsi].scale2;
            }
            if scale < spr.scale
                || lowscale < spr.scale
                    && s.level
                        .point_on_seg_side(spr.gx, spr.gy, s.view.bsp.drawsegs[dsi].curline)
                        == 0
            {
                if s.view.bsp.drawsegs[dsi].maskedtexturecol != CLIP_NULL {
                    render_masked_seg_range(s, dsi, r1, r2);
                }
            } else {
                let mut silhouette: i32 = s.view.bsp.drawsegs[dsi].silhouette;
                if spr.gz >= s.view.bsp.drawsegs[dsi].bsilheight {
                    silhouette &= !SIL_BOTTOM;
                }
                if spr.gzt <= s.view.bsp.drawsegs[dsi].tsilheight {
                    silhouette &= !SIL_TOP;
                }
                if silhouette == 1 {
                    x = r1;
                    while x <= r2 {
                        if s.view.plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
                            s.view.plane.clipmem[(CLIP_BOT + x as isize) as usize] =
                                s.view.plane.clipmem[(s.view.bsp.drawsegs[dsi].sprbottomclip
                                    + x as isize)
                                    as usize];
                        }
                        x += 1;
                    }
                } else if silhouette == 2 {
                    x = r1;
                    while x <= r2 {
                        if s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
                            s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize] =
                                s.view.plane.clipmem
                                    [(s.view.bsp.drawsegs[dsi].sprtopclip + x as isize) as usize];
                        }
                        x += 1;
                    }
                } else if silhouette == 3 {
                    x = r1;
                    while x <= r2 {
                        if s.view.plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
                            s.view.plane.clipmem[(CLIP_BOT + x as isize) as usize] =
                                s.view.plane.clipmem[(s.view.bsp.drawsegs[dsi].sprbottomclip
                                    + x as isize)
                                    as usize];
                        }
                        if s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
                            s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize] =
                                s.view.plane.clipmem
                                    [(s.view.bsp.drawsegs[dsi].sprtopclip + x as isize) as usize];
                        }
                        x += 1;
                    }
                }
            }
        }
        ds -= 1;
    }
    x = spr.x1;
    while x <= spr.x2 {
        if s.view.plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
            s.view.plane.clipmem[(CLIP_BOT + x as isize) as usize] = s.view.draw.viewheight as i16;
        }
        if s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
            s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize] = -1_i16;
        }
        x += 1;
    }
    s.view.things.mfloorclip = CLIP_BOT;
    s.view.things.mceilingclip = CLIP_TOP;
    draw_vis_sprite(s, *spr);
}
pub fn draw_masked(s: &mut Scene) {
    sort_vis_sprites(s);
    for k in 0..s.view.things.vsprsorted.len() {
        let spr = s.view.things.vsprsorted[k];
        draw_sprite(s, spr);
    }
    let mut ds: isize = s.view.bsp.ds_p as isize - 1;
    while ds >= 0 {
        let dsi = ds as usize;
        if s.view.bsp.drawsegs[dsi].maskedtexturecol != CLIP_NULL {
            let (dx1, dx2) = (s.view.bsp.drawsegs[dsi].x1, s.view.bsp.drawsegs[dsi].x2);
            render_masked_seg_range(s, dsi, dx1, dx2);
        }
        ds -= 1;
    }
    if crate::r_main::VIEWANGLEOFFSET == 0 {
        draw_player_sprites(s);
    }
}

pub struct SpriteState {
    pub pspritescale: Fixed,
    pub pspriteiscale: Fixed,
    pub spritelights: [Light; 48],
    pub vissprites: [Vissprite; 129],
    pub vissprite_p: usize,
    pub mfloorclip: isize,
    pub mceilingclip: isize,
    pub vsprsorted: Vec<usize>,
}
impl SpriteState {
    pub const fn new() -> Self {
        Self {
            pspritescale: Fixed(0),
            pspriteiscale: Fixed(0),
            spritelights: [Light::FULL; 48],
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
            mfloorclip: CLIP_NULL,
            mceilingclip: CLIP_NULL,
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
