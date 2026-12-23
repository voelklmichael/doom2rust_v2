//! Status bar widget library: numbers, icons, percents (C: st_lib.c).
use crate::overlay::Overlay;
use crate::types::*;
use crate::v_video::{copy_rect, v_draw_patch, Screen};
use crate::w_wad::{patch_height, patch_leftoffset, patch_topoffset, patch_width, w_patch, PatchH};

/// Which game value a status bar widget displays (vanilla stored a raw `int *`).
#[derive(Clone, Copy)]
pub enum StVal {
    /// `plyr->ammo[i]`; an index >= NUMAMMO (am_noammo) shows `largeammo` (1994 = nothing drawn)
    Ammo(usize),
    MaxAmmo(usize),
    Health,
    ArmorPoints,
    FragsCount,
    FaceIndex,
    KeyBox(usize),
    WeaponOwned(usize),
    NotDeathmatch,
}
/// Which flag enables a widget (vanilla `bool *on`).
#[derive(Clone, Copy)]
pub enum StOn {
    StatusBar,
    ArmsOn,
    FragsOn,
}
/// Which patch array a widget draws from (vanilla `patch_t **`).
#[derive(Clone, Copy)]
pub enum StFont {
    Tall,
    Short,
    Keys,
    Arms(usize),
    Faces,
}
pub fn st_val(g: &Overlay, v: StVal) -> i32 {
    let plr = &g.world.roster.players[g.ui.status_bar.plyr];
    match v {
        StVal::Ammo(i) => {
            if i < 4 {
                plr.ammo[i]
            } else {
                crate::st_stuff::LARGEAMMO
            }
        }
        StVal::MaxAmmo(i) => plr.maxammo[i],
        StVal::Health => plr.health,
        StVal::ArmorPoints => plr.armorpoints,
        StVal::FragsCount => g.ui.status_bar.st_fragscount,
        StVal::FaceIndex => g.ui.status_bar.st_faceindex,
        StVal::KeyBox(_) => unreachable!("key boxes are icons, see `st_icon`"),
        StVal::WeaponOwned(i) => plr.weaponowned[i] as i32,
        StVal::NotDeathmatch => g.ui.status_bar.st_notdeathmatch as i32,
    }
}
/// The picture a multi-icon widget shows, if any.
fn st_icon(g: &Overlay, v: StVal) -> Option<usize> {
    match v {
        StVal::KeyBox(i) => g.ui.status_bar.keyboxes[i],
        _ => usize::try_from(st_val(g, v)).ok(),
    }
}
pub fn st_on(g: &Overlay, o: StOn) -> bool {
    match o {
        StOn::StatusBar => g.ui.status_bar.st_statusbaron,
        StOn::ArmsOn => g.ui.status_bar.st_armson,
        StOn::FragsOn => g.ui.status_bar.st_fragson,
    }
}
pub fn st_font<'a>(g: &'a Overlay, f: StFont) -> &'a [PatchH] {
    match f {
        StFont::Tall => &g.ui.status_bar.tallnum,
        StFont::Short => &g.ui.status_bar.shortnum,
        StFont::Keys => &g.ui.status_bar.keys,
        StFont::Arms(i) => &g.ui.status_bar.arms[i],
        StFont::Faces => &g.ui.status_bar.faces,
    }
}

#[derive(Clone, Copy)]
pub struct StNumber {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub oldnum: i32,
    pub num: StVal,
    pub on: StOn,
    pub p: StFont,
    pub data: i32,
}
impl StNumber {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 0,
            oldnum: 0,
            num: StVal::Health,
            on: StOn::StatusBar,
            p: StFont::Tall,
            data: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct StPercent {
    pub n: StNumber,
    pub p: PatchH,
}
impl StPercent {
    pub const fn new() -> Self {
        Self {
            n: StNumber::new(),
            p: PatchH::NONE,
        }
    }
}

#[derive(Clone, Copy)]
pub struct StMulticon {
    pub x: i32,
    pub y: i32,
    pub oldinum: Option<usize>,
    pub inum: StVal,
    pub on: StOn,
    pub p: StFont,
}
impl StMulticon {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            oldinum: Some(0),
            inum: StVal::Health,
            on: StOn::StatusBar,
            p: StFont::Tall,
        }
    }
}

#[derive(Clone, Copy)]
pub struct StBinicon {
    pub x: i32,
    pub y: i32,
    pub oldval: bool,
    pub val: StVal,
    pub on: StOn,
    pub p: PatchH,
}
impl StBinicon {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            oldval: false,
            val: StVal::NotDeathmatch,
            on: StOn::StatusBar,
            p: PatchH::NONE,
        }
    }
}

pub fn stlib_init(g: &mut Overlay) {
    g.ui.widgets.sttminus = w_patch(g.w_wad, "STTMINUS");
}
pub fn init_num(n: &mut StNumber, x: i32, y: i32, pl: StFont, num: StVal, on: StOn, width: i32) {
    n.x = x;
    n.y = y;
    n.oldnum = 0;
    n.width = width;
    n.num = num;
    n.on = on;
    n.p = pl;
}
/// Widgets are `Copy`: callers copy a widget out of `g`, call this, and store the result back.
pub fn stlib_draw_num(g: &mut Overlay, mut n: StNumber) -> StNumber {
    let mut numdigits: i32 = n.width;
    let value = st_val(g, n.num);
    let mut num: i32 = value;
    let font0 = st_font(g, n.p)[0];
    let w: i32 = patch_width(g.w_wad, font0);
    let h: i32 = patch_height(g.w_wad, font0);
    n.oldnum = value;
    let neg = num < 0;
    if neg {
        if numdigits == 2 && num < -9 {
            num = -9;
        } else if numdigits == 3 && num < -99 {
            num = -99;
        }
        num = -num;
    }
    let mut x = n.x - numdigits * w;
    if n.y - ST_Y < 0 {
        panic!("drawNum: n->y - ST_Y < 0");
    }
    copy_rect(
        g,
        x,
        n.y - ST_Y,
        Screen::StBacking,
        (w * numdigits, h),
        x,
        n.y,
    );
    if num == 1994 {
        return n;
    }
    x = n.x;
    if num == 0 {
        let pat = st_font(g, n.p)[0];
        v_draw_patch(g, x - w, n.y, pat);
    }
    while num != 0 && numdigits != 0 {
        numdigits -= 1;
        x -= w;
        let pat = st_font(g, n.p)[(num % 10) as usize];
        v_draw_patch(g, x, n.y, pat);
        num /= 10;
    }
    if neg {
        let minus = g.ui.widgets.sttminus;
        v_draw_patch(g, x - 8, n.y, minus);
    }
    n
}
pub fn update_num(g: &mut Overlay, n: StNumber) -> StNumber {
    if st_on(g, n.on) {
        return stlib_draw_num(g, n);
    }
    n
}
pub fn init_percent(
    p: &mut StPercent,
    x: i32,
    y: i32,
    pl: StFont,
    num: StVal,
    on: StOn,
    percent: PatchH,
) {
    init_num(&mut p.n, x, y, pl, num, on, 3);
    p.p = percent;
}
pub fn update_percent(g: &mut Overlay, mut per: StPercent, refresh: i32) -> StPercent {
    if refresh != 0 && st_on(g, per.n.on) {
        v_draw_patch(g, per.n.x, per.n.y, per.p);
    }
    per.n = update_num(g, per.n);
    per
}
pub fn init_mult_icon(i: &mut StMulticon, x: i32, y: i32, il: StFont, inum: StVal, on: StOn) {
    i.x = x;
    i.y = y;
    i.oldinum = None;
    i.inum = inum;
    i.on = on;
    i.p = il;
}
pub fn update_mult_icon(g: &mut Overlay, mut mi: StMulticon, refresh: bool) -> StMulticon {
    let Some(inum) = st_icon(g, mi.inum) else {
        return mi;
    };
    if st_on(g, mi.on) && (mi.oldinum != Some(inum) || refresh) {
        if let Some(oldinum) = mi.oldinum {
            let old = st_font(g, mi.p)[oldinum];
            let x = mi.x - patch_leftoffset(g.w_wad, old);
            let y = mi.y - patch_topoffset(g.w_wad, old);
            let w = patch_width(g.w_wad, old);
            let h = patch_height(g.w_wad, old);
            if y - ST_Y < 0 {
                panic!("updateMultIcon: y - ST_Y < 0");
            }
            copy_rect(g, x, y - ST_Y, Screen::StBacking, (w, h), x, y);
        }
        let pat = st_font(g, mi.p)[inum];
        v_draw_patch(g, mi.x, mi.y, pat);
        mi.oldinum = Some(inum);
    }
    mi
}
pub fn init_bin_icon(b: &mut StBinicon, x: i32, y: i32, i: PatchH, val: StVal, on: StOn) {
    b.x = x;
    b.y = y;
    b.oldval = false;
    b.val = val;
    b.on = on;
    b.p = i;
}
pub fn update_bin_icon(g: &mut Overlay, mut bi: StBinicon, refresh: bool) -> StBinicon {
    let val = (st_val(g, bi.val)) != 0;
    if st_on(g, bi.on) && (bi.oldval != val || refresh) {
        let x = bi.x - patch_leftoffset(g.w_wad, bi.p);
        let y = bi.y - patch_topoffset(g.w_wad, bi.p);
        let w = patch_width(g.w_wad, bi.p);
        let h = patch_height(g.w_wad, bi.p);
        if y - ST_Y < 0 {
            panic!("updateBinIcon: y - ST_Y < 0");
        }
        if val {
            v_draw_patch(g, bi.x, bi.y, bi.p);
        } else {
            copy_rect(g, x, y - ST_Y, Screen::StBacking, (w, h), x, y);
        }
        bi.oldval = val;
    }
    bi
}

pub struct WidgetState {
    sttminus: PatchH,
}
impl WidgetState {
    pub const fn new() -> Self {
        Self {
            sttminus: PatchH::NONE,
        }
    }
}
