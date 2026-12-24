//! Sound effect and music tables (C: sounds.c).
use crate::types::SFX_PISTOL;

pub struct SfxInfo {
    /// Name of the lump, without its `ds` prefix.
    pub name: &'static str,
    /// A playing sound gives up its channel to one with a lower or equal value.
    pub priority: i32,
    /// The sound whose lump this one plays.
    pub link: Option<usize>,
}

const fn sfx(name: &'static str, priority: i32, link: Option<usize>) -> SfxInfo {
    SfxInfo {
        name,
        priority,
        link,
    }
}

pub static SFX: [SfxInfo; 109] = [
    sfx("none", 0, None),
    sfx("pistol", 64, None),
    sfx("shotgn", 64, None),
    sfx("sgcock", 64, None),
    sfx("dshtgn", 64, None),
    sfx("dbopn", 64, None),
    sfx("dbcls", 64, None),
    sfx("dbload", 64, None),
    sfx("plasma", 64, None),
    sfx("bfg", 64, None),
    sfx("sawup", 64, None),
    sfx("sawidl", 118, None),
    sfx("sawful", 64, None),
    sfx("sawhit", 64, None),
    sfx("rlaunc", 64, None),
    sfx("rxplod", 70, None),
    sfx("firsht", 70, None),
    sfx("firxpl", 70, None),
    sfx("pstart", 100, None),
    sfx("pstop", 100, None),
    sfx("doropn", 100, None),
    sfx("dorcls", 100, None),
    sfx("stnmov", 119, None),
    sfx("swtchn", 78, None),
    sfx("swtchx", 78, None),
    sfx("plpain", 96, None),
    sfx("dmpain", 96, None),
    sfx("popain", 96, None),
    sfx("vipain", 96, None),
    sfx("mnpain", 96, None),
    sfx("pepain", 96, None),
    sfx("slop", 78, None),
    sfx("itemup", 78, None),
    sfx("wpnup", 78, None),
    sfx("oof", 96, None),
    sfx("telept", 32, None),
    sfx("posit1", 98, None),
    sfx("posit2", 98, None),
    sfx("posit3", 98, None),
    sfx("bgsit1", 98, None),
    sfx("bgsit2", 98, None),
    sfx("sgtsit", 98, None),
    sfx("cacsit", 98, None),
    sfx("brssit", 94, None),
    sfx("cybsit", 92, None),
    sfx("spisit", 90, None),
    sfx("bspsit", 90, None),
    sfx("kntsit", 90, None),
    sfx("vilsit", 90, None),
    sfx("mansit", 90, None),
    sfx("pesit", 90, None),
    sfx("sklatk", 70, None),
    sfx("sgtatk", 70, None),
    sfx("skepch", 70, None),
    sfx("vilatk", 70, None),
    sfx("claw", 70, None),
    sfx("skeswg", 70, None),
    sfx("pldeth", 32, None),
    sfx("pdiehi", 32, None),
    sfx("podth1", 70, None),
    sfx("podth2", 70, None),
    sfx("podth3", 70, None),
    sfx("bgdth1", 70, None),
    sfx("bgdth2", 70, None),
    sfx("sgtdth", 70, None),
    sfx("cacdth", 70, None),
    sfx("skldth", 70, None),
    sfx("brsdth", 32, None),
    sfx("cybdth", 32, None),
    sfx("spidth", 32, None),
    sfx("bspdth", 32, None),
    sfx("vildth", 32, None),
    sfx("kntdth", 32, None),
    sfx("pedth", 32, None),
    sfx("skedth", 32, None),
    sfx("posact", 120, None),
    sfx("bgact", 120, None),
    sfx("dmact", 120, None),
    sfx("bspact", 100, None),
    sfx("bspwlk", 100, None),
    sfx("vilact", 100, None),
    sfx("noway", 78, None),
    sfx("barexp", 60, None),
    sfx("punch", 64, None),
    sfx("hoof", 70, None),
    sfx("metal", 70, None),
    sfx("chgun", 64, Some(SFX_PISTOL)),
    sfx("tink", 60, None),
    sfx("bdopn", 100, None),
    sfx("bdcls", 100, None),
    sfx("itmbk", 100, None),
    sfx("flame", 32, None),
    sfx("flamst", 32, None),
    sfx("getpow", 60, None),
    sfx("bospit", 70, None),
    sfx("boscub", 70, None),
    sfx("bossit", 70, None),
    sfx("bospn", 70, None),
    sfx("bosdth", 70, None),
    sfx("manatk", 70, None),
    sfx("mandth", 70, None),
    sfx("sssit", 70, None),
    sfx("ssdth", 70, None),
    sfx("keenpn", 70, None),
    sfx("keendt", 70, None),
    sfx("skeact", 70, None),
    sfx("skesit", 70, None),
    sfx("skeatk", 70, None),
    sfx("radio", 60, None),
];

/// Names of the music lumps, without their `d_` prefix.
pub static MUSIC: [&str; 68] = [
    "", "e1m1", "e1m2", "e1m3", "e1m4", "e1m5", "e1m6", "e1m7", "e1m8", "e1m9", "e2m1", "e2m2",
    "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9", "e3m1", "e3m2", "e3m3", "e3m4", "e3m5",
    "e3m6", "e3m7", "e3m8", "e3m9", "inter", "intro", "bunny", "victor", "introa", "runnin",
    "stalks", "countd", "betwee", "doom", "the_da", "shawn", "ddtblu", "in_cit", "dead", "stlks2",
    "theda2", "doom2", "ddtbl2", "runni2", "dead2", "stlks3", "romero", "shawn2", "messag",
    "count2", "ddtbl3", "ampie", "theda3", "adrian", "messg2", "romer2", "tense", "shawn3",
    "openin", "evil", "ultima", "read_m", "dm2ttl", "dm2int",
];

pub struct SoundsState {
    /// The lump of each sound effect, looked up when it first plays.
    pub sfx_lumps: [Option<usize>; 109],
}
impl SoundsState {
    pub const fn new() -> Self {
        Self {
            sfx_lumps: [None; 109],
        }
    }
}
