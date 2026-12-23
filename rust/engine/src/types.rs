//! Shared type definitions and Doom domain aliases (Fixed, Angle, byte, ...).
pub use crate::fixed::Angle;
pub use crate::fixed::{Fixed, FRACBITS, FRACUNIT};
use crate::game::GameState;
use crate::prelude::*;
use serde::{Deserialize, Serialize};
pub type Byte = u8;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Weapontype {
    WpFist = 0,
    WpPistol = 1,
    WpShotgun = 2,
    WpChaingun = 3,
    WpMissile = 4,
    WpPlasma = 5,
    WpBfg = 6,
    WpChainsaw = 7,
    WpSupershotgun = 8,
    NUMWEAPONS = 9,
    WpNochange = 10,
}
impl Weapontype {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => WpFist,
            1 => WpPistol,
            2 => WpShotgun,
            3 => WpChaingun,
            4 => WpMissile,
            5 => WpPlasma,
            6 => WpBfg,
            7 => WpChainsaw,
            8 => WpSupershotgun,
            9 => NUMWEAPONS,
            10 => WpNochange,
            _ => panic!("invalid weapontype_t: {}", v),
        }
    }
}
pub use Weapontype::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Powertype {
    PwInvulnerability = 0,
    PwStrength = 1,
    PwInvisibility = 2,
    PwIronfeet = 3,
    PwAllmap = 4,
    PwInfrared = 5,
    NUMPOWERS = 6,
}
impl Powertype {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => PwInvulnerability,
            1 => PwStrength,
            2 => PwInvisibility,
            3 => PwIronfeet,
            4 => PwAllmap,
            5 => PwInfrared,
            6 => NUMPOWERS,
            _ => panic!("invalid powertype_t: {}", v),
        }
    }
}
pub use Powertype::*;
/// An input event. Keys are Doom key codes (`KEY_*`, or the ASCII code of a letter or digit).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Event {
    /// `typed` is the character the key produces, with shift applied.
    KeyDown {
        key: u8,
        typed: u8,
    },
    KeyUp {
        key: u8,
    },
    #[allow(dead_code)] // no front end reports it yet
    Mouse {
        buttons: u32,
        dx: i32,
        dy: i32,
    },
    #[allow(dead_code)] // no front end reports it yet
    Joystick {
        buttons: u32,
        x: i32,
        y: i32,
        strafe: i32,
    },
    /// The window was closed.
    Quit,
    /// The automap opened (tells the status bar).
    AutomapEntered,
}
#[derive(Copy, Clone)]
pub struct Cheatseq {
    pub sequence: [u8; 25],
    pub sequence_len: usize,
    pub parameter_chars: i32,
    pub chars_read: usize,
    pub param_chars_read: i32,
    pub parameter_buf: [u8; 5],
}

#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct ThinkerState {
    /// `degenmobj_t`/`mobj_t` prefix layout stay identical.
    /// Set by `remove_mobj`: the mobj is freed when `run_thinkers` reaches it (C: function == -1).
    pub removed: u32,
    /// Index of this mobj in the arena `g.world.thinkers.mobjs` (see `MobjRef`).
    pub id: u32,
}
pub use crate::g_game::PlayerRef;
pub use crate::info::{InfoRef, StateRef};
pub use crate::p_setup::{LineRef, SectorRef, SegRef, SideRef, SubsectorRef, VertexRef};
pub use crate::p_tick::{MobjRef, SpecialRef};
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Mapthing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_0: i16,
    pub options: i16,
}
pub type Spritenum = usize;
pub const SPR_TLP2: Spritenum = 137;
pub const SPR_TLMP: Spritenum = 136;
pub const SPR_BRS1: Spritenum = 135;
pub const SPR_POB2: Spritenum = 134;
pub const SPR_POB1: Spritenum = 133;
pub const SPR_HDB6: Spritenum = 132;
pub const SPR_HDB5: Spritenum = 131;
pub const SPR_HDB4: Spritenum = 130;
pub const SPR_HDB3: Spritenum = 129;
pub const SPR_HDB2: Spritenum = 128;
pub const SPR_HDB1: Spritenum = 127;
pub const SPR_SMRT: Spritenum = 126;
pub const SPR_SMGT: Spritenum = 125;
pub const SPR_SMBT: Spritenum = 124;
pub const SPR_TRED: Spritenum = 123;
pub const SPR_TGRN: Spritenum = 122;
pub const SPR_TBLU: Spritenum = 121;
pub const SPR_COL5: Spritenum = 120;
pub const SPR_FSKU: Spritenum = 119;
pub const SPR_CEYE: Spritenum = 118;
pub const SPR_ELEC: Spritenum = 117;
pub const SPR_TRE2: Spritenum = 116;
pub const SPR_TRE1: Spritenum = 115;
pub const SPR_COL6: Spritenum = 114;
pub const SPR_CBRA: Spritenum = 113;
pub const SPR_CAND: Spritenum = 112;
pub const SPR_COL4: Spritenum = 111;
pub const SPR_COL3: Spritenum = 110;
pub const SPR_COL2: Spritenum = 109;
pub const SPR_COL1: Spritenum = 108;
pub const SPR_SMIT: Spritenum = 107;
pub const SPR_GOR5: Spritenum = 106;
pub const SPR_GOR4: Spritenum = 105;
pub const SPR_GOR3: Spritenum = 104;
pub const SPR_GOR2: Spritenum = 103;
pub const SPR_POL6: Spritenum = 102;
pub const SPR_POL1: Spritenum = 101;
pub const SPR_POL3: Spritenum = 100;
pub const SPR_POL4: Spritenum = 99;
pub const SPR_POL5: Spritenum = 98;
pub const SPR_POL2: Spritenum = 97;
pub const SPR_GOR1: Spritenum = 96;
pub const SPR_SMT2: Spritenum = 95;
pub const SPR_COLU: Spritenum = 94;
pub const SPR_SGN2: Spritenum = 93;
pub const SPR_SHOT: Spritenum = 92;
pub const SPR_PLAS: Spritenum = 91;
pub const SPR_LAUN: Spritenum = 90;
pub const SPR_CSAW: Spritenum = 89;
pub const SPR_MGUN: Spritenum = 88;
pub const SPR_BFUG: Spritenum = 87;
pub const SPR_BPAK: Spritenum = 86;
pub const SPR_SBOX: Spritenum = 85;
pub const SPR_SHEL: Spritenum = 84;
pub const SPR_CELP: Spritenum = 83;
pub const SPR_CELL: Spritenum = 82;
pub const SPR_BROK: Spritenum = 81;
pub const SPR_ROCK: Spritenum = 80;
pub const SPR_AMMO: Spritenum = 79;
pub const SPR_CLIP: Spritenum = 78;
pub const SPR_PVIS: Spritenum = 77;
pub const SPR_PMAP: Spritenum = 76;
pub const SPR_SUIT: Spritenum = 75;
pub const SPR_MEGA: Spritenum = 74;
pub const SPR_PINS: Spritenum = 73;
pub const SPR_PSTR: Spritenum = 72;
pub const SPR_PINV: Spritenum = 71;
pub const SPR_SOUL: Spritenum = 70;
pub const SPR_MEDI: Spritenum = 69;
pub const SPR_STIM: Spritenum = 68;
pub const SPR_YSKU: Spritenum = 67;
pub const SPR_RSKU: Spritenum = 66;
pub const SPR_BSKU: Spritenum = 65;
pub const SPR_YKEY: Spritenum = 64;
pub const SPR_RKEY: Spritenum = 63;
pub const SPR_BKEY: Spritenum = 62;
pub const SPR_BON2: Spritenum = 61;
pub const SPR_BON1: Spritenum = 60;
pub const SPR_FCAN: Spritenum = 59;
pub const SPR_BEXP: Spritenum = 58;
pub const SPR_BAR1: Spritenum = 57;
pub const SPR_ARM2: Spritenum = 56;
pub const SPR_ARM1: Spritenum = 55;
pub const SPR_BOSF: Spritenum = 54;
pub const SPR_BBRN: Spritenum = 53;
pub const SPR_KEEN: Spritenum = 52;
pub const SPR_SSWV: Spritenum = 51;
pub const SPR_PAIN: Spritenum = 50;
pub const SPR_CYBR: Spritenum = 49;
pub const SPR_APBX: Spritenum = 48;
pub const SPR_APLS: Spritenum = 47;
pub const SPR_BSPI: Spritenum = 46;
pub const SPR_SPID: Spritenum = 45;
pub const SPR_SKUL: Spritenum = 44;
pub const SPR_BOS2: Spritenum = 43;
pub const SPR_BOSS: Spritenum = 42;
pub const SPR_BAL7: Spritenum = 41;
pub const SPR_HEAD: Spritenum = 40;
pub const SPR_SARG: Spritenum = 39;
pub const SPR_CPOS: Spritenum = 38;
pub const SPR_FATT: Spritenum = 37;
pub const SPR_MANF: Spritenum = 36;
pub const SPR_SKEL: Spritenum = 35;
pub const SPR_FBXP: Spritenum = 34;
pub const SPR_FATB: Spritenum = 33;
pub const SPR_FIRE: Spritenum = 32;
pub const SPR_VILE: Spritenum = 31;
pub const SPR_SPOS: Spritenum = 30;
pub const SPR_POSS: Spritenum = 29;
pub const SPR_PLAY: Spritenum = 28;
pub const SPR_IFOG: Spritenum = 27;
pub const SPR_TFOG: Spritenum = 26;
pub const SPR_BFE2: Spritenum = 25;
pub const SPR_BFE1: Spritenum = 24;
pub const SPR_BFS1: Spritenum = 23;
pub const SPR_MISL: Spritenum = 22;
pub const SPR_PLSE: Spritenum = 21;
pub const SPR_PLSS: Spritenum = 20;
pub const SPR_BAL2: Spritenum = 19;
pub const SPR_BAL1: Spritenum = 18;
pub const SPR_PUFF: Spritenum = 17;
pub const SPR_BLUD: Spritenum = 16;
pub const SPR_BFGF: Spritenum = 15;
pub const SPR_BFGG: Spritenum = 14;
pub const SPR_PLSF: Spritenum = 13;
pub const SPR_PLSG: Spritenum = 12;
pub const SPR_SAWG: Spritenum = 11;
pub const SPR_MISF: Spritenum = 10;
pub const SPR_MISG: Spritenum = 9;
pub const SPR_CHGF: Spritenum = 8;
pub const SPR_CHGG: Spritenum = 7;
pub const SPR_SHT2: Spritenum = 6;
pub const SPR_SHTF: Spritenum = 5;
pub const SPR_PISF: Spritenum = 4;
pub const SPR_PISG: Spritenum = 3;
pub const SPR_PUNG: Spritenum = 2;
pub const SPR_SHTG: Spritenum = 1;
pub const SPR_TROO: Spritenum = 0;
pub type Statenum = usize;
pub const S_TECH2LAMP4: Statenum = 966;
pub const S_TECH2LAMP3: Statenum = 965;
pub const S_TECH2LAMP2: Statenum = 964;
pub const S_TECH2LAMP: Statenum = 963;
pub const S_TECHLAMP4: Statenum = 962;
pub const S_TECHLAMP3: Statenum = 961;
pub const S_TECHLAMP2: Statenum = 960;
pub const S_TECHLAMP: Statenum = 959;
pub const S_BRAINSTEM: Statenum = 958;
pub const S_SMALLPOOL: Statenum = 957;
pub const S_COLONGIBS: Statenum = 956;
pub const S_HANGTNOBRAIN: Statenum = 955;
pub const S_HANGTLOOKUP: Statenum = 954;
pub const S_HANGTSKULL: Statenum = 953;
pub const S_HANGTLOOKDN: Statenum = 952;
pub const S_HANGBNOBRAIN: Statenum = 951;
pub const S_HANGNOGUTS: Statenum = 950;
pub const S_RTORCHSHRT4: Statenum = 949;
pub const S_RTORCHSHRT3: Statenum = 948;
pub const S_RTORCHSHRT2: Statenum = 947;
pub const S_RTORCHSHRT: Statenum = 946;
pub const S_GTORCHSHRT4: Statenum = 945;
pub const S_GTORCHSHRT3: Statenum = 944;
pub const S_GTORCHSHRT2: Statenum = 943;
pub const S_GTORCHSHRT: Statenum = 942;
pub const S_BTORCHSHRT4: Statenum = 941;
pub const S_BTORCHSHRT3: Statenum = 940;
pub const S_BTORCHSHRT2: Statenum = 939;
pub const S_BTORCHSHRT: Statenum = 938;
pub const S_REDTORCH4: Statenum = 937;
pub const S_REDTORCH3: Statenum = 936;
pub const S_REDTORCH2: Statenum = 935;
pub const S_REDTORCH: Statenum = 934;
pub const S_GREENTORCH4: Statenum = 933;
pub const S_GREENTORCH3: Statenum = 932;
pub const S_GREENTORCH2: Statenum = 931;
pub const S_GREENTORCH: Statenum = 930;
pub const S_BLUETORCH4: Statenum = 929;
pub const S_BLUETORCH3: Statenum = 928;
pub const S_BLUETORCH2: Statenum = 927;
pub const S_BLUETORCH: Statenum = 926;
pub const S_HEARTCOL2: Statenum = 925;
pub const S_HEARTCOL: Statenum = 924;
pub const S_FLOATSKULL3: Statenum = 923;
pub const S_FLOATSKULL2: Statenum = 922;
pub const S_FLOATSKULL: Statenum = 921;
pub const S_EVILEYE4: Statenum = 920;
pub const S_EVILEYE3: Statenum = 919;
pub const S_EVILEYE2: Statenum = 918;
pub const S_EVILEYE: Statenum = 917;
pub const S_TECHPILLAR: Statenum = 916;
pub const S_BIGTREE: Statenum = 915;
pub const S_TORCHTREE: Statenum = 914;
pub const S_SKULLCOL: Statenum = 913;
pub const S_CANDELABRA: Statenum = 912;
pub const S_CANDLESTIK: Statenum = 911;
pub const S_SHRTREDCOL: Statenum = 910;
pub const S_TALLREDCOL: Statenum = 909;
pub const S_SHRTGRNCOL: Statenum = 908;
pub const S_TALLGRNCOL: Statenum = 907;
pub const S_STALAGTITE: Statenum = 906;
pub const S_MEAT5: Statenum = 905;
pub const S_MEAT4: Statenum = 904;
pub const S_MEAT3: Statenum = 903;
pub const S_MEAT2: Statenum = 902;
pub const S_LIVESTICK2: Statenum = 901;
pub const S_LIVESTICK: Statenum = 900;
pub const S_DEADSTICK: Statenum = 899;
pub const S_HEADCANDLES2: Statenum = 898;
pub const S_HEADCANDLES: Statenum = 897;
pub const S_HEADONASTICK: Statenum = 896;
pub const S_GIBS: Statenum = 895;
pub const S_HEADSONSTICK: Statenum = 894;
pub const S_BLOODYTWITCH4: Statenum = 891;
pub const S_BLOODYTWITCH3: Statenum = 890;
pub const S_BLOODYTWITCH2: Statenum = 889;
pub const S_BLOODYTWITCH: Statenum = 888;
pub const S_COLU: Statenum = 886;
pub const S_SHOT2: Statenum = 885;
pub const S_SHOT: Statenum = 884;
pub const S_PLAS: Statenum = 883;
pub const S_LAUN: Statenum = 882;
pub const S_CSAW: Statenum = 881;
pub const S_MGUN: Statenum = 880;
pub const S_BFUG: Statenum = 879;
pub const S_BPAK: Statenum = 878;
pub const S_SBOX: Statenum = 877;
pub const S_SHEL: Statenum = 876;
pub const S_CELP: Statenum = 875;
pub const S_CELL: Statenum = 874;
pub const S_BROK: Statenum = 873;
pub const S_ROCK: Statenum = 872;
pub const S_AMMO: Statenum = 871;
pub const S_CLIP: Statenum = 870;
pub const S_PVIS2: Statenum = 869;
pub const S_PVIS: Statenum = 868;
pub const S_PMAP6: Statenum = 867;
pub const S_PMAP5: Statenum = 866;
pub const S_PMAP4: Statenum = 865;
pub const S_PMAP3: Statenum = 864;
pub const S_PMAP2: Statenum = 863;
pub const S_PMAP: Statenum = 862;
pub const S_SUIT: Statenum = 861;
pub const S_MEGA4: Statenum = 860;
pub const S_MEGA3: Statenum = 859;
pub const S_MEGA2: Statenum = 858;
pub const S_MEGA: Statenum = 857;
pub const S_PINS4: Statenum = 856;
pub const S_PINS3: Statenum = 855;
pub const S_PINS2: Statenum = 854;
pub const S_PINS: Statenum = 853;
pub const S_PSTR: Statenum = 852;
pub const S_PINV4: Statenum = 851;
pub const S_PINV3: Statenum = 850;
pub const S_PINV2: Statenum = 849;
pub const S_PINV: Statenum = 848;
pub const S_SOUL6: Statenum = 847;
pub const S_SOUL5: Statenum = 846;
pub const S_SOUL4: Statenum = 845;
pub const S_SOUL3: Statenum = 844;
pub const S_SOUL2: Statenum = 843;
pub const S_SOUL: Statenum = 842;
pub const S_MEDI: Statenum = 841;
pub const S_STIM: Statenum = 840;
pub const S_YSKULL2: Statenum = 839;
pub const S_YSKULL: Statenum = 838;
pub const S_RSKULL2: Statenum = 837;
pub const S_RSKULL: Statenum = 836;
pub const S_BSKULL2: Statenum = 835;
pub const S_BSKULL: Statenum = 834;
pub const S_YKEY2: Statenum = 833;
pub const S_YKEY: Statenum = 832;
pub const S_RKEY2: Statenum = 831;
pub const S_RKEY: Statenum = 830;
pub const S_BKEY2: Statenum = 829;
pub const S_BKEY: Statenum = 828;
pub const S_BON2E: Statenum = 827;
pub const S_BON2D: Statenum = 826;
pub const S_BON2C: Statenum = 825;
pub const S_BON2B: Statenum = 824;
pub const S_BON2A: Statenum = 823;
pub const S_BON2: Statenum = 822;
pub const S_BON1E: Statenum = 821;
pub const S_BON1D: Statenum = 820;
pub const S_BON1C: Statenum = 819;
pub const S_BON1B: Statenum = 818;
pub const S_BON1A: Statenum = 817;
pub const S_BON1: Statenum = 816;
pub const S_BBAR3: Statenum = 815;
pub const S_BBAR2: Statenum = 814;
pub const S_BBAR1: Statenum = 813;
pub const S_BEXP5: Statenum = 812;
pub const S_BEXP4: Statenum = 811;
pub const S_BEXP3: Statenum = 810;
pub const S_BEXP2: Statenum = 809;
pub const S_BEXP: Statenum = 808;
pub const S_BAR2: Statenum = 807;
pub const S_BAR1: Statenum = 806;
pub const S_ARM2A: Statenum = 805;
pub const S_ARM2: Statenum = 804;
pub const S_ARM1A: Statenum = 803;
pub const S_ARM1: Statenum = 802;
pub const S_BRAINEXPLODE3: Statenum = 801;
pub const S_BRAINEXPLODE2: Statenum = 800;
pub const S_BRAINEXPLODE1: Statenum = 799;
pub const S_SPAWNFIRE8: Statenum = 798;
pub const S_SPAWNFIRE7: Statenum = 797;
pub const S_SPAWNFIRE6: Statenum = 796;
pub const S_SPAWNFIRE5: Statenum = 795;
pub const S_SPAWNFIRE4: Statenum = 794;
pub const S_SPAWNFIRE3: Statenum = 793;
pub const S_SPAWNFIRE2: Statenum = 792;
pub const S_SPAWNFIRE1: Statenum = 791;
pub const S_SPAWN4: Statenum = 790;
pub const S_SPAWN3: Statenum = 789;
pub const S_SPAWN2: Statenum = 788;
pub const S_SPAWN1: Statenum = 787;
pub const S_BRAINEYE1: Statenum = 786;
pub const S_BRAINEYESEE: Statenum = 785;
pub const S_BRAINEYE: Statenum = 784;
pub const S_BRAIN_DIE4: Statenum = 783;
pub const S_BRAIN_DIE3: Statenum = 782;
pub const S_BRAIN_DIE2: Statenum = 781;
pub const S_BRAIN_DIE1: Statenum = 780;
pub const S_BRAIN_PAIN: Statenum = 779;
pub const S_BRAIN: Statenum = 778;
pub const S_KEENPAIN2: Statenum = 777;
pub const S_KEENPAIN: Statenum = 776;
pub const S_COMMKEEN12: Statenum = 775;
pub const S_COMMKEEN11: Statenum = 774;
pub const S_COMMKEEN10: Statenum = 773;
pub const S_COMMKEEN9: Statenum = 772;
pub const S_COMMKEEN8: Statenum = 771;
pub const S_COMMKEEN7: Statenum = 770;
pub const S_COMMKEEN6: Statenum = 769;
pub const S_COMMKEEN5: Statenum = 768;
pub const S_COMMKEEN4: Statenum = 767;
pub const S_COMMKEEN3: Statenum = 766;
pub const S_COMMKEEN2: Statenum = 765;
pub const S_COMMKEEN: Statenum = 764;
pub const S_KEENSTND: Statenum = 763;
pub const S_SSWV_RAISE5: Statenum = 762;
pub const S_SSWV_RAISE4: Statenum = 761;
pub const S_SSWV_RAISE3: Statenum = 760;
pub const S_SSWV_RAISE2: Statenum = 759;
pub const S_SSWV_RAISE1: Statenum = 758;
pub const S_SSWV_XDIE9: Statenum = 757;
pub const S_SSWV_XDIE8: Statenum = 756;
pub const S_SSWV_XDIE7: Statenum = 755;
pub const S_SSWV_XDIE6: Statenum = 754;
pub const S_SSWV_XDIE5: Statenum = 753;
pub const S_SSWV_XDIE4: Statenum = 752;
pub const S_SSWV_XDIE3: Statenum = 751;
pub const S_SSWV_XDIE2: Statenum = 750;
pub const S_SSWV_XDIE1: Statenum = 749;
pub const S_SSWV_DIE5: Statenum = 748;
pub const S_SSWV_DIE4: Statenum = 747;
pub const S_SSWV_DIE3: Statenum = 746;
pub const S_SSWV_DIE2: Statenum = 745;
pub const S_SSWV_DIE1: Statenum = 744;
pub const S_SSWV_PAIN2: Statenum = 743;
pub const S_SSWV_PAIN: Statenum = 742;
pub const S_SSWV_ATK6: Statenum = 741;
pub const S_SSWV_ATK5: Statenum = 740;
pub const S_SSWV_ATK4: Statenum = 739;
pub const S_SSWV_ATK3: Statenum = 738;
pub const S_SSWV_ATK2: Statenum = 737;
pub const S_SSWV_ATK1: Statenum = 736;
pub const S_SSWV_RUN8: Statenum = 735;
pub const S_SSWV_RUN7: Statenum = 734;
pub const S_SSWV_RUN6: Statenum = 733;
pub const S_SSWV_RUN5: Statenum = 732;
pub const S_SSWV_RUN4: Statenum = 731;
pub const S_SSWV_RUN3: Statenum = 730;
pub const S_SSWV_RUN2: Statenum = 729;
pub const S_SSWV_RUN1: Statenum = 728;
pub const S_SSWV_STND2: Statenum = 727;
pub const S_SSWV_STND: Statenum = 726;
pub const S_PAIN_RAISE6: Statenum = 725;
pub const S_PAIN_RAISE5: Statenum = 724;
pub const S_PAIN_RAISE4: Statenum = 723;
pub const S_PAIN_RAISE3: Statenum = 722;
pub const S_PAIN_RAISE2: Statenum = 721;
pub const S_PAIN_RAISE1: Statenum = 720;
pub const S_PAIN_DIE6: Statenum = 719;
pub const S_PAIN_DIE5: Statenum = 718;
pub const S_PAIN_DIE4: Statenum = 717;
pub const S_PAIN_DIE3: Statenum = 716;
pub const S_PAIN_DIE2: Statenum = 715;
pub const S_PAIN_DIE1: Statenum = 714;
pub const S_PAIN_PAIN2: Statenum = 713;
pub const S_PAIN_PAIN: Statenum = 712;
pub const S_PAIN_ATK4: Statenum = 711;
pub const S_PAIN_ATK3: Statenum = 710;
pub const S_PAIN_ATK2: Statenum = 709;
pub const S_PAIN_ATK1: Statenum = 708;
pub const S_PAIN_RUN6: Statenum = 707;
pub const S_PAIN_RUN5: Statenum = 706;
pub const S_PAIN_RUN4: Statenum = 705;
pub const S_PAIN_RUN3: Statenum = 704;
pub const S_PAIN_RUN2: Statenum = 703;
pub const S_PAIN_RUN1: Statenum = 702;
pub const S_PAIN_STND: Statenum = 701;
pub const S_CYBER_DIE10: Statenum = 700;
pub const S_CYBER_DIE9: Statenum = 699;
pub const S_CYBER_DIE8: Statenum = 698;
pub const S_CYBER_DIE7: Statenum = 697;
pub const S_CYBER_DIE6: Statenum = 696;
pub const S_CYBER_DIE5: Statenum = 695;
pub const S_CYBER_DIE4: Statenum = 694;
pub const S_CYBER_DIE3: Statenum = 693;
pub const S_CYBER_DIE2: Statenum = 692;
pub const S_CYBER_DIE1: Statenum = 691;
pub const S_CYBER_PAIN: Statenum = 690;
pub const S_CYBER_ATK6: Statenum = 689;
pub const S_CYBER_ATK5: Statenum = 688;
pub const S_CYBER_ATK4: Statenum = 687;
pub const S_CYBER_ATK3: Statenum = 686;
pub const S_CYBER_ATK2: Statenum = 685;
pub const S_CYBER_ATK1: Statenum = 684;
pub const S_CYBER_RUN8: Statenum = 683;
pub const S_CYBER_RUN7: Statenum = 682;
pub const S_CYBER_RUN6: Statenum = 681;
pub const S_CYBER_RUN5: Statenum = 680;
pub const S_CYBER_RUN4: Statenum = 679;
pub const S_CYBER_RUN3: Statenum = 678;
pub const S_CYBER_RUN2: Statenum = 677;
pub const S_CYBER_RUN1: Statenum = 676;
pub const S_CYBER_STND2: Statenum = 675;
pub const S_CYBER_STND: Statenum = 674;
pub const S_ARACH_PLEX5: Statenum = 673;
pub const S_ARACH_PLEX4: Statenum = 672;
pub const S_ARACH_PLEX3: Statenum = 671;
pub const S_ARACH_PLEX2: Statenum = 670;
pub const S_ARACH_PLEX: Statenum = 669;
pub const S_ARACH_PLAZ2: Statenum = 668;
pub const S_ARACH_PLAZ: Statenum = 667;
pub const S_BSPI_RAISE7: Statenum = 666;
pub const S_BSPI_RAISE6: Statenum = 665;
pub const S_BSPI_RAISE5: Statenum = 664;
pub const S_BSPI_RAISE4: Statenum = 663;
pub const S_BSPI_RAISE3: Statenum = 662;
pub const S_BSPI_RAISE2: Statenum = 661;
pub const S_BSPI_RAISE1: Statenum = 660;
pub const S_BSPI_DIE7: Statenum = 659;
pub const S_BSPI_DIE6: Statenum = 658;
pub const S_BSPI_DIE5: Statenum = 657;
pub const S_BSPI_DIE4: Statenum = 656;
pub const S_BSPI_DIE3: Statenum = 655;
pub const S_BSPI_DIE2: Statenum = 654;
pub const S_BSPI_DIE1: Statenum = 653;
pub const S_BSPI_PAIN2: Statenum = 652;
pub const S_BSPI_PAIN: Statenum = 651;
pub const S_BSPI_ATK4: Statenum = 650;
pub const S_BSPI_ATK3: Statenum = 649;
pub const S_BSPI_ATK2: Statenum = 648;
pub const S_BSPI_ATK1: Statenum = 647;
pub const S_BSPI_RUN12: Statenum = 646;
pub const S_BSPI_RUN11: Statenum = 645;
pub const S_BSPI_RUN10: Statenum = 644;
pub const S_BSPI_RUN9: Statenum = 643;
pub const S_BSPI_RUN8: Statenum = 642;
pub const S_BSPI_RUN7: Statenum = 641;
pub const S_BSPI_RUN6: Statenum = 640;
pub const S_BSPI_RUN5: Statenum = 639;
pub const S_BSPI_RUN4: Statenum = 638;
pub const S_BSPI_RUN3: Statenum = 637;
pub const S_BSPI_RUN2: Statenum = 636;
pub const S_BSPI_RUN1: Statenum = 635;
pub const S_BSPI_SIGHT: Statenum = 634;
pub const S_BSPI_STND2: Statenum = 633;
pub const S_BSPI_STND: Statenum = 632;
pub const S_SPID_DIE11: Statenum = 631;
pub const S_SPID_DIE10: Statenum = 630;
pub const S_SPID_DIE9: Statenum = 629;
pub const S_SPID_DIE8: Statenum = 628;
pub const S_SPID_DIE7: Statenum = 627;
pub const S_SPID_DIE6: Statenum = 626;
pub const S_SPID_DIE5: Statenum = 625;
pub const S_SPID_DIE4: Statenum = 624;
pub const S_SPID_DIE3: Statenum = 623;
pub const S_SPID_DIE2: Statenum = 622;
pub const S_SPID_DIE1: Statenum = 621;
pub const S_SPID_PAIN2: Statenum = 620;
pub const S_SPID_PAIN: Statenum = 619;
pub const S_SPID_ATK4: Statenum = 618;
pub const S_SPID_ATK3: Statenum = 617;
pub const S_SPID_ATK2: Statenum = 616;
pub const S_SPID_ATK1: Statenum = 615;
pub const S_SPID_RUN12: Statenum = 614;
pub const S_SPID_RUN11: Statenum = 613;
pub const S_SPID_RUN10: Statenum = 612;
pub const S_SPID_RUN9: Statenum = 611;
pub const S_SPID_RUN8: Statenum = 610;
pub const S_SPID_RUN7: Statenum = 609;
pub const S_SPID_RUN6: Statenum = 608;
pub const S_SPID_RUN5: Statenum = 607;
pub const S_SPID_RUN4: Statenum = 606;
pub const S_SPID_RUN3: Statenum = 605;
pub const S_SPID_RUN2: Statenum = 604;
pub const S_SPID_RUN1: Statenum = 603;
pub const S_SPID_STND2: Statenum = 602;
pub const S_SPID_STND: Statenum = 601;
pub const S_SKULL_DIE6: Statenum = 600;
pub const S_SKULL_DIE5: Statenum = 599;
pub const S_SKULL_DIE4: Statenum = 598;
pub const S_SKULL_DIE3: Statenum = 597;
pub const S_SKULL_DIE2: Statenum = 596;
pub const S_SKULL_DIE1: Statenum = 595;
pub const S_SKULL_PAIN2: Statenum = 594;
pub const S_SKULL_PAIN: Statenum = 593;
pub const S_SKULL_ATK4: Statenum = 592;
pub const S_SKULL_ATK3: Statenum = 591;
pub const S_SKULL_ATK2: Statenum = 590;
pub const S_SKULL_ATK1: Statenum = 589;
pub const S_SKULL_RUN2: Statenum = 588;
pub const S_SKULL_RUN1: Statenum = 587;
pub const S_SKULL_STND2: Statenum = 586;
pub const S_SKULL_STND: Statenum = 585;
pub const S_BOS2_RAISE7: Statenum = 584;
pub const S_BOS2_RAISE6: Statenum = 583;
pub const S_BOS2_RAISE5: Statenum = 582;
pub const S_BOS2_RAISE4: Statenum = 581;
pub const S_BOS2_RAISE3: Statenum = 580;
pub const S_BOS2_RAISE2: Statenum = 579;
pub const S_BOS2_RAISE1: Statenum = 578;
pub const S_BOS2_DIE7: Statenum = 577;
pub const S_BOS2_DIE6: Statenum = 576;
pub const S_BOS2_DIE5: Statenum = 575;
pub const S_BOS2_DIE4: Statenum = 574;
pub const S_BOS2_DIE3: Statenum = 573;
pub const S_BOS2_DIE2: Statenum = 572;
pub const S_BOS2_DIE1: Statenum = 571;
pub const S_BOS2_PAIN2: Statenum = 570;
pub const S_BOS2_PAIN: Statenum = 569;
pub const S_BOS2_ATK3: Statenum = 568;
pub const S_BOS2_ATK2: Statenum = 567;
pub const S_BOS2_ATK1: Statenum = 566;
pub const S_BOS2_RUN8: Statenum = 565;
pub const S_BOS2_RUN7: Statenum = 564;
pub const S_BOS2_RUN6: Statenum = 563;
pub const S_BOS2_RUN5: Statenum = 562;
pub const S_BOS2_RUN4: Statenum = 561;
pub const S_BOS2_RUN3: Statenum = 560;
pub const S_BOS2_RUN2: Statenum = 559;
pub const S_BOS2_RUN1: Statenum = 558;
pub const S_BOS2_STND2: Statenum = 557;
pub const S_BOS2_STND: Statenum = 556;
pub const S_BOSS_RAISE7: Statenum = 555;
pub const S_BOSS_RAISE6: Statenum = 554;
pub const S_BOSS_RAISE5: Statenum = 553;
pub const S_BOSS_RAISE4: Statenum = 552;
pub const S_BOSS_RAISE3: Statenum = 551;
pub const S_BOSS_RAISE2: Statenum = 550;
pub const S_BOSS_RAISE1: Statenum = 549;
pub const S_BOSS_DIE7: Statenum = 548;
pub const S_BOSS_DIE6: Statenum = 547;
pub const S_BOSS_DIE5: Statenum = 546;
pub const S_BOSS_DIE4: Statenum = 545;
pub const S_BOSS_DIE3: Statenum = 544;
pub const S_BOSS_DIE2: Statenum = 543;
pub const S_BOSS_DIE1: Statenum = 542;
pub const S_BOSS_PAIN2: Statenum = 541;
pub const S_BOSS_PAIN: Statenum = 540;
pub const S_BOSS_ATK3: Statenum = 539;
pub const S_BOSS_ATK2: Statenum = 538;
pub const S_BOSS_ATK1: Statenum = 537;
pub const S_BOSS_RUN8: Statenum = 536;
pub const S_BOSS_RUN7: Statenum = 535;
pub const S_BOSS_RUN6: Statenum = 534;
pub const S_BOSS_RUN5: Statenum = 533;
pub const S_BOSS_RUN4: Statenum = 532;
pub const S_BOSS_RUN3: Statenum = 531;
pub const S_BOSS_RUN2: Statenum = 530;
pub const S_BOSS_RUN1: Statenum = 529;
pub const S_BOSS_STND2: Statenum = 528;
pub const S_BOSS_STND: Statenum = 527;
pub const S_BRBALLX3: Statenum = 526;
pub const S_BRBALLX2: Statenum = 525;
pub const S_BRBALLX1: Statenum = 524;
pub const S_BRBALL2: Statenum = 523;
pub const S_BRBALL1: Statenum = 522;
pub const S_HEAD_RAISE6: Statenum = 521;
pub const S_HEAD_RAISE5: Statenum = 520;
pub const S_HEAD_RAISE4: Statenum = 519;
pub const S_HEAD_RAISE3: Statenum = 518;
pub const S_HEAD_RAISE2: Statenum = 517;
pub const S_HEAD_RAISE1: Statenum = 516;
pub const S_HEAD_DIE6: Statenum = 515;
pub const S_HEAD_DIE5: Statenum = 514;
pub const S_HEAD_DIE4: Statenum = 513;
pub const S_HEAD_DIE3: Statenum = 512;
pub const S_HEAD_DIE2: Statenum = 511;
pub const S_HEAD_DIE1: Statenum = 510;
pub const S_HEAD_PAIN3: Statenum = 509;
pub const S_HEAD_PAIN2: Statenum = 508;
pub const S_HEAD_PAIN: Statenum = 507;
pub const S_HEAD_ATK3: Statenum = 506;
pub const S_HEAD_ATK2: Statenum = 505;
pub const S_HEAD_ATK1: Statenum = 504;
pub const S_HEAD_RUN1: Statenum = 503;
pub const S_HEAD_STND: Statenum = 502;
pub const S_SARG_RAISE6: Statenum = 501;
pub const S_SARG_RAISE5: Statenum = 500;
pub const S_SARG_RAISE4: Statenum = 499;
pub const S_SARG_RAISE3: Statenum = 498;
pub const S_SARG_RAISE2: Statenum = 497;
pub const S_SARG_RAISE1: Statenum = 496;
pub const S_SARG_DIE6: Statenum = 495;
pub const S_SARG_DIE5: Statenum = 494;
pub const S_SARG_DIE4: Statenum = 493;
pub const S_SARG_DIE3: Statenum = 492;
pub const S_SARG_DIE2: Statenum = 491;
pub const S_SARG_DIE1: Statenum = 490;
pub const S_SARG_PAIN2: Statenum = 489;
pub const S_SARG_PAIN: Statenum = 488;
pub const S_SARG_ATK3: Statenum = 487;
pub const S_SARG_ATK2: Statenum = 486;
pub const S_SARG_ATK1: Statenum = 485;
pub const S_SARG_RUN8: Statenum = 484;
pub const S_SARG_RUN7: Statenum = 483;
pub const S_SARG_RUN6: Statenum = 482;
pub const S_SARG_RUN5: Statenum = 481;
pub const S_SARG_RUN4: Statenum = 480;
pub const S_SARG_RUN3: Statenum = 479;
pub const S_SARG_RUN2: Statenum = 478;
pub const S_SARG_RUN1: Statenum = 477;
pub const S_SARG_STND2: Statenum = 476;
pub const S_SARG_STND: Statenum = 475;
pub const S_TROO_RAISE5: Statenum = 474;
pub const S_TROO_RAISE4: Statenum = 473;
pub const S_TROO_RAISE3: Statenum = 472;
pub const S_TROO_RAISE2: Statenum = 471;
pub const S_TROO_RAISE1: Statenum = 470;
pub const S_TROO_XDIE8: Statenum = 469;
pub const S_TROO_XDIE7: Statenum = 468;
pub const S_TROO_XDIE6: Statenum = 467;
pub const S_TROO_XDIE5: Statenum = 466;
pub const S_TROO_XDIE4: Statenum = 465;
pub const S_TROO_XDIE3: Statenum = 464;
pub const S_TROO_XDIE2: Statenum = 463;
pub const S_TROO_XDIE1: Statenum = 462;
pub const S_TROO_DIE5: Statenum = 461;
pub const S_TROO_DIE4: Statenum = 460;
pub const S_TROO_DIE3: Statenum = 459;
pub const S_TROO_DIE2: Statenum = 458;
pub const S_TROO_DIE1: Statenum = 457;
pub const S_TROO_PAIN2: Statenum = 456;
pub const S_TROO_PAIN: Statenum = 455;
pub const S_TROO_ATK3: Statenum = 454;
pub const S_TROO_ATK2: Statenum = 453;
pub const S_TROO_ATK1: Statenum = 452;
pub const S_TROO_RUN8: Statenum = 451;
pub const S_TROO_RUN7: Statenum = 450;
pub const S_TROO_RUN6: Statenum = 449;
pub const S_TROO_RUN5: Statenum = 448;
pub const S_TROO_RUN4: Statenum = 447;
pub const S_TROO_RUN3: Statenum = 446;
pub const S_TROO_RUN2: Statenum = 445;
pub const S_TROO_RUN1: Statenum = 444;
pub const S_TROO_STND2: Statenum = 443;
pub const S_TROO_STND: Statenum = 442;
pub const S_CPOS_RAISE7: Statenum = 441;
pub const S_CPOS_RAISE6: Statenum = 440;
pub const S_CPOS_RAISE5: Statenum = 439;
pub const S_CPOS_RAISE4: Statenum = 438;
pub const S_CPOS_RAISE3: Statenum = 437;
pub const S_CPOS_RAISE2: Statenum = 436;
pub const S_CPOS_RAISE1: Statenum = 435;
pub const S_CPOS_XDIE6: Statenum = 434;
pub const S_CPOS_XDIE5: Statenum = 433;
pub const S_CPOS_XDIE4: Statenum = 432;
pub const S_CPOS_XDIE3: Statenum = 431;
pub const S_CPOS_XDIE2: Statenum = 430;
pub const S_CPOS_XDIE1: Statenum = 429;
pub const S_CPOS_DIE7: Statenum = 428;
pub const S_CPOS_DIE6: Statenum = 427;
pub const S_CPOS_DIE5: Statenum = 426;
pub const S_CPOS_DIE4: Statenum = 425;
pub const S_CPOS_DIE3: Statenum = 424;
pub const S_CPOS_DIE2: Statenum = 423;
pub const S_CPOS_DIE1: Statenum = 422;
pub const S_CPOS_PAIN2: Statenum = 421;
pub const S_CPOS_PAIN: Statenum = 420;
pub const S_CPOS_ATK4: Statenum = 419;
pub const S_CPOS_ATK3: Statenum = 418;
pub const S_CPOS_ATK2: Statenum = 417;
pub const S_CPOS_ATK1: Statenum = 416;
pub const S_CPOS_RUN8: Statenum = 415;
pub const S_CPOS_RUN7: Statenum = 414;
pub const S_CPOS_RUN6: Statenum = 413;
pub const S_CPOS_RUN5: Statenum = 412;
pub const S_CPOS_RUN4: Statenum = 411;
pub const S_CPOS_RUN3: Statenum = 410;
pub const S_CPOS_RUN2: Statenum = 409;
pub const S_CPOS_RUN1: Statenum = 408;
pub const S_CPOS_STND2: Statenum = 407;
pub const S_CPOS_STND: Statenum = 406;
pub const S_FATT_RAISE8: Statenum = 405;
pub const S_FATT_RAISE7: Statenum = 404;
pub const S_FATT_RAISE6: Statenum = 403;
pub const S_FATT_RAISE5: Statenum = 402;
pub const S_FATT_RAISE4: Statenum = 401;
pub const S_FATT_RAISE3: Statenum = 400;
pub const S_FATT_RAISE2: Statenum = 399;
pub const S_FATT_RAISE1: Statenum = 398;
pub const S_FATT_DIE10: Statenum = 397;
pub const S_FATT_DIE9: Statenum = 396;
pub const S_FATT_DIE8: Statenum = 395;
pub const S_FATT_DIE7: Statenum = 394;
pub const S_FATT_DIE6: Statenum = 393;
pub const S_FATT_DIE5: Statenum = 392;
pub const S_FATT_DIE4: Statenum = 391;
pub const S_FATT_DIE3: Statenum = 390;
pub const S_FATT_DIE2: Statenum = 389;
pub const S_FATT_DIE1: Statenum = 388;
pub const S_FATT_PAIN2: Statenum = 387;
pub const S_FATT_PAIN: Statenum = 386;
pub const S_FATT_ATK10: Statenum = 385;
pub const S_FATT_ATK9: Statenum = 384;
pub const S_FATT_ATK8: Statenum = 383;
pub const S_FATT_ATK7: Statenum = 382;
pub const S_FATT_ATK6: Statenum = 381;
pub const S_FATT_ATK5: Statenum = 380;
pub const S_FATT_ATK4: Statenum = 379;
pub const S_FATT_ATK3: Statenum = 378;
pub const S_FATT_ATK2: Statenum = 377;
pub const S_FATT_ATK1: Statenum = 376;
pub const S_FATT_RUN12: Statenum = 375;
pub const S_FATT_RUN11: Statenum = 374;
pub const S_FATT_RUN10: Statenum = 373;
pub const S_FATT_RUN9: Statenum = 372;
pub const S_FATT_RUN8: Statenum = 371;
pub const S_FATT_RUN7: Statenum = 370;
pub const S_FATT_RUN6: Statenum = 369;
pub const S_FATT_RUN5: Statenum = 368;
pub const S_FATT_RUN4: Statenum = 367;
pub const S_FATT_RUN3: Statenum = 366;
pub const S_FATT_RUN2: Statenum = 365;
pub const S_FATT_RUN1: Statenum = 364;
pub const S_FATT_STND2: Statenum = 363;
pub const S_FATT_STND: Statenum = 362;
pub const S_FATSHOTX3: Statenum = 361;
pub const S_FATSHOTX2: Statenum = 360;
pub const S_FATSHOTX1: Statenum = 359;
pub const S_FATSHOT2: Statenum = 358;
pub const S_FATSHOT1: Statenum = 357;
pub const S_SKEL_RAISE6: Statenum = 356;
pub const S_SKEL_RAISE5: Statenum = 355;
pub const S_SKEL_RAISE4: Statenum = 354;
pub const S_SKEL_RAISE3: Statenum = 353;
pub const S_SKEL_RAISE2: Statenum = 352;
pub const S_SKEL_RAISE1: Statenum = 351;
pub const S_SKEL_DIE6: Statenum = 350;
pub const S_SKEL_DIE5: Statenum = 349;
pub const S_SKEL_DIE4: Statenum = 348;
pub const S_SKEL_DIE3: Statenum = 347;
pub const S_SKEL_DIE2: Statenum = 346;
pub const S_SKEL_DIE1: Statenum = 345;
pub const S_SKEL_PAIN2: Statenum = 344;
pub const S_SKEL_PAIN: Statenum = 343;
pub const S_SKEL_MISS4: Statenum = 342;
pub const S_SKEL_MISS3: Statenum = 341;
pub const S_SKEL_MISS2: Statenum = 340;
pub const S_SKEL_MISS1: Statenum = 339;
pub const S_SKEL_FIST4: Statenum = 338;
pub const S_SKEL_FIST3: Statenum = 337;
pub const S_SKEL_FIST2: Statenum = 336;
pub const S_SKEL_FIST1: Statenum = 335;
pub const S_SKEL_RUN12: Statenum = 334;
pub const S_SKEL_RUN11: Statenum = 333;
pub const S_SKEL_RUN10: Statenum = 332;
pub const S_SKEL_RUN9: Statenum = 331;
pub const S_SKEL_RUN8: Statenum = 330;
pub const S_SKEL_RUN7: Statenum = 329;
pub const S_SKEL_RUN6: Statenum = 328;
pub const S_SKEL_RUN5: Statenum = 327;
pub const S_SKEL_RUN4: Statenum = 326;
pub const S_SKEL_RUN3: Statenum = 325;
pub const S_SKEL_RUN2: Statenum = 324;
pub const S_SKEL_RUN1: Statenum = 323;
pub const S_SKEL_STND2: Statenum = 322;
pub const S_SKEL_STND: Statenum = 321;
pub const S_TRACEEXP3: Statenum = 320;
pub const S_TRACEEXP2: Statenum = 319;
pub const S_TRACEEXP1: Statenum = 318;
pub const S_TRACER2: Statenum = 317;
pub const S_TRACER: Statenum = 316;
pub const S_SMOKE5: Statenum = 315;
pub const S_SMOKE4: Statenum = 314;
pub const S_SMOKE3: Statenum = 313;
pub const S_SMOKE2: Statenum = 312;
pub const S_SMOKE1: Statenum = 311;
pub const S_FIRE30: Statenum = 310;
pub const S_FIRE29: Statenum = 309;
pub const S_FIRE28: Statenum = 308;
pub const S_FIRE27: Statenum = 307;
pub const S_FIRE26: Statenum = 306;
pub const S_FIRE25: Statenum = 305;
pub const S_FIRE24: Statenum = 304;
pub const S_FIRE23: Statenum = 303;
pub const S_FIRE22: Statenum = 302;
pub const S_FIRE21: Statenum = 301;
pub const S_FIRE20: Statenum = 300;
pub const S_FIRE19: Statenum = 299;
pub const S_FIRE18: Statenum = 298;
pub const S_FIRE17: Statenum = 297;
pub const S_FIRE16: Statenum = 296;
pub const S_FIRE15: Statenum = 295;
pub const S_FIRE14: Statenum = 294;
pub const S_FIRE13: Statenum = 293;
pub const S_FIRE12: Statenum = 292;
pub const S_FIRE11: Statenum = 291;
pub const S_FIRE10: Statenum = 290;
pub const S_FIRE9: Statenum = 289;
pub const S_FIRE8: Statenum = 288;
pub const S_FIRE7: Statenum = 287;
pub const S_FIRE6: Statenum = 286;
pub const S_FIRE5: Statenum = 285;
pub const S_FIRE4: Statenum = 284;
pub const S_FIRE3: Statenum = 283;
pub const S_FIRE2: Statenum = 282;
pub const S_FIRE1: Statenum = 281;
pub const S_VILE_DIE10: Statenum = 280;
pub const S_VILE_DIE9: Statenum = 279;
pub const S_VILE_DIE8: Statenum = 278;
pub const S_VILE_DIE7: Statenum = 277;
pub const S_VILE_DIE6: Statenum = 276;
pub const S_VILE_DIE5: Statenum = 275;
pub const S_VILE_DIE4: Statenum = 274;
pub const S_VILE_DIE3: Statenum = 273;
pub const S_VILE_DIE2: Statenum = 272;
pub const S_VILE_DIE1: Statenum = 271;
pub const S_VILE_PAIN2: Statenum = 270;
pub const S_VILE_PAIN: Statenum = 269;
pub const S_VILE_HEAL3: Statenum = 268;
pub const S_VILE_HEAL2: Statenum = 267;
pub const S_VILE_HEAL1: Statenum = 266;
pub const S_VILE_ATK11: Statenum = 265;
pub const S_VILE_ATK10: Statenum = 264;
pub const S_VILE_ATK9: Statenum = 263;
pub const S_VILE_ATK8: Statenum = 262;
pub const S_VILE_ATK7: Statenum = 261;
pub const S_VILE_ATK6: Statenum = 260;
pub const S_VILE_ATK5: Statenum = 259;
pub const S_VILE_ATK4: Statenum = 258;
pub const S_VILE_ATK3: Statenum = 257;
pub const S_VILE_ATK2: Statenum = 256;
pub const S_VILE_ATK1: Statenum = 255;
pub const S_VILE_RUN12: Statenum = 254;
pub const S_VILE_RUN11: Statenum = 253;
pub const S_VILE_RUN10: Statenum = 252;
pub const S_VILE_RUN9: Statenum = 251;
pub const S_VILE_RUN8: Statenum = 250;
pub const S_VILE_RUN7: Statenum = 249;
pub const S_VILE_RUN6: Statenum = 248;
pub const S_VILE_RUN5: Statenum = 247;
pub const S_VILE_RUN4: Statenum = 246;
pub const S_VILE_RUN3: Statenum = 245;
pub const S_VILE_RUN2: Statenum = 244;
pub const S_VILE_RUN1: Statenum = 243;
pub const S_VILE_STND2: Statenum = 242;
pub const S_VILE_STND: Statenum = 241;
pub const S_SPOS_RAISE5: Statenum = 240;
pub const S_SPOS_RAISE4: Statenum = 239;
pub const S_SPOS_RAISE3: Statenum = 238;
pub const S_SPOS_RAISE2: Statenum = 237;
pub const S_SPOS_RAISE1: Statenum = 236;
pub const S_SPOS_XDIE9: Statenum = 235;
pub const S_SPOS_XDIE8: Statenum = 234;
pub const S_SPOS_XDIE7: Statenum = 233;
pub const S_SPOS_XDIE6: Statenum = 232;
pub const S_SPOS_XDIE5: Statenum = 231;
pub const S_SPOS_XDIE4: Statenum = 230;
pub const S_SPOS_XDIE3: Statenum = 229;
pub const S_SPOS_XDIE2: Statenum = 228;
pub const S_SPOS_XDIE1: Statenum = 227;
pub const S_SPOS_DIE5: Statenum = 226;
pub const S_SPOS_DIE4: Statenum = 225;
pub const S_SPOS_DIE3: Statenum = 224;
pub const S_SPOS_DIE2: Statenum = 223;
pub const S_SPOS_DIE1: Statenum = 222;
pub const S_SPOS_PAIN2: Statenum = 221;
pub const S_SPOS_PAIN: Statenum = 220;
pub const S_SPOS_ATK3: Statenum = 219;
pub const S_SPOS_ATK2: Statenum = 218;
pub const S_SPOS_ATK1: Statenum = 217;
pub const S_SPOS_RUN8: Statenum = 216;
pub const S_SPOS_RUN7: Statenum = 215;
pub const S_SPOS_RUN6: Statenum = 214;
pub const S_SPOS_RUN5: Statenum = 213;
pub const S_SPOS_RUN4: Statenum = 212;
pub const S_SPOS_RUN3: Statenum = 211;
pub const S_SPOS_RUN2: Statenum = 210;
pub const S_SPOS_RUN1: Statenum = 209;
pub const S_SPOS_STND2: Statenum = 208;
pub const S_SPOS_STND: Statenum = 207;
pub const S_POSS_RAISE4: Statenum = 206;
pub const S_POSS_RAISE3: Statenum = 205;
pub const S_POSS_RAISE2: Statenum = 204;
pub const S_POSS_RAISE1: Statenum = 203;
pub const S_POSS_XDIE9: Statenum = 202;
pub const S_POSS_XDIE8: Statenum = 201;
pub const S_POSS_XDIE7: Statenum = 200;
pub const S_POSS_XDIE6: Statenum = 199;
pub const S_POSS_XDIE5: Statenum = 198;
pub const S_POSS_XDIE4: Statenum = 197;
pub const S_POSS_XDIE3: Statenum = 196;
pub const S_POSS_XDIE2: Statenum = 195;
pub const S_POSS_XDIE1: Statenum = 194;
pub const S_POSS_DIE5: Statenum = 193;
pub const S_POSS_DIE4: Statenum = 192;
pub const S_POSS_DIE3: Statenum = 191;
pub const S_POSS_DIE2: Statenum = 190;
pub const S_POSS_DIE1: Statenum = 189;
pub const S_POSS_PAIN2: Statenum = 188;
pub const S_POSS_PAIN: Statenum = 187;
pub const S_POSS_ATK3: Statenum = 186;
pub const S_POSS_ATK2: Statenum = 185;
pub const S_POSS_ATK1: Statenum = 184;
pub const S_POSS_RUN8: Statenum = 183;
pub const S_POSS_RUN7: Statenum = 182;
pub const S_POSS_RUN6: Statenum = 181;
pub const S_POSS_RUN5: Statenum = 180;
pub const S_POSS_RUN4: Statenum = 179;
pub const S_POSS_RUN3: Statenum = 178;
pub const S_POSS_RUN2: Statenum = 177;
pub const S_POSS_RUN1: Statenum = 176;
pub const S_POSS_STND2: Statenum = 175;
pub const S_POSS_STND: Statenum = 174;
pub const S_PLAY_XDIE9: Statenum = 173;
pub const S_PLAY_XDIE8: Statenum = 172;
pub const S_PLAY_XDIE7: Statenum = 171;
pub const S_PLAY_XDIE6: Statenum = 170;
pub const S_PLAY_XDIE5: Statenum = 169;
pub const S_PLAY_XDIE4: Statenum = 168;
pub const S_PLAY_XDIE3: Statenum = 167;
pub const S_PLAY_XDIE2: Statenum = 166;
pub const S_PLAY_XDIE1: Statenum = 165;
pub const S_PLAY_DIE7: Statenum = 164;
pub const S_PLAY_DIE6: Statenum = 163;
pub const S_PLAY_DIE5: Statenum = 162;
pub const S_PLAY_DIE4: Statenum = 161;
pub const S_PLAY_DIE3: Statenum = 160;
pub const S_PLAY_DIE2: Statenum = 159;
pub const S_PLAY_DIE1: Statenum = 158;
pub const S_PLAY_PAIN2: Statenum = 157;
pub const S_PLAY_PAIN: Statenum = 156;
pub const S_PLAY_ATK2: Statenum = 155;
pub const S_PLAY_ATK1: Statenum = 154;
pub const S_PLAY_RUN4: Statenum = 153;
pub const S_PLAY_RUN3: Statenum = 152;
pub const S_PLAY_RUN2: Statenum = 151;
pub const S_PLAY_RUN1: Statenum = 150;
pub const S_PLAY: Statenum = 149;
pub const S_IFOG5: Statenum = 148;
pub const S_IFOG4: Statenum = 147;
pub const S_IFOG3: Statenum = 146;
pub const S_IFOG2: Statenum = 145;
pub const S_IFOG02: Statenum = 144;
pub const S_IFOG01: Statenum = 143;
pub const S_IFOG: Statenum = 142;
pub const S_TFOG10: Statenum = 141;
pub const S_TFOG9: Statenum = 140;
pub const S_TFOG8: Statenum = 139;
pub const S_TFOG7: Statenum = 138;
pub const S_TFOG6: Statenum = 137;
pub const S_TFOG5: Statenum = 136;
pub const S_TFOG4: Statenum = 135;
pub const S_TFOG3: Statenum = 134;
pub const S_TFOG2: Statenum = 133;
pub const S_TFOG02: Statenum = 132;
pub const S_TFOG01: Statenum = 131;
pub const S_TFOG: Statenum = 130;
pub const S_EXPLODE3: Statenum = 129;
pub const S_EXPLODE2: Statenum = 128;
pub const S_EXPLODE1: Statenum = 127;
pub const S_BFGEXP4: Statenum = 126;
pub const S_BFGEXP3: Statenum = 125;
pub const S_BFGEXP2: Statenum = 124;
pub const S_BFGEXP: Statenum = 123;
pub const S_BFGLAND6: Statenum = 122;
pub const S_BFGLAND5: Statenum = 121;
pub const S_BFGLAND4: Statenum = 120;
pub const S_BFGLAND3: Statenum = 119;
pub const S_BFGLAND2: Statenum = 118;
pub const S_BFGLAND: Statenum = 117;
pub const S_BFGSHOT2: Statenum = 116;
pub const S_BFGSHOT: Statenum = 115;
pub const S_ROCKET: Statenum = 114;
pub const S_PLASEXP5: Statenum = 113;
pub const S_PLASEXP4: Statenum = 112;
pub const S_PLASEXP3: Statenum = 111;
pub const S_PLASEXP2: Statenum = 110;
pub const S_PLASEXP: Statenum = 109;
pub const S_PLASBALL2: Statenum = 108;
pub const S_PLASBALL: Statenum = 107;
pub const S_RBALLX3: Statenum = 106;
pub const S_RBALLX2: Statenum = 105;
pub const S_RBALLX1: Statenum = 104;
pub const S_RBALL2: Statenum = 103;
pub const S_RBALL1: Statenum = 102;
pub const S_TBALLX3: Statenum = 101;
pub const S_TBALLX2: Statenum = 100;
pub const S_TBALLX1: Statenum = 99;
pub const S_TBALL2: Statenum = 98;
pub const S_TBALL1: Statenum = 97;
pub const S_PUFF4: Statenum = 96;
pub const S_PUFF3: Statenum = 95;
pub const S_PUFF2: Statenum = 94;
pub const S_PUFF1: Statenum = 93;
pub const S_BLOOD3: Statenum = 92;
pub const S_BLOOD2: Statenum = 91;
pub const S_BLOOD1: Statenum = 90;
pub const S_BFGFLASH2: Statenum = 89;
pub const S_BFGFLASH1: Statenum = 88;
pub const S_BFG4: Statenum = 87;
pub const S_BFG3: Statenum = 86;
pub const S_BFG2: Statenum = 85;
pub const S_BFG1: Statenum = 84;
pub const S_BFGUP: Statenum = 83;
pub const S_BFGDOWN: Statenum = 82;
pub const S_BFG: Statenum = 81;
pub const S_PLASMAFLASH1: Statenum = 79;
pub const S_PLASMA2: Statenum = 78;
pub const S_PLASMA1: Statenum = 77;
pub const S_PLASMAUP: Statenum = 76;
pub const S_PLASMADOWN: Statenum = 75;
pub const S_PLASMA: Statenum = 74;
pub const S_SAW3: Statenum = 73;
pub const S_SAW2: Statenum = 72;
pub const S_SAW1: Statenum = 71;
pub const S_SAWUP: Statenum = 70;
pub const S_SAWDOWN: Statenum = 69;
pub const S_SAWB: Statenum = 68;
pub const S_SAW: Statenum = 67;
pub const S_MISSILEFLASH4: Statenum = 66;
pub const S_MISSILEFLASH3: Statenum = 65;
pub const S_MISSILEFLASH2: Statenum = 64;
pub const S_MISSILEFLASH1: Statenum = 63;
pub const S_MISSILE3: Statenum = 62;
pub const S_MISSILE2: Statenum = 61;
pub const S_MISSILE1: Statenum = 60;
pub const S_MISSILEUP: Statenum = 59;
pub const S_MISSILEDOWN: Statenum = 58;
pub const S_MISSILE: Statenum = 57;
pub const S_CHAINFLASH1: Statenum = 55;
pub const S_CHAIN3: Statenum = 54;
pub const S_CHAIN2: Statenum = 53;
pub const S_CHAIN1: Statenum = 52;
pub const S_CHAINUP: Statenum = 51;
pub const S_CHAINDOWN: Statenum = 50;
pub const S_CHAIN: Statenum = 49;
pub const S_DSGUNFLASH2: Statenum = 48;
pub const S_DSGUNFLASH1: Statenum = 47;
pub const S_DSNR2: Statenum = 46;
pub const S_DSGUN10: Statenum = 44;
pub const S_DSGUN9: Statenum = 43;
pub const S_DSGUN8: Statenum = 42;
pub const S_DSGUN7: Statenum = 41;
pub const S_DSGUN6: Statenum = 40;
pub const S_DSGUN5: Statenum = 39;
pub const S_DSGUN4: Statenum = 38;
pub const S_DSGUN3: Statenum = 37;
pub const S_DSGUN2: Statenum = 36;
pub const S_DSGUN1: Statenum = 35;
pub const S_DSGUNUP: Statenum = 34;
pub const S_DSGUNDOWN: Statenum = 33;
pub const S_DSGUN: Statenum = 32;
pub const S_SGUNFLASH2: Statenum = 31;
pub const S_SGUNFLASH1: Statenum = 30;
pub const S_SGUN9: Statenum = 29;
pub const S_SGUN8: Statenum = 28;
pub const S_SGUN7: Statenum = 27;
pub const S_SGUN6: Statenum = 26;
pub const S_SGUN5: Statenum = 25;
pub const S_SGUN4: Statenum = 24;
pub const S_SGUN3: Statenum = 23;
pub const S_SGUN2: Statenum = 22;
pub const S_SGUN1: Statenum = 21;
pub const S_SGUNUP: Statenum = 20;
pub const S_SGUNDOWN: Statenum = 19;
pub const S_SGUN: Statenum = 18;
pub const S_PISTOLFLASH: Statenum = 17;
pub const S_PISTOL4: Statenum = 16;
pub const S_PISTOL3: Statenum = 15;
pub const S_PISTOL2: Statenum = 14;
pub const S_PISTOL1: Statenum = 13;
pub const S_PISTOLUP: Statenum = 12;
pub const S_PISTOLDOWN: Statenum = 11;
pub const S_PISTOL: Statenum = 10;
pub const S_PUNCH5: Statenum = 9;
pub const S_PUNCH4: Statenum = 8;
pub const S_PUNCH3: Statenum = 7;
pub const S_PUNCH2: Statenum = 6;
pub const S_PUNCH1: Statenum = 5;
pub const S_PUNCHUP: Statenum = 4;
pub const S_PUNCHDOWN: Statenum = 3;
pub const S_PUNCH: Statenum = 2;
pub const S_LIGHTDONE: Statenum = 1;
pub const S_NULL: Statenum = 0;
#[derive(Copy, Clone)]
pub struct State {
    pub sprite: Spritenum,
    pub frame: i32,
    pub tics: i32,
    pub action: crate::action::Action,
    pub nextstate: Statenum,
    pub misc1: i32,
    pub misc2: i32,
}
/// Kinds of things.
#[allow(dead_code)] // many kinds only appear in the info table
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum Mobjtype {
    #[default]
    MtPlayer,
    MtPossessed,
    MtShotguy,
    MtVile,
    MtFire,
    MtUndead,
    MtTracer,
    MtSmoke,
    MtFatso,
    MtFatshot,
    MtChainguy,
    MtTroop,
    MtSergeant,
    MtShadows,
    MtHead,
    MtBruiser,
    MtBruisershot,
    MtKnight,
    MtSkull,
    MtSpider,
    MtBaby,
    MtCyborg,
    MtPain,
    MtWolfss,
    MtKeen,
    MtBossbrain,
    MtBossspit,
    MtBosstarget,
    MtSpawnshot,
    MtSpawnfire,
    MtBarrel,
    MtTroopshot,
    MtHeadshot,
    MtRocket,
    MtPlasma,
    MtBfg,
    MtArachplaz,
    MtPuff,
    MtBlood,
    MtTfog,
    MtIfog,
    MtTeleportman,
    MtExtrabfg,
    MtMisc0,
    MtMisc1,
    MtMisc2,
    MtMisc3,
    MtMisc4,
    MtMisc5,
    MtMisc6,
    MtMisc7,
    MtMisc8,
    MtMisc9,
    MtMisc10,
    MtMisc11,
    MtMisc12,
    MtInv,
    MtMisc13,
    MtIns,
    MtMisc14,
    MtMisc15,
    MtMisc16,
    MtMega,
    MtClip,
    MtMisc17,
    MtMisc18,
    MtMisc19,
    MtMisc20,
    MtMisc21,
    MtMisc22,
    MtMisc23,
    MtMisc24,
    MtMisc25,
    MtChaingun,
    MtMisc26,
    MtMisc27,
    MtMisc28,
    MtShotgun,
    MtSupershotgun,
    MtMisc29,
    MtMisc30,
    MtMisc31,
    MtMisc32,
    MtMisc33,
    MtMisc34,
    MtMisc35,
    MtMisc36,
    MtMisc37,
    MtMisc38,
    MtMisc39,
    MtMisc40,
    MtMisc41,
    MtMisc42,
    MtMisc43,
    MtMisc44,
    MtMisc45,
    MtMisc46,
    MtMisc47,
    MtMisc48,
    MtMisc49,
    MtMisc50,
    MtMisc51,
    MtMisc52,
    MtMisc53,
    MtMisc54,
    MtMisc55,
    MtMisc56,
    MtMisc57,
    MtMisc58,
    MtMisc59,
    MtMisc60,
    MtMisc61,
    MtMisc62,
    MtMisc63,
    MtMisc64,
    MtMisc65,
    MtMisc66,
    MtMisc67,
    MtMisc68,
    MtMisc69,
    MtMisc70,
    MtMisc71,
    MtMisc72,
    MtMisc73,
    MtMisc74,
    MtMisc75,
    MtMisc76,
    MtMisc77,
    MtMisc78,
    MtMisc79,
    MtMisc80,
    MtMisc81,
    MtMisc82,
    MtMisc83,
    MtMisc84,
    MtMisc85,
    MtMisc86,
}
impl Mobjtype {
    /// All kinds in table order.
    pub const ALL: [Mobjtype; NUMMOBJTYPES] = [
        MtPlayer,
        MtPossessed,
        MtShotguy,
        MtVile,
        MtFire,
        MtUndead,
        MtTracer,
        MtSmoke,
        MtFatso,
        MtFatshot,
        MtChainguy,
        MtTroop,
        MtSergeant,
        MtShadows,
        MtHead,
        MtBruiser,
        MtBruisershot,
        MtKnight,
        MtSkull,
        MtSpider,
        MtBaby,
        MtCyborg,
        MtPain,
        MtWolfss,
        MtKeen,
        MtBossbrain,
        MtBossspit,
        MtBosstarget,
        MtSpawnshot,
        MtSpawnfire,
        MtBarrel,
        MtTroopshot,
        MtHeadshot,
        MtRocket,
        MtPlasma,
        MtBfg,
        MtArachplaz,
        MtPuff,
        MtBlood,
        MtTfog,
        MtIfog,
        MtTeleportman,
        MtExtrabfg,
        MtMisc0,
        MtMisc1,
        MtMisc2,
        MtMisc3,
        MtMisc4,
        MtMisc5,
        MtMisc6,
        MtMisc7,
        MtMisc8,
        MtMisc9,
        MtMisc10,
        MtMisc11,
        MtMisc12,
        MtInv,
        MtMisc13,
        MtIns,
        MtMisc14,
        MtMisc15,
        MtMisc16,
        MtMega,
        MtClip,
        MtMisc17,
        MtMisc18,
        MtMisc19,
        MtMisc20,
        MtMisc21,
        MtMisc22,
        MtMisc23,
        MtMisc24,
        MtMisc25,
        MtChaingun,
        MtMisc26,
        MtMisc27,
        MtMisc28,
        MtShotgun,
        MtSupershotgun,
        MtMisc29,
        MtMisc30,
        MtMisc31,
        MtMisc32,
        MtMisc33,
        MtMisc34,
        MtMisc35,
        MtMisc36,
        MtMisc37,
        MtMisc38,
        MtMisc39,
        MtMisc40,
        MtMisc41,
        MtMisc42,
        MtMisc43,
        MtMisc44,
        MtMisc45,
        MtMisc46,
        MtMisc47,
        MtMisc48,
        MtMisc49,
        MtMisc50,
        MtMisc51,
        MtMisc52,
        MtMisc53,
        MtMisc54,
        MtMisc55,
        MtMisc56,
        MtMisc57,
        MtMisc58,
        MtMisc59,
        MtMisc60,
        MtMisc61,
        MtMisc62,
        MtMisc63,
        MtMisc64,
        MtMisc65,
        MtMisc66,
        MtMisc67,
        MtMisc68,
        MtMisc69,
        MtMisc70,
        MtMisc71,
        MtMisc72,
        MtMisc73,
        MtMisc74,
        MtMisc75,
        MtMisc76,
        MtMisc77,
        MtMisc78,
        MtMisc79,
        MtMisc80,
        MtMisc81,
        MtMisc82,
        MtMisc83,
        MtMisc84,
        MtMisc85,
        MtMisc86,
    ];
}
pub use Mobjtype::*;
pub const NUMMOBJTYPES: usize = 137;
#[derive(Copy, Clone)]
pub struct Mobjinfo {
    pub doomednum: i16,
    pub spawnstate: Statenum,
    pub spawnhealth: i32,
    pub seestate: Statenum,
    pub seesound: Sfxenum,
    pub reactiontime: i32,
    pub attacksound: Sfxenum,
    pub painstate: Statenum,
    pub painchance: i32,
    pub painsound: Sfxenum,
    pub meleestate: Statenum,
    pub missilestate: Statenum,
    pub deathstate: Statenum,
    pub xdeathstate: Statenum,
    pub deathsound: Sfxenum,
    pub speed: i32,
    pub radius: Fixed,
    pub height: Fixed,
    pub mass: i32,
    pub damage: i32,
    pub activesound: Sfxenum,
    pub flags: i32,
    pub raisestate: Statenum,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct MobjState {
    #[serde(skip)]
    pub thinker: ThinkerState,
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    #[serde(skip)]
    pub snext: MobjRef,
    #[serde(skip)]
    pub sprev: MobjRef,
    pub angle: Angle,
    pub sprite: Spritenum,
    pub frame: i32,
    #[serde(skip)]
    pub bnext: MobjRef,
    #[serde(skip)]
    pub bprev: MobjRef,
    #[serde(skip)]
    pub subsector: SubsectorRef,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub type_0: Mobjtype,
    #[serde(skip)]
    pub info: InfoRef,
    pub tics: i32,
    pub state: StateRef,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    #[serde(skip)]
    pub target: MobjRef,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: PlayerRef,
    pub lastlook: usize,
    pub spawnpoint: Mapthing,
    #[serde(skip)]
    pub tracer: MobjRef,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Player {
    #[serde(skip)]
    pub mo: MobjRef,
    pub playerstate: Playerstate,
    pub cmd: Ticcmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub readyweapon: Weapontype,
    pub pendingweapon: Weapontype,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    #[serde(skip)]
    pub message: Option<&'static str>,
    pub damagecount: i32,
    pub bonuscount: i32,
    #[serde(skip)]
    pub attacker: MobjRef,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [Pspdef; 2],
    pub didsecret: bool,
}
impl Player {
    pub const fn zeroed() -> Self {
        Player {
            mo: MobjRef::NONE,
            playerstate: PstLive,
            cmd: Ticcmd {
                forwardmove: 0,
                sidemove: 0,
                angleturn: 0,
                chatchar: 0,
                buttons: 0,
                consistancy: 0,
            },
            viewz: Fixed(0),
            viewheight: Fixed(0),
            deltaviewheight: Fixed(0),
            bob: Fixed(0),
            health: 0,
            armorpoints: 0,
            armortype: 0,
            powers: [0; 6],
            cards: [false; 6],
            backpack: false,
            frags: [0; 4],
            readyweapon: WpFist,
            pendingweapon: WpFist,
            weaponowned: [false; 9],
            ammo: [0; 4],
            maxammo: [0; 4],
            attackdown: false,
            usedown: false,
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
            psprites: [Pspdef {
                state: StateRef::NONE,
                tics: 0,
                sx: Fixed(0),
                sy: Fixed(0),
            }; 2],
            didsecret: false,
        }
    }
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Pspdef {
    pub state: StateRef,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Ticcmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub chatchar: Byte,
    pub buttons: Byte,
    pub consistancy: Byte,
}
impl Ticcmd {
    pub const fn zeroed() -> Self {
        Self {
            forwardmove: 0,
            sidemove: 0,
            angleturn: 0,
            chatchar: 0,
            buttons: 0,
            consistancy: 0,
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Playerstate {
    PstLive = 0,
    PstDead = 1,
    PstReborn = 2,
}
impl Playerstate {}
pub use Playerstate::*;
#[derive(Copy, Clone, Default)]
pub struct Subsector {
    pub sector: SectorRef,
    pub numlines: i16,
    pub firstline: i16,
}
#[derive(Copy, Clone, Default)]
pub struct SectorType {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: MobjRef,
    pub blockbox: [i32; 4],
    pub soundorg: Degenmobj,
    pub validcount: i32,
    pub thinglist: MobjRef,
    pub specialdata: SpecialRef,
    pub linecount: usize,
}
#[derive(Copy, Clone, Default)]
pub struct Line {
    pub v1: VertexRef,
    pub v2: VertexRef,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    /// Front and back side.
    pub sidenum: [Option<usize>; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: Slopetype,
    pub frontsector: crate::p_setup::SectorRef,
    pub backsector: crate::p_setup::SectorRef,
    pub validcount: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum Slopetype {
    #[default]
    StHorizontal = 0,
    StVertical = 1,
    StPositive = 2,
    StNegative = 3,
}
impl Slopetype {}
pub use Slopetype::*;
#[derive(Copy, Clone)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}
#[derive(Copy, Clone, Default)]
pub struct Degenmobj {
    pub x: Fixed,
    pub y: Fixed,
}
impl Line {
    /// Index of the front (0) or back (1) side, which must exist.
    pub fn side(&self, i: usize) -> usize {
        self.sidenum[i].expect("line has no such side")
    }
}
#[derive(Copy, Clone)]
pub struct Mpoint {
    pub x: Fixed,
    pub y: Fixed,
}
#[derive(Copy, Clone)]
pub struct Mline {
    pub a: Mpoint,
    pub b: Mpoint,
}
#[derive(Copy, Clone)]
pub struct Fline {
    pub a: Fpoint,
    pub b: Fpoint,
}
#[derive(Copy, Clone)]
pub struct Fpoint {
    pub x: i32,
    pub y: i32,
}
pub const INT_MAX: i32 = __INT_MAX__;
pub const MAXPLAYERS: usize = 4;
pub const ANGLETOFINESHIFT: i32 = 19;
pub const ML_SECRET: i32 = 32;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;
pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
pub const MAPBLOCKUNITS: i32 = 128;
pub const REDS: i32 = 256 - 5 * 16;
pub const REDRANGE: i32 = 16;
pub const GREENS: i32 = 7 * 16;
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
pub const SECRETWALLCOLORS: i32 = WALLCOLORS;
pub const GRIDCOLORS: i32 = GRAYS + GRAYSRANGE / 2;
pub const XHAIRCOLORS: i32 = GRAYS;
pub const AM_NUMMARKPOINTS: usize = 10;
pub const INITSCALEMTOF: f64 = 0.2f64 * FRACUNIT.0 as f64;
pub const M_ZOOMIN: i32 = (1.02f64 * FRACUNIT.0 as f64) as i32;
pub const M_ZOOMOUT: i32 = (FRACUNIT.0 as f64 / 1.02f64) as i32;
pub const LINE_NEVERSEE: i32 = ML_DONTDRAW;
pub const R_0: i32 = 8 * 16 * (1 << FRACBITS) / 7;
pub const R_1: i32 = 8 * 16 * (1 << FRACBITS) / 7;
pub const R: i32 = 1 << FRACBITS;
pub const __INT_MAX__: i32 = 2147483647;
pub const MAXEVENTS: i32 = 64;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Ammotype {
    AmClip = 0,
    AmShell = 1,
    AmCell = 2,
    AmMisl = 3,
    NUMAMMO = 4,
    AmNoammo = 5,
}
impl Ammotype {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => AmClip,
            1 => AmShell,
            2 => AmCell,
            3 => AmMisl,
            4 => NUMAMMO,
            5 => AmNoammo,
            _ => panic!("invalid ammotype_t: {}", v),
        }
    }
}
pub use Ammotype::*;
#[derive(Copy, Clone)]
pub struct Weaponinfo {
    pub ammo: Ammotype,
    pub upstate: Statenum,
    pub downstate: Statenum,
    pub readystate: Statenum,
    pub atkstate: Statenum,
    pub flashstate: Statenum,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMission {
    Doom = 0,
    Doom2 = 1,
    PackTnt = 2,
    PackPlut = 3,
    PackChex = 4,
    PackHacx = 5,
    Heretic = 6,
    Hexen = 7,
    Strife = 8,
    None_ = 9,
}
impl GameMission {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Doom,
            1 => Doom2,
            2 => PackTnt,
            3 => PackPlut,
            4 => PackChex,
            5 => PackHacx,
            6 => Heretic,
            7 => Hexen,
            8 => Strife,
            9 => None_,
            _ => panic!("invalid GameMission_t: {}", v),
        }
    }
}
pub use GameMission::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMode {
    Shareware = 0,
    Registered = 1,
    Commercial = 2,
    Retail = 3,
    Indetermined = 4,
}
impl GameMode {}
pub use GameMode::*;
pub const BTS_SAVESHIFT: u8 = 2;
pub const BTS_SAVEMASK: u8 = 28;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_PAUSE: u8 = 1;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_WEAPONMASK: u8 = 56;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIALMASK: u8 = 3;
pub const BT_SPECIAL: u8 = 128;
pub const BT_USE: u8 = 2;
pub const BT_ATTACK: u8 = 1;
pub type Sha1Digest = [Byte; 20];
#[derive(Copy, Clone)]
pub struct NetConnectData {
    pub gamemode: i32,
    pub gamemission: i32,
    pub lowres_turn: i32,
    pub drone: bool,
    pub max_players: i32,
    pub is_freedoom: i32,
    pub wad_sha1sum: Sha1Digest,
    pub player_class: i32,
}
#[derive(Copy, Clone)]
pub struct NetGamesettings {
    pub ticdup: i32,
    pub extratics: i32,
    pub deathmatch: i32,
    pub episode: usize,
    pub nomonsters: i32,
    pub fast_monsters: i32,
    pub respawn_monsters: i32,
    pub map: usize,
    pub skill: i32,
    pub gameversion: i32,
    pub lowres_turn: i32,
    pub new_sync: i32,
    pub timelimit: i32,
    pub loadgame: i32,
    pub num_players: i32,
    pub consoleplayer: usize,
    pub player_classes: [i32; 8],
}
pub type NetgameStartupCallback = Option<fn(&mut GameState, i32, i32) -> bool>;
#[derive(Copy, Clone)]
pub struct LoopInterface {
    pub process_events_hook: fn(&mut GameState) -> (),
    pub build_ticcmd_hook: fn(&mut GameState, &mut Ticcmd, i32) -> (),
    pub run_tic: fn(&mut GameState, &TiccmdSet) -> (),
    pub run_menu: fn(&mut GameState) -> (),
}
#[derive(Copy, Clone)]
pub struct TiccmdSet {
    pub cmds: [Ticcmd; 8],
    pub ingame: [bool; 8],
}
pub type AtexitFunc = fn(&mut GameState);
pub const NET_MAXPLAYERS: i32 = 8;
pub const BACKUPTICS: i32 = 128;
pub const TICRATE: i32 = 35;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameVersion {
    ExeDoom1_2 = 0,
    ExeDoom1_666 = 1,
    ExeDoom1_7 = 2,
    ExeDoom1_8 = 3,
    ExeDoom1_9 = 4,
    ExeHacx = 5,
    ExeUltimate = 6,
    ExeFinal = 7,
    ExeFinal2 = 8,
    ExeChex = 9,
    ExeHeretic1_3 = 10,
    ExeHexen1_1 = 11,
    ExeStrife1_2 = 12,
    ExeStrife1_31 = 13,
}
impl GameVersion {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ExeDoom1_2,
            1 => ExeDoom1_666,
            2 => ExeDoom1_7,
            3 => ExeDoom1_8,
            4 => ExeDoom1_9,
            5 => ExeHacx,
            6 => ExeUltimate,
            7 => ExeFinal,
            8 => ExeFinal2,
            9 => ExeChex,
            10 => ExeHeretic1_3,
            11 => ExeHexen1_1,
            12 => ExeStrife1_2,
            13 => ExeStrife1_31,
            _ => panic!("invalid GameVersion_t: {}", v),
        }
    }
}
pub use GameVersion::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Skill {
    SkBaby = 0,
    SkEasy = 1,
    SkMedium = 2,
    SkHard = 3,
    SkNightmare = 4,
}
impl Skill {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => SkBaby,
            1 => SkEasy,
            2 => SkMedium,
            3 => SkHard,
            4 => SkNightmare,
            _ => panic!("invalid skill_t: {}", v),
        }
    }
}
pub use Skill::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Gamestate {
    GsForceWipe = -1,
    GsLevel = 0,
    GsIntermission = 1,
    GsFinale = 2,
    GsDemoscreen = 3,
}
impl Gamestate {}
pub use Gamestate::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Gameaction {
    GaNothing = 0,
    GaLoadlevel = 1,
    GaNewgame = 2,
    GaLoadgame = 3,
    GaSavegame = 4,
    GaPlaydemo = 5,
    GaCompleted = 6,
    GaVictory = 7,
    GaWorlddone = 8,
    GaScreenshot = 9,
}
impl Gameaction {}
pub use Gameaction::*;
pub const NUMMUSIC: usize = 68;
pub const MUS_DM2INT: usize = 67;
pub const MUS_DM2TTL: usize = 66;
pub const MUS_READ_M: usize = 65;
pub const MUS_EVIL: usize = 63;
pub const MUS_RUNNIN: usize = 33;
pub const MUS_INTROA: usize = 32;
pub const MUS_VICTOR: usize = 31;
pub const MUS_BUNNY: usize = 30;
pub const MUS_INTRO: usize = 29;
pub const MUS_INTER: usize = 28;
pub const MUS_E3M4: usize = 22;
pub const MUS_E3M3: usize = 21;
pub const MUS_E3M2: usize = 20;
pub const MUS_E2M7: usize = 16;
pub const MUS_E2M6: usize = 15;
pub const MUS_E2M5: usize = 14;
pub const MUS_E2M4: usize = 13;
pub const MUS_E1M9: usize = 9;
pub const MUS_E1M5: usize = 5;
pub const MUS_E1M1: usize = 1;
pub const MUS_NONE: usize = 0;
pub const WIPE_MELT: i32 = 1;
pub const PACKAGE_STRING: &str = "Doom Generic 0.1";
pub const D_DEVSTR: &str = "Development mode ON.\n";
pub const HUSTR_KEYGREEN: u8 = b'g';
pub const HUSTR_KEYINDIGO: u8 = b'i';
pub const HUSTR_KEYBROWN: u8 = b'b';
pub const HUSTR_KEYRED: u8 = b'r';
pub const ANG90: Angle = Angle(0x40000000);
pub const ANG270: Angle = Angle(0xc0000000);
pub type Pixel = u32;
pub const DOOMGENERIC_RESX: i32 = 640;
pub const DOOMGENERIC_RESY: i32 = 400;
pub const KEY_ENTER: u8 = 13;
pub const KEY_BACKSPACE: u8 = 0x7f;
pub const KEY_RIGHTARROW: u8 = 0xae;
pub const KEY_LEFTARROW: u8 = 0xac;
pub const KEY_UPARROW: u8 = 0xad;
pub const KEY_DOWNARROW: u8 = 0xaf;
pub const KEY_STRAFE_L: u8 = 0xa0;
pub const KEY_STRAFE_R: u8 = 0xa1;
pub const KEY_USE: u8 = 0xa2;
pub const KEY_FIRE: u8 = 0xa3;
pub const KEY_ESCAPE: u8 = 27;
pub const KEY_TAB: u8 = 9;
pub const KEY_F1: u8 = 0x80 + 0x3b;
pub const KEY_F2: u8 = 0x80 + 0x3c;
pub const KEY_F3: u8 = 0x80 + 0x3d;
pub const KEY_F4: u8 = 0x80 + 0x3e;
pub const KEY_F5: u8 = 0x80 + 0x3f;
pub const KEY_F6: u8 = 0x80 + 0x40;
pub const KEY_F7: u8 = 0x80 + 0x41;
pub const KEY_F8: u8 = 0x80 + 0x42;
pub const KEY_F9: u8 = 0x80 + 0x43;
pub const KEY_F10: u8 = 0x80 + 0x44;
pub const KEY_F11: u8 = 0x80 + 0x57;
pub const KEY_F12: u8 = 0x80 + 0x58;
pub const KEY_RSHIFT: u8 = 0x80 + 0x36;
pub const KEY_RCTRL: u8 = 0x80 + 0x1d;
pub const KEY_RALT: u8 = 0x80 + 0x38;
pub type Sfxenum = usize;
pub const NUMSFX: Sfxenum = 109;
pub const SFX_RADIO: Sfxenum = 108;
pub const SFX_SKEATK: Sfxenum = 107;
pub const SFX_SKESIT: Sfxenum = 106;
pub const SFX_SKEACT: Sfxenum = 105;
pub const SFX_KEENDT: Sfxenum = 104;
pub const SFX_KEENPN: Sfxenum = 103;
pub const SFX_SSDTH: Sfxenum = 102;
pub const SFX_SSSIT: Sfxenum = 101;
pub const SFX_MANDTH: Sfxenum = 100;
pub const SFX_MANATK: Sfxenum = 99;
pub const SFX_BOSDTH: Sfxenum = 98;
pub const SFX_BOSPN: Sfxenum = 97;
pub const SFX_BOSSIT: Sfxenum = 96;
pub const SFX_BOSCUB: Sfxenum = 95;
pub const SFX_BOSPIT: Sfxenum = 94;
pub const SFX_GETPOW: Sfxenum = 93;
pub const SFX_FLAMST: Sfxenum = 92;
pub const SFX_FLAME: Sfxenum = 91;
pub const SFX_ITMBK: Sfxenum = 90;
pub const SFX_BDCLS: Sfxenum = 89;
pub const SFX_BDOPN: Sfxenum = 88;
pub const SFX_TINK: Sfxenum = 87;
pub const SFX_METAL: Sfxenum = 85;
pub const SFX_HOOF: Sfxenum = 84;
pub const SFX_PUNCH: Sfxenum = 83;
pub const SFX_BAREXP: Sfxenum = 82;
pub const SFX_NOWAY: Sfxenum = 81;
pub const SFX_VILACT: Sfxenum = 80;
pub const SFX_BSPWLK: Sfxenum = 79;
pub const SFX_BSPACT: Sfxenum = 78;
pub const SFX_DMACT: Sfxenum = 77;
pub const SFX_BGACT: Sfxenum = 76;
pub const SFX_POSACT: Sfxenum = 75;
pub const SFX_SKEDTH: Sfxenum = 74;
pub const SFX_PEDTH: Sfxenum = 73;
pub const SFX_KNTDTH: Sfxenum = 72;
pub const SFX_VILDTH: Sfxenum = 71;
pub const SFX_BSPDTH: Sfxenum = 70;
pub const SFX_SPIDTH: Sfxenum = 69;
pub const SFX_CYBDTH: Sfxenum = 68;
pub const SFX_BRSDTH: Sfxenum = 67;
pub const SFX_CACDTH: Sfxenum = 65;
pub const SFX_SGTDTH: Sfxenum = 64;
pub const SFX_BGDTH1: Sfxenum = 62;
pub const SFX_BGDTH2: Sfxenum = 63;
pub const SFX_PODTH2: Sfxenum = 60;
pub const SFX_PODTH3: Sfxenum = 61;
pub const SFX_PODTH1: Sfxenum = 59;
pub const SFX_PDIEHI: Sfxenum = 58;
pub const SFX_PLDETH: Sfxenum = 57;
pub const SFX_SKESWG: Sfxenum = 56;
pub const SFX_CLAW: Sfxenum = 55;
pub const SFX_VILATK: Sfxenum = 54;
pub const SFX_SKEPCH: Sfxenum = 53;
pub const SFX_SGTATK: Sfxenum = 52;
pub const SFX_SKLATK: Sfxenum = 51;
pub const SFX_PESIT: Sfxenum = 50;
pub const SFX_MANSIT: Sfxenum = 49;
pub const SFX_VILSIT: Sfxenum = 48;
pub const SFX_KNTSIT: Sfxenum = 47;
pub const SFX_BSPSIT: Sfxenum = 46;
pub const SFX_SPISIT: Sfxenum = 45;
pub const SFX_CYBSIT: Sfxenum = 44;
pub const SFX_BRSSIT: Sfxenum = 43;
pub const SFX_CACSIT: Sfxenum = 42;
pub const SFX_SGTSIT: Sfxenum = 41;
pub const SFX_BGSIT1: Sfxenum = 39;
pub const SFX_BGSIT2: Sfxenum = 40;
pub const SFX_POSIT3: Sfxenum = 38;
pub const SFX_POSIT2: Sfxenum = 37;
pub const SFX_POSIT1: Sfxenum = 36;
pub const SFX_TELEPT: Sfxenum = 35;
pub const SFX_OOF: Sfxenum = 34;
pub const SFX_WPNUP: Sfxenum = 33;
pub const SFX_ITEMUP: Sfxenum = 32;
pub const SFX_SLOP: Sfxenum = 31;
pub const SFX_PEPAIN: Sfxenum = 30;
pub const SFX_MNPAIN: Sfxenum = 29;
pub const SFX_VIPAIN: Sfxenum = 28;
pub const SFX_POPAIN: Sfxenum = 27;
pub const SFX_DMPAIN: Sfxenum = 26;
pub const SFX_PLPAIN: Sfxenum = 25;
pub const SFX_SWTCHX: Sfxenum = 24;
pub const SFX_SWTCHN: Sfxenum = 23;
pub const SFX_STNMOV: Sfxenum = 22;
pub const SFX_DORCLS: Sfxenum = 21;
pub const SFX_DOROPN: Sfxenum = 20;
pub const SFX_PSTOP: Sfxenum = 19;
pub const SFX_PSTART: Sfxenum = 18;
pub const SFX_FIRXPL: Sfxenum = 17;
pub const SFX_FIRSHT: Sfxenum = 16;
pub const SFX_RXPLOD: Sfxenum = 15;
pub const SFX_RLAUNC: Sfxenum = 14;
pub const SFX_SAWHIT: Sfxenum = 13;
pub const SFX_SAWFUL: Sfxenum = 12;
pub const SFX_SAWIDL: Sfxenum = 11;
pub const SFX_SAWUP: Sfxenum = 10;
pub const SFX_BFG: Sfxenum = 9;
pub const SFX_PLASMA: Sfxenum = 8;
pub const SFX_DBLOAD: Sfxenum = 7;
pub const SFX_DBCLS: Sfxenum = 6;
pub const SFX_DBOPN: Sfxenum = 5;
pub const SFX_DSHTGN: Sfxenum = 4;
pub const SFX_SGCOCK: Sfxenum = 3;
pub const SFX_SHOTGN: Sfxenum = 2;
pub const SFX_PISTOL: Sfxenum = 1;
pub const SFX_NONE: Sfxenum = 0;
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
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Finalestage {
    FStageText = 0,
    FStageArtscreen = 1,
    FStageCast = 2,
}
impl Finalestage {}
pub use Finalestage::*;
#[derive(Copy, Clone)]
pub struct Textscreen {
    pub mission: GameMission,
    pub episode: usize,
    pub level: usize,
    pub background: &'static str,
    pub text: &'static str,
}
#[derive(Copy, Clone)]
pub struct Castinfo {
    pub name: &'static str,
    pub type_0: Mobjtype,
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
pub const MF_TRANSSHIFT: i32 = 26;
pub const MF_TRANSLATION: i32 = 201326592;
pub const MF_NOTDMATCH: i32 = 33554432;
pub const MF_SKULLFLY: i32 = 16777216;
pub const MF_COUNTITEM: i32 = 8388608;
pub const MF_COUNTKILL: i32 = 4194304;
pub const MF_INFLOAT: i32 = 2097152;
pub const MF_CORPSE: i32 = 1048576;
pub const MF_NOBLOOD: i32 = 524288;
pub const MF_SHADOW: i32 = 262144;
pub const MF_DROPPED: i32 = 131072;
pub const MF_MISSILE: i32 = 65536;
pub const MF_TELEPORT: i32 = 32768;
pub const MF_FLOAT: i32 = 16384;
pub const MF_NOCLIP: i32 = 4096;
pub const MF_PICKUP: i32 = 2048;
pub const MF_DROPOFF: i32 = 1024;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_AMBUSH: i32 = 32;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_SOLID: i32 = 2;
pub const MF_SPECIAL: i32 = 1;
#[derive(Copy, Clone)]
pub struct Wbplayerstruct {
    pub in_0: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}
#[derive(Copy, Clone)]
pub struct Wbstartstruct {
    pub epsd: usize,
    pub didsecret: bool,
    /// Map numbers counted from 0 of the finished and the next level.
    pub last: usize,
    pub next: usize,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [Wbplayerstruct; 4],
}
#[derive(Copy, Clone)]
pub struct WeaponOrder {
    pub weapon: Weapontype,
    pub weapon_num: Weapontype,
}
pub const DEH_DEFAULT_INITIAL_HEALTH: i32 = 100;
pub const DEH_DEFAULT_INITIAL_BULLETS: i32 = 50;
pub const DEH_INITIAL_HEALTH: i32 = DEH_DEFAULT_INITIAL_HEALTH;
pub const DEH_INITIAL_BULLETS: i32 = DEH_DEFAULT_INITIAL_BULLETS;
pub const DOOM_191_VERSION: i32 = 111;
pub const ANG45: Angle = Angle(0x20000000);
pub const TURBOTHRESHOLD: i32 = 0x32_i32;
pub const SLOWTURNTICS: i32 = 6;
pub const MAX_JOY_BUTTONS: i32 = 20;
pub const BODYQUESIZE: i32 = 32;
pub const DEMOMARKER: i32 = 0x80_i32;
pub const MAX_MOUSE_BUTTONS: i32 = 8;
pub const HU_MAXLINELENGTH: i32 = 80;
pub const KEY_LALT: u8 = KEY_RALT;
pub const HU_BROADCAST: u8 = 5;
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
#[derive(Copy, Clone)]
pub struct SfxinfoStruct {
    pub name: [u8; 9],
    pub priority: i32,
    pub link: Option<usize>,
    pub volume: i32,
    pub usefulness: i32,
    pub lumpnum: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Snddevice {
    SnddeviceAdlib = 2,
    SnddeviceSb = 3,
}
impl Snddevice {}
pub use Snddevice::*;
#[derive(Copy, Clone, Default)]
pub struct FBScreenInfo {
    pub xres: u32,
    pub yres: u32,
    pub xres_virtual: u32,
    pub yres_virtual: u32,
    pub bits_per_pixel: u32,
    pub red: FBBitField,
    pub green: FBBitField,
    pub blue: FBBitField,
    pub transp: FBBitField,
}
#[derive(Copy, Clone, Default)]
pub struct FBBitField {
    pub offset: u32,
    pub length: u32,
}
#[derive(Copy, Clone)]
pub struct Bgra {
    // bytes in memory order: b, g, r, a
    pub b_g_r_a: [u8; 4],
}
#[derive(Copy, Clone)]
pub struct Col {
    pub r: Byte,
    pub g: Byte,
    pub b: Byte,
}
pub const BOXRIGHT: usize = 3;
pub const BOXLEFT: usize = 2;
pub const BOXBOTTOM: usize = 1;
pub const BOXTOP: usize = 0;
pub const INT_MIN: i32 = -__INT_MAX__ - 1;
pub const KEY_PAUSE: u8 = 0xff;
pub const KEY_MINUS: u8 = 0x2d;
pub const KEY_CAPSLOCK: u8 = 0x80 + 0x3a;
pub const KEY_SCRLCK: u8 = 0x80 + 0x46;
pub const KEY_EQUALS: u8 = 0x3d;
#[derive(Copy, Clone)]
pub struct Menuitem {
    /// -1: a gap, 0: greyed out, 1: selectable, 2: a slider changed with left and right.
    pub status: i32,
    pub name: [u8; 10],
    pub routine: Option<fn(&mut GameState, usize) -> ()>,
    pub alpha_key: u8,
}
#[derive(Clone)]
pub struct Menu {
    pub numitems: usize,
    /// index into `MMenuState::menus` (`MENU_*`)
    pub prev_menu: Option<usize>,
    pub items: Vec<Menuitem>,
    pub routine: Option<fn(&mut GameState) -> ()>,
    pub x: i32,
    pub y: i32,
    pub last_on: usize,
}
pub const READ2_END: usize = 1;
pub const READ1_END: usize = 1;
pub const LOAD_END: usize = 6;
pub const SCRNSIZE: usize = 3;
pub const MOUSESENS: usize = 5;
pub const MESSAGES: usize = 1;
pub const DETAIL: usize = 2;
pub const MUSIC_VOL: usize = 2;
pub const SFX_VOL: usize = 0;
pub const SOUND_END: usize = 4;
pub const OPT_END: usize = 8;
pub const EP1: usize = 0;
pub const HURTME: usize = 2;
pub const NIGHTMARE: usize = 4;
pub const NEWG_END: usize = 5;
pub const EP_END: usize = 4;
pub const MAIN_END: usize = 6;
pub const QUITDOOM: usize = 5;
pub const READTHIS: usize = 4;
pub const KEY_NUMLOCK: u8 = 0x80 + 0x45;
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
pub enum Card {
    ItBluecard = 0,
    ItYellowcard = 1,
    ItRedcard = 2,
    ItBlueskull = 3,
    ItYellowskull = 4,
    ItRedskull = 5,
    NUMCARDS = 6,
}
impl Card {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ItBluecard,
            1 => ItYellowcard,
            2 => ItRedcard,
            3 => ItBlueskull,
            4 => ItYellowskull,
            5 => ItRedskull,
            6 => NUMCARDS,
            _ => panic!("invalid card_t: {}", v),
        }
    }
}
pub use Card::*;
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum CeilingKind {
    #[default]
    LowerToFloor = 0,
    RaiseToHighest = 1,
    LowerAndCrush = 2,
    CrushAndRaise = 3,
    FastCrushAndRaise = 4,
    SilentCrushAndRaise = 5,
}
impl CeilingKind {}
pub use CeilingKind::*;
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct CeilingType {
    pub type_0: CeilingKind,
    pub sector: SectorRef,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: bool,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ResultKind {
    Moved = 0,
    Crushed = 1,
    Pastdest = 2,
}
impl ResultKind {}
pub use ResultKind::*;
pub const CEILSPEED: i32 = FRACUNIT.0;
pub const MAXCEILINGS: usize = 30;
#[derive(Copy, Clone, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i16,
    pub bottomtexture: i16,
    pub midtexture: i16,
    pub sector: SectorRef,
}
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum PlatKind {
    #[default]
    Up = 0,
    Down = 1,
    Waiting = 2,
    InStasis = 3,
}
impl PlatKind {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Up,
            1 => Down,
            2 => Waiting,
            3 => InStasis,
            _ => panic!("invalid plat_e: {}", v),
        }
    }
}
pub use PlatKind::*;
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum Plattype {
    #[default]
    PerpetualRaise = 0,
    DownWaitUpStay = 1,
    RaiseAndChange = 2,
    RaiseToNearestAndChange = 3,
    BlazeDwus = 4,
}
impl Plattype {}
pub use Plattype::*;
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct PlatType {
    pub sector: SectorRef,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: PlatKind,
    pub oldstatus: PlatKind,
    pub crush: bool,
    pub tag: i32,
    pub type_0: Plattype,
}
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum Vldoor {
    #[default]
    VldNormal = 0,
    VldClose30thenOpen = 1,
    VldClose = 2,
    VldOpen = 3,
    VldRaiseIn5mins = 4,
    VldBlazeRaise = 5,
    VldBlazeOpen = 6,
    VldBlazeClose = 7,
}
impl Vldoor {}
pub use Vldoor::*;
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct VldoorType {
    pub type_0: Vldoor,
    pub sector: SectorRef,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}
pub const VDOORWAIT: i32 = 150;
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum FloorKind {
    #[default]
    LowerFloor = 0,
    LowerFloorToLowest = 1,
    TurboLower = 2,
    RaiseFloor = 3,
    RaiseFloorToNearest = 4,
    RaiseToTexture = 5,
    LowerAndChange = 6,
    RaiseFloor24 = 7,
    RaiseFloor24andChange = 8,
    RaiseFloorCrush = 9,
    RaiseFloorTurbo = 10,
    DonutRaise = 11,
    RaiseFloor512 = 12,
}
impl FloorKind {}
pub use FloorKind::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Dirtype {
    DiEast = 0,
    DiNortheast = 1,
    DiNorth = 2,
    DiNorthwest = 3,
    DiWest = 4,
    DiSouthwest = 5,
    DiSouth = 6,
    DiSoutheast = 7,
    DiNodir = 8,
}
impl Dirtype {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => DiEast,
            1 => DiNortheast,
            2 => DiNorth,
            3 => DiNorthwest,
            4 => DiWest,
            5 => DiSouthwest,
            6 => DiSouth,
            7 => DiSoutheast,
            8 => DiNodir,
            _ => panic!("invalid dirtype_t: {}", v),
        }
    }
}
pub use Dirtype::*;
pub const ANG180: Angle = Angle(0x80000000);
pub const ML_TWOSIDED: i32 = 4;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const FLOATSPEED: Fixed = Fixed::from_int(4);
pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MELEERANGE: Fixed = Fixed::from_int(64);
pub const MISSILERANGE: Fixed = Fixed::from_int(32 * 64);
pub const FATSPREAD: Angle = Angle(ANG90.0 / 8);
pub const SKULLSPEED: Fixed = Fixed::from_int(20);
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Stair {
    Build8 = 0,
    Turbo16 = 1,
}
impl Stair {}
pub use Stair::*;
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Floormove {
    pub type_0: FloorKind,
    pub crush: bool,
    pub sector: SectorRef,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}
pub const FLOORSPEED: i32 = FRACUNIT.0;
pub const IRONTICS: i32 = 2100;
pub const INFRATICS: i32 = 4200;
pub const INVISTICS: i32 = 2100;
pub const INVULNTICS: i32 = 1050;
pub const CF_NOMOMENTUM: i32 = 4;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOCLIP: i32 = 1;
pub const DEH_DEFAULT_MAX_HEALTH: i32 = 200;
pub const DEH_DEFAULT_MAX_ARMOR: i32 = 200;
pub const DEH_DEFAULT_GREEN_ARMOR_CLASS: i32 = 1;
pub const DEH_DEFAULT_BLUE_ARMOR_CLASS: i32 = 2;
pub const DEH_DEFAULT_MAX_SOULSPHERE: i32 = 200;
pub const DEH_DEFAULT_SOULSPHERE_HEALTH: i32 = 100;
pub const DEH_DEFAULT_MEGASPHERE_HEALTH: i32 = 200;
pub const DEH_MAX_HEALTH: i32 = DEH_DEFAULT_MAX_HEALTH;
pub const DEH_MAX_ARMOR: i32 = DEH_DEFAULT_MAX_ARMOR;
pub const DEH_GREEN_ARMOR_CLASS: i32 = DEH_DEFAULT_GREEN_ARMOR_CLASS;
pub const DEH_BLUE_ARMOR_CLASS: i32 = DEH_DEFAULT_BLUE_ARMOR_CLASS;
pub const DEH_MAX_SOULSPHERE: i32 = DEH_DEFAULT_MAX_SOULSPHERE;
pub const DEH_SOULSPHERE_HEALTH: i32 = DEH_DEFAULT_SOULSPHERE_HEALTH;
pub const DEH_MEGASPHERE_HEALTH: i32 = DEH_DEFAULT_MEGASPHERE_HEALTH;
pub const MAXHEALTH: i32 = 100;
pub const BASETHRESHOLD: i32 = 100;
pub const ONFLOORZ: i32 = INT_MIN;
pub const BONUSADD: i32 = 6;
#[derive(Copy, Clone, Default)]
pub struct Fireflicker {
    pub sector: SectorRef,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Lightflash {
    pub sector: SectorRef,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct StrobeType {
    pub sector: SectorRef,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct GlowType {
    pub sector: SectorRef,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}
pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
pub const SLOWDARK: i32 = 35;
#[derive(Copy, Clone)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}
#[derive(Copy, Clone)]
pub struct Intercept {
    pub frac: Fixed,
    pub isaline: bool,
    pub d: InterceptTarget,
}
#[derive(Copy, Clone)]
pub struct InterceptTarget {
    pub thing: MobjRef,
    pub line: LineRef,
}
pub const DEH_DEFAULT_SPECIES_INFIGHTING: i32 = 0;
pub const DEH_SPECIES_INFIGHTING: i32 = DEH_DEFAULT_SPECIES_INFIGHTING;
pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const USERANGE: Fixed = Fixed::from_int(64);
pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const MAXSPECIALCROSS_ORIGINAL: i32 = 8;
pub const DEFAULT_SPECHIT_MAGIC: i32 = 0x1c09c98_i32;
pub const MAPBLOCKSIZE: Fixed = Fixed::from_int(MAPBLOCKUNITS);
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
pub const MAXINTERCEPTS_ORIGINAL: i32 = 128;
pub const PT_EARLYOUT: i32 = 4;
pub const MTF_AMBUSH: i32 = 8;
pub const VIEWHEIGHT: Fixed = Fixed::from_int(41);
pub const GRAVITY: i32 = FRACUNIT.0;
pub const MAXMOVE: Fixed = Fixed::from_int(30);
pub const ONCEILINGZ: i32 = INT_MAX;
pub const ITEMQUESIZE: i32 = 128;
pub const STOPSPEED: i32 = 0x1000_i32;
pub const FRICTION: i32 = 0xe800_i32;
pub const PLATWAIT: i32 = 3;
pub const PLATSPEED: i32 = FRACUNIT.0;
pub const MAXPLATS: usize = 30;
pub const NUMPSPRITES: usize = 2;
pub const PS_FLASH: usize = 1;
pub const PS_WEAPON: usize = 0;
pub const DEH_DEFAULT_BFG_CELLS_PER_SHOT: i32 = 40;
pub const DEH_BFG_CELLS_PER_SHOT: i32 = DEH_DEFAULT_BFG_CELLS_PER_SHOT;
pub const FINEANGLES: i32 = 8192;
pub const FINEMASK: i32 = FINEANGLES - 1;
pub const ML_BLOCKMAP: i32 = 10;
pub const ML_REJECT: i32 = 9;
pub const ML_SECTORS: i32 = 8;
pub const ML_NODES: i32 = 7;
pub const ML_SSECTORS: i32 = 6;
pub const ML_SEGS: i32 = 5;
pub const ML_VERTEXES: i32 = 4;
pub const ML_SIDEDEFS: i32 = 3;
pub const ML_LINEDEFS: i32 = 2;
pub const ML_THINGS: i32 = 1;
#[derive(Copy, Clone, Default)]
pub struct Seg {
    pub v1: VertexRef,
    pub v2: VertexRef,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: SideRef,
    pub linedef: LineRef,
    pub frontsector: crate::p_setup::SectorRef,
    pub backsector: crate::p_setup::SectorRef,
}
#[derive(Copy, Clone, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: i32 = 0x8000_i32;
#[derive(Copy, Clone)]
pub struct Animdef {
    pub istexture: Option<bool>,
    pub endname: [u8; 9],
    pub startname: [u8; 9],
    pub speed: i32,
}
#[derive(Copy, Clone)]
pub struct Button {
    pub line: LineRef,
    pub where_0: Bwhere,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: crate::s_sound::SoundOrigin,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Bwhere {
    Upper = 0,
    Middle = 1,
    Lower = 2,
}
impl Bwhere {}
pub use Bwhere::*;
pub const FASTDARK: i32 = 15;
pub const MAXBUTTONS: usize = 16;
pub const MAXLINEANIMS: i32 = 64;
pub const MAX_ADJOINING_SECTORS: i32 = 20;
pub const DONUT_FLOORHEIGHT_DEFAULT: i32 = 0;
pub const DONUT_FLOORPIC_DEFAULT: i32 = 0x16_i32;
#[derive(Copy, Clone)]
pub struct Switchlist {
    pub name1: [u8; 9],
    pub name2: [u8; 9],
    pub episode: i16,
}
pub const MAXSWITCHES: i32 = 50;
pub const BUTTONTIME: i32 = 35;
pub const INVERSECOLORMAP: i32 = 32;
pub const MAXBOB: i32 = 0x100000_i32;
pub const ANG5: Angle = Angle(ANG90.0 / 18);
#[derive(Copy, Clone)]
pub struct Drawseg {
    pub curline: SegRef,
    pub x1: i32,
    pub x2: i32,
    pub scale1: Fixed,
    pub scale2: Fixed,
    pub scalestep: Fixed,
    pub silhouette: i32,
    pub bsilheight: Fixed,
    pub tsilheight: Fixed,
    /// offsets into `RPlaneState::clipmem` of column 0 (CLIP_NULL for none)
    pub sprtopclip: isize,
    pub sprbottomclip: isize,
    pub maskedtexturecol: isize,
}
#[derive(Copy, Clone)]
pub struct Cliprange {
    pub first: i32,
    pub last: i32,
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
#[derive(Copy, Clone)]
pub struct Musicinfo {
    pub name: &'static str,
    pub lumpnum: i32,
    pub handle: usize,
}
#[derive(Copy, Clone)]
pub struct ChannelType {
    pub sfxinfo: Option<usize>,
    pub origin: crate::s_sound::SoundOrigin,
    pub handle: usize,
}
pub const S_CLIPPING_DIST: Fixed = Fixed::from_int(1200);
pub const S_CLOSE_DIST: Fixed = Fixed::from_int(200);
pub const S_ATTENUATOR: i32 = (S_CLIPPING_DIST.0 - S_CLOSE_DIST.0) >> FRACBITS;
pub const S_STEREO_SWING: Fixed = Fixed::from_int(96);
pub const NORM_SEP: i32 = 128;
#[derive(Copy, Clone)]
pub struct Sha1Context {
    pub h0: u32,
    pub h1: u32,
    pub h2: u32,
    pub h3: u32,
    pub h4: u32,
    pub nblocks: u32,
    pub buf: [Byte; 64],
    pub count: i32,
}
pub const ST_HEIGHT: i32 = 32;
pub const ST_Y: i32 = SCREENHEIGHT - ST_HEIGHT;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum StStateenum {
    AutomapState = 0,
    FirstPersonState = 1,
}
impl StStateenum {}
pub use StStateenum::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum StChatstateenum {
    StartChatState = 0,
}
impl StChatstateenum {}
pub use StChatstateenum::*;
pub const DEH_DEFAULT_GOD_MODE_HEALTH: i32 = 100;
pub const DEH_DEFAULT_IDFA_ARMOR: i32 = 200;
pub const DEH_DEFAULT_IDFA_ARMOR_CLASS: i32 = 2;
pub const DEH_DEFAULT_IDKFA_ARMOR: i32 = 200;
pub const DEH_DEFAULT_IDKFA_ARMOR_CLASS: i32 = 2;
pub const DEH_GOD_MODE_HEALTH: i32 = DEH_DEFAULT_GOD_MODE_HEALTH;
pub const DEH_IDFA_ARMOR: i32 = DEH_DEFAULT_IDFA_ARMOR;
pub const DEH_IDFA_ARMOR_CLASS: i32 = DEH_DEFAULT_IDFA_ARMOR_CLASS;
pub const DEH_IDKFA_ARMOR: i32 = DEH_DEFAULT_IDKFA_ARMOR;
pub const DEH_IDKFA_ARMOR_CLASS: i32 = DEH_DEFAULT_IDKFA_ARMOR_CLASS;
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
pub const SLOPERANGE: i32 = 2048;
pub const MOUSE_SPEED_BOX_WIDTH: i32 = 120;
pub const MOUSE_SPEED_BOX_HEIGHT: i32 = 9;
#[derive(Copy, Clone)]
pub struct UniqueLump {
    pub mission: GameMission,
    pub lumpname: &'static str,
}
pub const PROGRAM_PREFIX: &str = "doomgeneric";
pub type Stateenum = i32;
pub const SHOW_NEXT_LOC: Stateenum = 1;
pub const STAT_COUNT: Stateenum = 0;
pub const NO_STATE: Stateenum = -1;
#[derive(Copy, Clone)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Animenum {
    AnimAlways = 0,
    AnimRandom = 1,
    AnimLevel = 2,
}
impl Animenum {}
pub use Animenum::*;
pub const NUMMAPS: usize = 9;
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

/// Lets the arrays with one slot per variant be indexed by the enum itself.
macro_rules! index_by_enum {
    ($e:ident, $len:literal) => {
        impl<T> core::ops::Index<$e> for [T; $len] {
            type Output = T;
            fn index(&self, i: $e) -> &T {
                &self[i as usize]
            }
        }
        impl<T> core::ops::IndexMut<$e> for [T; $len] {
            fn index_mut(&mut self, i: $e) -> &mut T {
                &mut self[i as usize]
            }
        }
    };
}
index_by_enum!(Weapontype, 9);
index_by_enum!(Powertype, 6);
index_by_enum!(Card, 6);
index_by_enum!(Ammotype, 4);
pub const AMMO_COUNT: usize = 4;
pub const WEAPON_COUNT: usize = 9;
pub const CARD_COUNT: usize = 6;
pub const POWER_COUNT: usize = 6;
