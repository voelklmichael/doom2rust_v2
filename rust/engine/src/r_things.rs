//! Sprite and player-weapon rendering (C: r_things.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::prelude::*;
use crate::r_draw::ColumnStyle;
use crate::r_draw::R_Column;
use crate::r_draw::{src_bytes, Src, CM_NULL};
use crate::r_main::{R_PointOnSegSide, R_PointToAngle};
use crate::r_plane::{CLIP_BOT, CLIP_NEGONE, CLIP_NULL, CLIP_SCREENH, CLIP_TOP};
use crate::r_segs::R_RenderMaskedSegRange;
use crate::renderer::Scene;
use crate::types::SectorRef;
use crate::types::*;
use crate::w_wad::W_GetNumForName;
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
    fn finish(&self) -> Result<spritedef_t, String> {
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
            spriteframes.push(spriteframe_t {
                rotate,
                lump,
                flip: entry.flip,
            });
        }
        Ok(spritedef_t { spriteframes })
    }
}

/// Collects the frames of the sprite `name` from all sprite lumps.
fn build_sprite(g: &mut GameState, name: &'static str) -> Result<spritedef_t, String> {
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
            W_GetNumForName(&g.w_wad, &crate::cstr::name8(&lump_name))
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

pub fn R_InitSpriteDefs(g: &mut GameState, namelist: &[&'static str]) {
    let mut sprites = Vec::new();
    for &name in namelist.iter().take_while(|name| !name.is_empty()) {
        match build_sprite(g, name) {
            Ok(sprite) => sprites.push(sprite),
            Err(message) => I_Error(g, &message),
        }
    }
    g.renderer.things.sprites = sprites;
}
pub fn R_InitSprites(g: &mut GameState, namelist: &[&'static str]) {
    for i in 0..SCREENWIDTH {
        g.renderer.plane.clipmem[(CLIP_NEGONE + i as isize) as usize] = -1_i16;
    }
    R_InitSpriteDefs(g, namelist);
}
pub fn R_ClearSprites(s: &mut Scene) {
    s.view.things.vissprite_p = 0;
}
/// Index of a new vissprite; at the limit the extra overflow slot (index MAXVISSPRITES) is reused.
pub fn R_NewVisSprite(s: &mut Scene) -> usize {
    if s.view.things.vissprite_p == MAXVISSPRITES as usize {
        return MAXVISSPRITES as usize;
    }
    s.view.things.vissprite_p += 1;
    s.view.things.vissprite_p - 1
}
/// Draws the posts of the patch column starting at `col_ofs` in `src`; bytes outside the
/// source read as 0xff (end of column).
pub fn R_DrawMaskedColumn(s: &mut Scene, src: Src, col_ofs: usize) {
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
            R_Column(s);
        }
        p = p.wrapping_add(length as usize).wrapping_add(4);
    }
    s.view.draw.dc_texturemid = basetexturemid;
}
pub fn R_DrawVisSprite(s: &mut Scene, vis: vissprite_t) {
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
        R_DrawMaskedColumn(s, Src::Lump(lump), colofs);
        s.view.draw.dc_x += 1;
        frac += vis.xiscale;
    }
    s.view.main.column_style = ColumnStyle::Normal;
}
pub fn R_ProjectSprite(s: &mut Scene, thing_ref: MobjRef) {
    let thing = *s.thinkers.mobj(thing_ref);

    let mut gxt: Fixed;
    let mut gyt: Fixed;
    let mut tx: Fixed;

    let lump: usize;
    let rot: u32;
    let flip: bool;
    let mut index: i32;

    let ang: Angle;

    let tr_x: Fixed = thing.x - s.view.main.viewx;
    let tr_y: Fixed = thing.y - s.view.main.viewy;
    gxt = tr_x * s.view.main.viewcos;
    gyt = -(tr_y * s.view.main.viewsin);
    let tz: Fixed = gxt - gyt;
    if tz < MINZ {
        return;
    }
    let xscale: Fixed = s.view.main.projection / tz;
    gxt = -(tr_x * s.view.main.viewsin);
    gyt = tr_y * s.view.main.viewcos;
    tx = -(gyt + gxt);
    if tx.0.wrapping_abs() > (tz << 2).0 {
        return;
    }
    if thing.sprite as usize >= s.view.things.sprites.len() {
        panic!("R_ProjectSprite: invalid sprite number {} ", {
            thing.sprite
        });
    }
    let sprdef = &s.view.things.sprites[thing.sprite as usize];
    if (thing.frame & FF_FRAMEMASK) as usize >= sprdef.spriteframes.len() {
        panic!(
            "R_ProjectSprite: invalid sprite frame {} : {} ",
            { thing.sprite },
            thing.frame
        );
    }
    let sprframe = sprdef.spriteframes[(thing.frame & FF_FRAMEMASK) as usize];
    if sprframe.rotate {
        ang = R_PointToAngle(&s.view.main, thing.x, thing.y);
        rot = ang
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
    let vis: usize = R_NewVisSprite(s);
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
        index = xscale >> (LIGHTSCALESHIFT - s.view.main.detailshift);
        if index >= MAXLIGHTSCALE {
            index = MAXLIGHTSCALE - 1;
        }
        s.view.things.vissprites[vis].colormap = s.view.things.spritelights[index as usize];
    };
}
pub fn R_AddSprites(s: &mut Scene, sec: SectorRef) {
    let mut thing: MobjRef;

    if sec.get(&s.level).validcount == s.level.validcount {
        return;
    }
    sec.get_mut(&mut s.level).validcount = s.level.validcount;
    let lightnum: i32 = (sec.get(&s.level).lightlevel >> LIGHTSEGSHIFT) + s.view.main.extralight;
    s.view.things.spritelights =
        s.view.main.scalelight[lightnum.clamp(0, LIGHTLEVELS - 1) as usize];
    thing = sec.get(&s.level).thinglist;
    while !thing.is_none() {
        R_ProjectSprite(s, thing);
        thing = s.thinkers.mobj(thing).snext;
    }
}
pub fn R_DrawPSprite(s: &mut Scene, psp_index: usize) {
    let psp = s.roster.players[s.view.main.viewplayer].psprites[psp_index];
    let mut tx: Fixed;

    let mut vis: vissprite_t = vissprite_s {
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
    if psp.state.get(&s.info).sprite as usize >= s.view.things.sprites.len() {
        panic!("R_ProjectSprite: invalid sprite number {} ", {
            psp.state.get(&s.info).sprite
        });
    }
    let sprdef = &s.view.things.sprites[psp.state.get(&s.info).sprite as usize];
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
    tx = psp.sx - 160 * FRACUNIT;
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
    if s.roster.players[s.view.main.viewplayer].powers[pw_invisibility] > 4 * 32
        || s.roster.players[s.view.main.viewplayer].powers[pw_invisibility] & 8 != 0
    {
        vis.colormap = CM_NULL;
    } else if s.view.main.fixedcolormap != CM_NULL {
        vis.colormap = s.view.main.fixedcolormap;
    } else if psp.state.get(&s.info).frame & FF_FULLBRIGHT != 0 {
        vis.colormap = 0;
    } else {
        vis.colormap = s.view.things.spritelights[(MAXLIGHTSCALE - 1) as usize];
    }
    R_DrawVisSprite(s, vis);
}
pub fn R_DrawPlayerSprites(s: &mut Scene) {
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
            R_DrawPSprite(s, i);
        }
    }
}
/// Sorts the vissprites back to front (ascending scale, stable like vanilla's list selection sort).
pub fn R_SortVisSprites(s: &mut Scene) {
    let count = s.view.things.vissprite_p;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| s.view.things.vissprites[i].scale);
    s.view.things.vsprsorted = order;
}
pub fn R_DrawSprite(s: &mut Scene, spri: usize) {
    let spr = &s.view.things.vissprites[spri].clone();
    let mut ds: isize;
    let mut x: i32;
    let mut r1: i32;
    let mut r2: i32;
    let mut scale: Fixed;
    let mut lowscale: Fixed;
    let mut silhouette: i32;
    x = spr.x1;
    while x <= spr.x2 {
        s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize] = -2_i16;
        s.view.plane.clipmem[(CLIP_BOT + x as isize) as usize] =
            s.view.plane.clipmem[(CLIP_TOP + x as isize) as usize];
        x += 1;
    }
    ds = s.view.bsp.ds_p as isize - 1;
    while ds >= 0 {
        let dsi = ds as usize;
        if !(s.view.bsp.drawsegs[dsi].x1 > spr.x2
            || s.view.bsp.drawsegs[dsi].x2 < spr.x1
            || s.view.bsp.drawsegs[dsi].silhouette == 0
                && s.view.bsp.drawsegs[dsi].maskedtexturecol == CLIP_NULL)
        {
            r1 = if s.view.bsp.drawsegs[dsi].x1 < spr.x1 {
                spr.x1
            } else {
                s.view.bsp.drawsegs[dsi].x1
            };
            r2 = if s.view.bsp.drawsegs[dsi].x2 > spr.x2 {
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
                    && R_PointOnSegSide(&s.level, spr.gx, spr.gy, s.view.bsp.drawsegs[dsi].curline)
                        == 0
            {
                if s.view.bsp.drawsegs[dsi].maskedtexturecol != CLIP_NULL {
                    R_RenderMaskedSegRange(s, dsi, r1, r2);
                }
            } else {
                silhouette = s.view.bsp.drawsegs[dsi].silhouette;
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
    R_DrawVisSprite(s, *spr);
}
pub fn R_DrawMasked(s: &mut Scene) {
    let mut ds: isize;
    R_SortVisSprites(s);
    for k in 0..s.view.things.vsprsorted.len() {
        let spr = s.view.things.vsprsorted[k];
        R_DrawSprite(s, spr);
    }
    ds = s.view.bsp.ds_p as isize - 1;
    while ds >= 0 {
        let dsi = ds as usize;
        if s.view.bsp.drawsegs[dsi].maskedtexturecol != CLIP_NULL {
            let (dx1, dx2) = (s.view.bsp.drawsegs[dsi].x1, s.view.bsp.drawsegs[dsi].x2);
            R_RenderMaskedSegRange(s, dsi, dx1, dx2);
        }
        ds -= 1;
    }
    if crate::r_main::VIEWANGLEOFFSET == 0 {
        R_DrawPlayerSprites(s);
    }
}

pub struct RThingsState {
    pub pspritescale: Fixed,
    pub pspriteiscale: Fixed,
    pub spritelights: [usize; 48],
    pub sprites: Vec<spritedef_t>,
    pub vissprites: [vissprite_t; 129],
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
            vissprites: [vissprite_s {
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
