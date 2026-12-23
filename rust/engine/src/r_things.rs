//! Sprite and player-weapon rendering (C: r_things.c).
use crate::game::GameState;
use crate::i_system::i_error;
use crate::prelude::*;
use crate::r_draw::r_column;
use crate::r_draw::ColumnStyle;
use crate::r_draw::{src_bytes, Src, CM_NULL};
use crate::r_main::{point_on_seg_side, point_to_angle};
use crate::r_plane::{CLIP_BOT, CLIP_NEGONE, CLIP_NULL, CLIP_SCREENH, CLIP_TOP};
use crate::r_segs::render_masked_seg_range;
use crate::renderer::Scene;
use crate::types::SectorRef;
use crate::types::*;
use crate::w_wad::get_num_for_name;
const MAX_SPRITE_FRAMES: usize = 29;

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

fn frame_letter(frame: usize) -> char {
    char::from(b'A' + frame as u8)
}

impl SpriteBuilder {
    fn new(name: &'static str) -> Self {
        SpriteBuilder {
            name,
            frames: [FrameLumps {
                rotates: None,
                lump: [None; 8],
                flip: [false; 8],
            }; MAX_SPRITE_FRAMES],
            count: 0,
        }
    }

    /// Records sprite lump `lump` for `frame` seen from `rotation` (0: from every direction).
    fn install(
        &mut self,
        lump: usize,
        frame: usize,
        rotation: usize,
        flipped: bool,
    ) -> Result<(), String> {
        if frame >= MAX_SPRITE_FRAMES || rotation > 8 {
            return Err(format!(
                "R_InstallSpriteLump: Bad frame characters in lump {}",
                lump
            ));
        }
        self.count = self.count.max(frame + 1);
        let (name, letter) = (self.name, frame_letter(frame));
        let entry = &mut self.frames[frame];
        if rotation == 0 {
            match entry.rotates {
                Some(false) => {
                    return Err(format!(
                        "R_InitSprites: Sprite {name} frame {letter} has multip rot=0 lump"
                    ))
                }
                Some(true) => {
                    return Err(format!(
                        "R_InitSprites: Sprite {name} frame {letter} has rotations and a rot=0 lump"
                    ))
                }
                None => {}
            }
            entry.rotates = Some(false);
            entry.lump = [Some(lump); 8];
            entry.flip = [flipped; 8];
            return Ok(());
        }
        if entry.rotates == Some(false) {
            return Err(format!(
                "R_InitSprites: Sprite {name} frame {letter} has rotations and a rot=0 lump"
            ));
        }
        entry.rotates = Some(true);
        let direction = rotation - 1;
        if entry.lump[direction].is_some() {
            return Err(format!(
                "R_InitSprites: Sprite {name} : {letter} : {rotation} has two lumps mapped to it"
            ));
        }
        entry.lump[direction] = Some(lump);
        entry.flip[direction] = flipped;
        Ok(())
    }

    /// The finished sprite; every frame up to the highest must be complete.
    fn finish(&self) -> Result<Spritedef, String> {
        let name = self.name;
        let mut spriteframes = Vec::with_capacity(self.count);
        for (frame, entry) in self.frames[..self.count].iter().enumerate() {
            let letter = frame_letter(frame);
            let Some(rotate) = entry.rotates else {
                return Err(format!(
                    "R_InitSprites: No patches found for {name} frame {letter}"
                ));
            };
            let mut lump = [0; 8];
            for (to, from) in lump.iter_mut().zip(entry.lump) {
                *to = from.ok_or_else(|| {
                    format!("R_InitSprites: Sprite {name} frame {letter} is missing rotations")
                })?;
            }
            spriteframes.push(Spriteframe {
                rotate,
                lump,
                flip: entry.flip,
            });
        }
        Ok(Spritedef { spriteframes })
    }
}

/// Collects the frames of the sprite `name` from all sprite lumps.
fn build_sprite(g: &mut GameState, name: &'static str) -> Result<Spritedef, String> {
    let mut sprite = SpriteBuilder::new(name);
    let first = g.assets.firstspritelump;
    for l in first..=g.assets.lastspritelump {
        let lump_name = g.w_wad.lumps[l as usize].name;
        if !lump_name[..4].eq_ignore_ascii_case(&name.as_bytes()[..4]) {
            continue;
        }
        // frame letter and rotation digit; characters before 'A' or '0' wrap to a bad value
        let part = |at: usize, zero: u8| lump_name[at].wrapping_sub(zero) as usize;
        let patched = if g.doomstat.modifiedgame {
            get_num_for_name(&g.w_wad, &crate::cstr::name8(&lump_name))
        } else {
            l
        };
        sprite.install(
            (patched - first) as usize,
            part(4, b'A'),
            part(5, b'0'),
            false,
        )?;
        if lump_name[6] != 0 {
            sprite.install((l - first) as usize, part(6, b'A'), part(7, b'0'), true)?;
        }
    }
    sprite.finish()
}

pub fn init_sprite_defs(g: &mut GameState, namelist: &[&'static str]) {
    let mut sprites = Vec::new();
    for &name in namelist.iter().take_while(|name| !name.is_empty()) {
        match build_sprite(g, name) {
            Ok(sprite) => sprites.push(sprite),
            Err(message) => i_error(g, &message),
        }
    }
    g.renderer.things.sprites = sprites;
}
pub fn init_sprites(g: &mut GameState, namelist: &[&'static str]) {
    for i in 0..SCREENWIDTH {
        g.renderer.plane.clipmem[(CLIP_NEGONE + i as isize) as usize] = -1_i16;
    }
    init_sprite_defs(g, namelist);
}
pub fn clear_sprites(s: &mut Scene) {
    s.view.things.vissprite_p = 0;
}
/// Index of a new vissprite; at the limit the extra overflow slot (index MAXVISSPRITES) is reused.
pub fn new_vis_sprite(s: &mut Scene) -> usize {
    if s.view.things.vissprite_p == MAXVISSPRITES as usize {
        return MAXVISSPRITES as usize;
    }
    s.view.things.vissprite_p += 1;
    s.view.things.vissprite_p - 1
}
/// Draws the posts of the patch column starting at `col_ofs` in `src`; bytes outside the
/// source read as 0xff (end of column).
pub fn draw_masked_column(s: &mut Scene, src: Src, col_ofs: usize) {
    let basetexturemid = s.view.draw.dc_texturemid;
    let mut p = col_ofs;
    loop {
        let (topdelta, length) = {
            let d = src_bytes(&s.lumps, &s.assets.texturecomposite, src);
            (
                d.get(p).copied().unwrap_or(0xff) as i32,
                d.get(p.wrapping_add(1)).copied().unwrap_or(0) as i32,
            )
        };
        if topdelta == 0xff {
            break;
        }
        let topscreen = s
            .view
            .things
            .sprtopscreen
            .wrapping_add(s.view.things.spryscale.wrapping_mul(topdelta));
        let bottomscreen = topscreen.wrapping_add(s.view.things.spryscale.wrapping_mul(length));
        s.view.draw.dc_yl = (topscreen + FRACUNIT - Fixed(1)) >> FRACBITS;
        s.view.draw.dc_yh = (bottomscreen - Fixed(1)) >> FRACBITS;
        let x = s.view.draw.dc_x as isize;
        if s.view.draw.dc_yh >= s.view.plane.clipmem[(s.view.things.mfloorclip + x) as usize] as i32
        {
            s.view.draw.dc_yh =
                s.view.plane.clipmem[(s.view.things.mfloorclip + x) as usize] as i32 - 1;
        }
        if s.view.draw.dc_yl
            <= s.view.plane.clipmem[(s.view.things.mceilingclip + x) as usize] as i32
        {
            s.view.draw.dc_yl =
                s.view.plane.clipmem[(s.view.things.mceilingclip + x) as usize] as i32 + 1;
        }
        if s.view.draw.dc_yl <= s.view.draw.dc_yh {
            s.view.draw.dc_source = src;
            s.view.draw.dc_source_ofs = p.wrapping_add(3);
            s.view.draw.dc_texturemid = basetexturemid - Fixed(topdelta << FRACBITS);
            r_column(s);
        }
        p = p.wrapping_add(length as usize).wrapping_add(4);
    }
    s.view.draw.dc_texturemid = basetexturemid;
}
pub fn draw_vis_sprite(s: &mut Scene, vis: Vissprite) {
    let lump = vis.patch + s.assets.firstspritelump as usize;
    s.view.draw.dc_colormap = vis.colormap;
    if s.view.draw.dc_colormap == CM_NULL {
        s.view.main.column_style = ColumnStyle::Fuzz;
    } else if vis.mobjflags & MF_TRANSLATION != 0 {
        s.view.main.column_style = ColumnStyle::Translated;
        s.view.draw.dc_translation =
            (((vis.mobjflags & MF_TRANSLATION) >> (MF_TRANSSHIFT - 8)) as isize - 256) as usize;
    }
    s.view.draw.dc_iscale = Fixed(vis.xiscale.wrapping_abs() >> s.view.main.detailshift);
    s.view.draw.dc_texturemid = vis.texturemid;
    let mut frac = vis.startfrac;
    s.view.things.spryscale = vis.scale;
    s.view.things.sprtopscreen =
        s.view.main.centeryfrac - (s.view.draw.dc_texturemid * s.view.things.spryscale);
    s.view.draw.dc_x = vis.x1;
    while s.view.draw.dc_x <= vis.x2 {
        let texturecolumn = frac >> FRACBITS;
        let (width, colofs) = {
            let d = &s.lumps[lump].data;
            (
                crate::r_data::rd_i16(d, 0) as i32,
                crate::r_data::rd_i32(
                    d,
                    8usize.wrapping_add((texturecolumn as isize as usize).wrapping_mul(4)),
                ) as usize,
            )
        };
        if texturecolumn < Fixed(0).0 || texturecolumn >= Fixed(width).0 {
            panic!("R_DrawSpriteRange: bad texturecolumn");
        }
        draw_masked_column(s, Src::Lump(lump), colofs);
        s.view.draw.dc_x += 1;
        frac += vis.xiscale;
    }
    s.view.main.column_style = ColumnStyle::Normal;
}
pub fn project_sprite(s: &mut Scene, thing_ref: MobjRef) {
    let thing = *s.thinkers.mobj(thing_ref);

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
    if thing.sprite >= s.view.things.sprites.len() {
        panic!("R_ProjectSprite: invalid sprite number {} ", {
            thing.sprite
        });
    }
    let sprdef = &s.view.things.sprites[thing.sprite];
    if (thing.frame & FF_FRAMEMASK) as usize >= sprdef.spriteframes.len() {
        panic!(
            "R_ProjectSprite: invalid sprite frame {} : {} ",
            { thing.sprite },
            thing.frame
        );
    }
    let sprframe = sprdef.spriteframes[(thing.frame & FF_FRAMEMASK) as usize];
    if sprframe.rotate {
        let ang: Angle = point_to_angle(&s.view.main, thing.x, thing.y);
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
    tx -= s.assets.spriteoffset[lump];
    let x1: i32 = (s.view.main.centerxfrac + (tx * xscale)) >> FRACBITS;
    if x1 > s.view.draw.viewwidth {
        return;
    }
    tx += s.assets.spritewidth[lump];
    let x2: i32 = ((s.view.main.centerxfrac + (tx * xscale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    let vis: usize = new_vis_sprite(s);
    s.view.things.vissprites[vis].mobjflags = thing.flags;
    s.view.things.vissprites[vis].scale = xscale << s.view.main.detailshift;
    s.view.things.vissprites[vis].gx = thing.x;
    s.view.things.vissprites[vis].gy = thing.y;
    s.view.things.vissprites[vis].gz = thing.z;
    s.view.things.vissprites[vis].gzt = thing.z + s.assets.spritetopoffset[lump];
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
        s.view.things.vissprites[vis].startfrac = s.assets.spritewidth[lump] - Fixed(1);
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
    if thing.flags & MF_SHADOW != 0 {
        s.view.things.vissprites[vis].colormap = CM_NULL;
    } else if s.view.main.fixedcolormap != CM_NULL {
        s.view.things.vissprites[vis].colormap = s.view.main.fixedcolormap;
    } else if thing.frame & FF_FULLBRIGHT != 0 {
        s.view.things.vissprites[vis].colormap = 0;
    } else {
        let mut index: i32 = xscale >> (LIGHTSCALESHIFT - s.view.main.detailshift);
        if index >= MAXLIGHTSCALE {
            index = MAXLIGHTSCALE - 1;
        }
        s.view.things.vissprites[vis].colormap = s.view.things.spritelights[index as usize];
    };
}
pub fn add_sprites(s: &mut Scene, sec: SectorRef) {
    if sec.get(&s.level).validcount == s.level.validcount {
        return;
    }
    sec.get_mut(&mut s.level).validcount = s.level.validcount;
    let lightnum: i32 = (sec.get(&s.level).lightlevel >> LIGHTSEGSHIFT) + s.view.main.extralight;
    s.view.things.spritelights =
        s.view.main.scalelight[lightnum.clamp(0, LIGHTLEVELS - 1) as usize];
    let mut thing: MobjRef = sec.get(&s.level).thinglist;
    while !thing.is_none() {
        project_sprite(s, thing);
        thing = s.thinkers.mobj(thing).snext;
    }
}
pub fn draw_p_sprite(s: &mut Scene, psp_index: usize) {
    let psp = s.roster.players[s.view.main.viewplayer].psprites[psp_index];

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
        colormap: CM_NULL,
        mobjflags: 0,
    };
    if psp.state.get(&s.info).sprite >= s.view.things.sprites.len() {
        panic!("R_ProjectSprite: invalid sprite number {} ", {
            psp.state.get(&s.info).sprite
        });
    }
    let sprdef = &s.view.things.sprites[psp.state.get(&s.info).sprite];
    if (psp.state.get(&s.info).frame & FF_FRAMEMASK) as usize >= sprdef.spriteframes.len() {
        panic!(
            "R_ProjectSprite: invalid sprite frame {} : {} ",
            { psp.state.get(&s.info).sprite },
            psp.state.get(&s.info).frame
        );
    }
    let sprframe = sprdef.spriteframes[(psp.state.get(&s.info).frame & FF_FRAMEMASK) as usize];
    let lump = sprframe.lump[0];
    let flip = sprframe.flip[0];
    let mut tx: Fixed = psp.sx - 160 * FRACUNIT;
    tx -= s.assets.spriteoffset[lump];
    let x1: i32 = (s.view.main.centerxfrac + (tx * s.view.things.pspritescale)) >> FRACBITS;
    if x1 > s.view.draw.viewwidth {
        return;
    }
    tx += s.assets.spritewidth[lump];
    let x2: i32 = ((s.view.main.centerxfrac + (tx * s.view.things.pspritescale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    vis.mobjflags = 0;
    vis.texturemid =
        Fixed(BASEYCENTER << FRACBITS) + FRACUNIT / 2 - (psp.sy - s.assets.spritetopoffset[lump]);
    vis.x1 = if x1 < 0 { 0 } else { x1 };
    vis.x2 = if x2 >= s.view.draw.viewwidth {
        s.view.draw.viewwidth - 1
    } else {
        x2
    };
    vis.scale = s.view.things.pspritescale << s.view.main.detailshift;
    if flip {
        vis.xiscale = -s.view.things.pspriteiscale;
        vis.startfrac = s.assets.spritewidth[lump] - Fixed(1);
    } else {
        vis.xiscale = s.view.things.pspriteiscale;
        vis.startfrac = Fixed(0);
    }
    if vis.x1 > x1 {
        vis.startfrac += vis.xiscale * (vis.x1 - x1);
    }
    vis.patch = lump;
    if s.roster.players[s.view.main.viewplayer].powers[PwInvisibility] > 4 * 32
        || s.roster.players[s.view.main.viewplayer].powers[PwInvisibility] & 8 != 0
    {
        vis.colormap = CM_NULL;
    } else if s.view.main.fixedcolormap != CM_NULL {
        vis.colormap = s.view.main.fixedcolormap;
    } else if psp.state.get(&s.info).frame & FF_FULLBRIGHT != 0 {
        vis.colormap = 0;
    } else {
        vis.colormap = s.view.things.spritelights[(MAXLIGHTSCALE - 1) as usize];
    }
    draw_vis_sprite(s, vis);
}
pub fn draw_player_sprites(s: &mut Scene) {
    let mo = s.roster.players[s.view.main.viewplayer].mo;
    let sub = s.thinkers.mobj(mo).subsector;
    let sector = sub.get(&s.level).sector;
    let lightnum = (sector.get(&s.level).lightlevel >> LIGHTSEGSHIFT) + s.view.main.extralight;
    s.view.things.spritelights =
        s.view.main.scalelight[lightnum.clamp(0, LIGHTLEVELS - 1) as usize];
    s.view.things.mfloorclip = CLIP_SCREENH;
    s.view.things.mceilingclip = CLIP_NEGONE;
    for i in 0..NUMPSPRITES {
        if !s.roster.players[s.view.main.viewplayer].psprites[i]
            .state
            .is_none()
        {
            draw_p_sprite(s, i);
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
                    && point_on_seg_side(&s.level, spr.gx, spr.gy, s.view.bsp.drawsegs[dsi].curline)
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

pub struct RThingsState {
    pub pspritescale: Fixed,
    pub pspriteiscale: Fixed,
    pub spritelights: [usize; 48],
    pub sprites: Vec<Spritedef>,
    pub vissprites: [Vissprite; 129],
    pub vissprite_p: usize,
    pub mfloorclip: isize,
    pub mceilingclip: isize,
    pub spryscale: Fixed,
    pub sprtopscreen: Fixed,
    pub vsprsorted: Vec<usize>,
}
impl RThingsState {
    pub const fn new() -> Self {
        Self {
            pspritescale: Fixed(0),
            pspriteiscale: Fixed(0),
            spritelights: [0; 48],
            sprites: Vec::new(),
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
                colormap: CM_NULL,
                mobjflags: 0,
            }; 129],
            vissprite_p: 0,
            mfloorclip: CLIP_NULL,
            mceilingclip: CLIP_NULL,
            spryscale: Fixed(0),
            sprtopscreen: Fixed(0),
            vsprsorted: Vec::new(),
        }
    }
}

#[derive(Copy, Clone)]
pub struct Spriteframe {
    /// Whether the frame looks different from each of 8 directions.
    pub rotate: bool,
    /// Lump of each direction, counted from the first sprite lump.
    pub lump: [usize; 8],
    pub flip: [bool; 8],
}
#[derive(Clone, Default)]
pub struct Spritedef {
    pub spriteframes: Vec<Spriteframe>,
}
pub const MF_TRANSLATION: i32 = 201326592;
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
    pub colormap: usize,
    pub mobjflags: i32,
}
pub const FF_FULLBRIGHT: i32 = 0x8000_i32;
pub const MAXVISSPRITES: i32 = 128;
pub const MINZ: Fixed = Fixed::from_int(4);
pub const BASEYCENTER: i32 = 100;
