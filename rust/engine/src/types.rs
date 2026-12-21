//! Shared type definitions and Doom domain aliases (fixed_t, angle_t, byte, ...).
use crate::game::GameState;
#[allow(unused_imports)]
use crate::prelude::*;
pub type byte = u8;
pub type C2RustUnnamed_PU_NUM_TAGS = u32;
pub const PU_CACHE: C2RustUnnamed_PU_NUM_TAGS = 8;
pub const PU_PURGELEVEL: C2RustUnnamed_PU_NUM_TAGS = 7;
pub const PU_LEVSPEC: C2RustUnnamed_PU_NUM_TAGS = 6;
pub const PU_LEVEL: C2RustUnnamed_PU_NUM_TAGS = 5;
pub const PU_FREE: C2RustUnnamed_PU_NUM_TAGS = 4;
pub const PU_STATIC: C2RustUnnamed_PU_NUM_TAGS = 1;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum weapontype_t {
    wp_fist = 0,
    wp_pistol = 1,
    wp_shotgun = 2,
    wp_chaingun = 3,
    wp_missile = 4,
    wp_plasma = 5,
    wp_bfg = 6,
    wp_chainsaw = 7,
    wp_supershotgun = 8,
    NUMWEAPONS = 9,
    wp_nochange = 10,
}
impl weapontype_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => wp_fist,
            1 => wp_pistol,
            2 => wp_shotgun,
            3 => wp_chaingun,
            4 => wp_missile,
            5 => wp_plasma,
            6 => wp_bfg,
            7 => wp_chainsaw,
            8 => wp_supershotgun,
            9 => NUMWEAPONS,
            10 => wp_nochange,
            _ => panic!("invalid weapontype_t: {}", v),
        }
    }
}
pub use weapontype_t::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum powertype_t {
    pw_invulnerability = 0,
    pw_strength = 1,
    pw_invisibility = 2,
    pw_ironfeet = 3,
    pw_allmap = 4,
    pw_infrared = 5,
    NUMPOWERS = 6,
}
impl powertype_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => pw_invulnerability,
            1 => pw_strength,
            2 => pw_invisibility,
            3 => pw_ironfeet,
            4 => pw_allmap,
            5 => pw_infrared,
            6 => NUMPOWERS,
            _ => panic!("invalid powertype_t: {}", v),
        }
    }
}
pub use powertype_t::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum evtype_t {
    ev_keydown = 0,
    ev_keyup = 1,
    ev_mouse = 2,
    ev_joystick = 3,
    ev_quit = 4,
}
impl evtype_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ev_keydown,
            1 => ev_keyup,
            2 => ev_mouse,
            3 => ev_joystick,
            4 => ev_quit,
            _ => panic!("invalid evtype_t: {}", v),
        }
    }
}
pub use evtype_t::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct event_t {
    pub type_0: evtype_t,
    pub data1: i32,
    pub data2: i32,
    pub data3: i32,
    pub data4: i32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cheatseq_t {
    pub sequence: [u8; 25],
    pub sequence_len: usize,
    pub parameter_chars: i32,
    pub chars_read: usize,
    pub param_chars_read: i32,
    pub parameter_buf: [u8; 5],
}
pub type fixed_t = i32;
pub type angle_t = u32;

#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct thinker_s {
    /// `degenmobj_t`/`mobj_t` prefix layout stay identical.
    /// Set by `P_RemoveMobj`: the mobj is freed when `P_RunThinkers` reaches it (C: function == -1).
    pub removed: u32,
    /// Index of this mobj in the arena `g.p_tick.mobjs` (see `MobjRef`).
    pub id: u32,
}
pub type thinker_t = thinker_s;
pub use crate::g_game::PlayerRef;
pub use crate::info::{InfoRef, StateRef};
pub use crate::p_setup::{LineRef, SectorRef, SegRef, SideRef, SubsectorRef, VertexRef};
pub use crate::p_tick::{MobjRef, SpecialRef};
#[derive(Copy, Clone, Default)]
#[repr(C, packed)]
pub struct mapthing_t {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_0: i16,
    pub options: i16,
}
pub type spritenum_t = u32;
pub const SPR_TLP2: spritenum_t = 137;
pub const SPR_TLMP: spritenum_t = 136;
pub const SPR_BRS1: spritenum_t = 135;
pub const SPR_POB2: spritenum_t = 134;
pub const SPR_POB1: spritenum_t = 133;
pub const SPR_HDB6: spritenum_t = 132;
pub const SPR_HDB5: spritenum_t = 131;
pub const SPR_HDB4: spritenum_t = 130;
pub const SPR_HDB3: spritenum_t = 129;
pub const SPR_HDB2: spritenum_t = 128;
pub const SPR_HDB1: spritenum_t = 127;
pub const SPR_SMRT: spritenum_t = 126;
pub const SPR_SMGT: spritenum_t = 125;
pub const SPR_SMBT: spritenum_t = 124;
pub const SPR_TRED: spritenum_t = 123;
pub const SPR_TGRN: spritenum_t = 122;
pub const SPR_TBLU: spritenum_t = 121;
pub const SPR_COL5: spritenum_t = 120;
pub const SPR_FSKU: spritenum_t = 119;
pub const SPR_CEYE: spritenum_t = 118;
pub const SPR_ELEC: spritenum_t = 117;
pub const SPR_TRE2: spritenum_t = 116;
pub const SPR_TRE1: spritenum_t = 115;
pub const SPR_COL6: spritenum_t = 114;
pub const SPR_CBRA: spritenum_t = 113;
pub const SPR_CAND: spritenum_t = 112;
pub const SPR_COL4: spritenum_t = 111;
pub const SPR_COL3: spritenum_t = 110;
pub const SPR_COL2: spritenum_t = 109;
pub const SPR_COL1: spritenum_t = 108;
pub const SPR_SMIT: spritenum_t = 107;
pub const SPR_GOR5: spritenum_t = 106;
pub const SPR_GOR4: spritenum_t = 105;
pub const SPR_GOR3: spritenum_t = 104;
pub const SPR_GOR2: spritenum_t = 103;
pub const SPR_POL6: spritenum_t = 102;
pub const SPR_POL1: spritenum_t = 101;
pub const SPR_POL3: spritenum_t = 100;
pub const SPR_POL4: spritenum_t = 99;
pub const SPR_POL5: spritenum_t = 98;
pub const SPR_POL2: spritenum_t = 97;
pub const SPR_GOR1: spritenum_t = 96;
pub const SPR_SMT2: spritenum_t = 95;
pub const SPR_COLU: spritenum_t = 94;
pub const SPR_SGN2: spritenum_t = 93;
pub const SPR_SHOT: spritenum_t = 92;
pub const SPR_PLAS: spritenum_t = 91;
pub const SPR_LAUN: spritenum_t = 90;
pub const SPR_CSAW: spritenum_t = 89;
pub const SPR_MGUN: spritenum_t = 88;
pub const SPR_BFUG: spritenum_t = 87;
pub const SPR_BPAK: spritenum_t = 86;
pub const SPR_SBOX: spritenum_t = 85;
pub const SPR_SHEL: spritenum_t = 84;
pub const SPR_CELP: spritenum_t = 83;
pub const SPR_CELL: spritenum_t = 82;
pub const SPR_BROK: spritenum_t = 81;
pub const SPR_ROCK: spritenum_t = 80;
pub const SPR_AMMO: spritenum_t = 79;
pub const SPR_CLIP: spritenum_t = 78;
pub const SPR_PVIS: spritenum_t = 77;
pub const SPR_PMAP: spritenum_t = 76;
pub const SPR_SUIT: spritenum_t = 75;
pub const SPR_MEGA: spritenum_t = 74;
pub const SPR_PINS: spritenum_t = 73;
pub const SPR_PSTR: spritenum_t = 72;
pub const SPR_PINV: spritenum_t = 71;
pub const SPR_SOUL: spritenum_t = 70;
pub const SPR_MEDI: spritenum_t = 69;
pub const SPR_STIM: spritenum_t = 68;
pub const SPR_YSKU: spritenum_t = 67;
pub const SPR_RSKU: spritenum_t = 66;
pub const SPR_BSKU: spritenum_t = 65;
pub const SPR_YKEY: spritenum_t = 64;
pub const SPR_RKEY: spritenum_t = 63;
pub const SPR_BKEY: spritenum_t = 62;
pub const SPR_BON2: spritenum_t = 61;
pub const SPR_BON1: spritenum_t = 60;
pub const SPR_FCAN: spritenum_t = 59;
pub const SPR_BEXP: spritenum_t = 58;
pub const SPR_BAR1: spritenum_t = 57;
pub const SPR_ARM2: spritenum_t = 56;
pub const SPR_ARM1: spritenum_t = 55;
pub const SPR_BOSF: spritenum_t = 54;
pub const SPR_BBRN: spritenum_t = 53;
pub const SPR_KEEN: spritenum_t = 52;
pub const SPR_SSWV: spritenum_t = 51;
pub const SPR_PAIN: spritenum_t = 50;
pub const SPR_CYBR: spritenum_t = 49;
pub const SPR_APBX: spritenum_t = 48;
pub const SPR_APLS: spritenum_t = 47;
pub const SPR_BSPI: spritenum_t = 46;
pub const SPR_SPID: spritenum_t = 45;
pub const SPR_SKUL: spritenum_t = 44;
pub const SPR_BOS2: spritenum_t = 43;
pub const SPR_BOSS: spritenum_t = 42;
pub const SPR_BAL7: spritenum_t = 41;
pub const SPR_HEAD: spritenum_t = 40;
pub const SPR_SARG: spritenum_t = 39;
pub const SPR_CPOS: spritenum_t = 38;
pub const SPR_FATT: spritenum_t = 37;
pub const SPR_MANF: spritenum_t = 36;
pub const SPR_SKEL: spritenum_t = 35;
pub const SPR_FBXP: spritenum_t = 34;
pub const SPR_FATB: spritenum_t = 33;
pub const SPR_FIRE: spritenum_t = 32;
pub const SPR_VILE: spritenum_t = 31;
pub const SPR_SPOS: spritenum_t = 30;
pub const SPR_POSS: spritenum_t = 29;
pub const SPR_PLAY: spritenum_t = 28;
pub const SPR_IFOG: spritenum_t = 27;
pub const SPR_TFOG: spritenum_t = 26;
pub const SPR_BFE2: spritenum_t = 25;
pub const SPR_BFE1: spritenum_t = 24;
pub const SPR_BFS1: spritenum_t = 23;
pub const SPR_MISL: spritenum_t = 22;
pub const SPR_PLSE: spritenum_t = 21;
pub const SPR_PLSS: spritenum_t = 20;
pub const SPR_BAL2: spritenum_t = 19;
pub const SPR_BAL1: spritenum_t = 18;
pub const SPR_PUFF: spritenum_t = 17;
pub const SPR_BLUD: spritenum_t = 16;
pub const SPR_BFGF: spritenum_t = 15;
pub const SPR_BFGG: spritenum_t = 14;
pub const SPR_PLSF: spritenum_t = 13;
pub const SPR_PLSG: spritenum_t = 12;
pub const SPR_SAWG: spritenum_t = 11;
pub const SPR_MISF: spritenum_t = 10;
pub const SPR_MISG: spritenum_t = 9;
pub const SPR_CHGF: spritenum_t = 8;
pub const SPR_CHGG: spritenum_t = 7;
pub const SPR_SHT2: spritenum_t = 6;
pub const SPR_SHTF: spritenum_t = 5;
pub const SPR_PISF: spritenum_t = 4;
pub const SPR_PISG: spritenum_t = 3;
pub const SPR_PUNG: spritenum_t = 2;
pub const SPR_SHTG: spritenum_t = 1;
pub const SPR_TROO: spritenum_t = 0;
pub type statenum_t = u32;
pub const S_TECH2LAMP4: statenum_t = 966;
pub const S_TECH2LAMP3: statenum_t = 965;
pub const S_TECH2LAMP2: statenum_t = 964;
pub const S_TECH2LAMP: statenum_t = 963;
pub const S_TECHLAMP4: statenum_t = 962;
pub const S_TECHLAMP3: statenum_t = 961;
pub const S_TECHLAMP2: statenum_t = 960;
pub const S_TECHLAMP: statenum_t = 959;
pub const S_BRAINSTEM: statenum_t = 958;
pub const S_SMALLPOOL: statenum_t = 957;
pub const S_COLONGIBS: statenum_t = 956;
pub const S_HANGTNOBRAIN: statenum_t = 955;
pub const S_HANGTLOOKUP: statenum_t = 954;
pub const S_HANGTSKULL: statenum_t = 953;
pub const S_HANGTLOOKDN: statenum_t = 952;
pub const S_HANGBNOBRAIN: statenum_t = 951;
pub const S_HANGNOGUTS: statenum_t = 950;
pub const S_RTORCHSHRT4: statenum_t = 949;
pub const S_RTORCHSHRT3: statenum_t = 948;
pub const S_RTORCHSHRT2: statenum_t = 947;
pub const S_RTORCHSHRT: statenum_t = 946;
pub const S_GTORCHSHRT4: statenum_t = 945;
pub const S_GTORCHSHRT3: statenum_t = 944;
pub const S_GTORCHSHRT2: statenum_t = 943;
pub const S_GTORCHSHRT: statenum_t = 942;
pub const S_BTORCHSHRT4: statenum_t = 941;
pub const S_BTORCHSHRT3: statenum_t = 940;
pub const S_BTORCHSHRT2: statenum_t = 939;
pub const S_BTORCHSHRT: statenum_t = 938;
pub const S_REDTORCH4: statenum_t = 937;
pub const S_REDTORCH3: statenum_t = 936;
pub const S_REDTORCH2: statenum_t = 935;
pub const S_REDTORCH: statenum_t = 934;
pub const S_GREENTORCH4: statenum_t = 933;
pub const S_GREENTORCH3: statenum_t = 932;
pub const S_GREENTORCH2: statenum_t = 931;
pub const S_GREENTORCH: statenum_t = 930;
pub const S_BLUETORCH4: statenum_t = 929;
pub const S_BLUETORCH3: statenum_t = 928;
pub const S_BLUETORCH2: statenum_t = 927;
pub const S_BLUETORCH: statenum_t = 926;
pub const S_HEARTCOL2: statenum_t = 925;
pub const S_HEARTCOL: statenum_t = 924;
pub const S_FLOATSKULL3: statenum_t = 923;
pub const S_FLOATSKULL2: statenum_t = 922;
pub const S_FLOATSKULL: statenum_t = 921;
pub const S_EVILEYE4: statenum_t = 920;
pub const S_EVILEYE3: statenum_t = 919;
pub const S_EVILEYE2: statenum_t = 918;
pub const S_EVILEYE: statenum_t = 917;
pub const S_TECHPILLAR: statenum_t = 916;
pub const S_BIGTREE: statenum_t = 915;
pub const S_TORCHTREE: statenum_t = 914;
pub const S_SKULLCOL: statenum_t = 913;
pub const S_CANDELABRA: statenum_t = 912;
pub const S_CANDLESTIK: statenum_t = 911;
pub const S_SHRTREDCOL: statenum_t = 910;
pub const S_TALLREDCOL: statenum_t = 909;
pub const S_SHRTGRNCOL: statenum_t = 908;
pub const S_TALLGRNCOL: statenum_t = 907;
pub const S_STALAGTITE: statenum_t = 906;
pub const S_MEAT5: statenum_t = 905;
pub const S_MEAT4: statenum_t = 904;
pub const S_MEAT3: statenum_t = 903;
pub const S_MEAT2: statenum_t = 902;
pub const S_LIVESTICK2: statenum_t = 901;
pub const S_LIVESTICK: statenum_t = 900;
pub const S_DEADSTICK: statenum_t = 899;
pub const S_HEADCANDLES2: statenum_t = 898;
pub const S_HEADCANDLES: statenum_t = 897;
pub const S_HEADONASTICK: statenum_t = 896;
pub const S_GIBS: statenum_t = 895;
pub const S_HEADSONSTICK: statenum_t = 894;
pub const S_BLOODYTWITCH4: statenum_t = 891;
pub const S_BLOODYTWITCH3: statenum_t = 890;
pub const S_BLOODYTWITCH2: statenum_t = 889;
pub const S_BLOODYTWITCH: statenum_t = 888;
pub const S_COLU: statenum_t = 886;
pub const S_SHOT2: statenum_t = 885;
pub const S_SHOT: statenum_t = 884;
pub const S_PLAS: statenum_t = 883;
pub const S_LAUN: statenum_t = 882;
pub const S_CSAW: statenum_t = 881;
pub const S_MGUN: statenum_t = 880;
pub const S_BFUG: statenum_t = 879;
pub const S_BPAK: statenum_t = 878;
pub const S_SBOX: statenum_t = 877;
pub const S_SHEL: statenum_t = 876;
pub const S_CELP: statenum_t = 875;
pub const S_CELL: statenum_t = 874;
pub const S_BROK: statenum_t = 873;
pub const S_ROCK: statenum_t = 872;
pub const S_AMMO: statenum_t = 871;
pub const S_CLIP: statenum_t = 870;
pub const S_PVIS2: statenum_t = 869;
pub const S_PVIS: statenum_t = 868;
pub const S_PMAP6: statenum_t = 867;
pub const S_PMAP5: statenum_t = 866;
pub const S_PMAP4: statenum_t = 865;
pub const S_PMAP3: statenum_t = 864;
pub const S_PMAP2: statenum_t = 863;
pub const S_PMAP: statenum_t = 862;
pub const S_SUIT: statenum_t = 861;
pub const S_MEGA4: statenum_t = 860;
pub const S_MEGA3: statenum_t = 859;
pub const S_MEGA2: statenum_t = 858;
pub const S_MEGA: statenum_t = 857;
pub const S_PINS4: statenum_t = 856;
pub const S_PINS3: statenum_t = 855;
pub const S_PINS2: statenum_t = 854;
pub const S_PINS: statenum_t = 853;
pub const S_PSTR: statenum_t = 852;
pub const S_PINV4: statenum_t = 851;
pub const S_PINV3: statenum_t = 850;
pub const S_PINV2: statenum_t = 849;
pub const S_PINV: statenum_t = 848;
pub const S_SOUL6: statenum_t = 847;
pub const S_SOUL5: statenum_t = 846;
pub const S_SOUL4: statenum_t = 845;
pub const S_SOUL3: statenum_t = 844;
pub const S_SOUL2: statenum_t = 843;
pub const S_SOUL: statenum_t = 842;
pub const S_MEDI: statenum_t = 841;
pub const S_STIM: statenum_t = 840;
pub const S_YSKULL2: statenum_t = 839;
pub const S_YSKULL: statenum_t = 838;
pub const S_RSKULL2: statenum_t = 837;
pub const S_RSKULL: statenum_t = 836;
pub const S_BSKULL2: statenum_t = 835;
pub const S_BSKULL: statenum_t = 834;
pub const S_YKEY2: statenum_t = 833;
pub const S_YKEY: statenum_t = 832;
pub const S_RKEY2: statenum_t = 831;
pub const S_RKEY: statenum_t = 830;
pub const S_BKEY2: statenum_t = 829;
pub const S_BKEY: statenum_t = 828;
pub const S_BON2E: statenum_t = 827;
pub const S_BON2D: statenum_t = 826;
pub const S_BON2C: statenum_t = 825;
pub const S_BON2B: statenum_t = 824;
pub const S_BON2A: statenum_t = 823;
pub const S_BON2: statenum_t = 822;
pub const S_BON1E: statenum_t = 821;
pub const S_BON1D: statenum_t = 820;
pub const S_BON1C: statenum_t = 819;
pub const S_BON1B: statenum_t = 818;
pub const S_BON1A: statenum_t = 817;
pub const S_BON1: statenum_t = 816;
pub const S_BBAR3: statenum_t = 815;
pub const S_BBAR2: statenum_t = 814;
pub const S_BBAR1: statenum_t = 813;
pub const S_BEXP5: statenum_t = 812;
pub const S_BEXP4: statenum_t = 811;
pub const S_BEXP3: statenum_t = 810;
pub const S_BEXP2: statenum_t = 809;
pub const S_BEXP: statenum_t = 808;
pub const S_BAR2: statenum_t = 807;
pub const S_BAR1: statenum_t = 806;
pub const S_ARM2A: statenum_t = 805;
pub const S_ARM2: statenum_t = 804;
pub const S_ARM1A: statenum_t = 803;
pub const S_ARM1: statenum_t = 802;
pub const S_BRAINEXPLODE3: statenum_t = 801;
pub const S_BRAINEXPLODE2: statenum_t = 800;
pub const S_BRAINEXPLODE1: statenum_t = 799;
pub const S_SPAWNFIRE8: statenum_t = 798;
pub const S_SPAWNFIRE7: statenum_t = 797;
pub const S_SPAWNFIRE6: statenum_t = 796;
pub const S_SPAWNFIRE5: statenum_t = 795;
pub const S_SPAWNFIRE4: statenum_t = 794;
pub const S_SPAWNFIRE3: statenum_t = 793;
pub const S_SPAWNFIRE2: statenum_t = 792;
pub const S_SPAWNFIRE1: statenum_t = 791;
pub const S_SPAWN4: statenum_t = 790;
pub const S_SPAWN3: statenum_t = 789;
pub const S_SPAWN2: statenum_t = 788;
pub const S_SPAWN1: statenum_t = 787;
pub const S_BRAINEYE1: statenum_t = 786;
pub const S_BRAINEYESEE: statenum_t = 785;
pub const S_BRAINEYE: statenum_t = 784;
pub const S_BRAIN_DIE4: statenum_t = 783;
pub const S_BRAIN_DIE3: statenum_t = 782;
pub const S_BRAIN_DIE2: statenum_t = 781;
pub const S_BRAIN_DIE1: statenum_t = 780;
pub const S_BRAIN_PAIN: statenum_t = 779;
pub const S_BRAIN: statenum_t = 778;
pub const S_KEENPAIN2: statenum_t = 777;
pub const S_KEENPAIN: statenum_t = 776;
pub const S_COMMKEEN12: statenum_t = 775;
pub const S_COMMKEEN11: statenum_t = 774;
pub const S_COMMKEEN10: statenum_t = 773;
pub const S_COMMKEEN9: statenum_t = 772;
pub const S_COMMKEEN8: statenum_t = 771;
pub const S_COMMKEEN7: statenum_t = 770;
pub const S_COMMKEEN6: statenum_t = 769;
pub const S_COMMKEEN5: statenum_t = 768;
pub const S_COMMKEEN4: statenum_t = 767;
pub const S_COMMKEEN3: statenum_t = 766;
pub const S_COMMKEEN2: statenum_t = 765;
pub const S_COMMKEEN: statenum_t = 764;
pub const S_KEENSTND: statenum_t = 763;
pub const S_SSWV_RAISE5: statenum_t = 762;
pub const S_SSWV_RAISE4: statenum_t = 761;
pub const S_SSWV_RAISE3: statenum_t = 760;
pub const S_SSWV_RAISE2: statenum_t = 759;
pub const S_SSWV_RAISE1: statenum_t = 758;
pub const S_SSWV_XDIE9: statenum_t = 757;
pub const S_SSWV_XDIE8: statenum_t = 756;
pub const S_SSWV_XDIE7: statenum_t = 755;
pub const S_SSWV_XDIE6: statenum_t = 754;
pub const S_SSWV_XDIE5: statenum_t = 753;
pub const S_SSWV_XDIE4: statenum_t = 752;
pub const S_SSWV_XDIE3: statenum_t = 751;
pub const S_SSWV_XDIE2: statenum_t = 750;
pub const S_SSWV_XDIE1: statenum_t = 749;
pub const S_SSWV_DIE5: statenum_t = 748;
pub const S_SSWV_DIE4: statenum_t = 747;
pub const S_SSWV_DIE3: statenum_t = 746;
pub const S_SSWV_DIE2: statenum_t = 745;
pub const S_SSWV_DIE1: statenum_t = 744;
pub const S_SSWV_PAIN2: statenum_t = 743;
pub const S_SSWV_PAIN: statenum_t = 742;
pub const S_SSWV_ATK6: statenum_t = 741;
pub const S_SSWV_ATK5: statenum_t = 740;
pub const S_SSWV_ATK4: statenum_t = 739;
pub const S_SSWV_ATK3: statenum_t = 738;
pub const S_SSWV_ATK2: statenum_t = 737;
pub const S_SSWV_ATK1: statenum_t = 736;
pub const S_SSWV_RUN8: statenum_t = 735;
pub const S_SSWV_RUN7: statenum_t = 734;
pub const S_SSWV_RUN6: statenum_t = 733;
pub const S_SSWV_RUN5: statenum_t = 732;
pub const S_SSWV_RUN4: statenum_t = 731;
pub const S_SSWV_RUN3: statenum_t = 730;
pub const S_SSWV_RUN2: statenum_t = 729;
pub const S_SSWV_RUN1: statenum_t = 728;
pub const S_SSWV_STND2: statenum_t = 727;
pub const S_SSWV_STND: statenum_t = 726;
pub const S_PAIN_RAISE6: statenum_t = 725;
pub const S_PAIN_RAISE5: statenum_t = 724;
pub const S_PAIN_RAISE4: statenum_t = 723;
pub const S_PAIN_RAISE3: statenum_t = 722;
pub const S_PAIN_RAISE2: statenum_t = 721;
pub const S_PAIN_RAISE1: statenum_t = 720;
pub const S_PAIN_DIE6: statenum_t = 719;
pub const S_PAIN_DIE5: statenum_t = 718;
pub const S_PAIN_DIE4: statenum_t = 717;
pub const S_PAIN_DIE3: statenum_t = 716;
pub const S_PAIN_DIE2: statenum_t = 715;
pub const S_PAIN_DIE1: statenum_t = 714;
pub const S_PAIN_PAIN2: statenum_t = 713;
pub const S_PAIN_PAIN: statenum_t = 712;
pub const S_PAIN_ATK4: statenum_t = 711;
pub const S_PAIN_ATK3: statenum_t = 710;
pub const S_PAIN_ATK2: statenum_t = 709;
pub const S_PAIN_ATK1: statenum_t = 708;
pub const S_PAIN_RUN6: statenum_t = 707;
pub const S_PAIN_RUN5: statenum_t = 706;
pub const S_PAIN_RUN4: statenum_t = 705;
pub const S_PAIN_RUN3: statenum_t = 704;
pub const S_PAIN_RUN2: statenum_t = 703;
pub const S_PAIN_RUN1: statenum_t = 702;
pub const S_PAIN_STND: statenum_t = 701;
pub const S_CYBER_DIE10: statenum_t = 700;
pub const S_CYBER_DIE9: statenum_t = 699;
pub const S_CYBER_DIE8: statenum_t = 698;
pub const S_CYBER_DIE7: statenum_t = 697;
pub const S_CYBER_DIE6: statenum_t = 696;
pub const S_CYBER_DIE5: statenum_t = 695;
pub const S_CYBER_DIE4: statenum_t = 694;
pub const S_CYBER_DIE3: statenum_t = 693;
pub const S_CYBER_DIE2: statenum_t = 692;
pub const S_CYBER_DIE1: statenum_t = 691;
pub const S_CYBER_PAIN: statenum_t = 690;
pub const S_CYBER_ATK6: statenum_t = 689;
pub const S_CYBER_ATK5: statenum_t = 688;
pub const S_CYBER_ATK4: statenum_t = 687;
pub const S_CYBER_ATK3: statenum_t = 686;
pub const S_CYBER_ATK2: statenum_t = 685;
pub const S_CYBER_ATK1: statenum_t = 684;
pub const S_CYBER_RUN8: statenum_t = 683;
pub const S_CYBER_RUN7: statenum_t = 682;
pub const S_CYBER_RUN6: statenum_t = 681;
pub const S_CYBER_RUN5: statenum_t = 680;
pub const S_CYBER_RUN4: statenum_t = 679;
pub const S_CYBER_RUN3: statenum_t = 678;
pub const S_CYBER_RUN2: statenum_t = 677;
pub const S_CYBER_RUN1: statenum_t = 676;
pub const S_CYBER_STND2: statenum_t = 675;
pub const S_CYBER_STND: statenum_t = 674;
pub const S_ARACH_PLEX5: statenum_t = 673;
pub const S_ARACH_PLEX4: statenum_t = 672;
pub const S_ARACH_PLEX3: statenum_t = 671;
pub const S_ARACH_PLEX2: statenum_t = 670;
pub const S_ARACH_PLEX: statenum_t = 669;
pub const S_ARACH_PLAZ2: statenum_t = 668;
pub const S_ARACH_PLAZ: statenum_t = 667;
pub const S_BSPI_RAISE7: statenum_t = 666;
pub const S_BSPI_RAISE6: statenum_t = 665;
pub const S_BSPI_RAISE5: statenum_t = 664;
pub const S_BSPI_RAISE4: statenum_t = 663;
pub const S_BSPI_RAISE3: statenum_t = 662;
pub const S_BSPI_RAISE2: statenum_t = 661;
pub const S_BSPI_RAISE1: statenum_t = 660;
pub const S_BSPI_DIE7: statenum_t = 659;
pub const S_BSPI_DIE6: statenum_t = 658;
pub const S_BSPI_DIE5: statenum_t = 657;
pub const S_BSPI_DIE4: statenum_t = 656;
pub const S_BSPI_DIE3: statenum_t = 655;
pub const S_BSPI_DIE2: statenum_t = 654;
pub const S_BSPI_DIE1: statenum_t = 653;
pub const S_BSPI_PAIN2: statenum_t = 652;
pub const S_BSPI_PAIN: statenum_t = 651;
pub const S_BSPI_ATK4: statenum_t = 650;
pub const S_BSPI_ATK3: statenum_t = 649;
pub const S_BSPI_ATK2: statenum_t = 648;
pub const S_BSPI_ATK1: statenum_t = 647;
pub const S_BSPI_RUN12: statenum_t = 646;
pub const S_BSPI_RUN11: statenum_t = 645;
pub const S_BSPI_RUN10: statenum_t = 644;
pub const S_BSPI_RUN9: statenum_t = 643;
pub const S_BSPI_RUN8: statenum_t = 642;
pub const S_BSPI_RUN7: statenum_t = 641;
pub const S_BSPI_RUN6: statenum_t = 640;
pub const S_BSPI_RUN5: statenum_t = 639;
pub const S_BSPI_RUN4: statenum_t = 638;
pub const S_BSPI_RUN3: statenum_t = 637;
pub const S_BSPI_RUN2: statenum_t = 636;
pub const S_BSPI_RUN1: statenum_t = 635;
pub const S_BSPI_SIGHT: statenum_t = 634;
pub const S_BSPI_STND2: statenum_t = 633;
pub const S_BSPI_STND: statenum_t = 632;
pub const S_SPID_DIE11: statenum_t = 631;
pub const S_SPID_DIE10: statenum_t = 630;
pub const S_SPID_DIE9: statenum_t = 629;
pub const S_SPID_DIE8: statenum_t = 628;
pub const S_SPID_DIE7: statenum_t = 627;
pub const S_SPID_DIE6: statenum_t = 626;
pub const S_SPID_DIE5: statenum_t = 625;
pub const S_SPID_DIE4: statenum_t = 624;
pub const S_SPID_DIE3: statenum_t = 623;
pub const S_SPID_DIE2: statenum_t = 622;
pub const S_SPID_DIE1: statenum_t = 621;
pub const S_SPID_PAIN2: statenum_t = 620;
pub const S_SPID_PAIN: statenum_t = 619;
pub const S_SPID_ATK4: statenum_t = 618;
pub const S_SPID_ATK3: statenum_t = 617;
pub const S_SPID_ATK2: statenum_t = 616;
pub const S_SPID_ATK1: statenum_t = 615;
pub const S_SPID_RUN12: statenum_t = 614;
pub const S_SPID_RUN11: statenum_t = 613;
pub const S_SPID_RUN10: statenum_t = 612;
pub const S_SPID_RUN9: statenum_t = 611;
pub const S_SPID_RUN8: statenum_t = 610;
pub const S_SPID_RUN7: statenum_t = 609;
pub const S_SPID_RUN6: statenum_t = 608;
pub const S_SPID_RUN5: statenum_t = 607;
pub const S_SPID_RUN4: statenum_t = 606;
pub const S_SPID_RUN3: statenum_t = 605;
pub const S_SPID_RUN2: statenum_t = 604;
pub const S_SPID_RUN1: statenum_t = 603;
pub const S_SPID_STND2: statenum_t = 602;
pub const S_SPID_STND: statenum_t = 601;
pub const S_SKULL_DIE6: statenum_t = 600;
pub const S_SKULL_DIE5: statenum_t = 599;
pub const S_SKULL_DIE4: statenum_t = 598;
pub const S_SKULL_DIE3: statenum_t = 597;
pub const S_SKULL_DIE2: statenum_t = 596;
pub const S_SKULL_DIE1: statenum_t = 595;
pub const S_SKULL_PAIN2: statenum_t = 594;
pub const S_SKULL_PAIN: statenum_t = 593;
pub const S_SKULL_ATK4: statenum_t = 592;
pub const S_SKULL_ATK3: statenum_t = 591;
pub const S_SKULL_ATK2: statenum_t = 590;
pub const S_SKULL_ATK1: statenum_t = 589;
pub const S_SKULL_RUN2: statenum_t = 588;
pub const S_SKULL_RUN1: statenum_t = 587;
pub const S_SKULL_STND2: statenum_t = 586;
pub const S_SKULL_STND: statenum_t = 585;
pub const S_BOS2_RAISE7: statenum_t = 584;
pub const S_BOS2_RAISE6: statenum_t = 583;
pub const S_BOS2_RAISE5: statenum_t = 582;
pub const S_BOS2_RAISE4: statenum_t = 581;
pub const S_BOS2_RAISE3: statenum_t = 580;
pub const S_BOS2_RAISE2: statenum_t = 579;
pub const S_BOS2_RAISE1: statenum_t = 578;
pub const S_BOS2_DIE7: statenum_t = 577;
pub const S_BOS2_DIE6: statenum_t = 576;
pub const S_BOS2_DIE5: statenum_t = 575;
pub const S_BOS2_DIE4: statenum_t = 574;
pub const S_BOS2_DIE3: statenum_t = 573;
pub const S_BOS2_DIE2: statenum_t = 572;
pub const S_BOS2_DIE1: statenum_t = 571;
pub const S_BOS2_PAIN2: statenum_t = 570;
pub const S_BOS2_PAIN: statenum_t = 569;
pub const S_BOS2_ATK3: statenum_t = 568;
pub const S_BOS2_ATK2: statenum_t = 567;
pub const S_BOS2_ATK1: statenum_t = 566;
pub const S_BOS2_RUN8: statenum_t = 565;
pub const S_BOS2_RUN7: statenum_t = 564;
pub const S_BOS2_RUN6: statenum_t = 563;
pub const S_BOS2_RUN5: statenum_t = 562;
pub const S_BOS2_RUN4: statenum_t = 561;
pub const S_BOS2_RUN3: statenum_t = 560;
pub const S_BOS2_RUN2: statenum_t = 559;
pub const S_BOS2_RUN1: statenum_t = 558;
pub const S_BOS2_STND2: statenum_t = 557;
pub const S_BOS2_STND: statenum_t = 556;
pub const S_BOSS_RAISE7: statenum_t = 555;
pub const S_BOSS_RAISE6: statenum_t = 554;
pub const S_BOSS_RAISE5: statenum_t = 553;
pub const S_BOSS_RAISE4: statenum_t = 552;
pub const S_BOSS_RAISE3: statenum_t = 551;
pub const S_BOSS_RAISE2: statenum_t = 550;
pub const S_BOSS_RAISE1: statenum_t = 549;
pub const S_BOSS_DIE7: statenum_t = 548;
pub const S_BOSS_DIE6: statenum_t = 547;
pub const S_BOSS_DIE5: statenum_t = 546;
pub const S_BOSS_DIE4: statenum_t = 545;
pub const S_BOSS_DIE3: statenum_t = 544;
pub const S_BOSS_DIE2: statenum_t = 543;
pub const S_BOSS_DIE1: statenum_t = 542;
pub const S_BOSS_PAIN2: statenum_t = 541;
pub const S_BOSS_PAIN: statenum_t = 540;
pub const S_BOSS_ATK3: statenum_t = 539;
pub const S_BOSS_ATK2: statenum_t = 538;
pub const S_BOSS_ATK1: statenum_t = 537;
pub const S_BOSS_RUN8: statenum_t = 536;
pub const S_BOSS_RUN7: statenum_t = 535;
pub const S_BOSS_RUN6: statenum_t = 534;
pub const S_BOSS_RUN5: statenum_t = 533;
pub const S_BOSS_RUN4: statenum_t = 532;
pub const S_BOSS_RUN3: statenum_t = 531;
pub const S_BOSS_RUN2: statenum_t = 530;
pub const S_BOSS_RUN1: statenum_t = 529;
pub const S_BOSS_STND2: statenum_t = 528;
pub const S_BOSS_STND: statenum_t = 527;
pub const S_BRBALLX3: statenum_t = 526;
pub const S_BRBALLX2: statenum_t = 525;
pub const S_BRBALLX1: statenum_t = 524;
pub const S_BRBALL2: statenum_t = 523;
pub const S_BRBALL1: statenum_t = 522;
pub const S_HEAD_RAISE6: statenum_t = 521;
pub const S_HEAD_RAISE5: statenum_t = 520;
pub const S_HEAD_RAISE4: statenum_t = 519;
pub const S_HEAD_RAISE3: statenum_t = 518;
pub const S_HEAD_RAISE2: statenum_t = 517;
pub const S_HEAD_RAISE1: statenum_t = 516;
pub const S_HEAD_DIE6: statenum_t = 515;
pub const S_HEAD_DIE5: statenum_t = 514;
pub const S_HEAD_DIE4: statenum_t = 513;
pub const S_HEAD_DIE3: statenum_t = 512;
pub const S_HEAD_DIE2: statenum_t = 511;
pub const S_HEAD_DIE1: statenum_t = 510;
pub const S_HEAD_PAIN3: statenum_t = 509;
pub const S_HEAD_PAIN2: statenum_t = 508;
pub const S_HEAD_PAIN: statenum_t = 507;
pub const S_HEAD_ATK3: statenum_t = 506;
pub const S_HEAD_ATK2: statenum_t = 505;
pub const S_HEAD_ATK1: statenum_t = 504;
pub const S_HEAD_RUN1: statenum_t = 503;
pub const S_HEAD_STND: statenum_t = 502;
pub const S_SARG_RAISE6: statenum_t = 501;
pub const S_SARG_RAISE5: statenum_t = 500;
pub const S_SARG_RAISE4: statenum_t = 499;
pub const S_SARG_RAISE3: statenum_t = 498;
pub const S_SARG_RAISE2: statenum_t = 497;
pub const S_SARG_RAISE1: statenum_t = 496;
pub const S_SARG_DIE6: statenum_t = 495;
pub const S_SARG_DIE5: statenum_t = 494;
pub const S_SARG_DIE4: statenum_t = 493;
pub const S_SARG_DIE3: statenum_t = 492;
pub const S_SARG_DIE2: statenum_t = 491;
pub const S_SARG_DIE1: statenum_t = 490;
pub const S_SARG_PAIN2: statenum_t = 489;
pub const S_SARG_PAIN: statenum_t = 488;
pub const S_SARG_ATK3: statenum_t = 487;
pub const S_SARG_ATK2: statenum_t = 486;
pub const S_SARG_ATK1: statenum_t = 485;
pub const S_SARG_RUN8: statenum_t = 484;
pub const S_SARG_RUN7: statenum_t = 483;
pub const S_SARG_RUN6: statenum_t = 482;
pub const S_SARG_RUN5: statenum_t = 481;
pub const S_SARG_RUN4: statenum_t = 480;
pub const S_SARG_RUN3: statenum_t = 479;
pub const S_SARG_RUN2: statenum_t = 478;
pub const S_SARG_RUN1: statenum_t = 477;
pub const S_SARG_STND2: statenum_t = 476;
pub const S_SARG_STND: statenum_t = 475;
pub const S_TROO_RAISE5: statenum_t = 474;
pub const S_TROO_RAISE4: statenum_t = 473;
pub const S_TROO_RAISE3: statenum_t = 472;
pub const S_TROO_RAISE2: statenum_t = 471;
pub const S_TROO_RAISE1: statenum_t = 470;
pub const S_TROO_XDIE8: statenum_t = 469;
pub const S_TROO_XDIE7: statenum_t = 468;
pub const S_TROO_XDIE6: statenum_t = 467;
pub const S_TROO_XDIE5: statenum_t = 466;
pub const S_TROO_XDIE4: statenum_t = 465;
pub const S_TROO_XDIE3: statenum_t = 464;
pub const S_TROO_XDIE2: statenum_t = 463;
pub const S_TROO_XDIE1: statenum_t = 462;
pub const S_TROO_DIE5: statenum_t = 461;
pub const S_TROO_DIE4: statenum_t = 460;
pub const S_TROO_DIE3: statenum_t = 459;
pub const S_TROO_DIE2: statenum_t = 458;
pub const S_TROO_DIE1: statenum_t = 457;
pub const S_TROO_PAIN2: statenum_t = 456;
pub const S_TROO_PAIN: statenum_t = 455;
pub const S_TROO_ATK3: statenum_t = 454;
pub const S_TROO_ATK2: statenum_t = 453;
pub const S_TROO_ATK1: statenum_t = 452;
pub const S_TROO_RUN8: statenum_t = 451;
pub const S_TROO_RUN7: statenum_t = 450;
pub const S_TROO_RUN6: statenum_t = 449;
pub const S_TROO_RUN5: statenum_t = 448;
pub const S_TROO_RUN4: statenum_t = 447;
pub const S_TROO_RUN3: statenum_t = 446;
pub const S_TROO_RUN2: statenum_t = 445;
pub const S_TROO_RUN1: statenum_t = 444;
pub const S_TROO_STND2: statenum_t = 443;
pub const S_TROO_STND: statenum_t = 442;
pub const S_CPOS_RAISE7: statenum_t = 441;
pub const S_CPOS_RAISE6: statenum_t = 440;
pub const S_CPOS_RAISE5: statenum_t = 439;
pub const S_CPOS_RAISE4: statenum_t = 438;
pub const S_CPOS_RAISE3: statenum_t = 437;
pub const S_CPOS_RAISE2: statenum_t = 436;
pub const S_CPOS_RAISE1: statenum_t = 435;
pub const S_CPOS_XDIE6: statenum_t = 434;
pub const S_CPOS_XDIE5: statenum_t = 433;
pub const S_CPOS_XDIE4: statenum_t = 432;
pub const S_CPOS_XDIE3: statenum_t = 431;
pub const S_CPOS_XDIE2: statenum_t = 430;
pub const S_CPOS_XDIE1: statenum_t = 429;
pub const S_CPOS_DIE7: statenum_t = 428;
pub const S_CPOS_DIE6: statenum_t = 427;
pub const S_CPOS_DIE5: statenum_t = 426;
pub const S_CPOS_DIE4: statenum_t = 425;
pub const S_CPOS_DIE3: statenum_t = 424;
pub const S_CPOS_DIE2: statenum_t = 423;
pub const S_CPOS_DIE1: statenum_t = 422;
pub const S_CPOS_PAIN2: statenum_t = 421;
pub const S_CPOS_PAIN: statenum_t = 420;
pub const S_CPOS_ATK4: statenum_t = 419;
pub const S_CPOS_ATK3: statenum_t = 418;
pub const S_CPOS_ATK2: statenum_t = 417;
pub const S_CPOS_ATK1: statenum_t = 416;
pub const S_CPOS_RUN8: statenum_t = 415;
pub const S_CPOS_RUN7: statenum_t = 414;
pub const S_CPOS_RUN6: statenum_t = 413;
pub const S_CPOS_RUN5: statenum_t = 412;
pub const S_CPOS_RUN4: statenum_t = 411;
pub const S_CPOS_RUN3: statenum_t = 410;
pub const S_CPOS_RUN2: statenum_t = 409;
pub const S_CPOS_RUN1: statenum_t = 408;
pub const S_CPOS_STND2: statenum_t = 407;
pub const S_CPOS_STND: statenum_t = 406;
pub const S_FATT_RAISE8: statenum_t = 405;
pub const S_FATT_RAISE7: statenum_t = 404;
pub const S_FATT_RAISE6: statenum_t = 403;
pub const S_FATT_RAISE5: statenum_t = 402;
pub const S_FATT_RAISE4: statenum_t = 401;
pub const S_FATT_RAISE3: statenum_t = 400;
pub const S_FATT_RAISE2: statenum_t = 399;
pub const S_FATT_RAISE1: statenum_t = 398;
pub const S_FATT_DIE10: statenum_t = 397;
pub const S_FATT_DIE9: statenum_t = 396;
pub const S_FATT_DIE8: statenum_t = 395;
pub const S_FATT_DIE7: statenum_t = 394;
pub const S_FATT_DIE6: statenum_t = 393;
pub const S_FATT_DIE5: statenum_t = 392;
pub const S_FATT_DIE4: statenum_t = 391;
pub const S_FATT_DIE3: statenum_t = 390;
pub const S_FATT_DIE2: statenum_t = 389;
pub const S_FATT_DIE1: statenum_t = 388;
pub const S_FATT_PAIN2: statenum_t = 387;
pub const S_FATT_PAIN: statenum_t = 386;
pub const S_FATT_ATK10: statenum_t = 385;
pub const S_FATT_ATK9: statenum_t = 384;
pub const S_FATT_ATK8: statenum_t = 383;
pub const S_FATT_ATK7: statenum_t = 382;
pub const S_FATT_ATK6: statenum_t = 381;
pub const S_FATT_ATK5: statenum_t = 380;
pub const S_FATT_ATK4: statenum_t = 379;
pub const S_FATT_ATK3: statenum_t = 378;
pub const S_FATT_ATK2: statenum_t = 377;
pub const S_FATT_ATK1: statenum_t = 376;
pub const S_FATT_RUN12: statenum_t = 375;
pub const S_FATT_RUN11: statenum_t = 374;
pub const S_FATT_RUN10: statenum_t = 373;
pub const S_FATT_RUN9: statenum_t = 372;
pub const S_FATT_RUN8: statenum_t = 371;
pub const S_FATT_RUN7: statenum_t = 370;
pub const S_FATT_RUN6: statenum_t = 369;
pub const S_FATT_RUN5: statenum_t = 368;
pub const S_FATT_RUN4: statenum_t = 367;
pub const S_FATT_RUN3: statenum_t = 366;
pub const S_FATT_RUN2: statenum_t = 365;
pub const S_FATT_RUN1: statenum_t = 364;
pub const S_FATT_STND2: statenum_t = 363;
pub const S_FATT_STND: statenum_t = 362;
pub const S_FATSHOTX3: statenum_t = 361;
pub const S_FATSHOTX2: statenum_t = 360;
pub const S_FATSHOTX1: statenum_t = 359;
pub const S_FATSHOT2: statenum_t = 358;
pub const S_FATSHOT1: statenum_t = 357;
pub const S_SKEL_RAISE6: statenum_t = 356;
pub const S_SKEL_RAISE5: statenum_t = 355;
pub const S_SKEL_RAISE4: statenum_t = 354;
pub const S_SKEL_RAISE3: statenum_t = 353;
pub const S_SKEL_RAISE2: statenum_t = 352;
pub const S_SKEL_RAISE1: statenum_t = 351;
pub const S_SKEL_DIE6: statenum_t = 350;
pub const S_SKEL_DIE5: statenum_t = 349;
pub const S_SKEL_DIE4: statenum_t = 348;
pub const S_SKEL_DIE3: statenum_t = 347;
pub const S_SKEL_DIE2: statenum_t = 346;
pub const S_SKEL_DIE1: statenum_t = 345;
pub const S_SKEL_PAIN2: statenum_t = 344;
pub const S_SKEL_PAIN: statenum_t = 343;
pub const S_SKEL_MISS4: statenum_t = 342;
pub const S_SKEL_MISS3: statenum_t = 341;
pub const S_SKEL_MISS2: statenum_t = 340;
pub const S_SKEL_MISS1: statenum_t = 339;
pub const S_SKEL_FIST4: statenum_t = 338;
pub const S_SKEL_FIST3: statenum_t = 337;
pub const S_SKEL_FIST2: statenum_t = 336;
pub const S_SKEL_FIST1: statenum_t = 335;
pub const S_SKEL_RUN12: statenum_t = 334;
pub const S_SKEL_RUN11: statenum_t = 333;
pub const S_SKEL_RUN10: statenum_t = 332;
pub const S_SKEL_RUN9: statenum_t = 331;
pub const S_SKEL_RUN8: statenum_t = 330;
pub const S_SKEL_RUN7: statenum_t = 329;
pub const S_SKEL_RUN6: statenum_t = 328;
pub const S_SKEL_RUN5: statenum_t = 327;
pub const S_SKEL_RUN4: statenum_t = 326;
pub const S_SKEL_RUN3: statenum_t = 325;
pub const S_SKEL_RUN2: statenum_t = 324;
pub const S_SKEL_RUN1: statenum_t = 323;
pub const S_SKEL_STND2: statenum_t = 322;
pub const S_SKEL_STND: statenum_t = 321;
pub const S_TRACEEXP3: statenum_t = 320;
pub const S_TRACEEXP2: statenum_t = 319;
pub const S_TRACEEXP1: statenum_t = 318;
pub const S_TRACER2: statenum_t = 317;
pub const S_TRACER: statenum_t = 316;
pub const S_SMOKE5: statenum_t = 315;
pub const S_SMOKE4: statenum_t = 314;
pub const S_SMOKE3: statenum_t = 313;
pub const S_SMOKE2: statenum_t = 312;
pub const S_SMOKE1: statenum_t = 311;
pub const S_FIRE30: statenum_t = 310;
pub const S_FIRE29: statenum_t = 309;
pub const S_FIRE28: statenum_t = 308;
pub const S_FIRE27: statenum_t = 307;
pub const S_FIRE26: statenum_t = 306;
pub const S_FIRE25: statenum_t = 305;
pub const S_FIRE24: statenum_t = 304;
pub const S_FIRE23: statenum_t = 303;
pub const S_FIRE22: statenum_t = 302;
pub const S_FIRE21: statenum_t = 301;
pub const S_FIRE20: statenum_t = 300;
pub const S_FIRE19: statenum_t = 299;
pub const S_FIRE18: statenum_t = 298;
pub const S_FIRE17: statenum_t = 297;
pub const S_FIRE16: statenum_t = 296;
pub const S_FIRE15: statenum_t = 295;
pub const S_FIRE14: statenum_t = 294;
pub const S_FIRE13: statenum_t = 293;
pub const S_FIRE12: statenum_t = 292;
pub const S_FIRE11: statenum_t = 291;
pub const S_FIRE10: statenum_t = 290;
pub const S_FIRE9: statenum_t = 289;
pub const S_FIRE8: statenum_t = 288;
pub const S_FIRE7: statenum_t = 287;
pub const S_FIRE6: statenum_t = 286;
pub const S_FIRE5: statenum_t = 285;
pub const S_FIRE4: statenum_t = 284;
pub const S_FIRE3: statenum_t = 283;
pub const S_FIRE2: statenum_t = 282;
pub const S_FIRE1: statenum_t = 281;
pub const S_VILE_DIE10: statenum_t = 280;
pub const S_VILE_DIE9: statenum_t = 279;
pub const S_VILE_DIE8: statenum_t = 278;
pub const S_VILE_DIE7: statenum_t = 277;
pub const S_VILE_DIE6: statenum_t = 276;
pub const S_VILE_DIE5: statenum_t = 275;
pub const S_VILE_DIE4: statenum_t = 274;
pub const S_VILE_DIE3: statenum_t = 273;
pub const S_VILE_DIE2: statenum_t = 272;
pub const S_VILE_DIE1: statenum_t = 271;
pub const S_VILE_PAIN2: statenum_t = 270;
pub const S_VILE_PAIN: statenum_t = 269;
pub const S_VILE_HEAL3: statenum_t = 268;
pub const S_VILE_HEAL2: statenum_t = 267;
pub const S_VILE_HEAL1: statenum_t = 266;
pub const S_VILE_ATK11: statenum_t = 265;
pub const S_VILE_ATK10: statenum_t = 264;
pub const S_VILE_ATK9: statenum_t = 263;
pub const S_VILE_ATK8: statenum_t = 262;
pub const S_VILE_ATK7: statenum_t = 261;
pub const S_VILE_ATK6: statenum_t = 260;
pub const S_VILE_ATK5: statenum_t = 259;
pub const S_VILE_ATK4: statenum_t = 258;
pub const S_VILE_ATK3: statenum_t = 257;
pub const S_VILE_ATK2: statenum_t = 256;
pub const S_VILE_ATK1: statenum_t = 255;
pub const S_VILE_RUN12: statenum_t = 254;
pub const S_VILE_RUN11: statenum_t = 253;
pub const S_VILE_RUN10: statenum_t = 252;
pub const S_VILE_RUN9: statenum_t = 251;
pub const S_VILE_RUN8: statenum_t = 250;
pub const S_VILE_RUN7: statenum_t = 249;
pub const S_VILE_RUN6: statenum_t = 248;
pub const S_VILE_RUN5: statenum_t = 247;
pub const S_VILE_RUN4: statenum_t = 246;
pub const S_VILE_RUN3: statenum_t = 245;
pub const S_VILE_RUN2: statenum_t = 244;
pub const S_VILE_RUN1: statenum_t = 243;
pub const S_VILE_STND2: statenum_t = 242;
pub const S_VILE_STND: statenum_t = 241;
pub const S_SPOS_RAISE5: statenum_t = 240;
pub const S_SPOS_RAISE4: statenum_t = 239;
pub const S_SPOS_RAISE3: statenum_t = 238;
pub const S_SPOS_RAISE2: statenum_t = 237;
pub const S_SPOS_RAISE1: statenum_t = 236;
pub const S_SPOS_XDIE9: statenum_t = 235;
pub const S_SPOS_XDIE8: statenum_t = 234;
pub const S_SPOS_XDIE7: statenum_t = 233;
pub const S_SPOS_XDIE6: statenum_t = 232;
pub const S_SPOS_XDIE5: statenum_t = 231;
pub const S_SPOS_XDIE4: statenum_t = 230;
pub const S_SPOS_XDIE3: statenum_t = 229;
pub const S_SPOS_XDIE2: statenum_t = 228;
pub const S_SPOS_XDIE1: statenum_t = 227;
pub const S_SPOS_DIE5: statenum_t = 226;
pub const S_SPOS_DIE4: statenum_t = 225;
pub const S_SPOS_DIE3: statenum_t = 224;
pub const S_SPOS_DIE2: statenum_t = 223;
pub const S_SPOS_DIE1: statenum_t = 222;
pub const S_SPOS_PAIN2: statenum_t = 221;
pub const S_SPOS_PAIN: statenum_t = 220;
pub const S_SPOS_ATK3: statenum_t = 219;
pub const S_SPOS_ATK2: statenum_t = 218;
pub const S_SPOS_ATK1: statenum_t = 217;
pub const S_SPOS_RUN8: statenum_t = 216;
pub const S_SPOS_RUN7: statenum_t = 215;
pub const S_SPOS_RUN6: statenum_t = 214;
pub const S_SPOS_RUN5: statenum_t = 213;
pub const S_SPOS_RUN4: statenum_t = 212;
pub const S_SPOS_RUN3: statenum_t = 211;
pub const S_SPOS_RUN2: statenum_t = 210;
pub const S_SPOS_RUN1: statenum_t = 209;
pub const S_SPOS_STND2: statenum_t = 208;
pub const S_SPOS_STND: statenum_t = 207;
pub const S_POSS_RAISE4: statenum_t = 206;
pub const S_POSS_RAISE3: statenum_t = 205;
pub const S_POSS_RAISE2: statenum_t = 204;
pub const S_POSS_RAISE1: statenum_t = 203;
pub const S_POSS_XDIE9: statenum_t = 202;
pub const S_POSS_XDIE8: statenum_t = 201;
pub const S_POSS_XDIE7: statenum_t = 200;
pub const S_POSS_XDIE6: statenum_t = 199;
pub const S_POSS_XDIE5: statenum_t = 198;
pub const S_POSS_XDIE4: statenum_t = 197;
pub const S_POSS_XDIE3: statenum_t = 196;
pub const S_POSS_XDIE2: statenum_t = 195;
pub const S_POSS_XDIE1: statenum_t = 194;
pub const S_POSS_DIE5: statenum_t = 193;
pub const S_POSS_DIE4: statenum_t = 192;
pub const S_POSS_DIE3: statenum_t = 191;
pub const S_POSS_DIE2: statenum_t = 190;
pub const S_POSS_DIE1: statenum_t = 189;
pub const S_POSS_PAIN2: statenum_t = 188;
pub const S_POSS_PAIN: statenum_t = 187;
pub const S_POSS_ATK3: statenum_t = 186;
pub const S_POSS_ATK2: statenum_t = 185;
pub const S_POSS_ATK1: statenum_t = 184;
pub const S_POSS_RUN8: statenum_t = 183;
pub const S_POSS_RUN7: statenum_t = 182;
pub const S_POSS_RUN6: statenum_t = 181;
pub const S_POSS_RUN5: statenum_t = 180;
pub const S_POSS_RUN4: statenum_t = 179;
pub const S_POSS_RUN3: statenum_t = 178;
pub const S_POSS_RUN2: statenum_t = 177;
pub const S_POSS_RUN1: statenum_t = 176;
pub const S_POSS_STND2: statenum_t = 175;
pub const S_POSS_STND: statenum_t = 174;
pub const S_PLAY_XDIE9: statenum_t = 173;
pub const S_PLAY_XDIE8: statenum_t = 172;
pub const S_PLAY_XDIE7: statenum_t = 171;
pub const S_PLAY_XDIE6: statenum_t = 170;
pub const S_PLAY_XDIE5: statenum_t = 169;
pub const S_PLAY_XDIE4: statenum_t = 168;
pub const S_PLAY_XDIE3: statenum_t = 167;
pub const S_PLAY_XDIE2: statenum_t = 166;
pub const S_PLAY_XDIE1: statenum_t = 165;
pub const S_PLAY_DIE7: statenum_t = 164;
pub const S_PLAY_DIE6: statenum_t = 163;
pub const S_PLAY_DIE5: statenum_t = 162;
pub const S_PLAY_DIE4: statenum_t = 161;
pub const S_PLAY_DIE3: statenum_t = 160;
pub const S_PLAY_DIE2: statenum_t = 159;
pub const S_PLAY_DIE1: statenum_t = 158;
pub const S_PLAY_PAIN2: statenum_t = 157;
pub const S_PLAY_PAIN: statenum_t = 156;
pub const S_PLAY_ATK2: statenum_t = 155;
pub const S_PLAY_ATK1: statenum_t = 154;
pub const S_PLAY_RUN4: statenum_t = 153;
pub const S_PLAY_RUN3: statenum_t = 152;
pub const S_PLAY_RUN2: statenum_t = 151;
pub const S_PLAY_RUN1: statenum_t = 150;
pub const S_PLAY: statenum_t = 149;
pub const S_IFOG5: statenum_t = 148;
pub const S_IFOG4: statenum_t = 147;
pub const S_IFOG3: statenum_t = 146;
pub const S_IFOG2: statenum_t = 145;
pub const S_IFOG02: statenum_t = 144;
pub const S_IFOG01: statenum_t = 143;
pub const S_IFOG: statenum_t = 142;
pub const S_TFOG10: statenum_t = 141;
pub const S_TFOG9: statenum_t = 140;
pub const S_TFOG8: statenum_t = 139;
pub const S_TFOG7: statenum_t = 138;
pub const S_TFOG6: statenum_t = 137;
pub const S_TFOG5: statenum_t = 136;
pub const S_TFOG4: statenum_t = 135;
pub const S_TFOG3: statenum_t = 134;
pub const S_TFOG2: statenum_t = 133;
pub const S_TFOG02: statenum_t = 132;
pub const S_TFOG01: statenum_t = 131;
pub const S_TFOG: statenum_t = 130;
pub const S_EXPLODE3: statenum_t = 129;
pub const S_EXPLODE2: statenum_t = 128;
pub const S_EXPLODE1: statenum_t = 127;
pub const S_BFGEXP4: statenum_t = 126;
pub const S_BFGEXP3: statenum_t = 125;
pub const S_BFGEXP2: statenum_t = 124;
pub const S_BFGEXP: statenum_t = 123;
pub const S_BFGLAND6: statenum_t = 122;
pub const S_BFGLAND5: statenum_t = 121;
pub const S_BFGLAND4: statenum_t = 120;
pub const S_BFGLAND3: statenum_t = 119;
pub const S_BFGLAND2: statenum_t = 118;
pub const S_BFGLAND: statenum_t = 117;
pub const S_BFGSHOT2: statenum_t = 116;
pub const S_BFGSHOT: statenum_t = 115;
pub const S_ROCKET: statenum_t = 114;
pub const S_PLASEXP5: statenum_t = 113;
pub const S_PLASEXP4: statenum_t = 112;
pub const S_PLASEXP3: statenum_t = 111;
pub const S_PLASEXP2: statenum_t = 110;
pub const S_PLASEXP: statenum_t = 109;
pub const S_PLASBALL2: statenum_t = 108;
pub const S_PLASBALL: statenum_t = 107;
pub const S_RBALLX3: statenum_t = 106;
pub const S_RBALLX2: statenum_t = 105;
pub const S_RBALLX1: statenum_t = 104;
pub const S_RBALL2: statenum_t = 103;
pub const S_RBALL1: statenum_t = 102;
pub const S_TBALLX3: statenum_t = 101;
pub const S_TBALLX2: statenum_t = 100;
pub const S_TBALLX1: statenum_t = 99;
pub const S_TBALL2: statenum_t = 98;
pub const S_TBALL1: statenum_t = 97;
pub const S_PUFF4: statenum_t = 96;
pub const S_PUFF3: statenum_t = 95;
pub const S_PUFF2: statenum_t = 94;
pub const S_PUFF1: statenum_t = 93;
pub const S_BLOOD3: statenum_t = 92;
pub const S_BLOOD2: statenum_t = 91;
pub const S_BLOOD1: statenum_t = 90;
pub const S_BFGFLASH2: statenum_t = 89;
pub const S_BFGFLASH1: statenum_t = 88;
pub const S_BFG4: statenum_t = 87;
pub const S_BFG3: statenum_t = 86;
pub const S_BFG2: statenum_t = 85;
pub const S_BFG1: statenum_t = 84;
pub const S_BFGUP: statenum_t = 83;
pub const S_BFGDOWN: statenum_t = 82;
pub const S_BFG: statenum_t = 81;
pub const S_PLASMAFLASH1: statenum_t = 79;
pub const S_PLASMA2: statenum_t = 78;
pub const S_PLASMA1: statenum_t = 77;
pub const S_PLASMAUP: statenum_t = 76;
pub const S_PLASMADOWN: statenum_t = 75;
pub const S_PLASMA: statenum_t = 74;
pub const S_SAW3: statenum_t = 73;
pub const S_SAW2: statenum_t = 72;
pub const S_SAW1: statenum_t = 71;
pub const S_SAWUP: statenum_t = 70;
pub const S_SAWDOWN: statenum_t = 69;
pub const S_SAWB: statenum_t = 68;
pub const S_SAW: statenum_t = 67;
pub const S_MISSILEFLASH4: statenum_t = 66;
pub const S_MISSILEFLASH3: statenum_t = 65;
pub const S_MISSILEFLASH2: statenum_t = 64;
pub const S_MISSILEFLASH1: statenum_t = 63;
pub const S_MISSILE3: statenum_t = 62;
pub const S_MISSILE2: statenum_t = 61;
pub const S_MISSILE1: statenum_t = 60;
pub const S_MISSILEUP: statenum_t = 59;
pub const S_MISSILEDOWN: statenum_t = 58;
pub const S_MISSILE: statenum_t = 57;
pub const S_CHAINFLASH1: statenum_t = 55;
pub const S_CHAIN3: statenum_t = 54;
pub const S_CHAIN2: statenum_t = 53;
pub const S_CHAIN1: statenum_t = 52;
pub const S_CHAINUP: statenum_t = 51;
pub const S_CHAINDOWN: statenum_t = 50;
pub const S_CHAIN: statenum_t = 49;
pub const S_DSGUNFLASH2: statenum_t = 48;
pub const S_DSGUNFLASH1: statenum_t = 47;
pub const S_DSNR2: statenum_t = 46;
pub const S_DSGUN10: statenum_t = 44;
pub const S_DSGUN9: statenum_t = 43;
pub const S_DSGUN8: statenum_t = 42;
pub const S_DSGUN7: statenum_t = 41;
pub const S_DSGUN6: statenum_t = 40;
pub const S_DSGUN5: statenum_t = 39;
pub const S_DSGUN4: statenum_t = 38;
pub const S_DSGUN3: statenum_t = 37;
pub const S_DSGUN2: statenum_t = 36;
pub const S_DSGUN1: statenum_t = 35;
pub const S_DSGUNUP: statenum_t = 34;
pub const S_DSGUNDOWN: statenum_t = 33;
pub const S_DSGUN: statenum_t = 32;
pub const S_SGUNFLASH2: statenum_t = 31;
pub const S_SGUNFLASH1: statenum_t = 30;
pub const S_SGUN9: statenum_t = 29;
pub const S_SGUN8: statenum_t = 28;
pub const S_SGUN7: statenum_t = 27;
pub const S_SGUN6: statenum_t = 26;
pub const S_SGUN5: statenum_t = 25;
pub const S_SGUN4: statenum_t = 24;
pub const S_SGUN3: statenum_t = 23;
pub const S_SGUN2: statenum_t = 22;
pub const S_SGUN1: statenum_t = 21;
pub const S_SGUNUP: statenum_t = 20;
pub const S_SGUNDOWN: statenum_t = 19;
pub const S_SGUN: statenum_t = 18;
pub const S_PISTOLFLASH: statenum_t = 17;
pub const S_PISTOL4: statenum_t = 16;
pub const S_PISTOL3: statenum_t = 15;
pub const S_PISTOL2: statenum_t = 14;
pub const S_PISTOL1: statenum_t = 13;
pub const S_PISTOLUP: statenum_t = 12;
pub const S_PISTOLDOWN: statenum_t = 11;
pub const S_PISTOL: statenum_t = 10;
pub const S_PUNCH5: statenum_t = 9;
pub const S_PUNCH4: statenum_t = 8;
pub const S_PUNCH3: statenum_t = 7;
pub const S_PUNCH2: statenum_t = 6;
pub const S_PUNCH1: statenum_t = 5;
pub const S_PUNCHUP: statenum_t = 4;
pub const S_PUNCHDOWN: statenum_t = 3;
pub const S_PUNCH: statenum_t = 2;
pub const S_LIGHTDONE: statenum_t = 1;
pub const S_NULL: statenum_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct state_t {
    pub sprite: spritenum_t,
    pub frame: i32,
    pub tics: i32,
    pub action: crate::action::Action,
    pub nextstate: statenum_t,
    pub misc1: i32,
    pub misc2: i32,
}
pub type mobjtype_t = u32;
pub const NUMMOBJTYPES: mobjtype_t = 137;
pub const MT_SHOTGUN: mobjtype_t = 77;
pub const MT_CHAINGUN: mobjtype_t = 73;
pub const MT_CLIP: mobjtype_t = 63;
pub const MT_INS: mobjtype_t = 58;
pub const MT_INV: mobjtype_t = 56;
pub const MT_EXTRABFG: mobjtype_t = 42;
pub const MT_TELEPORTMAN: mobjtype_t = 41;
pub const MT_IFOG: mobjtype_t = 40;
pub const MT_TFOG: mobjtype_t = 39;
pub const MT_BLOOD: mobjtype_t = 38;
pub const MT_PUFF: mobjtype_t = 37;
pub const MT_ARACHPLAZ: mobjtype_t = 36;
pub const MT_BFG: mobjtype_t = 35;
pub const MT_PLASMA: mobjtype_t = 34;
pub const MT_ROCKET: mobjtype_t = 33;
pub const MT_HEADSHOT: mobjtype_t = 32;
pub const MT_TROOPSHOT: mobjtype_t = 31;
pub const MT_SPAWNFIRE: mobjtype_t = 29;
pub const MT_SPAWNSHOT: mobjtype_t = 28;
pub const MT_BOSSTARGET: mobjtype_t = 27;
pub const MT_PAIN: mobjtype_t = 22;
pub const MT_CYBORG: mobjtype_t = 21;
pub const MT_BABY: mobjtype_t = 20;
pub const MT_SPIDER: mobjtype_t = 19;
pub const MT_SKULL: mobjtype_t = 18;
pub const MT_KNIGHT: mobjtype_t = 17;
pub const MT_BRUISERSHOT: mobjtype_t = 16;
pub const MT_BRUISER: mobjtype_t = 15;
pub const MT_HEAD: mobjtype_t = 14;
pub const MT_SHADOWS: mobjtype_t = 13;
pub const MT_SERGEANT: mobjtype_t = 12;
pub const MT_TROOP: mobjtype_t = 11;
pub const MT_CHAINGUY: mobjtype_t = 10;
pub const MT_FATSHOT: mobjtype_t = 9;
pub const MT_FATSO: mobjtype_t = 8;
pub const MT_SMOKE: mobjtype_t = 7;
pub const MT_TRACER: mobjtype_t = 6;
pub const MT_UNDEAD: mobjtype_t = 5;
pub const MT_FIRE: mobjtype_t = 4;
pub const MT_VILE: mobjtype_t = 3;
pub const MT_SHOTGUY: mobjtype_t = 2;
pub const MT_POSSESSED: mobjtype_t = 1;
pub const MT_PLAYER: mobjtype_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mobjinfo_t {
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct mobj_s {
    pub thinker: thinker_t,
    pub x: fixed_t,
    pub y: fixed_t,
    pub z: fixed_t,
    pub snext: MobjRef,
    pub sprev: MobjRef,
    pub angle: angle_t,
    pub sprite: spritenum_t,
    pub frame: i32,
    pub bnext: MobjRef,
    pub bprev: MobjRef,
    pub subsector: SubsectorRef,
    pub floorz: fixed_t,
    pub ceilingz: fixed_t,
    pub radius: fixed_t,
    pub height: fixed_t,
    pub momx: fixed_t,
    pub momy: fixed_t,
    pub momz: fixed_t,
    pub validcount: i32,
    pub type_0: mobjtype_t,
    pub info: InfoRef,
    pub tics: i32,
    pub state: StateRef,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: MobjRef,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: PlayerRef,
    pub lastlook: i32,
    pub spawnpoint: mapthing_t,
    pub tracer: MobjRef,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct player_s {
    pub mo: MobjRef,
    pub playerstate: playerstate_t,
    pub cmd: ticcmd_t,
    pub viewz: fixed_t,
    pub viewheight: fixed_t,
    pub deltaviewheight: fixed_t,
    pub bob: fixed_t,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub readyweapon: weapontype_t,
    pub pendingweapon: weapontype_t,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: i32,
    pub usedown: i32,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: Option<&'static str>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: MobjRef,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [pspdef_t; 2],
    pub didsecret: bool,
}
impl player_s {
    pub const fn zeroed() -> Self {
        player_s {
            mo: MobjRef::NONE,
            playerstate: PST_LIVE,
            cmd: ticcmd_t {
                forwardmove: 0,
                sidemove: 0,
                angleturn: 0,
                chatchar: 0,
                buttons: 0,
                consistancy: 0,
                buttons2: 0,
                inventory: 0,
                lookfly: 0,
                arti: 0,
            },
            viewz: 0,
            viewheight: 0,
            deltaviewheight: 0,
            bob: 0,
            health: 0,
            armorpoints: 0,
            armortype: 0,
            powers: [0; 6],
            cards: [false; 6],
            backpack: false,
            frags: [0; 4],
            readyweapon: wp_fist,
            pendingweapon: wp_fist,
            weaponowned: [false; 9],
            ammo: [0; 4],
            maxammo: [0; 4],
            attackdown: 0,
            usedown: 0,
            cheats: 0,
            refire: 0,
            killcount: 0,
            itemcount: 0,
            secretcount: 0,
            message: None,
            damagecount: 0,
            bonuscount: 0,
            attacker: MobjRef::NONE,
            extralight: 0,
            fixedcolormap: 0,
            colormap: 0,
            psprites: [pspdef_t {
                state: StateRef::NONE,
                tics: 0,
                sx: 0,
                sy: 0,
            }; 2],
            didsecret: false,
        }
    }
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pspdef_t {
    pub state: StateRef,
    pub tics: i32,
    pub sx: fixed_t,
    pub sy: fixed_t,
}
pub type mobj_t = mobj_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ticcmd_t {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub chatchar: byte,
    pub buttons: byte,
    pub consistancy: byte,
    pub buttons2: byte,
    pub inventory: i32,
    pub lookfly: byte,
    pub arti: byte,
}
impl ticcmd_t {
    pub const fn zeroed() -> Self {
        Self {
            forwardmove: 0,
            sidemove: 0,
            angleturn: 0,
            chatchar: 0,
            buttons: 0,
            consistancy: 0,
            buttons2: 0,
            inventory: 0,
            lookfly: 0,
            arti: 0,
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum playerstate_t {
    PST_LIVE = 0,
    PST_DEAD = 1,
    PST_REBORN = 2,
}
impl playerstate_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => PST_LIVE,
            1 => PST_DEAD,
            2 => PST_REBORN,
            _ => panic!("invalid playerstate_t: {}", v),
        }
    }
}
pub use playerstate_t::*;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct subsector_s {
    pub sector: SectorRef,
    pub numlines: i16,
    pub firstline: i16,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct sector_t {
    pub floorheight: fixed_t,
    pub ceilingheight: fixed_t,
    pub floorpic: i16,
    pub ceilingpic: i16,
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
    pub soundtraversed: i32,
    pub soundtarget: MobjRef,
    pub blockbox: [i32; 4],
    pub soundorg: degenmobj_t,
    pub validcount: i32,
    pub thinglist: MobjRef,
    pub specialdata: SpecialRef,
    pub linecount: i32,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct line_s {
    pub v1: VertexRef,
    pub v2: VertexRef,
    pub dx: fixed_t,
    pub dy: fixed_t,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    pub sidenum: [i16; 2],
    pub bbox: [fixed_t; 4],
    pub slopetype: slopetype_t,
    pub frontsector: crate::p_setup::SectorRef,
    pub backsector: crate::p_setup::SectorRef,
    pub validcount: i32,
    pub specialdata: SpecialRef,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum slopetype_t {
    #[default]
    ST_HORIZONTAL = 0,
    ST_VERTICAL = 1,
    ST_POSITIVE = 2,
    ST_NEGATIVE = 3,
}
impl slopetype_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ST_HORIZONTAL,
            1 => ST_VERTICAL,
            2 => ST_POSITIVE,
            3 => ST_NEGATIVE,
            _ => panic!("invalid slopetype_t: {}", v),
        }
    }
}
pub use slopetype_t::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vertex_t {
    pub x: fixed_t,
    pub y: fixed_t,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct degenmobj_t {
    pub thinker: thinker_t,
    pub x: fixed_t,
    pub y: fixed_t,
    pub z: fixed_t,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct patch_t {
    pub width: i16,
    pub height: i16,
    pub leftoffset: i16,
    pub topoffset: i16,
    pub columnofs: [i32; 8],
}
pub type line_t = line_s;
pub type player_t = player_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mpoint_t {
    pub x: fixed_t,
    pub y: fixed_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mline_t {
    pub a: mpoint_t,
    pub b: mpoint_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fline_t {
    pub a: fpoint_t,
    pub b: fpoint_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpoint_t {
    pub x: i32,
    pub y: i32,
}
pub const RIGHT: C2RustUnnamed_RIGHT = 2;
pub const LEFT: C2RustUnnamed_RIGHT = 1;
pub const BOTTOM: C2RustUnnamed_RIGHT = 4;
pub const TOP: C2RustUnnamed_RIGHT = 8;
pub type C2RustUnnamed_RIGHT = u32;
pub const true_0: i32 = 1;
pub const false_0: i32 = 0;
pub const INT_MAX: i32 = __INT_MAX__;
pub const MAXPLAYERS: i32 = 4;
pub const FRACBITS: i32 = 16;
pub const FRACUNIT: i32 = 1 << FRACBITS;
pub const ANGLETOFINESHIFT: i32 = 19;
pub const ML_SECRET: i32 = 32;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;
pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
pub const MAPBLOCKUNITS: i32 = 128;
pub const AM_MSGHEADER: i32 = (('a' as i32) << 24) + (('m' as i32) << 16);
pub const REDS: i32 = 256 - 5 * 16;
pub const REDRANGE: i32 = 16;
pub const GREENS: i32 = 7 * 16;
pub const GREENRANGE: i32 = 16;
pub const GRAYS: i32 = 6 * 16;
pub const GRAYSRANGE: i32 = 16;
pub const BROWNS: i32 = 4 * 16;
pub const YELLOWS: i32 = 256 - 32 + 7;
pub const BLACK: i32 = 0;
pub const WHITE: i32 = 256 - 47;
pub const BACKGROUND: i32 = BLACK;
pub const WALLCOLORS: i32 = REDS;
pub const WALLRANGE: i32 = REDRANGE;
pub const TSWALLCOLORS: i32 = GRAYS;
pub const FDWALLCOLORS: i32 = BROWNS;
pub const CDWALLCOLORS: i32 = YELLOWS;
pub const THINGCOLORS: i32 = GREENS;
pub const THINGRANGE: i32 = GREENRANGE;
pub const SECRETWALLCOLORS: i32 = WALLCOLORS;
pub const GRIDCOLORS: i32 = GRAYS + GRAYSRANGE / 2;
pub const XHAIRCOLORS: i32 = GRAYS;
pub const AM_NUMMARKPOINTS: i32 = 10;
pub const INITSCALEMTOF: f64 = 0.2f64 * FRACUNIT as f64;
pub const M_ZOOMIN: i32 = (1.02f64 * FRACUNIT as f64) as i32;
pub const M_ZOOMOUT: i32 = (FRACUNIT as f64 / 1.02f64) as i32;
pub const LINE_NEVERSEE: i32 = ML_DONTDRAW;
pub const R_0: i32 = 8 * 16 * FRACUNIT / 7;
pub const R_1: i32 = 8 * 16 * FRACUNIT / 7;
pub const R_2: i32 = 1 << FRACBITS;
pub const R: i32 = 1 << FRACBITS;
pub const __INT_MAX__: i32 = 2147483647;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MAXEVENTS: i32 = 64;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum ammotype_t {
    am_clip = 0,
    am_shell = 1,
    am_cell = 2,
    am_misl = 3,
    NUMAMMO = 4,
    am_noammo = 5,
}
impl ammotype_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => am_clip,
            1 => am_shell,
            2 => am_cell,
            3 => am_misl,
            4 => NUMAMMO,
            5 => am_noammo,
            _ => panic!("invalid ammotype_t: {}", v),
        }
    }
}
pub use ammotype_t::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct weaponinfo_t {
    pub ammo: ammotype_t,
    pub upstate: i32,
    pub downstate: i32,
    pub readystate: i32,
    pub atkstate: i32,
    pub flashstate: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum GameMission_t {
    doom = 0,
    doom2 = 1,
    pack_tnt = 2,
    pack_plut = 3,
    pack_chex = 4,
    pack_hacx = 5,
    heretic = 6,
    hexen = 7,
    strife = 8,
    none = 9,
}
impl GameMission_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => doom,
            1 => doom2,
            2 => pack_tnt,
            3 => pack_plut,
            4 => pack_chex,
            5 => pack_hacx,
            6 => heretic,
            7 => hexen,
            8 => strife,
            9 => none,
            _ => panic!("invalid GameMission_t: {}", v),
        }
    }
}
pub use GameMission_t::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum GameMode_t {
    shareware = 0,
    registered = 1,
    commercial = 2,
    retail = 3,
    indetermined = 4,
}
impl GameMode_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => shareware,
            1 => registered,
            2 => commercial,
            3 => retail,
            4 => indetermined,
            _ => panic!("invalid GameMode_t: {}", v),
        }
    }
}
pub use GameMode_t::*;
pub type C2RustUnnamed_BTS_SAVESHIFT = u32;
pub const BTS_SAVESHIFT: C2RustUnnamed_BTS_SAVESHIFT = 2;
pub const BTS_SAVEMASK: C2RustUnnamed_BTS_SAVESHIFT = 28;
pub const BTS_SAVEGAME: C2RustUnnamed_BTS_SAVESHIFT = 2;
pub const BTS_PAUSE: C2RustUnnamed_BTS_SAVESHIFT = 1;
pub const BT_WEAPONSHIFT: C2RustUnnamed_BTS_SAVESHIFT = 3;
pub const BT_WEAPONMASK: C2RustUnnamed_BTS_SAVESHIFT = 56;
pub const BT_CHANGE: C2RustUnnamed_BTS_SAVESHIFT = 4;
pub const BT_SPECIALMASK: C2RustUnnamed_BTS_SAVESHIFT = 3;
pub const BT_SPECIAL: C2RustUnnamed_BTS_SAVESHIFT = 128;
pub const BT_USE: C2RustUnnamed_BTS_SAVESHIFT = 2;
pub const BT_ATTACK: C2RustUnnamed_BTS_SAVESHIFT = 1;
pub type sha1_digest_t = [byte; 20];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct net_connect_data_t {
    pub gamemode: i32,
    pub gamemission: i32,
    pub lowres_turn: i32,
    pub drone: i32,
    pub max_players: i32,
    pub is_freedoom: i32,
    pub wad_sha1sum: sha1_digest_t,
    pub deh_sha1sum: sha1_digest_t,
    pub player_class: i32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct net_gamesettings_t {
    pub ticdup: i32,
    pub extratics: i32,
    pub deathmatch: i32,
    pub episode: i32,
    pub nomonsters: i32,
    pub fast_monsters: i32,
    pub respawn_monsters: i32,
    pub map: i32,
    pub skill: i32,
    pub gameversion: i32,
    pub lowres_turn: i32,
    pub new_sync: i32,
    pub timelimit: i32,
    pub loadgame: i32,
    pub random: i32,
    pub num_players: i32,
    pub consoleplayer: i32,
    pub player_classes: [i32; 8],
}
pub type netgame_startup_callback_t = Option<fn(&mut GameState, i32, i32) -> bool>;
#[derive(Copy, Clone)]
pub struct loop_interface_t {
    pub ProcessEvents: fn(&mut GameState) -> (),
    pub BuildTiccmd: fn(&mut GameState, &mut ticcmd_t, i32) -> (),
    pub RunTic: fn(&mut GameState, &ticcmd_set_t) -> (),
    pub RunMenu: fn(&mut GameState) -> (),
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ticcmd_set_t {
    pub cmds: [ticcmd_t; 8],
    pub ingame: [bool; 8],
}
pub type atexit_func_t = fn(&mut GameState);
pub const NET_MAXPLAYERS: i32 = 8;
pub const BACKUPTICS: i32 = 128;
pub const TICRATE: i32 = 35;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum GameVersion_t {
    exe_doom_1_2 = 0,
    exe_doom_1_666 = 1,
    exe_doom_1_7 = 2,
    exe_doom_1_8 = 3,
    exe_doom_1_9 = 4,
    exe_hacx = 5,
    exe_ultimate = 6,
    exe_final = 7,
    exe_final2 = 8,
    exe_chex = 9,
    exe_heretic_1_3 = 10,
    exe_hexen_1_1 = 11,
    exe_strife_1_2 = 12,
    exe_strife_1_31 = 13,
}
impl GameVersion_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => exe_doom_1_2,
            1 => exe_doom_1_666,
            2 => exe_doom_1_7,
            3 => exe_doom_1_8,
            4 => exe_doom_1_9,
            5 => exe_hacx,
            6 => exe_ultimate,
            7 => exe_final,
            8 => exe_final2,
            9 => exe_chex,
            10 => exe_heretic_1_3,
            11 => exe_hexen_1_1,
            12 => exe_strife_1_2,
            13 => exe_strife_1_31,
            _ => panic!("invalid GameVersion_t: {}", v),
        }
    }
}
pub use GameVersion_t::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(i32)]
#[allow(non_camel_case_types)]
pub enum skill_t {
    sk_baby = 0,
    sk_easy = 1,
    sk_medium = 2,
    sk_nightmare = 4,
}
impl skill_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => sk_baby,
            1 => sk_easy,
            2 => sk_medium,
            4 => sk_nightmare,
            _ => panic!("invalid skill_t: {}", v),
        }
    }
}
pub use skill_t::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(i32)]
#[allow(non_camel_case_types)]
pub enum gamestate_t {
    GS_FORCE_WIPE = -1,
    GS_LEVEL = 0,
    GS_INTERMISSION = 1,
    GS_FINALE = 2,
    GS_DEMOSCREEN = 3,
}
impl gamestate_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            -1 => GS_FORCE_WIPE,
            0 => GS_LEVEL,
            1 => GS_INTERMISSION,
            2 => GS_FINALE,
            3 => GS_DEMOSCREEN,
            _ => panic!("invalid gamestate_t: {}", v),
        }
    }
}
pub use gamestate_t::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum gameaction_t {
    ga_nothing = 0,
    ga_loadlevel = 1,
    ga_newgame = 2,
    ga_loadgame = 3,
    ga_savegame = 4,
    ga_playdemo = 5,
    ga_completed = 6,
    ga_victory = 7,
    ga_worlddone = 8,
    ga_screenshot = 9,
}
impl gameaction_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ga_nothing,
            1 => ga_loadlevel,
            2 => ga_newgame,
            3 => ga_loadgame,
            4 => ga_savegame,
            5 => ga_playdemo,
            6 => ga_completed,
            7 => ga_victory,
            8 => ga_worlddone,
            9 => ga_screenshot,
            _ => panic!("invalid gameaction_t: {}", v),
        }
    }
}
pub use gameaction_t::*;
pub type C2RustUnnamed_NUMMUSIC = u32;
pub const NUMMUSIC: C2RustUnnamed_NUMMUSIC = 68;
pub const mus_dm2int: C2RustUnnamed_NUMMUSIC = 67;
pub const mus_dm2ttl: C2RustUnnamed_NUMMUSIC = 66;
pub const mus_read_m: C2RustUnnamed_NUMMUSIC = 65;
pub const mus_evil: C2RustUnnamed_NUMMUSIC = 63;
pub const mus_runnin: C2RustUnnamed_NUMMUSIC = 33;
pub const mus_introa: C2RustUnnamed_NUMMUSIC = 32;
pub const mus_victor: C2RustUnnamed_NUMMUSIC = 31;
pub const mus_bunny: C2RustUnnamed_NUMMUSIC = 30;
pub const mus_intro: C2RustUnnamed_NUMMUSIC = 29;
pub const mus_inter: C2RustUnnamed_NUMMUSIC = 28;
pub const mus_e3m4: C2RustUnnamed_NUMMUSIC = 22;
pub const mus_e3m3: C2RustUnnamed_NUMMUSIC = 21;
pub const mus_e3m2: C2RustUnnamed_NUMMUSIC = 20;
pub const mus_e2m7: C2RustUnnamed_NUMMUSIC = 16;
pub const mus_e2m6: C2RustUnnamed_NUMMUSIC = 15;
pub const mus_e2m5: C2RustUnnamed_NUMMUSIC = 14;
pub const mus_e2m4: C2RustUnnamed_NUMMUSIC = 13;
pub const mus_e1m9: C2RustUnnamed_NUMMUSIC = 9;
pub const mus_e1m5: C2RustUnnamed_NUMMUSIC = 5;
pub const mus_e1m1: C2RustUnnamed_NUMMUSIC = 1;
pub const mus_None: C2RustUnnamed_NUMMUSIC = 0;
pub type C2RustUnnamed_wipe_NUMWIPES = u32;
pub const wipe_Melt: C2RustUnnamed_wipe_NUMWIPES = 1;
pub type grabmouse_callback_t = Option<fn(&mut GameState) -> bool>;
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const PACKAGE_STRING: &str = "Doom Generic 0.1";
pub const D_DEVSTR: &str = "Development mode ON.\n";
pub const HUSTR_KEYGREEN: i32 = 'g' as i32;
pub const HUSTR_KEYINDIGO: i32 = 'i' as i32;
pub const HUSTR_KEYBROWN: i32 = 'b' as i32;
pub const HUSTR_KEYRED: i32 = 'r' as i32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_37c25b23 {
    pub mission: GameMission_t,
    pub mode: GameMode_t,
    pub episode: i32,
    pub map: i32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_e0fa9b9a {
    pub mission: GameMission_t,
    pub version: GameVersion_t,
}
pub const ANG90: i32 = 0x40000000_i32;
pub const ANG270: u32 = 0xc0000000_u32;
pub type pixel_t = u32;
pub const DOOMGENERIC_RESX: i32 = 640;
pub const DOOMGENERIC_RESY: i32 = 400;
pub const EOF: i32 = -1;
pub const KEY_RIGHTARROW: i32 = 0xae_i32;
pub const KEY_LEFTARROW: i32 = 0xac_i32;
pub const KEY_UPARROW: i32 = 0xad_i32;
pub const KEY_DOWNARROW: i32 = 0xaf_i32;
pub const KEY_STRAFE_L: i32 = 0xa0_i32;
pub const KEY_STRAFE_R: i32 = 0xa1_i32;
pub const KEY_USE: i32 = 0xa2_i32;
pub const KEY_FIRE: i32 = 0xa3_i32;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_TAB: i32 = 9;
pub const KEY_F1: i32 = 0x80_i32 + 0x3b_i32;
pub const KEY_F2: i32 = 0x80_i32 + 0x3c_i32;
pub const KEY_F3: i32 = 0x80_i32 + 0x3d_i32;
pub const KEY_F4: i32 = 0x80_i32 + 0x3e_i32;
pub const KEY_F5: i32 = 0x80_i32 + 0x3f_i32;
pub const KEY_F6: i32 = 0x80_i32 + 0x40_i32;
pub const KEY_F7: i32 = 0x80_i32 + 0x41_i32;
pub const KEY_F8: i32 = 0x80_i32 + 0x42_i32;
pub const KEY_F9: i32 = 0x80_i32 + 0x43_i32;
pub const KEY_F10: i32 = 0x80_i32 + 0x44_i32;
pub const KEY_F11: i32 = 0x80_i32 + 0x57_i32;
pub const KEY_F12: i32 = 0x80_i32 + 0x58_i32;
pub const KEY_RSHIFT: i32 = 0x80_i32 + 0x36_i32;
pub const KEY_RCTRL: i32 = 0x80_i32 + 0x1d_i32;
pub const KEY_RALT: i32 = 0x80_i32 + 0x38_i32;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct post_t {
    pub topdelta: byte,
    pub length: byte,
}
pub type column_t = post_t;
pub type C2RustUnnamed_NUMSFX = u32;
pub const NUMSFX: C2RustUnnamed_NUMSFX = 109;
pub const sfx_radio: C2RustUnnamed_NUMSFX = 108;
pub const sfx_skeatk: C2RustUnnamed_NUMSFX = 107;
pub const sfx_skesit: C2RustUnnamed_NUMSFX = 106;
pub const sfx_skeact: C2RustUnnamed_NUMSFX = 105;
pub const sfx_keendt: C2RustUnnamed_NUMSFX = 104;
pub const sfx_keenpn: C2RustUnnamed_NUMSFX = 103;
pub const sfx_ssdth: C2RustUnnamed_NUMSFX = 102;
pub const sfx_sssit: C2RustUnnamed_NUMSFX = 101;
pub const sfx_mandth: C2RustUnnamed_NUMSFX = 100;
pub const sfx_manatk: C2RustUnnamed_NUMSFX = 99;
pub const sfx_bosdth: C2RustUnnamed_NUMSFX = 98;
pub const sfx_bospn: C2RustUnnamed_NUMSFX = 97;
pub const sfx_bossit: C2RustUnnamed_NUMSFX = 96;
pub const sfx_boscub: C2RustUnnamed_NUMSFX = 95;
pub const sfx_bospit: C2RustUnnamed_NUMSFX = 94;
pub const sfx_getpow: C2RustUnnamed_NUMSFX = 93;
pub const sfx_flamst: C2RustUnnamed_NUMSFX = 92;
pub const sfx_flame: C2RustUnnamed_NUMSFX = 91;
pub const sfx_itmbk: C2RustUnnamed_NUMSFX = 90;
pub const sfx_bdcls: C2RustUnnamed_NUMSFX = 89;
pub const sfx_bdopn: C2RustUnnamed_NUMSFX = 88;
pub const sfx_tink: C2RustUnnamed_NUMSFX = 87;
pub const sfx_metal: C2RustUnnamed_NUMSFX = 85;
pub const sfx_hoof: C2RustUnnamed_NUMSFX = 84;
pub const sfx_punch: C2RustUnnamed_NUMSFX = 83;
pub const sfx_barexp: C2RustUnnamed_NUMSFX = 82;
pub const sfx_noway: C2RustUnnamed_NUMSFX = 81;
pub const sfx_vilact: C2RustUnnamed_NUMSFX = 80;
pub const sfx_bspwlk: C2RustUnnamed_NUMSFX = 79;
pub const sfx_bspact: C2RustUnnamed_NUMSFX = 78;
pub const sfx_dmact: C2RustUnnamed_NUMSFX = 77;
pub const sfx_bgact: C2RustUnnamed_NUMSFX = 76;
pub const sfx_posact: C2RustUnnamed_NUMSFX = 75;
pub const sfx_skedth: C2RustUnnamed_NUMSFX = 74;
pub const sfx_pedth: C2RustUnnamed_NUMSFX = 73;
pub const sfx_kntdth: C2RustUnnamed_NUMSFX = 72;
pub const sfx_vildth: C2RustUnnamed_NUMSFX = 71;
pub const sfx_bspdth: C2RustUnnamed_NUMSFX = 70;
pub const sfx_spidth: C2RustUnnamed_NUMSFX = 69;
pub const sfx_cybdth: C2RustUnnamed_NUMSFX = 68;
pub const sfx_brsdth: C2RustUnnamed_NUMSFX = 67;
pub const sfx_cacdth: C2RustUnnamed_NUMSFX = 65;
pub const sfx_sgtdth: C2RustUnnamed_NUMSFX = 64;
pub const sfx_bgdth1: C2RustUnnamed_NUMSFX = 62;
pub const sfx_podth2: C2RustUnnamed_NUMSFX = 60;
pub const sfx_podth1: C2RustUnnamed_NUMSFX = 59;
pub const sfx_pdiehi: C2RustUnnamed_NUMSFX = 58;
pub const sfx_pldeth: C2RustUnnamed_NUMSFX = 57;
pub const sfx_skeswg: C2RustUnnamed_NUMSFX = 56;
pub const sfx_claw: C2RustUnnamed_NUMSFX = 55;
pub const sfx_vilatk: C2RustUnnamed_NUMSFX = 54;
pub const sfx_skepch: C2RustUnnamed_NUMSFX = 53;
pub const sfx_sgtatk: C2RustUnnamed_NUMSFX = 52;
pub const sfx_sklatk: C2RustUnnamed_NUMSFX = 51;
pub const sfx_pesit: C2RustUnnamed_NUMSFX = 50;
pub const sfx_mansit: C2RustUnnamed_NUMSFX = 49;
pub const sfx_vilsit: C2RustUnnamed_NUMSFX = 48;
pub const sfx_kntsit: C2RustUnnamed_NUMSFX = 47;
pub const sfx_bspsit: C2RustUnnamed_NUMSFX = 46;
pub const sfx_spisit: C2RustUnnamed_NUMSFX = 45;
pub const sfx_cybsit: C2RustUnnamed_NUMSFX = 44;
pub const sfx_brssit: C2RustUnnamed_NUMSFX = 43;
pub const sfx_cacsit: C2RustUnnamed_NUMSFX = 42;
pub const sfx_sgtsit: C2RustUnnamed_NUMSFX = 41;
pub const sfx_bgsit1: C2RustUnnamed_NUMSFX = 39;
pub const sfx_posit3: C2RustUnnamed_NUMSFX = 38;
pub const sfx_posit2: C2RustUnnamed_NUMSFX = 37;
pub const sfx_posit1: C2RustUnnamed_NUMSFX = 36;
pub const sfx_telept: C2RustUnnamed_NUMSFX = 35;
pub const sfx_oof: C2RustUnnamed_NUMSFX = 34;
pub const sfx_wpnup: C2RustUnnamed_NUMSFX = 33;
pub const sfx_itemup: C2RustUnnamed_NUMSFX = 32;
pub const sfx_slop: C2RustUnnamed_NUMSFX = 31;
pub const sfx_pepain: C2RustUnnamed_NUMSFX = 30;
pub const sfx_mnpain: C2RustUnnamed_NUMSFX = 29;
pub const sfx_vipain: C2RustUnnamed_NUMSFX = 28;
pub const sfx_popain: C2RustUnnamed_NUMSFX = 27;
pub const sfx_dmpain: C2RustUnnamed_NUMSFX = 26;
pub const sfx_plpain: C2RustUnnamed_NUMSFX = 25;
pub const sfx_swtchx: C2RustUnnamed_NUMSFX = 24;
pub const sfx_swtchn: C2RustUnnamed_NUMSFX = 23;
pub const sfx_stnmov: C2RustUnnamed_NUMSFX = 22;
pub const sfx_dorcls: C2RustUnnamed_NUMSFX = 21;
pub const sfx_doropn: C2RustUnnamed_NUMSFX = 20;
pub const sfx_pstop: C2RustUnnamed_NUMSFX = 19;
pub const sfx_pstart: C2RustUnnamed_NUMSFX = 18;
pub const sfx_firxpl: C2RustUnnamed_NUMSFX = 17;
pub const sfx_firsht: C2RustUnnamed_NUMSFX = 16;
pub const sfx_rxplod: C2RustUnnamed_NUMSFX = 15;
pub const sfx_rlaunc: C2RustUnnamed_NUMSFX = 14;
pub const sfx_sawhit: C2RustUnnamed_NUMSFX = 13;
pub const sfx_sawful: C2RustUnnamed_NUMSFX = 12;
pub const sfx_sawidl: C2RustUnnamed_NUMSFX = 11;
pub const sfx_sawup: C2RustUnnamed_NUMSFX = 10;
pub const sfx_bfg: C2RustUnnamed_NUMSFX = 9;
pub const sfx_plasma: C2RustUnnamed_NUMSFX = 8;
pub const sfx_dbload: C2RustUnnamed_NUMSFX = 7;
pub const sfx_dbcls: C2RustUnnamed_NUMSFX = 6;
pub const sfx_dbopn: C2RustUnnamed_NUMSFX = 5;
pub const sfx_dshtgn: C2RustUnnamed_NUMSFX = 4;
pub const sfx_sgcock: C2RustUnnamed_NUMSFX = 3;
pub const sfx_shotgn: C2RustUnnamed_NUMSFX = 2;
pub const sfx_pistol: C2RustUnnamed_NUMSFX = 1;
pub const sfx_None: C2RustUnnamed_NUMSFX = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct spriteframe_t {
    pub rotate: u32,
    pub lump: [i16; 8],
    pub flip: [byte; 8],
}
#[derive(Clone)]
pub struct spritedef_t {
    pub numframes: i32,
    pub spriteframes: Vec<spriteframe_t>,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum finalestage_t {
    F_STAGE_TEXT = 0,
    F_STAGE_ARTSCREEN = 1,
    F_STAGE_CAST = 2,
}
impl finalestage_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => F_STAGE_TEXT,
            1 => F_STAGE_ARTSCREEN,
            2 => F_STAGE_CAST,
            _ => panic!("invalid finalestage_t: {}", v),
        }
    }
}
pub use finalestage_t::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct textscreen_t {
    pub mission: GameMission_t,
    pub episode: i32,
    pub level: i32,
    pub background: &'static str,
    pub text: &'static str,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct castinfo_t {
    pub name: &'static str,
    pub type_0: mobjtype_t,
}
pub const E1TEXT: &str = "Once you beat the big badasses and\nclean out the moon base you're supposed\nto win, aren't you? Aren't you? Where's\nyour fat reward and ticket home? What\nthe hell is this? It's not supposed to\nend this way!\n\nIt stinks like rotten meat, but looks\nlike the lost Deimos base.  Looks like\nyou're stuck on The Shores of Hell.\nThe only way out is through.\n\nTo continue the DOOM experience, play\nThe Shores of Hell and its amazing\nsequel, Inferno!\n";
pub const E2TEXT: &str = "You've done it! The hideous cyber-\ndemon lord that ruled the lost Deimos\nmoon base has been slain and you\nare triumphant! But ... where are\nyou? You clamber to the edge of the\nmoon and look down to see the awful\ntruth.\n\nDeimos floats above Hell itself!\nYou've never heard of anyone escaping\nfrom Hell, but you'll make the bastards\nsorry they ever heard of you! Quickly,\nyou rappel down to  the surface of\nHell.\n\nNow, it's on to the final chapter of\nDOOM! -- Inferno.";
pub const E3TEXT: &str = "The loathsome spiderdemon that\nmasterminded the invasion of the moon\nbases and caused so much death has had\nits ass kicked for all time.\n\nA hidden doorway opens and you enter.\nYou've proven too tough for Hell to\ncontain, and now Hell at last plays\nfair -- for you emerge from the door\nto see the green fields of Earth!\nHome at last.\n\nYou wonder what's been happening on\nEarth while you were battling evil\nunleashed. It's good that no Hell-\nspawn could have come through that\ndoor with you ...";
pub const E4TEXT: &str = "the spider mastermind must have sent forth\nits legions of hellspawn before your\nfinal confrontation with that terrible\nbeast from hell.  but you stepped forward\nand brought forth eternal damnation and\nsuffering upon the horde as a true hero\nwould in the face of something so evil.\n\nbesides, someone was gonna pay for what\nhappened to daisy, your pet rabbit.\n\nbut now, you see spread before you more\npotential pain and gibbitude as a nation\nof demons run amok among our cities.\n\nnext stop, hell on earth!";
pub const C1TEXT: &str = "YOU HAVE ENTERED DEEPLY INTO THE INFESTED\nSTARPORT. BUT SOMETHING IS WRONG. THE\nMONSTERS HAVE BROUGHT THEIR OWN REALITY\nWITH THEM, AND THE STARPORT'S TECHNOLOGY\nIS BEING SUBVERTED BY THEIR PRESENCE.\n\nAHEAD, YOU SEE AN OUTPOST OF HELL, A\nFORTIFIED ZONE. IF YOU CAN GET PAST IT,\nYOU CAN PENETRATE INTO THE HAUNTED HEART\nOF THE STARBASE AND FIND THE CONTROLLING\nSWITCH WHICH HOLDS EARTH'S POPULATION\nHOSTAGE.";
pub const C2TEXT: &str = "YOU HAVE WON! YOUR VICTORY HAS ENABLED\nHUMANKIND TO EVACUATE EARTH AND ESCAPE\nTHE NIGHTMARE.  NOW YOU ARE THE ONLY\nHUMAN LEFT ON THE FACE OF THE PLANET.\nCANNIBAL MUTATIONS, CARNIVOROUS ALIENS,\nAND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.\nYOU SIT BACK AND WAIT FOR DEATH, CONTENT\nTHAT YOU HAVE SAVED YOUR SPECIES.\n\nBUT THEN, EARTH CONTROL BEAMS DOWN A\nMESSAGE FROM SPACE: \"SENSORS HAVE LOCATED\nTHE SOURCE OF THE ALIEN INVASION. IF YOU\nGO THERE, YOU MAY BE ABLE TO BLOCK THEIR\nENTRY.  THE ALIEN BASE IS IN THE HEART OF\nYOUR OWN HOME CITY, NOT FAR FROM THE\nSTARPORT.\" SLOWLY AND PAINFULLY YOU GET\nUP AND RETURN TO THE FRAY.";
pub const C3TEXT: &str = "YOU ARE AT THE CORRUPT HEART OF THE CITY,\nSURROUNDED BY THE CORPSES OF YOUR ENEMIES.\nYOU SEE NO WAY TO DESTROY THE CREATURES'\nENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR\nTEETH AND PLUNGE THROUGH IT.\n\nTHERE MUST BE A WAY TO CLOSE IT ON THE\nOTHER SIDE. WHAT DO YOU CARE IF YOU'VE\nGOT TO GO THROUGH HELL TO GET TO IT?";
pub const C4TEXT: &str = "THE HORRENDOUS VISAGE OF THE BIGGEST\nDEMON YOU'VE EVER SEEN CRUMBLES BEFORE\nYOU, AFTER YOU PUMP YOUR ROCKETS INTO\nHIS EXPOSED BRAIN. THE MONSTER SHRIVELS\nUP AND DIES, ITS THRASHING LIMBS\nDEVASTATING UNTOLD MILES OF HELL'S\nSURFACE.\n\nYOU'VE DONE IT. THE INVASION IS OVER.\nEARTH IS SAVED. HELL IS A WRECK. YOU\nWONDER WHERE BAD FOLKS WILL GO WHEN THEY\nDIE, NOW. WIPING THE SWEAT FROM YOUR\nFOREHEAD YOU BEGIN THE LONG TREK BACK\nHOME. REBUILDING EARTH OUGHT TO BE A\nLOT MORE FUN THAN RUINING IT WAS.\n";
pub const C5TEXT: &str = "CONGRATULATIONS, YOU'VE FOUND THE SECRET\nLEVEL! LOOKS LIKE IT'S BEEN BUILT BY\nHUMANS, RATHER THAN DEMONS. YOU WONDER\nWHO THE INMATES OF THIS CORNER OF HELL\nWILL BE.";
pub const C6TEXT: &str = "CONGRATULATIONS, YOU'VE FOUND THE\nSUPER SECRET LEVEL!  YOU'D BETTER\nBLAZE THROUGH THIS ONE!\n";
pub const P1TEXT: &str = "You gloat over the steaming carcass of the\nGuardian.  With its death, you've wrested\nthe Accelerator from the stinking claws\nof Hell.  You relax and glance around the\nroom.  Damn!  There was supposed to be at\nleast one working prototype, but you can't\nsee it. The demons must have taken it.\n\nYou must find the prototype, or all your\nstruggles will have been wasted. Keep\nmoving, keep fighting, keep killing.\nOh yes, keep living, too.";
pub const P2TEXT: &str = "Even the deadly Arch-Vile labyrinth could\nnot stop you, and you've gotten to the\nprototype Accelerator which is soon\nefficiently and permanently deactivated.\n\nYou're good at that kind of thing.";
pub const P3TEXT: &str = "You've bashed and battered your way into\nthe heart of the devil-hive.  Time for a\nSearch-and-Destroy mission, aimed at the\nGatekeeper, whose foul offspring is\ncascading to Earth.  Yeah, he's bad. But\nyou know who's worse!\n\nGrinning evilly, you check your gear, and\nget ready to give the bastard a little Hell\nof your own making!";
pub const P4TEXT: &str = "The Gatekeeper's evil face is splattered\nall over the place.  As its tattered corpse\ncollapses, an inverted Gate forms and\nsucks down the shards of the last\nprototype Accelerator, not to mention the\nfew remaining demons.  You're done. Hell\nhas gone back to pounding bad dead folks \ninstead of good live ones.  Remember to\ntell your grandkids to put a rocket\nlauncher in your coffin. If you go to Hell\nwhen you die, you'll need it for some\nfinal cleaning-up ...";
pub const P5TEXT: &str = "You've found the second-hardest level we\ngot. Hope you have a saved game a level or\ntwo previous.  If not, be prepared to die\naplenty. For master marines only.";
pub const P6TEXT: &str = "Betcha wondered just what WAS the hardest\nlevel we had ready for ya?  Now you know.\nNo one gets out alive.";
pub const T1TEXT: &str = "You've fought your way out of the infested\nexperimental labs.   It seems that UAC has\nonce again gulped it down.  With their\nhigh turnover, it must be hard for poor\nold UAC to buy corporate health insurance\nnowadays..\n\nAhead lies the military complex, now\nswarming with diseased horrors hot to get\ntheir teeth into you. With luck, the\ncomplex still has some warlike ordnance\nlaying around.";
pub const T2TEXT: &str = "You hear the grinding of heavy machinery\nahead.  You sure hope they're not stamping\nout new hellspawn, but you're ready to\nream out a whole herd if you have to.\nThey might be planning a blood feast, but\nyou feel about as mean as two thousand\nmaniacs packed into one mad killer.\n\nYou don't plan to go down easy.";
pub const T3TEXT: &str = "The vista opening ahead looks real damn\nfamiliar. Smells familiar, too -- like\nfried excrement. You didn't like this\nplace before, and you sure as hell ain't\nplanning to like it now. The more you\nbrood on it, the madder you get.\nHefting your gun, an evil grin trickles\nonto your face. Time to take some names.";
pub const T4TEXT: &str = "Suddenly, all is silent, from one horizon\nto the other. The agonizing echo of Hell\nfades away, the nightmare sky turns to\nblue, the heaps of monster corpses start \nto evaporate along with the evil stench \nthat filled the air. Jeeze, maybe you've\ndone it. Have you really won?\n\nSomething rumbles in the distance.\nA blue light begins to glow inside the\nruined skull of the demon-spitter.";
pub const T5TEXT: &str = "What now? Looks totally different. Kind\nof like King Tut's condo. Well,\nwhatever's here can't be any worse\nthan usual. Can it?  Or maybe it's best\nto let sleeping gods lie..";
pub const T6TEXT: &str = "Time for a vacation. You've burst the\nbowels of hell and by golly you're ready\nfor a break. You mutter to yourself,\nMaybe someone else can kick Hell's ass\nnext time around. Ahead lies a quiet town,\nwith peaceful flowing water, quaint\nbuildings, and presumably no Hellspawn.\n\nAs you step off the transport, you hear\nthe stomp of a cyberdemon's iron shoe.";
pub const CC_ZOMBIE: &str = "ZOMBIEMAN";
pub const CC_SHOTGUN: &str = "SHOTGUN GUY";
pub const CC_HEAVY: &str = "HEAVY WEAPON DUDE";
pub const CC_IMP: &str = "IMP";
pub const CC_DEMON: &str = "DEMON";
pub const CC_LOST: &str = "LOST SOUL";
pub const CC_CACO: &str = "CACODEMON";
pub const CC_HELL: &str = "HELL KNIGHT";
pub const CC_BARON: &str = "BARON OF HELL";
pub const CC_ARACH: &str = "ARACHNOTRON";
pub const CC_PAIN: &str = "PAIN ELEMENTAL";
pub const CC_REVEN: &str = "REVENANT";
pub const CC_MANCU: &str = "MANCUBUS";
pub const CC_ARCH: &str = "ARCH-VILE";
pub const CC_SPIDER: &str = "THE SPIDER MASTERMIND";
pub const CC_CYBER: &str = "THE CYBERDEMON";
pub const CC_HERO: &str = "OUR HERO";
pub const FF_FRAMEMASK: i32 = 0x7fff_i32;
pub const TEXTSPEED: i32 = 3;
pub const TEXTWAIT: i32 = 250;
pub const HU_FONTSTART: i32 = '!' as i32;
pub const HU_FONTEND: i32 = '_' as i32;
pub const HU_FONTSIZE: i32 = HU_FONTEND - HU_FONTSTART + 1;
pub type C2RustUnnamed_MF_TRANSSHIFT = u32;
pub const MF_TRANSSHIFT: C2RustUnnamed_MF_TRANSSHIFT = 26;
pub const MF_TRANSLATION: C2RustUnnamed_MF_TRANSSHIFT = 201326592;
pub const MF_NOTDMATCH: C2RustUnnamed_MF_TRANSSHIFT = 33554432;
pub const MF_SKULLFLY: C2RustUnnamed_MF_TRANSSHIFT = 16777216;
pub const MF_COUNTITEM: C2RustUnnamed_MF_TRANSSHIFT = 8388608;
pub const MF_COUNTKILL: C2RustUnnamed_MF_TRANSSHIFT = 4194304;
pub const MF_INFLOAT: C2RustUnnamed_MF_TRANSSHIFT = 2097152;
pub const MF_CORPSE: C2RustUnnamed_MF_TRANSSHIFT = 1048576;
pub const MF_NOBLOOD: C2RustUnnamed_MF_TRANSSHIFT = 524288;
pub const MF_SHADOW: C2RustUnnamed_MF_TRANSSHIFT = 262144;
pub const MF_DROPPED: C2RustUnnamed_MF_TRANSSHIFT = 131072;
pub const MF_MISSILE: C2RustUnnamed_MF_TRANSSHIFT = 65536;
pub const MF_TELEPORT: C2RustUnnamed_MF_TRANSSHIFT = 32768;
pub const MF_FLOAT: C2RustUnnamed_MF_TRANSSHIFT = 16384;
pub const MF_NOCLIP: C2RustUnnamed_MF_TRANSSHIFT = 4096;
pub const MF_PICKUP: C2RustUnnamed_MF_TRANSSHIFT = 2048;
pub const MF_DROPOFF: C2RustUnnamed_MF_TRANSSHIFT = 1024;
pub const MF_NOGRAVITY: C2RustUnnamed_MF_TRANSSHIFT = 512;
pub const MF_SPAWNCEILING: C2RustUnnamed_MF_TRANSSHIFT = 256;
pub const MF_JUSTATTACKED: C2RustUnnamed_MF_TRANSSHIFT = 128;
pub const MF_JUSTHIT: C2RustUnnamed_MF_TRANSSHIFT = 64;
pub const MF_AMBUSH: C2RustUnnamed_MF_TRANSSHIFT = 32;
pub const MF_NOBLOCKMAP: C2RustUnnamed_MF_TRANSSHIFT = 16;
pub const MF_NOSECTOR: C2RustUnnamed_MF_TRANSSHIFT = 8;
pub const MF_SHOOTABLE: C2RustUnnamed_MF_TRANSSHIFT = 4;
pub const MF_SOLID: C2RustUnnamed_MF_TRANSSHIFT = 2;
pub const MF_SPECIAL: C2RustUnnamed_MF_TRANSSHIFT = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wbplayerstruct_t {
    pub in_0: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wbstartstruct_t {
    pub epsd: i32,
    pub didsecret: bool,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: i32,
    pub plyr: [wbplayerstruct_t; 4],
}
pub type subsector_t = subsector_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8f3a1846 {
    pub weapon: weapontype_t,
    pub weapon_num: weapontype_t,
}
pub const DEH_DEFAULT_INITIAL_HEALTH: i32 = 100;
pub const DEH_DEFAULT_INITIAL_BULLETS: i32 = 50;
pub const deh_initial_health: i32 = DEH_DEFAULT_INITIAL_HEALTH;
pub const deh_initial_bullets: i32 = DEH_DEFAULT_INITIAL_BULLETS;
pub const DOOM_191_VERSION: i32 = 111;
pub const ANG45: i32 = 0x20000000_i32;
pub const SAVEGAMESIZE: i32 = 0x2c000_i32;
pub const TURBOTHRESHOLD: i32 = 0x32_i32;
pub const SLOWTURNTICS: i32 = 6;
pub const NUMKEYS: i32 = 256;
pub const MAX_JOY_BUTTONS: i32 = 20;
pub const BODYQUESIZE: i32 = 32;
pub const DEMOMARKER: i32 = 0x80_i32;
pub const MAX_MOUSE_BUTTONS: i32 = 8;
pub const HU_MAXLINELENGTH: i32 = 80;
pub const KEY_LALT: i32 = KEY_RALT;
pub const HU_BROADCAST: i32 = 5;
pub const HU_MSGX: i32 = 0;
pub const HU_MSGY: i32 = 0;
pub const HU_MSGHEIGHT: i32 = 1;
pub const HU_MSGTIMEOUT: i32 = 4 * TICRATE;
pub const HUSTR_E1M1: &str = "E1M1: Hangar";
pub const HUSTR_E1M2: &str = "E1M2: Nuclear Plant";
pub const HUSTR_E1M3: &str = "E1M3: Toxin Refinery";
pub const HUSTR_E1M4: &str = "E1M4: Command Control";
pub const HUSTR_E1M5: &str = "E1M5: Phobos Lab";
pub const HUSTR_E1M6: &str = "E1M6: Central Processing";
pub const HUSTR_E1M7: &str = "E1M7: Computer Station";
pub const HUSTR_E1M8: &str = "E1M8: Phobos Anomaly";
pub const HUSTR_E1M9: &str = "E1M9: Military Base";
pub const HUSTR_E2M1: &str = "E2M1: Deimos Anomaly";
pub const HUSTR_E2M2: &str = "E2M2: Containment Area";
pub const HUSTR_E2M3: &str = "E2M3: Refinery";
pub const HUSTR_E2M4: &str = "E2M4: Deimos Lab";
pub const HUSTR_E2M5: &str = "E2M5: Command Center";
pub const HUSTR_E2M6: &str = "E2M6: Halls of the Damned";
pub const HUSTR_E2M7: &str = "E2M7: Spawning Vats";
pub const HUSTR_E2M8: &str = "E2M8: Tower of Babel";
pub const HUSTR_E2M9: &str = "E2M9: Fortress of Mystery";
pub const HUSTR_E3M1: &str = "E3M1: Hell Keep";
pub const HUSTR_E3M2: &str = "E3M2: Slough of Despair";
pub const HUSTR_E3M3: &str = "E3M3: Pandemonium";
pub const HUSTR_E3M4: &str = "E3M4: House of Pain";
pub const HUSTR_E3M5: &str = "E3M5: Unholy Cathedral";
pub const HUSTR_E3M6: &str = "E3M6: Mt. Erebus";
pub const HUSTR_E3M7: &str = "E3M7: Limbo";
pub const HUSTR_E3M8: &str = "E3M8: Dis";
pub const HUSTR_E3M9: &str = "E3M9: Warrens";
pub const HUSTR_E4M1: &str = "E4M1: Hell Beneath";
pub const HUSTR_E4M2: &str = "E4M2: Perfect Hatred";
pub const HUSTR_E4M3: &str = "E4M3: Sever The Wicked";
pub const HUSTR_E4M4: &str = "E4M4: Unruly Evil";
pub const HUSTR_E4M5: &str = "E4M5: They Will Repent";
pub const HUSTR_E4M6: &str = "E4M6: Against Thee Wickedly";
pub const HUSTR_E4M7: &str = "E4M7: And Hell Followed";
pub const HUSTR_E4M8: &str = "E4M8: Unto The Cruel";
pub const HUSTR_E4M9: &str = "E4M9: Fear";
pub const HUSTR_1: &str = "level 1: entryway";
pub const HUSTR_2: &str = "level 2: underhalls";
pub const HUSTR_3: &str = "level 3: the gantlet";
pub const HUSTR_4: &str = "level 4: the focus";
pub const HUSTR_5: &str = "level 5: the waste tunnels";
pub const HUSTR_6: &str = "level 6: the crusher";
pub const HUSTR_7: &str = "level 7: dead simple";
pub const HUSTR_8: &str = "level 8: tricks and traps";
pub const HUSTR_9: &str = "level 9: the pit";
pub const HUSTR_10: &str = "level 10: refueling base";
pub const HUSTR_11: &str = "level 11: 'o' of destruction!";
pub const HUSTR_12: &str = "level 12: the factory";
pub const HUSTR_13: &str = "level 13: downtown";
pub const HUSTR_14: &str = "level 14: the inmost dens";
pub const HUSTR_15: &str = "level 15: industrial zone";
pub const HUSTR_16: &str = "level 16: suburbs";
pub const HUSTR_17: &str = "level 17: tenements";
pub const HUSTR_18: &str = "level 18: the courtyard";
pub const HUSTR_19: &str = "level 19: the citadel";
pub const HUSTR_20: &str = "level 20: gotcha!";
pub const HUSTR_21: &str = "level 21: nirvana";
pub const HUSTR_22: &str = "level 22: the catacombs";
pub const HUSTR_23: &str = "level 23: barrels o' fun";
pub const HUSTR_24: &str = "level 24: the chasm";
pub const HUSTR_25: &str = "level 25: bloodfalls";
pub const HUSTR_26: &str = "level 26: the abandoned mines";
pub const HUSTR_27: &str = "level 27: monster condo";
pub const HUSTR_28: &str = "level 28: the spirit world";
pub const HUSTR_29: &str = "level 29: the living end";
pub const HUSTR_30: &str = "level 30: icon of sin";
pub const HUSTR_31: &str = "level 31: wolfenstein";
pub const HUSTR_32: &str = "level 32: grosse";
pub const PHUSTR_1: &str = "level 1: congo";
pub const PHUSTR_2: &str = "level 2: well of souls";
pub const PHUSTR_3: &str = "level 3: aztec";
pub const PHUSTR_4: &str = "level 4: caged";
pub const PHUSTR_5: &str = "level 5: ghost town";
pub const PHUSTR_6: &str = "level 6: baron's lair";
pub const PHUSTR_7: &str = "level 7: caughtyard";
pub const PHUSTR_8: &str = "level 8: realm";
pub const PHUSTR_9: &str = "level 9: abattoire";
pub const PHUSTR_10: &str = "level 10: onslaught";
pub const PHUSTR_11: &str = "level 11: hunted";
pub const PHUSTR_12: &str = "level 12: speed";
pub const PHUSTR_13: &str = "level 13: the crypt";
pub const PHUSTR_14: &str = "level 14: genesis";
pub const PHUSTR_15: &str = "level 15: the twilight";
pub const PHUSTR_16: &str = "level 16: the omen";
pub const PHUSTR_17: &str = "level 17: compound";
pub const PHUSTR_18: &str = "level 18: neurosphere";
pub const PHUSTR_19: &str = "level 19: nme";
pub const PHUSTR_20: &str = "level 20: the death domain";
pub const PHUSTR_21: &str = "level 21: slayer";
pub const PHUSTR_22: &str = "level 22: impossible mission";
pub const PHUSTR_23: &str = "level 23: tombstone";
pub const PHUSTR_24: &str = "level 24: the final frontier";
pub const PHUSTR_25: &str = "level 25: the temple of darkness";
pub const PHUSTR_26: &str = "level 26: bunker";
pub const PHUSTR_27: &str = "level 27: anti-christ";
pub const PHUSTR_28: &str = "level 28: the sewers";
pub const PHUSTR_29: &str = "level 29: odyssey of noises";
pub const PHUSTR_30: &str = "level 30: the gateway of hell";
pub const PHUSTR_31: &str = "level 31: cyberden";
pub const PHUSTR_32: &str = "level 32: go 2 it";
pub const THUSTR_1: &str = "level 1: system control";
pub const THUSTR_2: &str = "level 2: human bbq";
pub const THUSTR_3: &str = "level 3: power control";
pub const THUSTR_4: &str = "level 4: wormhole";
pub const THUSTR_5: &str = "level 5: hanger";
pub const THUSTR_6: &str = "level 6: open season";
pub const THUSTR_7: &str = "level 7: prison";
pub const THUSTR_8: &str = "level 8: metal";
pub const THUSTR_9: &str = "level 9: stronghold";
pub const THUSTR_10: &str = "level 10: redemption";
pub const THUSTR_11: &str = "level 11: storage facility";
pub const THUSTR_12: &str = "level 12: crater";
pub const THUSTR_13: &str = "level 13: nukage processing";
pub const THUSTR_14: &str = "level 14: steel works";
pub const THUSTR_15: &str = "level 15: dead zone";
pub const THUSTR_16: &str = "level 16: deepest reaches";
pub const THUSTR_17: &str = "level 17: processing area";
pub const THUSTR_18: &str = "level 18: mill";
pub const THUSTR_19: &str = "level 19: shipping/respawning";
pub const THUSTR_20: &str = "level 20: central processing";
pub const THUSTR_21: &str = "level 21: administration center";
pub const THUSTR_22: &str = "level 22: habitat";
pub const THUSTR_23: &str = "level 23: lunar mining project";
pub const THUSTR_24: &str = "level 24: quarry";
pub const THUSTR_25: &str = "level 25: baron's den";
pub const THUSTR_26: &str = "level 26: ballistyx";
pub const THUSTR_27: &str = "level 27: mount pain";
pub const THUSTR_28: &str = "level 28: heck";
pub const THUSTR_29: &str = "level 29: river styx";
pub const THUSTR_30: &str = "level 30: last call";
pub const THUSTR_31: &str = "level 31: pharaoh";
pub const THUSTR_32: &str = "level 32: caribbean";
pub const HUSTR_CHATMACRO1: &str = "I'm ready to kick butt!";
pub const HUSTR_CHATMACRO2: &str = "I'm OK.";
pub const HUSTR_CHATMACRO3: &str = "I'm not looking too good!";
pub const HUSTR_CHATMACRO4: &str = "Help!";
pub const HUSTR_CHATMACRO5: &str = "You suck!";
pub const HUSTR_CHATMACRO6: &str = "Next time, scumbag...";
pub const HUSTR_CHATMACRO7: &str = "Come here!";
pub const HUSTR_CHATMACRO8: &str = "I'll take care of it.";
pub const HUSTR_CHATMACRO9: &str = "Yes";
pub const HUSTR_CHATMACRO0: &str = "No";
pub const HUSTR_PLRGREEN: &str = "Green: ";
pub const HUSTR_PLRINDIGO: &str = "Indigo: ";
pub const HUSTR_PLRBROWN: &str = "Brown: ";
pub const HUSTR_PLRRED: &str = "Red: ";
pub const HU_TITLEX: i32 = 0;
pub const HU_INPUTX: i32 = HU_MSGX;
pub const QUEUESIZE: i32 = 128;
pub type DrawScreenFn = fn(&mut GameState, i32, i32, i32, i32) -> bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct screen_mode_t {
    pub width: i32,
    pub height: i32,
    pub InitMode: Option<fn(&mut GameState, *mut byte) -> ()>,
    pub DrawScreen: Option<DrawScreenFn>,
    pub poor_quality: bool,
}
pub const SCREENWIDTH_4_3: i32 = 256;
pub const SCREENHEIGHT_4_3: i32 = 240;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sfxinfo_struct {
    pub name: [u8; 9],
    pub priority: i32,
    pub link: Option<usize>,
    pub pitch: i32,
    pub volume: i32,
    pub usefulness: i32,
    pub lumpnum: i32,
    pub numchannels: i32,
}
pub type sfxinfo_t = sfxinfo_struct;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum snddevice_t {
    SNDDEVICE_ADLIB = 2,
    SNDDEVICE_SB = 3,
}
impl snddevice_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            2 => SNDDEVICE_ADLIB,
            3 => SNDDEVICE_SB,
            _ => panic!("invalid snddevice_t: {}", v),
        }
    }
}
pub use snddevice_t::*;
pub const DEFAULT_RAM: i32 = 6;
pub const MIN_RAM: i32 = 6;
pub const DOS_MEM_DUMP_SIZE: i32 = 10;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct FB_ScreenInfo {
    pub xres: u32,
    pub yres: u32,
    pub xres_virtual: u32,
    pub yres_virtual: u32,
    pub bits_per_pixel: u32,
    pub red: FB_BitField,
    pub green: FB_BitField,
    pub blue: FB_BitField,
    pub transp: FB_BitField,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct FB_BitField {
    pub offset: u32,
    pub length: u32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct color {
    // bytes in memory order: b, g, r, a
    pub b_g_r_a: [u8; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct col_t {
    pub r: byte,
    pub g: byte,
    pub b: byte,
}
pub type C2RustUnnamed_BOXRIGHT = u32;
pub const BOXRIGHT: C2RustUnnamed_BOXRIGHT = 3;
pub const BOXLEFT: C2RustUnnamed_BOXRIGHT = 2;
pub const BOXBOTTOM: C2RustUnnamed_BOXRIGHT = 1;
pub const BOXTOP: C2RustUnnamed_BOXRIGHT = 0;
pub const INT_MIN: i32 = -__INT_MAX__ - 1;
pub const KEY_PAUSE: i32 = 0xff_i32;
pub const KEY_MINUS: i32 = 0x2d_i32;
pub const KEY_CAPSLOCK: i32 = 0x80_i32 + 0x3a_i32;
pub const KEY_SCRLCK: i32 = 0x80_i32 + 0x46_i32;
pub const KEY_HOME: i32 = 0x80_i32 + 0x47_i32;
pub const KEY_END: i32 = 0x80_i32 + 0x4f_i32;
pub const KEY_PGUP: i32 = 0x80_i32 + 0x49_i32;
pub const KEY_PGDN: i32 = 0x80_i32 + 0x51_i32;
pub const KEY_INS: i32 = 0x80_i32 + 0x52_i32;
pub const KEY_DEL: i32 = 0x80_i32 + 0x53_i32;
pub const KEY_EQUALS: i32 = 0x3d_i32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct menuitem_t {
    pub status: i16,
    pub name: [u8; 10],
    pub routine: Option<fn(&mut GameState, i32) -> ()>,
    pub alphaKey: i8,
}
pub type menu_t = menu_s;
#[derive(Clone)]
pub struct menu_s {
    pub numitems: i16,
    /// index into `MMenuState::menus` (`MENU_*`)
    pub prevMenu: Option<usize>,
    pub items: Vec<menuitem_t>,
    pub routine: Option<fn(&mut GameState) -> ()>,
    pub x: i16,
    pub y: i16,
    pub lastOn: i16,
}
pub const read2_end: C2RustUnnamed_read2_end = 1;
pub const read1_end: C2RustUnnamed_read1_end = 1;
pub const load_end: C2RustUnnamed_load_end = 6;
pub const scrnsize: C2RustUnnamed_scrnsize = 3;
pub const mousesens: C2RustUnnamed_scrnsize = 5;
pub const messages: C2RustUnnamed_scrnsize = 1;
pub const detail: C2RustUnnamed_scrnsize = 2;
pub const music_vol: C2RustUnnamed_music_vol = 2;
pub const sfx_vol: C2RustUnnamed_music_vol = 0;
pub const sound_end: C2RustUnnamed_music_vol = 4;
pub const opt_end: C2RustUnnamed_scrnsize = 8;
pub const ep1: C2RustUnnamed_ep1 = 0;
pub const hurtme: C2RustUnnamed_hurtme = 2;
pub const nightmare: C2RustUnnamed_hurtme = 4;
pub const newg_end: C2RustUnnamed_hurtme = 5;
pub const ep_end: C2RustUnnamed_ep1 = 4;
pub const main_end: C2RustUnnamed_main_end = 6;
pub const quitdoom: C2RustUnnamed_main_end = 5;
pub const readthis: C2RustUnnamed_main_end = 4;
pub type C2RustUnnamed_main_end = u32;
pub const savegame: C2RustUnnamed_main_end = 3;
pub const loadgame: C2RustUnnamed_main_end = 2;
pub const options: C2RustUnnamed_main_end = 1;
pub const newgame: C2RustUnnamed_main_end = 0;
pub type C2RustUnnamed_ep1 = u32;
pub type C2RustUnnamed_hurtme = u32;
pub const killthings: C2RustUnnamed_hurtme = 0;
pub type C2RustUnnamed_scrnsize = u32;
pub const endgame: C2RustUnnamed_scrnsize = 0;
pub type C2RustUnnamed_read1_end = u32;
pub const rdthsempty1: C2RustUnnamed_read1_end = 0;
pub type C2RustUnnamed_read2_end = u32;
pub const rdthsempty2: C2RustUnnamed_read2_end = 0;
pub type C2RustUnnamed_music_vol = u32;
pub type C2RustUnnamed_load_end = u32;
pub const load1: C2RustUnnamed_load_end = 0;
pub const KEY_NUMLOCK: i32 = 0x80_i32 + 0x45_i32;
pub const GAMMALVL0: &str = "Gamma correction OFF";
pub const GAMMALVL1: &str = "Gamma correction level 1";
pub const GAMMALVL2: &str = "Gamma correction level 2";
pub const GAMMALVL3: &str = "Gamma correction level 3";
pub const GAMMALVL4: &str = "Gamma correction level 4";
pub const EMPTYSTRING: &str = "empty slot";
pub const NUM_QUITMESSAGES: i32 = 8;
pub const SAVESTRINGSIZE: i32 = 24;
pub const SKULLXOFF: i32 = -32;
pub const LINEHEIGHT: i32 = 16;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum card_t {
    it_bluecard = 0,
    it_yellowcard = 1,
    it_redcard = 2,
    it_blueskull = 3,
    it_yellowskull = 4,
    it_redskull = 5,
    NUMCARDS = 6,
}
impl card_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => it_bluecard,
            1 => it_yellowcard,
            2 => it_redcard,
            3 => it_blueskull,
            4 => it_yellowskull,
            5 => it_redskull,
            6 => NUMCARDS,
            _ => panic!("invalid card_t: {}", v),
        }
    }
}
pub use card_t::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum ceiling_e {
    #[default]
    lowerToFloor = 0,
    raiseToHighest = 1,
    lowerAndCrush = 2,
    crushAndRaise = 3,
    fastCrushAndRaise = 4,
    silentCrushAndRaise = 5,
}
impl ceiling_e {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => lowerToFloor,
            1 => raiseToHighest,
            2 => lowerAndCrush,
            3 => crushAndRaise,
            4 => fastCrushAndRaise,
            5 => silentCrushAndRaise,
            _ => panic!("invalid ceiling_e: {}", v),
        }
    }
}
pub use ceiling_e::*;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct ceiling_t {
    pub type_0: ceiling_e,
    pub sector: SectorRef,
    pub bottomheight: fixed_t,
    pub topheight: fixed_t,
    pub speed: fixed_t,
    pub crush: bool,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum result_e {
    ok = 0,
    crushed = 1,
    pastdest = 2,
}
impl result_e {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ok,
            1 => crushed,
            2 => pastdest,
            _ => panic!("invalid result_e: {}", v),
        }
    }
}
pub use result_e::*;
pub const CEILSPEED: i32 = FRACUNIT;
pub const MAXCEILINGS: i32 = 30;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct side_t {
    pub textureoffset: fixed_t,
    pub rowoffset: fixed_t,
    pub toptexture: i16,
    pub bottomtexture: i16,
    pub midtexture: i16,
    pub sector: SectorRef,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum plat_e {
    #[default]
    up = 0,
    down = 1,
    waiting = 2,
    in_stasis = 3,
}
impl plat_e {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => up,
            1 => down,
            2 => waiting,
            3 => in_stasis,
            _ => panic!("invalid plat_e: {}", v),
        }
    }
}
pub use plat_e::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum plattype_e {
    #[default]
    perpetualRaise = 0,
    downWaitUpStay = 1,
    raiseAndChange = 2,
    raiseToNearestAndChange = 3,
    blazeDWUS = 4,
}
impl plattype_e {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => perpetualRaise,
            1 => downWaitUpStay,
            2 => raiseAndChange,
            3 => raiseToNearestAndChange,
            4 => blazeDWUS,
            _ => panic!("invalid plattype_e: {}", v),
        }
    }
}
pub use plattype_e::*;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct plat_t {
    pub sector: SectorRef,
    pub speed: fixed_t,
    pub low: fixed_t,
    pub high: fixed_t,
    pub wait: i32,
    pub count: i32,
    pub status: plat_e,
    pub oldstatus: plat_e,
    pub crush: bool,
    pub tag: i32,
    pub type_0: plattype_e,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum vldoor_e {
    #[default]
    vld_normal = 0,
    vld_close30ThenOpen = 1,
    vld_close = 2,
    vld_open = 3,
    vld_raiseIn5Mins = 4,
    vld_blazeRaise = 5,
    vld_blazeOpen = 6,
    vld_blazeClose = 7,
}
impl vldoor_e {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => vld_normal,
            1 => vld_close30ThenOpen,
            2 => vld_close,
            3 => vld_open,
            4 => vld_raiseIn5Mins,
            5 => vld_blazeRaise,
            6 => vld_blazeOpen,
            7 => vld_blazeClose,
            _ => panic!("invalid vldoor_e: {}", v),
        }
    }
}
pub use vldoor_e::*;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct vldoor_t {
    pub type_0: vldoor_e,
    pub sector: SectorRef,
    pub topheight: fixed_t,
    pub speed: fixed_t,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}
pub const VDOORWAIT: i32 = 150;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum floor_e {
    #[default]
    lowerFloor = 0,
    lowerFloorToLowest = 1,
    turboLower = 2,
    raiseFloor = 3,
    raiseFloorToNearest = 4,
    raiseToTexture = 5,
    lowerAndChange = 6,
    raiseFloor24 = 7,
    raiseFloor24AndChange = 8,
    raiseFloorCrush = 9,
    raiseFloorTurbo = 10,
    donutRaise = 11,
    raiseFloor512 = 12,
}
impl floor_e {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => lowerFloor,
            1 => lowerFloorToLowest,
            2 => turboLower,
            3 => raiseFloor,
            4 => raiseFloorToNearest,
            5 => raiseToTexture,
            6 => lowerAndChange,
            7 => raiseFloor24,
            8 => raiseFloor24AndChange,
            9 => raiseFloorCrush,
            10 => raiseFloorTurbo,
            11 => donutRaise,
            12 => raiseFloor512,
            _ => panic!("invalid floor_e: {}", v),
        }
    }
}
pub use floor_e::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum dirtype_t {
    DI_EAST = 0,
    DI_NORTHEAST = 1,
    DI_NORTH = 2,
    DI_NORTHWEST = 3,
    DI_WEST = 4,
    DI_SOUTHWEST = 5,
    DI_SOUTH = 6,
    DI_SOUTHEAST = 7,
    DI_NODIR = 8,
}
impl dirtype_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => DI_EAST,
            1 => DI_NORTHEAST,
            2 => DI_NORTH,
            3 => DI_NORTHWEST,
            4 => DI_WEST,
            5 => DI_SOUTHWEST,
            6 => DI_SOUTH,
            7 => DI_SOUTHEAST,
            8 => DI_NODIR,
            _ => panic!("invalid dirtype_t: {}", v),
        }
    }
}
pub use dirtype_t::*;
pub const ANG180: u32 = 0x80000000_u32;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const FLOATSPEED: i32 = FRACUNIT * 4;
pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
pub const FATSPREAD: i32 = ANG90 / 8;
pub const SKULLSPEED: i32 = 20 * FRACUNIT;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum stair_e {
    build8 = 0,
    turbo16 = 1,
}
impl stair_e {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => build8,
            1 => turbo16,
            _ => panic!("invalid stair_e: {}", v),
        }
    }
}
pub use stair_e::*;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct floormove_t {
    pub type_0: floor_e,
    pub crush: bool,
    pub sector: SectorRef,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i16,
    pub floordestheight: fixed_t,
    pub speed: fixed_t,
}
pub const FLOORSPEED: i32 = FRACUNIT;
pub type C2RustUnnamed_IRONTICS = u32;
pub const IRONTICS: C2RustUnnamed_IRONTICS = 2100;
pub const INFRATICS: C2RustUnnamed_IRONTICS = 4200;
pub const INVISTICS: C2RustUnnamed_IRONTICS = 2100;
pub const INVULNTICS: C2RustUnnamed_IRONTICS = 1050;
pub type C2RustUnnamed_CF_NOMOMENTUM = u32;
pub const CF_NOMOMENTUM: C2RustUnnamed_CF_NOMOMENTUM = 4;
pub const CF_GODMODE: C2RustUnnamed_CF_NOMOMENTUM = 2;
pub const CF_NOCLIP: C2RustUnnamed_CF_NOMOMENTUM = 1;
pub const DEH_DEFAULT_MAX_HEALTH: i32 = 200;
pub const DEH_DEFAULT_MAX_ARMOR: i32 = 200;
pub const DEH_DEFAULT_GREEN_ARMOR_CLASS: i32 = 1;
pub const DEH_DEFAULT_BLUE_ARMOR_CLASS: i32 = 2;
pub const DEH_DEFAULT_MAX_SOULSPHERE: i32 = 200;
pub const DEH_DEFAULT_SOULSPHERE_HEALTH: i32 = 100;
pub const DEH_DEFAULT_MEGASPHERE_HEALTH: i32 = 200;
pub const deh_max_health: i32 = DEH_DEFAULT_MAX_HEALTH;
pub const deh_max_armor: i32 = DEH_DEFAULT_MAX_ARMOR;
pub const deh_green_armor_class: i32 = DEH_DEFAULT_GREEN_ARMOR_CLASS;
pub const deh_blue_armor_class: i32 = DEH_DEFAULT_BLUE_ARMOR_CLASS;
pub const deh_max_soulsphere: i32 = DEH_DEFAULT_MAX_SOULSPHERE;
pub const deh_soulsphere_health: i32 = DEH_DEFAULT_SOULSPHERE_HEALTH;
pub const deh_megasphere_health: i32 = DEH_DEFAULT_MEGASPHERE_HEALTH;
pub const MAXHEALTH: i32 = 100;
pub const BASETHRESHOLD: i32 = 100;
pub const ONFLOORZ: i32 = INT_MIN;
pub const BONUSADD: i32 = 6;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct fireflicker_t {
    pub sector: SectorRef,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct lightflash_t {
    pub sector: SectorRef,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct strobe_t {
    pub sector: SectorRef,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct glow_t {
    pub sector: SectorRef,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}
pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
pub const SLOWDARK: i32 = 35;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct divline_t {
    pub x: fixed_t,
    pub y: fixed_t,
    pub dx: fixed_t,
    pub dy: fixed_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct intercept_t {
    pub frac: fixed_t,
    pub isaline: bool,
    pub d: C2RustUnnamed_98e6d6ff,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_98e6d6ff {
    pub thing: MobjRef,
    pub line: LineRef,
}
pub const DEH_DEFAULT_SPECIES_INFIGHTING: i32 = 0;
pub const deh_species_infighting: i32 = DEH_DEFAULT_SPECIES_INFIGHTING;
pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const USERANGE: i32 = 64 * FRACUNIT;
pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const MAXSPECIALCROSS_ORIGINAL: i32 = 8;
pub const DEFAULT_SPECHIT_MAGIC: i32 = 0x1c09c98_i32;
pub type traverser_t = Option<fn(&mut GameState, intercept_t) -> bool>;
pub const MAPBLOCKSIZE: i32 = MAPBLOCKUNITS * FRACUNIT;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
pub const MAXINTERCEPTS_ORIGINAL: i32 = 128;
pub const PT_EARLYOUT: i32 = 4;
pub const MTF_AMBUSH: i32 = 8;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const GRAVITY: i32 = FRACUNIT;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const ONCEILINGZ: i32 = INT_MAX;
pub const ITEMQUESIZE: i32 = 128;
pub const STOPSPEED: i32 = 0x1000_i32;
pub const FRICTION: i32 = 0xe800_i32;
pub const PLATWAIT: i32 = 3;
pub const PLATSPEED: i32 = FRACUNIT;
pub const MAXPLATS: i32 = 30;
pub type C2RustUnnamed_NUMPSPRITES = u32;
pub const NUMPSPRITES: C2RustUnnamed_NUMPSPRITES = 2;
pub const ps_flash: C2RustUnnamed_NUMPSPRITES = 1;
pub const ps_weapon: C2RustUnnamed_NUMPSPRITES = 0;
pub const DEH_DEFAULT_BFG_CELLS_PER_SHOT: i32 = 40;
pub const deh_bfg_cells_per_shot: i32 = DEH_DEFAULT_BFG_CELLS_PER_SHOT;
pub const FINEANGLES: i32 = 8192;
pub const FINEMASK: i32 = FINEANGLES - 1;
pub type intptr_t = isize;
pub const tc_end: C2RustUnnamed_tc_end = 0;
pub const tc_mobj: C2RustUnnamed_tc_end = 1;
pub const tc_endspecials: C2RustUnnamed_tc_endspecials = 7;
pub const tc_glow: C2RustUnnamed_tc_endspecials = 6;
pub const tc_strobe: C2RustUnnamed_tc_endspecials = 5;
pub const tc_flash: C2RustUnnamed_tc_endspecials = 4;
pub const tc_plat: C2RustUnnamed_tc_endspecials = 3;
pub const tc_floor: C2RustUnnamed_tc_endspecials = 2;
pub const tc_door: C2RustUnnamed_tc_endspecials = 1;
pub const tc_ceiling: C2RustUnnamed_tc_endspecials = 0;
pub type C2RustUnnamed_tc_end = u32;
pub type C2RustUnnamed_tc_endspecials = u32;
pub const SAVEGAME_EOF: i32 = 0x1d_i32;
pub const VERSIONSIZE: i32 = 16;
pub type C2RustUnnamed_ML_BLOCKMAP = u32;
pub const ML_BLOCKMAP: C2RustUnnamed_ML_BLOCKMAP = 10;
pub const ML_REJECT: C2RustUnnamed_ML_BLOCKMAP = 9;
pub const ML_SECTORS: C2RustUnnamed_ML_BLOCKMAP = 8;
pub const ML_NODES: C2RustUnnamed_ML_BLOCKMAP = 7;
pub const ML_SSECTORS: C2RustUnnamed_ML_BLOCKMAP = 6;
pub const ML_SEGS: C2RustUnnamed_ML_BLOCKMAP = 5;
pub const ML_VERTEXES: C2RustUnnamed_ML_BLOCKMAP = 4;
pub const ML_SIDEDEFS: C2RustUnnamed_ML_BLOCKMAP = 3;
pub const ML_LINEDEFS: C2RustUnnamed_ML_BLOCKMAP = 2;
pub const ML_THINGS: C2RustUnnamed_ML_BLOCKMAP = 1;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapvertex_t {
    pub x: i16,
    pub y: i16,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapsidedef_t {
    pub textureoffset: i16,
    pub rowoffset: i16,
    pub toptexture: [i8; 8],
    pub bottomtexture: [i8; 8],
    pub midtexture: [i8; 8],
    pub sector: i16,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct maplinedef_t {
    pub v1: i16,
    pub v2: i16,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    pub sidenum: [i16; 2],
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapsector_t {
    pub floorheight: i16,
    pub ceilingheight: i16,
    pub floorpic: [i8; 8],
    pub ceilingpic: [i8; 8],
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapsubsector_t {
    pub numsegs: i16,
    pub firstseg: i16,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapseg_t {
    pub v1: i16,
    pub v2: i16,
    pub angle: i16,
    pub linedef: i16,
    pub side: i16,
    pub offset: i16,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapnode_t {
    pub x: i16,
    pub y: i16,
    pub dx: i16,
    pub dy: i16,
    pub bbox: [[i16; 4]; 2],
    pub children: [u16; 2],
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct seg_t {
    pub v1: VertexRef,
    pub v2: VertexRef,
    pub offset: fixed_t,
    pub angle: angle_t,
    pub sidedef: SideRef,
    pub linedef: LineRef,
    pub frontsector: crate::p_setup::SectorRef,
    pub backsector: crate::p_setup::SectorRef,
}
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct node_t {
    pub x: fixed_t,
    pub y: fixed_t,
    pub dx: fixed_t,
    pub dy: fixed_t,
    pub bbox: [[fixed_t; 4]; 2],
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: i32 = 0x8000_i32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct animdef_t {
    pub istexture: i32,
    pub endname: [u8; 9],
    pub startname: [u8; 9],
    pub speed: i32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct button_t {
    pub line: LineRef,
    pub where_0: bwhere_e,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: crate::s_sound::SoundOrigin,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum bwhere_e {
    top = 0,
    middle = 1,
    bottom = 2,
}
impl bwhere_e {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => top,
            1 => middle,
            2 => bottom,
            _ => panic!("invalid bwhere_e: {}", v),
        }
    }
}
pub use bwhere_e::*;
pub const FASTDARK: i32 = 15;
pub const MAXBUTTONS: i32 = 16;
pub const MAXLINEANIMS: i32 = 64;
pub const MAX_ADJOINING_SECTORS: i32 = 20;
pub const DONUT_FLOORHEIGHT_DEFAULT: i32 = 0;
pub const DONUT_FLOORPIC_DEFAULT: i32 = 0x16_i32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct switchlist_t {
    pub name1: [u8; 9],
    pub name2: [u8; 9],
    pub episode: i16,
}
pub const MAXSWITCHES: i32 = 50;
pub const BUTTONTIME: i32 = 35;
pub const INVERSECOLORMAP: i32 = 32;
pub const MAXBOB: i32 = 0x100000_i32;
pub const ANG5: i32 = ANG90 / 18;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct drawseg_s {
    pub curline: SegRef,
    pub x1: i32,
    pub x2: i32,
    pub scale1: fixed_t,
    pub scale2: fixed_t,
    pub scalestep: fixed_t,
    pub silhouette: i32,
    pub bsilheight: fixed_t,
    pub tsilheight: fixed_t,
    /// offsets into `RPlaneState::clipmem` of column 0 (CLIP_NULL for none)
    pub sprtopclip: isize,
    pub sprbottomclip: isize,
    pub maskedtexturecol: isize,
}
pub type drawseg_t = drawseg_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cliprange_t {
    pub first: i32,
    pub last: i32,
}
pub type lighttable_t = byte;
pub type texture_t = texture_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct texture_s {
    pub name: [i8; 8],
    pub width: i16,
    pub height: i16,
    pub index: i32,
    pub next: *mut texture_t,
    pub patchcount: i16,
    pub patches: [texpatch_t; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct texpatch_t {
    pub originx: i16,
    pub originy: i16,
    pub patch: i32,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mappatch_t {
    pub originx: i16,
    pub originy: i16,
    pub patch: i16,
    pub stepdir: i16,
    pub colormap: i16,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct maptexture_t {
    pub name: [i8; 8],
    pub masked: i32,
    pub width: i16,
    pub height: i16,
    pub obsolete: i32,
    pub patchcount: i16,
    pub patches: [mappatch_t; 1],
}
pub const SBARHEIGHT: i32 = 32;
pub const FUZZTABLE: i32 = 50;
pub const FUZZOFF: i32 = 320;
pub const SLOPEBITS: i32 = 11;
pub const DBITS: i32 = FRACBITS - SLOPEBITS;
pub const FIELDOFVIEW: i32 = 2048;
pub const DISTMAP: i32 = 2;
pub const LIGHTLEVELS: i32 = 16;
pub const MAXLIGHTSCALE: i32 = 48;
pub const LIGHTSCALESHIFT: i32 = 12;
pub const MAXLIGHTZ: i32 = 128;
pub const LIGHTZSHIFT: i32 = 20;
pub const NUMCOLORMAPS: i32 = 32;
pub type planefunction_t = Option<fn(&mut GameState, i32, i32) -> ()>;
pub const MAXDRAWSEGS: i32 = 256;
pub const LIGHTSEGSHIFT: i32 = 4;
pub const ANGLETOSKYSHIFT: i32 = 22;
pub const MAXVISPLANES: i32 = 128;
pub const SHRT_MAX: i32 = __SHRT_MAX__;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const SIL_BOTTOM: i32 = 1;
pub const SIL_TOP: i32 = 2;
pub const SIL_BOTH: i32 = 3;
pub const HEIGHTBITS: i32 = 12;
pub const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
pub const __SHRT_MAX__: i32 = 32767;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vissprite_s {
    pub x1: i32,
    pub x2: i32,
    pub gx: fixed_t,
    pub gy: fixed_t,
    pub gz: fixed_t,
    pub gzt: fixed_t,
    pub startfrac: fixed_t,
    pub scale: fixed_t,
    pub xiscale: fixed_t,
    pub texturemid: fixed_t,
    pub patch: i32,
    pub colormap: usize,
    pub mobjflags: i32,
}
pub type vissprite_t = vissprite_s;
pub const FF_FULLBRIGHT: i32 = 0x8000_i32;
pub const MAXVISSPRITES: i32 = 128;
pub const MINZ: i32 = FRACUNIT * 4;
pub const BASEYCENTER: i32 = 100;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct musicinfo_t {
    pub name: &'static str,
    pub lumpnum: i32,
    pub handle: usize,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct channel_t {
    pub sfxinfo: Option<usize>,
    pub origin: crate::s_sound::SoundOrigin,
    pub handle: i32,
}
pub const S_CLIPPING_DIST: i32 = 1200 * FRACUNIT;
pub const S_CLOSE_DIST: i32 = 200 * FRACUNIT;
pub const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> FRACBITS;
pub const S_STEREO_SWING: i32 = 96 * FRACUNIT;
pub const NORM_SEP: i32 = 128;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sha1_context_s {
    pub h0: u32,
    pub h1: u32,
    pub h2: u32,
    pub h3: u32,
    pub h4: u32,
    pub nblocks: u32,
    pub buf: [byte; 64],
    pub count: i32,
}
pub type sha1_context_t = sha1_context_s;
pub const ST_HEIGHT: i32 = 32;
pub const ST_Y: i32 = SCREENHEIGHT - ST_HEIGHT;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum st_stateenum_t {
    AutomapState = 0,
    FirstPersonState = 1,
}
impl st_stateenum_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => AutomapState,
            1 => FirstPersonState,
            _ => panic!("invalid st_stateenum_t: {}", v),
        }
    }
}
pub use st_stateenum_t::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum st_chatstateenum_t {
    StartChatState = 0,
}
impl st_chatstateenum_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => StartChatState,
            _ => panic!("invalid st_chatstateenum_t: {}", v),
        }
    }
}
pub use st_chatstateenum_t::*;
pub type load_callback_t = Option<fn(&mut GameState, &str, *mut *mut patch_t) -> ()>;
pub const DEH_DEFAULT_GOD_MODE_HEALTH: i32 = 100;
pub const DEH_DEFAULT_IDFA_ARMOR: i32 = 200;
pub const DEH_DEFAULT_IDFA_ARMOR_CLASS: i32 = 2;
pub const DEH_DEFAULT_IDKFA_ARMOR: i32 = 200;
pub const DEH_DEFAULT_IDKFA_ARMOR_CLASS: i32 = 2;
pub const deh_god_mode_health: i32 = DEH_DEFAULT_GOD_MODE_HEALTH;
pub const deh_idfa_armor: i32 = DEH_DEFAULT_IDFA_ARMOR;
pub const deh_idfa_armor_class: i32 = DEH_DEFAULT_IDFA_ARMOR_CLASS;
pub const deh_idkfa_armor: i32 = DEH_DEFAULT_IDKFA_ARMOR;
pub const deh_idkfa_armor_class: i32 = DEH_DEFAULT_IDKFA_ARMOR_CLASS;
pub const ST_WIDTH: i32 = SCREENWIDTH;
pub const STARTREDPALS: i32 = 1;
pub const STARTBONUSPALS: i32 = 9;
pub const NUMREDPALS: i32 = 8;
pub const NUMBONUSPALS: i32 = 4;
pub const RADIATIONPAL: i32 = 13;
pub const ST_X: i32 = 0;
pub const ST_FX: i32 = 143;
pub const ST_NUMPAINFACES: i32 = 5;
pub const ST_NUMSTRAIGHTFACES: i32 = 3;
pub const ST_NUMTURNFACES: i32 = 2;
pub const ST_NUMSPECIALFACES: i32 = 3;
pub const ST_FACESTRIDE: i32 = ST_NUMSTRAIGHTFACES + ST_NUMTURNFACES + ST_NUMSPECIALFACES;
pub const ST_TURNOFFSET: i32 = 3;
pub const ST_OUCHOFFSET: i32 = ST_TURNOFFSET + ST_NUMTURNFACES;
pub const ST_EVILGRINOFFSET: i32 = ST_OUCHOFFSET + 1;
pub const ST_RAMPAGEOFFSET: i32 = ST_EVILGRINOFFSET + 1;
pub const ST_GODFACE: i32 = ST_NUMPAINFACES * ST_FACESTRIDE;
pub const ST_DEADFACE: i32 = ST_GODFACE + 1;
pub const ST_FACESX: i32 = 143;
pub const ST_FACESY: i32 = 168;
pub const ST_EVILGRINCOUNT: i32 = 2 * TICRATE;
pub const ST_STRAIGHTFACECOUNT: i32 = TICRATE / 2;
pub const ST_TURNCOUNT: i32 = TICRATE;
pub const ST_RAMPAGEDELAY: i32 = 2 * TICRATE;
pub const ST_MUCHPAIN: i32 = 20;
pub const ST_AMMOWIDTH: i32 = 3;
pub const ST_AMMOX: i32 = 44;
pub const ST_AMMOY: i32 = 171;
pub const ST_HEALTHX: i32 = 90;
pub const ST_HEALTHY: i32 = 171;
pub const ST_ARMSX: i32 = 111;
pub const ST_ARMSY: i32 = 172;
pub const ST_ARMSBGX: i32 = 104;
pub const ST_ARMSBGY: i32 = 168;
pub const ST_ARMSXSPACE: i32 = 12;
pub const ST_ARMSYSPACE: i32 = 10;
pub const ST_FRAGSX: i32 = 138;
pub const ST_FRAGSY: i32 = 171;
pub const ST_FRAGSWIDTH: i32 = 2;
pub const ST_ARMORX: i32 = 221;
pub const ST_ARMORY: i32 = 171;
pub const ST_KEY0X: i32 = 239;
pub const ST_KEY0Y: i32 = 171;
pub const ST_KEY1X: i32 = 239;
pub const ST_KEY1Y: i32 = 181;
pub const ST_KEY2X: i32 = 239;
pub const ST_KEY2Y: i32 = 191;
pub const ST_AMMO0WIDTH: i32 = 3;
pub const ST_AMMO0X: i32 = 288;
pub const ST_AMMO0Y: i32 = 173;
pub const ST_AMMO1WIDTH: i32 = ST_AMMO0WIDTH;
pub const ST_AMMO1X: i32 = 288;
pub const ST_AMMO1Y: i32 = 179;
pub const ST_AMMO2WIDTH: i32 = ST_AMMO0WIDTH;
pub const ST_AMMO2X: i32 = 288;
pub const ST_AMMO2Y: i32 = 191;
pub const ST_AMMO3WIDTH: i32 = ST_AMMO0WIDTH;
pub const ST_AMMO3X: i32 = 288;
pub const ST_AMMO3Y: i32 = 185;
pub const ST_MAXAMMO0WIDTH: i32 = 3;
pub const ST_MAXAMMO0X: i32 = 314;
pub const ST_MAXAMMO0Y: i32 = 173;
pub const ST_MAXAMMO1WIDTH: i32 = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO1X: i32 = 314;
pub const ST_MAXAMMO1Y: i32 = 179;
pub const ST_MAXAMMO2WIDTH: i32 = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO2X: i32 = 314;
pub const ST_MAXAMMO2Y: i32 = 191;
pub const ST_MAXAMMO3WIDTH: i32 = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO3X: i32 = 314;
pub const ST_MAXAMMO3Y: i32 = 185;
pub const MAX_CAPTURES: i32 = 32;
pub const SLOPERANGE: i32 = 2048;
pub type vpatchclipfunc_t = Option<fn(&mut GameState, *mut patch_t, i32, i32) -> bool>;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct pcx_t {
    pub manufacturer: i8,
    pub version: i8,
    pub encoding: i8,
    pub bits_per_pixel: i8,
    pub xmin: u16,
    pub ymin: u16,
    pub xmax: u16,
    pub ymax: u16,
    pub hres: u16,
    pub vres: u16,
    pub palette: [u8; 48],
    pub reserved: i8,
    pub color_planes: i8,
    pub bytes_per_line: u16,
    pub palette_type: u16,
    pub filler: [i8; 58],
    pub data: u8,
}
pub const MOUSE_SPEED_BOX_WIDTH: i32 = 120;
pub const MOUSE_SPEED_BOX_HEIGHT: i32 = 9;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct filelump_t {
    pub filepos: i32,
    pub size: i32,
    pub name: [i8; 8],
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct wadinfo_t {
    pub identification: [i8; 4],
    pub numlumps: i32,
    pub infotableofs: i32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3b60098b {
    pub mission: GameMission_t,
    pub lumpname: &'static str,
}
pub const PROGRAM_PREFIX: &str = "doomgeneric";
pub type stateenum_t = i32;
pub const ShowNextLoc: stateenum_t = 1;
pub const StatCount: stateenum_t = 0;
pub const NoState: stateenum_t = -1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct point_t {
    pub x: i32,
    pub y: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u32)]
#[allow(non_camel_case_types)]
pub enum animenum_t {
    ANIM_ALWAYS = 0,
    ANIM_RANDOM = 1,
    ANIM_LEVEL = 2,
}
impl animenum_t {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ANIM_ALWAYS,
            1 => ANIM_RANDOM,
            2 => ANIM_LEVEL,
            _ => panic!("invalid animenum_t: {}", v),
        }
    }
}
pub use animenum_t::*;
pub const NUMMAPS: i32 = 9;
pub const WI_TITLEY: i32 = 2;
pub const WI_SPACINGY: i32 = 33;
pub const SP_STATSX: i32 = 50;
pub const SP_STATSY: i32 = 50;
pub const SP_TIMEX: i32 = 16;
pub const SP_TIMEY: i32 = SCREENHEIGHT - 32;
pub const NG_STATSY: i32 = 50;
pub const NG_SPACINGX: i32 = 64;
pub const DM_MATRIXX: i32 = 42;
pub const DM_MATRIXY: i32 = 68;
pub const DM_SPACINGX: i32 = 40;
pub const DM_TOTALSX: i32 = 269;
pub const DM_KILLERSX: i32 = 10;
pub const DM_KILLERSY: i32 = 100;
pub const DM_VICTIMSX: i32 = 5;
pub const DM_VICTIMSY: i32 = 50;
pub const SHOWNEXTLOCDELAY: i32 = 4;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct memzone_t {
    pub size: i32,
    pub blocklist: memblock_t,
    pub rover: *mut memblock_t,
}
pub type memblock_t = memblock_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct memblock_s {
    pub size: i32,
    pub user: *mut *mut ::core::ffi::c_void,
    pub tag: i32,
    pub id: i32,
    pub next: *mut memblock_s,
    pub prev: *mut memblock_s,
}
pub const MEM_ALIGN: usize = ::core::mem::size_of::<*mut ::core::ffi::c_void>();
pub const ZONEID: i32 = 0x1d4a11_i32;
pub const MINFRAGMENT: i32 = 64;
