//! Sound effects and music (C: sounds.c).

pub struct SfxInfo {
    name: &'static str,
    /// A playing sound gives up its channel to one with a lower or equal value.
    pub priority: i32,
}

/// `Name: lump, priority;` defines [`Sfx`] and its table together.
macro_rules! sounds {
    ($($id:ident: $name:literal, $priority:literal;)*) => {
        #[derive(Copy, Clone, PartialEq, Eq, Debug)]
        pub enum Sfx {
            $($id),*
        }
        static SFX: &[SfxInfo] = &[$(SfxInfo {
            name: $name,
            priority: $priority,
        }),*];
        impl Sfx {
            pub const COUNT: usize = [$($name),*].len();
        }
    };
}
impl Sfx {
    pub fn info(self) -> &'static SfxInfo {
        &SFX[self as usize]
    }
    /// The sound whose lump this one plays, if it has none of its own.
    pub fn like(self) -> Option<Sfx> {
        (self == Sfx::Chgun).then_some(Sfx::Pistol)
    }
    /// Name of the lump, without its `ds` prefix.
    pub fn lump_name(self) -> &'static str {
        self.like().unwrap_or(self).info().name
    }
}

/// `Name: lump;` defines [`Music`] and the names of its lumps together.
macro_rules! music {
    ($($id:ident: $name:literal;)*) => {
        #[derive(Copy, Clone, PartialEq, Eq, Debug)]
        pub enum Music {
            $($id),*
        }
        impl Music {
            const ALL: &[(Music, &str)] = &[$((Music::$id, $name)),*];
        }
    };
}
impl Music {
    /// The track `n` places after this one, if there is one.
    pub fn plus(self, n: usize) -> Option<Music> {
        Self::ALL.get(self as usize + n).map(|(music, _)| *music)
    }
    /// Name of the lump, without its `d_` prefix.
    pub fn lump_name(self) -> &'static str {
        Self::ALL[self as usize].1
    }
}

sounds! {
    Pistol: "pistol", 64;
    Shotgn: "shotgn", 64;
    Sgcock: "sgcock", 64;
    Dshtgn: "dshtgn", 64;
    Dbopn: "dbopn", 64;
    Dbcls: "dbcls", 64;
    Dbload: "dbload", 64;
    Plasma: "plasma", 64;
    Bfg: "bfg", 64;
    Sawup: "sawup", 64;
    Sawidl: "sawidl", 118;
    Sawful: "sawful", 64;
    Sawhit: "sawhit", 64;
    Rlaunc: "rlaunc", 64;
    Rxplod: "rxplod", 70;
    Firsht: "firsht", 70;
    Firxpl: "firxpl", 70;
    Pstart: "pstart", 100;
    Pstop: "pstop", 100;
    Doropn: "doropn", 100;
    Dorcls: "dorcls", 100;
    Stnmov: "stnmov", 119;
    Swtchn: "swtchn", 78;
    Swtchx: "swtchx", 78;
    Plpain: "plpain", 96;
    Dmpain: "dmpain", 96;
    Popain: "popain", 96;
    Vipain: "vipain", 96;
    Mnpain: "mnpain", 96;
    Pepain: "pepain", 96;
    Slop: "slop", 78;
    Itemup: "itemup", 78;
    Wpnup: "wpnup", 78;
    Oof: "oof", 96;
    Telept: "telept", 32;
    Posit1: "posit1", 98;
    Posit2: "posit2", 98;
    Posit3: "posit3", 98;
    Bgsit1: "bgsit1", 98;
    Bgsit2: "bgsit2", 98;
    Sgtsit: "sgtsit", 98;
    Cacsit: "cacsit", 98;
    Brssit: "brssit", 94;
    Cybsit: "cybsit", 92;
    Spisit: "spisit", 90;
    Bspsit: "bspsit", 90;
    Kntsit: "kntsit", 90;
    Vilsit: "vilsit", 90;
    Mansit: "mansit", 90;
    Pesit: "pesit", 90;
    Sklatk: "sklatk", 70;
    Sgtatk: "sgtatk", 70;
    Skepch: "skepch", 70;
    Vilatk: "vilatk", 70;
    Claw: "claw", 70;
    Skeswg: "skeswg", 70;
    Pldeth: "pldeth", 32;
    Pdiehi: "pdiehi", 32;
    Podth1: "podth1", 70;
    Podth2: "podth2", 70;
    Podth3: "podth3", 70;
    Bgdth1: "bgdth1", 70;
    Bgdth2: "bgdth2", 70;
    Sgtdth: "sgtdth", 70;
    Cacdth: "cacdth", 70;
    Brsdth: "brsdth", 32;
    Cybdth: "cybdth", 32;
    Spidth: "spidth", 32;
    Bspdth: "bspdth", 32;
    Vildth: "vildth", 32;
    Kntdth: "kntdth", 32;
    Pedth: "pedth", 32;
    Skedth: "skedth", 32;
    Posact: "posact", 120;
    Bgact: "bgact", 120;
    Dmact: "dmact", 120;
    Bspact: "bspact", 100;
    Bspwlk: "bspwlk", 100;
    Vilact: "vilact", 100;
    Noway: "noway", 78;
    Barexp: "barexp", 60;
    Punch: "punch", 64;
    Hoof: "hoof", 70;
    Metal: "metal", 70;
    Chgun: "chgun", 64;
    Tink: "tink", 60;
    Bdopn: "bdopn", 100;
    Bdcls: "bdcls", 100;
    Itmbk: "itmbk", 100;
    Flame: "flame", 32;
    Flamst: "flamst", 32;
    Getpow: "getpow", 60;
    Bospit: "bospit", 70;
    Boscub: "boscub", 70;
    Bossit: "bossit", 70;
    Bospn: "bospn", 70;
    Bosdth: "bosdth", 70;
    Manatk: "manatk", 70;
    Mandth: "mandth", 70;
    Sssit: "sssit", 70;
    Ssdth: "ssdth", 70;
    Keenpn: "keenpn", 70;
    Keendt: "keendt", 70;
    Skeact: "skeact", 70;
    Skesit: "skesit", 70;
    Skeatk: "skeatk", 70;
    Radio: "radio", 60;
}

music! {
    E1m1: "e1m1";
    E1m2: "e1m2";
    E1m3: "e1m3";
    E1m4: "e1m4";
    E1m5: "e1m5";
    E1m6: "e1m6";
    E1m7: "e1m7";
    E1m8: "e1m8";
    E1m9: "e1m9";
    E2m1: "e2m1";
    E2m2: "e2m2";
    E2m3: "e2m3";
    E2m4: "e2m4";
    E2m5: "e2m5";
    E2m6: "e2m6";
    E2m7: "e2m7";
    E2m8: "e2m8";
    E2m9: "e2m9";
    E3m1: "e3m1";
    E3m2: "e3m2";
    E3m3: "e3m3";
    E3m4: "e3m4";
    E3m5: "e3m5";
    E3m6: "e3m6";
    E3m7: "e3m7";
    E3m8: "e3m8";
    E3m9: "e3m9";
    Inter: "inter";
    Intro: "intro";
    Bunny: "bunny";
    Victor: "victor";
    Introa: "introa";
    Runnin: "runnin";
    Stalks: "stalks";
    Countd: "countd";
    Betwee: "betwee";
    Doom: "doom";
    TheDa: "the_da";
    Shawn: "shawn";
    Ddtblu: "ddtblu";
    InCit: "in_cit";
    Dead: "dead";
    Stlks2: "stlks2";
    Theda2: "theda2";
    Doom2: "doom2";
    Ddtbl2: "ddtbl2";
    Runni2: "runni2";
    Dead2: "dead2";
    Stlks3: "stlks3";
    Romero: "romero";
    Shawn2: "shawn2";
    Messag: "messag";
    Count2: "count2";
    Ddtbl3: "ddtbl3";
    Ampie: "ampie";
    Theda3: "theda3";
    Adrian: "adrian";
    Messg2: "messg2";
    Romer2: "romer2";
    Tense: "tense";
    Shawn3: "shawn3";
    Openin: "openin";
    Evil: "evil";
    Ultima: "ultima";
    ReadM: "read_m";
    Dm2ttl: "dm2ttl";
    Dm2int: "dm2int";
}
