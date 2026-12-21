//! Status bar widget library: numbers, icons, percents (C: st_lib.c).
use crate::game::GameState;
use crate::i_system::I_Error;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
use crate::v_video::{Screen, V_CopyRect, V_DrawPatch};
use crate::w_wad::{patch_height, patch_leftoffset, patch_topoffset, patch_width, PatchH, W_Patch};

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
pub fn st_val(g: &GameState, v: StVal) -> i32 {
    let plr = &g.g_game.players[g.st_stuff.plyr];
    match v {
        StVal::Ammo(i) => {
            if i < 4 {
                plr.ammo[i]
            } else {
                g.st_stuff.largeammo
            }
        }
        StVal::MaxAmmo(i) => plr.maxammo[i],
        StVal::Health => plr.health,
        StVal::ArmorPoints => plr.armorpoints,
        StVal::FragsCount => g.st_stuff.st_fragscount,
        StVal::FaceIndex => g.st_stuff.st_faceindex,
        StVal::KeyBox(i) => g.st_stuff.keyboxes[i],
        StVal::WeaponOwned(i) => plr.weaponowned[i] as i32,
        StVal::NotDeathmatch => g.st_stuff.st_notdeathmatch as i32,
    }
}
pub fn st_on(g: &GameState, o: StOn) -> bool {
    match o {
        StOn::StatusBar => g.st_stuff.st_statusbaron,
        StOn::ArmsOn => g.st_stuff.st_armson,
        StOn::FragsOn => g.st_stuff.st_fragson,
    }
}
pub fn st_font(g: &GameState, f: StFont) -> &[PatchH] {
    match f {
        StFont::Tall => &g.st_stuff.tallnum,
        StFont::Short => &g.st_stuff.shortnum,
        StFont::Keys => &g.st_stuff.keys,
        StFont::Arms(i) => &g.st_stuff.arms[i],
        StFont::Faces => &g.st_stuff.faces,
    }
}

#[derive(Clone, Copy)]
pub struct st_number_t {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub oldnum: i32,
    pub num: StVal,
    pub on: StOn,
    pub p: StFont,
    pub data: i32,
}
impl st_number_t {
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

impl Default for st_number_t {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Copy)]
pub struct st_percent_t {
    pub n: st_number_t,
    pub p: PatchH,
}
impl st_percent_t {
    pub const fn new() -> Self {
        Self {
            n: st_number_t::new(),
            p: PatchH::NONE,
        }
    }
}

impl Default for st_percent_t {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Copy)]
pub struct st_multicon_t {
    pub x: i32,
    pub y: i32,
    pub oldinum: i32,
    pub inum: StVal,
    pub on: StOn,
    pub p: StFont,
    pub data: i32,
}
impl st_multicon_t {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            oldinum: 0,
            inum: StVal::Health,
            on: StOn::StatusBar,
            p: StFont::Tall,
            data: 0,
        }
    }
}

impl Default for st_multicon_t {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Copy)]
pub struct st_binicon_t {
    pub x: i32,
    pub y: i32,
    pub oldval: bool,
    pub val: StVal,
    pub on: StOn,
    pub p: PatchH,
    pub data: i32,
}
impl st_binicon_t {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            oldval: false,
            val: StVal::NotDeathmatch,
            on: StOn::StatusBar,
            p: PatchH::NONE,
            data: 0,
        }
    }
}

impl Default for st_binicon_t {
    fn default() -> Self {
        Self::new()
    }
}

pub fn STlib_init(g: &mut GameState) {
    g.st_lib.sttminus = W_Patch(g, "STTMINUS");
}
pub fn STlib_initNum(
    n: &mut st_number_t,
    x: i32,
    y: i32,
    pl: StFont,
    num: StVal,
    on: StOn,
    width: i32,
) {
    n.x = x;
    n.y = y;
    n.oldnum = 0;
    n.width = width;
    n.num = num;
    n.on = on;
    n.p = pl;
}
/// Widgets are `Copy`: callers copy a widget out of `g`, call this, and store the result back.
pub fn STlib_drawNum(g: &mut GameState, mut n: st_number_t, _refresh: bool) -> st_number_t {
    let mut numdigits: i32 = n.width;
    let value = st_val(g, n.num);
    let mut num: i32 = value;
    let font0 = st_font(g, n.p)[0];
    let w: i32 = patch_width(g, font0);
    let h: i32 = patch_height(g, font0);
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
        I_Error(g, "drawNum: n->y - ST_Y < 0");
    }
    V_CopyRect(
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
        V_DrawPatch(g, x - w, n.y, pat);
    }
    while num != 0 && {
        let fresh0 = numdigits;
        numdigits -= 1;
        fresh0 != 0
    } {
        x -= w;
        let pat = st_font(g, n.p)[(num % 10) as usize];
        V_DrawPatch(g, x, n.y, pat);
        num /= 10;
    }
    if neg {
        let minus = g.st_lib.sttminus;
        V_DrawPatch(g, x - 8, n.y, minus);
    }
    n
}
pub fn STlib_updateNum(g: &mut GameState, n: st_number_t, refresh: bool) -> st_number_t {
    if st_on(g, n.on) {
        return STlib_drawNum(g, n, refresh);
    }
    n
}
pub fn STlib_initPercent(
    p: &mut st_percent_t,
    x: i32,
    y: i32,
    pl: StFont,
    num: StVal,
    on: StOn,
    percent: PatchH,
) {
    STlib_initNum(&mut p.n, x, y, pl, num, on, 3);
    p.p = percent;
}
pub fn STlib_updatePercent(g: &mut GameState, mut per: st_percent_t, refresh: i32) -> st_percent_t {
    if refresh != 0 && st_on(g, per.n.on) {
        V_DrawPatch(g, per.n.x, per.n.y, per.p);
    }
    per.n = STlib_updateNum(g, per.n, (refresh) != 0);
    per
}
pub fn STlib_initMultIcon(
    i: &mut st_multicon_t,
    x: i32,
    y: i32,
    il: StFont,
    inum: StVal,
    on: StOn,
) {
    i.x = x;
    i.y = y;
    i.oldinum = -1;
    i.inum = inum;
    i.on = on;
    i.p = il;
}
pub fn STlib_updateMultIcon(
    g: &mut GameState,
    mut mi: st_multicon_t,
    refresh: bool,
) -> st_multicon_t {
    let inum = st_val(g, mi.inum);
    if st_on(g, mi.on) && (mi.oldinum != inum || refresh) && inum != -1 {
        if mi.oldinum != -1 {
            let old = st_font(g, mi.p)[mi.oldinum as usize];
            let x = mi.x - patch_leftoffset(g, old);
            let y = mi.y - patch_topoffset(g, old);
            let w = patch_width(g, old);
            let h = patch_height(g, old);
            if y - ST_Y < 0 {
                I_Error(g, "updateMultIcon: y - ST_Y < 0");
            }
            V_CopyRect(g, x, y - ST_Y, Screen::StBacking, (w, h), x, y);
        }
        let pat = st_font(g, mi.p)[inum as usize];
        V_DrawPatch(g, mi.x, mi.y, pat);
        mi.oldinum = inum;
    }
    mi
}
pub fn STlib_initBinIcon(b: &mut st_binicon_t, x: i32, y: i32, i: PatchH, val: StVal, on: StOn) {
    b.x = x;
    b.y = y;
    b.oldval = false;
    b.val = val;
    b.on = on;
    b.p = i;
}
pub fn STlib_updateBinIcon(g: &mut GameState, mut bi: st_binicon_t, refresh: bool) -> st_binicon_t {
    let val = (st_val(g, bi.val)) != 0;
    if st_on(g, bi.on) && (bi.oldval != val || refresh) {
        let x = bi.x - patch_leftoffset(g, bi.p);
        let y = bi.y - patch_topoffset(g, bi.p);
        let w = patch_width(g, bi.p);
        let h = patch_height(g, bi.p);
        if y - ST_Y < 0 {
            I_Error(g, "updateBinIcon: y - ST_Y < 0");
        }
        if val {
            V_DrawPatch(g, bi.x, bi.y, bi.p);
        } else {
            V_CopyRect(g, x, y - ST_Y, Screen::StBacking, (w, h), x, y);
        }
        bi.oldval = val;
    }
    bi
}

pub struct StLibState {
    pub sttminus: PatchH,
}
impl StLibState {
    pub const fn new() -> Self {
        Self {
            sttminus: PatchH::NONE,
        }
    }
}

impl Default for StLibState {
    fn default() -> Self {
        Self::new()
    }
}
