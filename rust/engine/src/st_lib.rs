//! Status bar widget library: numbers, icons, percents (C: st_lib.c).
use crate::overlay::Overlay;
use crate::types::*;
use crate::v_video::{Canvas, v_draw_patch};
use crate::w_wad::PatchH;

/// Which game value a status bar widget displays.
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
/// Which patch array a widget draws from.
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
pub fn st_on(status_bar: &crate::st_stuff::StatusBarState, o: StOn) -> bool {
    match o {
        StOn::StatusBar => status_bar.st_statusbaron,
        StOn::ArmsOn => status_bar.st_armson,
        StOn::FragsOn => status_bar.st_fragson,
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

pub fn stlib_init(widgets: &mut WidgetState, w_wad: &mut crate::w_wad::Wad) {
    widgets.sttminus = w_wad.patch("STTMINUS");
}
/// Widgets are `Copy`: callers copy a widget out of `g`, call this, and store the result back.
pub fn stlib_draw_num(g: &mut Overlay, mut n: StNumber) -> StNumber {
    let mut numdigits: i32 = n.width;
    let value = st_val(g, n.num);
    let mut num: i32 = value;
    let font0 = st_font(g, n.p)[0];
    let w: i32 = g.w_wad.patch_width(font0);
    let h: i32 = g.w_wad.patch_height(font0);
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
    restore_background(g, x, n.y, (w * numdigits, h));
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
/// Draws the empty status bar over a rectangle of the screen.
pub fn restore_background(g: &mut Overlay, x: i32, y: i32, size: (i32, i32)) {
    let mut canvas = Canvas {
        pixels: &mut g.i_video.video,
        wad: g.w_wad,
    };
    let source = &g.v_video.status_bar_backing;
    canvas.copy_rect(source, (x, y - ST_Y), size, (x, y));
}
pub fn update_num(g: &mut Overlay, n: StNumber) -> StNumber {
    if st_on(&g.ui.status_bar, n.on) {
        return stlib_draw_num(g, n);
    }
    n
}
pub fn update_percent(g: &mut Overlay, mut per: StPercent, refresh: i32) -> StPercent {
    if refresh != 0 && st_on(&g.ui.status_bar, per.n.on) {
        v_draw_patch(g, per.n.x, per.n.y, per.p);
    }
    per.n = update_num(g, per.n);
    per
}
pub fn update_mult_icon(g: &mut Overlay, mut mi: StMulticon, refresh: bool) -> StMulticon {
    let Some(inum) = st_icon(g, mi.inum) else {
        return mi;
    };
    if st_on(&g.ui.status_bar, mi.on) && (mi.oldinum != Some(inum) || refresh) {
        if let Some(oldinum) = mi.oldinum {
            let old = st_font(g, mi.p)[oldinum];
            let x = mi.x - g.w_wad.patch_leftoffset(old);
            let y = mi.y - g.w_wad.patch_topoffset(old);
            let w = g.w_wad.patch_width(old);
            let h = g.w_wad.patch_height(old);
            if y - ST_Y < 0 {
                panic!("updateMultIcon: y - ST_Y < 0");
            }
            restore_background(g, x, y, (w, h));
        }
        let pat = st_font(g, mi.p)[inum];
        v_draw_patch(g, mi.x, mi.y, pat);
        mi.oldinum = Some(inum);
    }
    mi
}
pub fn update_bin_icon(g: &mut Overlay, mut bi: StBinicon, refresh: bool) -> StBinicon {
    let val = (st_val(g, bi.val)) != 0;
    if st_on(&g.ui.status_bar, bi.on) && (bi.oldval != val || refresh) {
        let x = bi.x - g.w_wad.patch_leftoffset(bi.p);
        let y = bi.y - g.w_wad.patch_topoffset(bi.p);
        let w = g.w_wad.patch_width(bi.p);
        let h = g.w_wad.patch_height(bi.p);
        if y - ST_Y < 0 {
            panic!("updateBinIcon: y - ST_Y < 0");
        }
        if val {
            v_draw_patch(g, bi.x, bi.y, bi.p);
        } else {
            restore_background(g, x, y, (w, h));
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

impl StNumber {
    pub fn init(&mut self, x: i32, y: i32, pl: StFont, num: StVal, on: StOn, width: i32) {
        self.x = x;
        self.y = y;
        self.oldnum = 0;
        self.width = width;
        self.num = num;
        self.on = on;
        self.p = pl;
    }
}

impl StPercent {
    pub fn init(&mut self, x: i32, y: i32, pl: StFont, num: StVal, on: StOn, percent: PatchH) {
        self.n.init(x, y, pl, num, on, 3);
        self.p = percent;
    }
}

impl StMulticon {
    pub fn init(&mut self, x: i32, y: i32, il: StFont, inum: StVal, on: StOn) {
        self.x = x;
        self.y = y;
        self.oldinum = None;
        self.inum = inum;
        self.on = on;
        self.p = il;
    }
}

impl StBinicon {
    pub fn init(&mut self, x: i32, y: i32, i: PatchH, val: StVal, on: StOn) {
        self.x = x;
        self.y = y;
        self.oldval = false;
        self.val = val;
        self.on = on;
        self.p = i;
    }
}
