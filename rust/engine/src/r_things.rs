//! Sprite and player-weapon rendering (C: r_things.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::prelude::*;
use crate::r_draw::{src_bytes, Src, CM_NULL};
use crate::r_main::{R_PointOnSegSide, R_PointToAngle};
use crate::r_plane::{CLIP_BOT, CLIP_NEGONE, CLIP_NULL, CLIP_SCREENH, CLIP_TOP};
use crate::r_segs::R_RenderMaskedSegRange;
use crate::types::SectorRef;
use crate::types::*;
use crate::w_wad::W_GetNumForName;
use crate::w_wad::W_LumpData;
pub fn R_InstallSpriteLump(
    g: &mut GameState,
    lump: i32,
    frame: u32,
    mut rotation: u32,
    flipped: bool,
) {
    if frame >= 29_u32 || rotation > 8_u32 {
        I_Error(
            g,
            &::alloc::format!("R_InstallSpriteLump: Bad frame characters in lump {}", lump),
        );
    }
    if frame as i32 > g.renderer.things.maxframe {
        g.renderer.things.maxframe = frame as i32;
    }
    if rotation == 0_u32 {
        if g.renderer.things.sprtemp[frame as usize].rotate == 0 {
            {
                let __a0 = &::alloc::format!(
                    "R_InitSprites: Sprite {} frame {} has multip rot=0 lump",
                    g.renderer.things.spritename,
                    ((('A' as i32 as u32).wrapping_add(frame)) as u8 as char)
                );
                I_Error(g, __a0);
            };
        }
        if g.renderer.things.sprtemp[frame as usize].rotate == 1 {
            {
                let __a0 = &::alloc::format!(
                    "R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump",
                    g.renderer.things.spritename,
                    ((('A' as i32 as u32).wrapping_add(frame)) as u8 as char)
                );
                I_Error(g, __a0);
            };
        }
        g.renderer.things.sprtemp[frame as usize].rotate = 0;
        for r in 0..8 {
            g.renderer.things.sprtemp[frame as usize].lump[r as usize] =
                (lump - g.assets.firstspritelump) as i16;
            g.renderer.things.sprtemp[frame as usize].flip[r as usize] = flipped as byte;
        }
        return;
    }
    if g.renderer.things.sprtemp[frame as usize].rotate == 0 {
        {
            let __a0 = &::alloc::format!(
                "R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump",
                g.renderer.things.spritename,
                ((('A' as i32 as u32).wrapping_add(frame)) as u8 as char)
            );
            I_Error(g, __a0);
        };
    }
    g.renderer.things.sprtemp[frame as usize].rotate = 1;
    rotation = rotation.wrapping_sub(1);
    if g.renderer.things.sprtemp[frame as usize].lump[rotation as usize] as i32 != -1 {
        {
            let __a0 = &::alloc::format!(
                "R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it",
                g.renderer.things.spritename,
                ((('A' as i32 as u32).wrapping_add(frame)) as u8 as char),
                ((('1' as i32 as u32).wrapping_add(rotation)) as u8 as char)
            );
            I_Error(g, __a0);
        };
    }
    g.renderer.things.sprtemp[frame as usize].lump[rotation as usize] =
        (lump - g.assets.firstspritelump) as i16;
    g.renderer.things.sprtemp[frame as usize].flip[rotation as usize] = flipped as byte;
}
pub fn R_InitSpriteDefs(g: &mut GameState, namelist: &[&'static str]) {
    let mut l: i32;
    let mut frame: i32;
    let mut rotation: i32;

    let mut patched: i32;
    g.renderer.things.numsprites = namelist
        .iter()
        .position(|s| s.is_empty())
        .unwrap_or(namelist.len()) as i32;
    if g.renderer.things.numsprites == 0 {
        return;
    }
    g.renderer.things.sprites = vec![
        spritedef_t {
            numframes: 0,
            spriteframes: Vec::new()
        };
        g.renderer.things.numsprites as usize
    ];
    let start: i32 = g.assets.firstspritelump - 1;
    let end: i32 = g.assets.lastspritelump + 1;
    for i in 0..g.renderer.things.numsprites {
        g.renderer.things.spritename = namelist[i as usize];
        g.renderer.things.sprtemp = [spriteframe_t {
            rotate: u32::MAX,
            lump: [-1; 8],
            flip: [0xff; 8],
        }; 29];
        g.renderer.things.maxframe = -1;
        l = start + 1;
        while l < end {
            let lump_name4: [u8; 4] = {
                let n = &g.w_wad.lumps[l as usize].name;
                [n[0] as u8, n[1] as u8, n[2] as u8, n[3] as u8]
            };
            if lump_name4.eq_ignore_ascii_case(&g.renderer.things.spritename.as_bytes()[..4]) {
                frame = g.w_wad.lumps[l as usize].name[4_usize] as i32 - 'A' as i32;
                rotation = g.w_wad.lumps[l as usize].name[5_usize] as i32 - '0' as i32;
                if g.doomstat.modifiedgame {
                    patched = {
                        let __a0 = crate::cstr::name8(&g.w_wad.lumps[l as usize].name).to_string();
                        W_GetNumForName(g, &__a0)
                    };
                } else {
                    patched = l;
                }
                R_InstallSpriteLump(g, patched, frame as u32, rotation as u32, false);
                if g.w_wad.lumps[l as usize].name[6_usize] != 0 {
                    frame = g.w_wad.lumps[l as usize].name[6_usize] as i32 - 'A' as i32;
                    rotation = g.w_wad.lumps[l as usize].name[7_usize] as i32 - '0' as i32;
                    R_InstallSpriteLump(g, l, frame as u32, rotation as u32, true);
                }
            }
            l += 1;
        }
        if g.renderer.things.maxframe == -1 {
            g.renderer.things.sprites[i as usize].numframes = 0;
        } else {
            g.renderer.things.maxframe += 1;
            for frame in 0..g.renderer.things.maxframe {
                match g.renderer.things.sprtemp[frame as usize].rotate as i32 {
                    -1 => {
                        {
                            let __a0 = &::alloc::format!(
                                "R_InitSprites: No patches found for {} frame {}",
                                g.renderer.things.spritename,
                                ((frame + 'A' as i32) as u8 as char)
                            );
                            I_Error(g, __a0);
                        };
                    }
                    1 => {
                        for rotation in 0..8 {
                            if g.renderer.things.sprtemp[frame as usize].lump[rotation as usize]
                                as i32
                                == -1
                            {
                                {
                                    let __a0 = &::alloc::format!(
                                        "R_InitSprites: Sprite {} frame {} is missing rotations",
                                        g.renderer.things.spritename,
                                        ((frame + 'A' as i32) as u8 as char)
                                    );
                                    I_Error(g, __a0);
                                };
                            }
                        }
                    }
                    _ => {}
                }
            }
            g.renderer.things.sprites[i as usize].numframes = g.renderer.things.maxframe;
            g.renderer.things.sprites[i as usize].spriteframes =
                g.renderer.things.sprtemp[..g.renderer.things.maxframe as usize].to_vec();
        }
    }
}
pub fn R_InitSprites(g: &mut GameState, namelist: &[&'static str]) {
    for i in 0..SCREENWIDTH {
        g.renderer.plane.clipmem[(CLIP_NEGONE + i as isize) as usize] = -1_i16;
    }
    R_InitSpriteDefs(g, namelist);
}
pub fn R_ClearSprites(g: &mut GameState) {
    g.renderer.things.vissprite_p = 0;
}
/// Index of a new vissprite; at the limit the extra overflow slot (index MAXVISSPRITES) is reused.
pub fn R_NewVisSprite(g: &mut GameState) -> usize {
    if g.renderer.things.vissprite_p == MAXVISSPRITES as usize {
        return MAXVISSPRITES as usize;
    }
    g.renderer.things.vissprite_p += 1;
    g.renderer.things.vissprite_p - 1
}
/// Draws the posts of the patch column starting at `col_ofs` in `src`; bytes outside the
/// source read as 0xff (end of column).
pub fn R_DrawMaskedColumn(g: &mut GameState, src: Src, col_ofs: usize) {
    let basetexturemid = g.renderer.draw.dc_texturemid;
    let mut p = col_ofs;
    loop {
        let (topdelta, length) = {
            let d = src_bytes(&g.w_wad.lumps, &g.assets.texturecomposite, src);
            (
                d.get(p).copied().unwrap_or(0xff) as i32,
                d.get(p.wrapping_add(1)).copied().unwrap_or(0) as i32,
            )
        };
        if topdelta == 0xff {
            break;
        }
        let topscreen = g
            .renderer
            .things
            .sprtopscreen
            .wrapping_add(g.renderer.things.spryscale.wrapping_mul(topdelta));
        let bottomscreen = topscreen.wrapping_add(g.renderer.things.spryscale.wrapping_mul(length));
        g.renderer.draw.dc_yl = (topscreen + FRACUNIT - Fixed(1)) >> FRACBITS;
        g.renderer.draw.dc_yh = (bottomscreen - Fixed(1)) >> FRACBITS;
        let x = g.renderer.draw.dc_x as isize;
        if g.renderer.draw.dc_yh
            >= g.renderer.plane.clipmem[(g.renderer.things.mfloorclip + x) as usize] as i32
        {
            g.renderer.draw.dc_yh =
                g.renderer.plane.clipmem[(g.renderer.things.mfloorclip + x) as usize] as i32 - 1;
        }
        if g.renderer.draw.dc_yl
            <= g.renderer.plane.clipmem[(g.renderer.things.mceilingclip + x) as usize] as i32
        {
            g.renderer.draw.dc_yl =
                g.renderer.plane.clipmem[(g.renderer.things.mceilingclip + x) as usize] as i32 + 1;
        }
        if g.renderer.draw.dc_yl <= g.renderer.draw.dc_yh {
            g.renderer.draw.dc_source = src;
            g.renderer.draw.dc_source_ofs = p.wrapping_add(3);
            g.renderer.draw.dc_texturemid = basetexturemid - Fixed(topdelta << FRACBITS);
            g.renderer.main.colfunc.expect("non-null function pointer")(g);
        }
        p = p.wrapping_add(length as usize).wrapping_add(4);
    }
    g.renderer.draw.dc_texturemid = basetexturemid;
}
pub fn R_DrawVisSprite(g: &mut GameState, vis: vissprite_t) {
    let lump = (vis.patch + g.assets.firstspritelump) as usize;
    W_LumpData(g, lump as u32);
    g.renderer.draw.dc_colormap = vis.colormap;
    if g.renderer.draw.dc_colormap == CM_NULL {
        g.renderer.main.colfunc = g.renderer.main.fuzzcolfunc;
    } else if vis.mobjflags & MF_TRANSLATION != 0 {
        g.renderer.main.colfunc = g.renderer.main.transcolfunc;
        g.renderer.draw.dc_translation =
            (((vis.mobjflags & MF_TRANSLATION) >> (MF_TRANSSHIFT - 8)) as isize - 256) as usize;
    }
    g.renderer.draw.dc_iscale = Fixed(vis.xiscale.wrapping_abs() >> g.renderer.main.detailshift);
    g.renderer.draw.dc_texturemid = vis.texturemid;
    let mut frac = vis.startfrac;
    g.renderer.things.spryscale = vis.scale;
    g.renderer.things.sprtopscreen =
        g.renderer.main.centeryfrac - (g.renderer.draw.dc_texturemid * g.renderer.things.spryscale);
    g.renderer.draw.dc_x = vis.x1;
    while g.renderer.draw.dc_x <= vis.x2 {
        let texturecolumn = frac >> FRACBITS;
        let (width, colofs) = {
            let d = &g.w_wad.lumps[lump].data;
            (
                crate::r_data::rd_i16(d, 0) as i32,
                crate::r_data::rd_i32(
                    d,
                    8usize.wrapping_add((texturecolumn as isize as usize).wrapping_mul(4)),
                ) as usize,
            )
        };
        if texturecolumn < Fixed(0).0 || texturecolumn >= Fixed(width).0 {
            I_Error(g, "R_DrawSpriteRange: bad texturecolumn");
        }
        R_DrawMaskedColumn(g, Src::Lump(lump), colofs);
        g.renderer.draw.dc_x += 1;
        frac += vis.xiscale;
    }
    g.renderer.main.colfunc = g.renderer.main.basecolfunc;
}
pub fn R_ProjectSprite(g: &mut GameState, thing_ref: MobjRef) {
    let thing = *g.p_tick.mobj(thing_ref);

    let mut gxt: Fixed;
    let mut gyt: Fixed;
    let mut tx: Fixed;

    let lump: i32;
    let rot: u32;
    let flip: bool;
    let mut index: i32;

    let ang: Angle;

    let tr_x: Fixed = thing.x - g.renderer.main.viewx;
    let tr_y: Fixed = thing.y - g.renderer.main.viewy;
    gxt = tr_x * g.renderer.main.viewcos;
    gyt = -(tr_y * g.renderer.main.viewsin);
    let tz: Fixed = gxt - gyt;
    if tz < MINZ {
        return;
    }
    let xscale: Fixed = g.renderer.main.projection / tz;
    gxt = -(tr_x * g.renderer.main.viewsin);
    gyt = tr_y * g.renderer.main.viewcos;
    tx = -(gyt + gxt);
    if tx.0.wrapping_abs() > (tz << 2).0 {
        return;
    }
    if thing.sprite >= g.renderer.things.numsprites as u32 {
        I_Error(
            g,
            &::alloc::format!("R_ProjectSprite: invalid sprite number {} ", {
                thing.sprite
            }),
        );
    }
    let sprdef = &g.renderer.things.sprites[thing.sprite as usize];
    if thing.frame & FF_FRAMEMASK >= sprdef.numframes {
        I_Error(
            g,
            &::alloc::format!(
                "R_ProjectSprite: invalid sprite frame {} : {} ",
                { thing.sprite },
                thing.frame
            ),
        );
    }
    let sprframe = sprdef.spriteframes[(thing.frame & FF_FRAMEMASK) as usize];
    if sprframe.rotate != 0 {
        ang = R_PointToAngle(&g.renderer.main, thing.x, thing.y);
        rot = ang
            .wrapping_sub(thing.angle)
            .wrapping_add((ANG45 / 2).wrapping_mul(Angle(9)))
            >> 29;
        lump = sprframe.lump[rot as usize] as i32;
        flip = (sprframe.flip[rot as usize]) != 0;
    } else {
        lump = sprframe.lump[0] as i32;
        flip = (sprframe.flip[0]) != 0;
    }
    tx -= g.assets.spriteoffset[lump as usize];
    let x1: i32 = (g.renderer.main.centerxfrac + (tx * xscale)) >> FRACBITS;
    if x1 > g.renderer.draw.viewwidth {
        return;
    }
    tx += g.assets.spritewidth[lump as usize];
    let x2: i32 = ((g.renderer.main.centerxfrac + (tx * xscale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    let vis: usize = R_NewVisSprite(g);
    g.renderer.things.vissprites[vis].mobjflags = thing.flags;
    g.renderer.things.vissprites[vis].scale = xscale << g.renderer.main.detailshift;
    g.renderer.things.vissprites[vis].gx = thing.x;
    g.renderer.things.vissprites[vis].gy = thing.y;
    g.renderer.things.vissprites[vis].gz = thing.z;
    g.renderer.things.vissprites[vis].gzt = thing.z + g.assets.spritetopoffset[lump as usize];
    g.renderer.things.vissprites[vis].texturemid =
        g.renderer.things.vissprites[vis].gzt - g.renderer.main.viewz;
    g.renderer.things.vissprites[vis].x1 = if x1 < 0 { 0 } else { x1 };
    g.renderer.things.vissprites[vis].x2 = if x2 >= g.renderer.draw.viewwidth {
        g.renderer.draw.viewwidth - 1
    } else {
        x2
    };
    let iscale: Fixed = FRACUNIT / xscale;
    if flip {
        g.renderer.things.vissprites[vis].startfrac =
            g.assets.spritewidth[lump as usize] - Fixed(1);
        g.renderer.things.vissprites[vis].xiscale = -iscale;
    } else {
        g.renderer.things.vissprites[vis].startfrac = Fixed(0);
        g.renderer.things.vissprites[vis].xiscale = iscale;
    }
    if g.renderer.things.vissprites[vis].x1 > x1 {
        g.renderer.things.vissprites[vis].startfrac +=
            g.renderer.things.vissprites[vis].xiscale * (g.renderer.things.vissprites[vis].x1 - x1);
    }
    g.renderer.things.vissprites[vis].patch = lump;
    if thing.flags & MF_SHADOW != 0 {
        g.renderer.things.vissprites[vis].colormap = CM_NULL;
    } else if g.renderer.main.fixedcolormap != CM_NULL {
        g.renderer.things.vissprites[vis].colormap = g.renderer.main.fixedcolormap;
    } else if thing.frame & FF_FULLBRIGHT != 0 {
        g.renderer.things.vissprites[vis].colormap = 0;
    } else {
        index = xscale >> (LIGHTSCALESHIFT - g.renderer.main.detailshift);
        if index >= MAXLIGHTSCALE {
            index = MAXLIGHTSCALE - 1;
        }
        g.renderer.things.vissprites[vis].colormap = g.renderer.things.spritelights[index as usize];
    };
}
pub fn R_AddSprites(g: &mut GameState, sec: SectorRef) {
    let mut thing: MobjRef;

    if sec.get(&g.p_setup).validcount == g.renderer.main.validcount {
        return;
    }
    sec.get_mut(&mut g.p_setup).validcount = g.renderer.main.validcount;
    let lightnum: i32 =
        (sec.get(&g.p_setup).lightlevel as i32 >> LIGHTSEGSHIFT) + g.renderer.main.extralight;
    if lightnum < 0 {
        g.renderer.things.spritelights = g.renderer.main.scalelight[0_usize];
    } else if lightnum >= LIGHTLEVELS {
        g.renderer.things.spritelights = g.renderer.main.scalelight[(LIGHTLEVELS - 1) as usize];
    } else {
        g.renderer.things.spritelights = g.renderer.main.scalelight[(lightnum) as usize];
    }
    thing = sec.get(&g.p_setup).thinglist;
    while !thing.is_none() {
        R_ProjectSprite(g, thing);
        thing = g.p_tick.mobj(thing).snext;
    }
}
pub fn R_DrawPSprite(g: &mut GameState, psp_index: usize) {
    let psp = g.g_game.players[g.renderer.main.viewplayer].psprites[psp_index];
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
    if psp.state.get(&g.info).sprite >= g.renderer.things.numsprites as u32 {
        I_Error(
            g,
            &::alloc::format!("R_ProjectSprite: invalid sprite number {} ", {
                psp.state.get(&g.info).sprite
            }),
        );
    }
    let sprdef = &g.renderer.things.sprites[psp.state.get(&g.info).sprite as usize];
    if psp.state.get(&g.info).frame & FF_FRAMEMASK >= sprdef.numframes {
        I_Error(
            g,
            &::alloc::format!(
                "R_ProjectSprite: invalid sprite frame {} : {} ",
                { psp.state.get(&g.info).sprite },
                psp.state.get(&g.info).frame
            ),
        );
    }
    let sprframe = sprdef.spriteframes[(psp.state.get(&g.info).frame & FF_FRAMEMASK) as usize];
    let lump: i32 = sprframe.lump[0] as i32;
    let flip: bool = (sprframe.flip[0]) != 0;
    tx = psp.sx - 160 * FRACUNIT;
    tx -= g.assets.spriteoffset[lump as usize];
    let x1: i32 = (g.renderer.main.centerxfrac + (tx * g.renderer.things.pspritescale)) >> FRACBITS;
    if x1 > g.renderer.draw.viewwidth {
        return;
    }
    tx += g.assets.spritewidth[lump as usize];
    let x2: i32 =
        ((g.renderer.main.centerxfrac + (tx * g.renderer.things.pspritescale)) >> FRACBITS) - 1;
    if x2 < 0 {
        return;
    }
    vis.mobjflags = 0;
    vis.texturemid = Fixed(BASEYCENTER << FRACBITS) + FRACUNIT / 2
        - (psp.sy - g.assets.spritetopoffset[lump as usize]);
    vis.x1 = if x1 < 0 { 0 } else { x1 };
    vis.x2 = if x2 >= g.renderer.draw.viewwidth {
        g.renderer.draw.viewwidth - 1
    } else {
        x2
    };
    vis.scale = g.renderer.things.pspritescale << g.renderer.main.detailshift;
    if flip {
        vis.xiscale = -g.renderer.things.pspriteiscale;
        vis.startfrac = g.assets.spritewidth[lump as usize] - Fixed(1);
    } else {
        vis.xiscale = g.renderer.things.pspriteiscale;
        vis.startfrac = Fixed(0);
    }
    if vis.x1 > x1 {
        vis.startfrac += vis.xiscale * (vis.x1 - x1);
    }
    vis.patch = lump;
    if g.g_game.players[g.renderer.main.viewplayer].powers[pw_invisibility] > 4 * 32
        || g.g_game.players[g.renderer.main.viewplayer].powers[pw_invisibility] & 8 != 0
    {
        vis.colormap = CM_NULL;
    } else if g.renderer.main.fixedcolormap != CM_NULL {
        vis.colormap = g.renderer.main.fixedcolormap;
    } else if psp.state.get(&g.info).frame & FF_FULLBRIGHT != 0 {
        vis.colormap = 0;
    } else {
        vis.colormap = g.renderer.things.spritelights[(MAXLIGHTSCALE - 1) as usize];
    }
    R_DrawVisSprite(g, vis);
}
pub fn R_DrawPlayerSprites(g: &mut GameState) {
    let mo = g.g_game.players[g.renderer.main.viewplayer].mo;
    let sub = g.p_tick.mobj(mo).subsector;
    let sector = sub.get(&g.p_setup).sector;
    let lightnum =
        (sector.get(&g.p_setup).lightlevel as i32 >> LIGHTSEGSHIFT) + g.renderer.main.extralight;
    if lightnum < 0 {
        g.renderer.things.spritelights = g.renderer.main.scalelight[0];
    } else if lightnum >= LIGHTLEVELS {
        g.renderer.things.spritelights = g.renderer.main.scalelight[(LIGHTLEVELS - 1) as usize];
    } else {
        g.renderer.things.spritelights = g.renderer.main.scalelight[lightnum as usize];
    }
    g.renderer.things.mfloorclip = CLIP_SCREENH;
    g.renderer.things.mceilingclip = CLIP_NEGONE;
    for i in 0..NUMPSPRITES {
        if !g.g_game.players[g.renderer.main.viewplayer].psprites[i]
            .state
            .is_none()
        {
            R_DrawPSprite(g, i);
        }
    }
}
/// Sorts the vissprites back to front (ascending scale, stable like vanilla's list selection sort).
pub fn R_SortVisSprites(g: &mut GameState) {
    let count = g.renderer.things.vissprite_p;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| g.renderer.things.vissprites[i].scale);
    g.renderer.things.vsprsorted = order;
}
pub fn R_DrawSprite(g: &mut GameState, spri: usize) {
    let spr = &g.renderer.things.vissprites[spri].clone();
    let mut ds: isize;
    let mut x: i32;
    let mut r1: i32;
    let mut r2: i32;
    let mut scale: Fixed;
    let mut lowscale: Fixed;
    let mut silhouette: i32;
    x = spr.x1;
    while x <= spr.x2 {
        g.renderer.plane.clipmem[(CLIP_TOP + x as isize) as usize] = -2_i16;
        g.renderer.plane.clipmem[(CLIP_BOT + x as isize) as usize] =
            g.renderer.plane.clipmem[(CLIP_TOP + x as isize) as usize];
        x += 1;
    }
    ds = g.renderer.bsp.ds_p as isize - 1;
    while ds >= 0 {
        let dsi = ds as usize;
        if !(g.renderer.bsp.drawsegs[dsi].x1 > spr.x2
            || g.renderer.bsp.drawsegs[dsi].x2 < spr.x1
            || g.renderer.bsp.drawsegs[dsi].silhouette == 0
                && g.renderer.bsp.drawsegs[dsi].maskedtexturecol == CLIP_NULL)
        {
            r1 = if g.renderer.bsp.drawsegs[dsi].x1 < spr.x1 {
                spr.x1
            } else {
                g.renderer.bsp.drawsegs[dsi].x1
            };
            r2 = if g.renderer.bsp.drawsegs[dsi].x2 > spr.x2 {
                spr.x2
            } else {
                g.renderer.bsp.drawsegs[dsi].x2
            };
            if g.renderer.bsp.drawsegs[dsi].scale1 > g.renderer.bsp.drawsegs[dsi].scale2 {
                lowscale = g.renderer.bsp.drawsegs[dsi].scale2;
                scale = g.renderer.bsp.drawsegs[dsi].scale1;
            } else {
                lowscale = g.renderer.bsp.drawsegs[dsi].scale1;
                scale = g.renderer.bsp.drawsegs[dsi].scale2;
            }
            if scale < spr.scale
                || lowscale < spr.scale
                    && R_PointOnSegSide(
                        &g.p_setup,
                        spr.gx,
                        spr.gy,
                        g.renderer.bsp.drawsegs[dsi].curline,
                    ) == 0
            {
                if g.renderer.bsp.drawsegs[dsi].maskedtexturecol != CLIP_NULL {
                    R_RenderMaskedSegRange(g, dsi, r1, r2);
                }
            } else {
                silhouette = g.renderer.bsp.drawsegs[dsi].silhouette;
                if spr.gz >= g.renderer.bsp.drawsegs[dsi].bsilheight {
                    silhouette &= !SIL_BOTTOM;
                }
                if spr.gzt <= g.renderer.bsp.drawsegs[dsi].tsilheight {
                    silhouette &= !SIL_TOP;
                }
                if silhouette == 1 {
                    x = r1;
                    while x <= r2 {
                        if g.renderer.plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
                            g.renderer.plane.clipmem[(CLIP_BOT + x as isize) as usize] =
                                g.renderer.plane.clipmem[(g.renderer.bsp.drawsegs[dsi]
                                    .sprbottomclip
                                    + x as isize)
                                    as usize];
                        }
                        x += 1;
                    }
                } else if silhouette == 2 {
                    x = r1;
                    while x <= r2 {
                        if g.renderer.plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
                            g.renderer.plane.clipmem[(CLIP_TOP + x as isize) as usize] =
                                g.renderer.plane.clipmem[(g.renderer.bsp.drawsegs[dsi].sprtopclip
                                    + x as isize)
                                    as usize];
                        }
                        x += 1;
                    }
                } else if silhouette == 3 {
                    x = r1;
                    while x <= r2 {
                        if g.renderer.plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
                            g.renderer.plane.clipmem[(CLIP_BOT + x as isize) as usize] =
                                g.renderer.plane.clipmem[(g.renderer.bsp.drawsegs[dsi]
                                    .sprbottomclip
                                    + x as isize)
                                    as usize];
                        }
                        if g.renderer.plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
                            g.renderer.plane.clipmem[(CLIP_TOP + x as isize) as usize] =
                                g.renderer.plane.clipmem[(g.renderer.bsp.drawsegs[dsi].sprtopclip
                                    + x as isize)
                                    as usize];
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
        if g.renderer.plane.clipmem[(CLIP_BOT + x as isize) as usize] as i32 == -2 {
            g.renderer.plane.clipmem[(CLIP_BOT + x as isize) as usize] =
                g.renderer.draw.viewheight as i16;
        }
        if g.renderer.plane.clipmem[(CLIP_TOP + x as isize) as usize] as i32 == -2 {
            g.renderer.plane.clipmem[(CLIP_TOP + x as isize) as usize] = -1_i16;
        }
        x += 1;
    }
    g.renderer.things.mfloorclip = CLIP_BOT;
    g.renderer.things.mceilingclip = CLIP_TOP;
    R_DrawVisSprite(g, *spr);
}
pub fn R_DrawMasked(g: &mut GameState) {
    let mut ds: isize;
    R_SortVisSprites(g);
    for k in 0..g.renderer.things.vsprsorted.len() {
        let spr = g.renderer.things.vsprsorted[k];
        R_DrawSprite(g, spr);
    }
    ds = g.renderer.bsp.ds_p as isize - 1;
    while ds >= 0 {
        let dsi = ds as usize;
        if g.renderer.bsp.drawsegs[dsi].maskedtexturecol != CLIP_NULL {
            let (dx1, dx2) = (
                g.renderer.bsp.drawsegs[dsi].x1,
                g.renderer.bsp.drawsegs[dsi].x2,
            );
            R_RenderMaskedSegRange(g, dsi, dx1, dx2);
        }
        ds -= 1;
    }
    if crate::r_main::VIEWANGLEOFFSET == 0 {
        R_DrawPlayerSprites(g);
    }
}

pub struct RThingsState {
    pub pspritescale: Fixed,
    pub pspriteiscale: Fixed,
    pub spritelights: [usize; 48],
    pub sprites: Vec<spritedef_t>,
    pub numsprites: i32,
    pub sprtemp: [spriteframe_t; 29],
    pub maxframe: i32,
    pub spritename: &'static str,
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
            numsprites: 0,
            sprtemp: [spriteframe_t {
                rotate: 0,
                lump: [0; 8],
                flip: [0; 8],
            }; 29],
            maxframe: 0,
            spritename: "",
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
