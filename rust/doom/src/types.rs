use crate::src::game::{GameState};
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type uint8_t = __uint8_t;
pub type boolean = ::core::ffi::c_uint;
pub type byte = uint8_t;
pub type C2RustUnnamed_PU_NUM_TAGS = ::core::ffi::c_uint;
pub const PU_NUM_TAGS: C2RustUnnamed_PU_NUM_TAGS = 9;
pub const PU_CACHE: C2RustUnnamed_PU_NUM_TAGS = 8;
pub const PU_PURGELEVEL: C2RustUnnamed_PU_NUM_TAGS = 7;
pub const PU_LEVSPEC: C2RustUnnamed_PU_NUM_TAGS = 6;
pub const PU_LEVEL: C2RustUnnamed_PU_NUM_TAGS = 5;
pub const PU_FREE: C2RustUnnamed_PU_NUM_TAGS = 4;
pub const PU_MUSIC: C2RustUnnamed_PU_NUM_TAGS = 3;
pub const PU_SOUND: C2RustUnnamed_PU_NUM_TAGS = 2;
pub const PU_STATIC: C2RustUnnamed_PU_NUM_TAGS = 1;
pub type weapontype_t = ::core::ffi::c_uint;
pub const wp_nochange: weapontype_t = 10;
pub const NUMWEAPONS: weapontype_t = 9;
pub const wp_supershotgun: weapontype_t = 8;
pub const wp_chainsaw: weapontype_t = 7;
pub const wp_bfg: weapontype_t = 6;
pub const wp_plasma: weapontype_t = 5;
pub const wp_missile: weapontype_t = 4;
pub const wp_chaingun: weapontype_t = 3;
pub const wp_shotgun: weapontype_t = 2;
pub const wp_pistol: weapontype_t = 1;
pub const wp_fist: weapontype_t = 0;
pub type C2RustUnnamed_NUMPOWERS = ::core::ffi::c_uint;
pub const NUMPOWERS: C2RustUnnamed_NUMPOWERS = 6;
pub const pw_infrared: C2RustUnnamed_NUMPOWERS = 5;
pub const pw_allmap: C2RustUnnamed_NUMPOWERS = 4;
pub const pw_ironfeet: C2RustUnnamed_NUMPOWERS = 3;
pub const pw_invisibility: C2RustUnnamed_NUMPOWERS = 2;
pub const pw_strength: C2RustUnnamed_NUMPOWERS = 1;
pub const pw_invulnerability: C2RustUnnamed_NUMPOWERS = 0;
pub type evtype_t = ::core::ffi::c_uint;
pub const ev_quit: evtype_t = 4;
pub const ev_joystick: evtype_t = 3;
pub const ev_mouse: evtype_t = 2;
pub const ev_keyup: evtype_t = 1;
pub const ev_keydown: evtype_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct event_t {
    pub type_0: evtype_t,
    pub data1: ::core::ffi::c_int,
    pub data2: ::core::ffi::c_int,
    pub data3: ::core::ffi::c_int,
    pub data4: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cheatseq_t {
    pub sequence: [::core::ffi::c_char; 25],
    pub sequence_len: size_t,
    pub parameter_chars: ::core::ffi::c_int,
    pub chars_read: size_t,
    pub param_chars_read: ::core::ffi::c_int,
    pub parameter_buf: [::core::ffi::c_char; 5],
}
pub type fixed_t = ::core::ffi::c_int;
pub type angle_t = ::core::ffi::c_uint;
pub type actionf_v = Option<unsafe extern "C" fn(&mut GameState) -> ()>;
pub type actionf_p1 = Option<unsafe extern "C" fn(&mut GameState, *mut ::core::ffi::c_void) -> ()>;
pub type actionf_p2 =
    Option<unsafe extern "C" fn(&mut GameState, *mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub union actionf_t {
    pub acv: actionf_v,
    pub acp1: actionf_p1,
    pub acp2: actionf_p2,
}
pub type think_t = actionf_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct thinker_s {
    pub prev: *mut thinker_s,
    pub next: *mut thinker_s,
    pub function: think_t,
}
pub type thinker_t = thinker_s;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapthing_t {
    pub x: ::core::ffi::c_short,
    pub y: ::core::ffi::c_short,
    pub angle: ::core::ffi::c_short,
    pub type_0: ::core::ffi::c_short,
    pub options: ::core::ffi::c_short,
}
pub type spritenum_t = ::core::ffi::c_uint;
pub const NUMSPRITES: spritenum_t = 138;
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
pub type statenum_t = ::core::ffi::c_uint;
pub const NUMSTATES: statenum_t = 967;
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
pub const S_DEADBOTTOM: statenum_t = 893;
pub const S_DEADTORSO: statenum_t = 892;
pub const S_BLOODYTWITCH4: statenum_t = 891;
pub const S_BLOODYTWITCH3: statenum_t = 890;
pub const S_BLOODYTWITCH2: statenum_t = 889;
pub const S_BLOODYTWITCH: statenum_t = 888;
pub const S_STALAG: statenum_t = 887;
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
pub const S_PLASMAFLASH2: statenum_t = 80;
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
pub const S_CHAINFLASH2: statenum_t = 56;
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
pub const S_DSNR1: statenum_t = 45;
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
    pub frame: ::core::ffi::c_int,
    pub tics: ::core::ffi::c_int,
    pub action: actionf_t,
    pub nextstate: statenum_t,
    pub misc1: ::core::ffi::c_int,
    pub misc2: ::core::ffi::c_int,
}
pub type mobjtype_t = ::core::ffi::c_uint;
pub const NUMMOBJTYPES: mobjtype_t = 137;
pub const MT_MISC86: mobjtype_t = 136;
pub const MT_MISC85: mobjtype_t = 135;
pub const MT_MISC84: mobjtype_t = 134;
pub const MT_MISC83: mobjtype_t = 133;
pub const MT_MISC82: mobjtype_t = 132;
pub const MT_MISC81: mobjtype_t = 131;
pub const MT_MISC80: mobjtype_t = 130;
pub const MT_MISC79: mobjtype_t = 129;
pub const MT_MISC78: mobjtype_t = 128;
pub const MT_MISC77: mobjtype_t = 127;
pub const MT_MISC76: mobjtype_t = 126;
pub const MT_MISC75: mobjtype_t = 125;
pub const MT_MISC74: mobjtype_t = 124;
pub const MT_MISC73: mobjtype_t = 123;
pub const MT_MISC72: mobjtype_t = 122;
pub const MT_MISC71: mobjtype_t = 121;
pub const MT_MISC70: mobjtype_t = 120;
pub const MT_MISC69: mobjtype_t = 119;
pub const MT_MISC68: mobjtype_t = 118;
pub const MT_MISC67: mobjtype_t = 117;
pub const MT_MISC66: mobjtype_t = 116;
pub const MT_MISC65: mobjtype_t = 115;
pub const MT_MISC64: mobjtype_t = 114;
pub const MT_MISC63: mobjtype_t = 113;
pub const MT_MISC62: mobjtype_t = 112;
pub const MT_MISC61: mobjtype_t = 111;
pub const MT_MISC60: mobjtype_t = 110;
pub const MT_MISC59: mobjtype_t = 109;
pub const MT_MISC58: mobjtype_t = 108;
pub const MT_MISC57: mobjtype_t = 107;
pub const MT_MISC56: mobjtype_t = 106;
pub const MT_MISC55: mobjtype_t = 105;
pub const MT_MISC54: mobjtype_t = 104;
pub const MT_MISC53: mobjtype_t = 103;
pub const MT_MISC52: mobjtype_t = 102;
pub const MT_MISC51: mobjtype_t = 101;
pub const MT_MISC50: mobjtype_t = 100;
pub const MT_MISC49: mobjtype_t = 99;
pub const MT_MISC48: mobjtype_t = 98;
pub const MT_MISC47: mobjtype_t = 97;
pub const MT_MISC46: mobjtype_t = 96;
pub const MT_MISC45: mobjtype_t = 95;
pub const MT_MISC44: mobjtype_t = 94;
pub const MT_MISC43: mobjtype_t = 93;
pub const MT_MISC42: mobjtype_t = 92;
pub const MT_MISC41: mobjtype_t = 91;
pub const MT_MISC40: mobjtype_t = 90;
pub const MT_MISC39: mobjtype_t = 89;
pub const MT_MISC38: mobjtype_t = 88;
pub const MT_MISC37: mobjtype_t = 87;
pub const MT_MISC36: mobjtype_t = 86;
pub const MT_MISC35: mobjtype_t = 85;
pub const MT_MISC34: mobjtype_t = 84;
pub const MT_MISC33: mobjtype_t = 83;
pub const MT_MISC32: mobjtype_t = 82;
pub const MT_MISC31: mobjtype_t = 81;
pub const MT_MISC30: mobjtype_t = 80;
pub const MT_MISC29: mobjtype_t = 79;
pub const MT_SUPERSHOTGUN: mobjtype_t = 78;
pub const MT_SHOTGUN: mobjtype_t = 77;
pub const MT_MISC28: mobjtype_t = 76;
pub const MT_MISC27: mobjtype_t = 75;
pub const MT_MISC26: mobjtype_t = 74;
pub const MT_CHAINGUN: mobjtype_t = 73;
pub const MT_MISC25: mobjtype_t = 72;
pub const MT_MISC24: mobjtype_t = 71;
pub const MT_MISC23: mobjtype_t = 70;
pub const MT_MISC22: mobjtype_t = 69;
pub const MT_MISC21: mobjtype_t = 68;
pub const MT_MISC20: mobjtype_t = 67;
pub const MT_MISC19: mobjtype_t = 66;
pub const MT_MISC18: mobjtype_t = 65;
pub const MT_MISC17: mobjtype_t = 64;
pub const MT_CLIP: mobjtype_t = 63;
pub const MT_MEGA: mobjtype_t = 62;
pub const MT_MISC16: mobjtype_t = 61;
pub const MT_MISC15: mobjtype_t = 60;
pub const MT_MISC14: mobjtype_t = 59;
pub const MT_INS: mobjtype_t = 58;
pub const MT_MISC13: mobjtype_t = 57;
pub const MT_INV: mobjtype_t = 56;
pub const MT_MISC12: mobjtype_t = 55;
pub const MT_MISC11: mobjtype_t = 54;
pub const MT_MISC10: mobjtype_t = 53;
pub const MT_MISC9: mobjtype_t = 52;
pub const MT_MISC8: mobjtype_t = 51;
pub const MT_MISC7: mobjtype_t = 50;
pub const MT_MISC6: mobjtype_t = 49;
pub const MT_MISC5: mobjtype_t = 48;
pub const MT_MISC4: mobjtype_t = 47;
pub const MT_MISC3: mobjtype_t = 46;
pub const MT_MISC2: mobjtype_t = 45;
pub const MT_MISC1: mobjtype_t = 44;
pub const MT_MISC0: mobjtype_t = 43;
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
pub const MT_BARREL: mobjtype_t = 30;
pub const MT_SPAWNFIRE: mobjtype_t = 29;
pub const MT_SPAWNSHOT: mobjtype_t = 28;
pub const MT_BOSSTARGET: mobjtype_t = 27;
pub const MT_BOSSSPIT: mobjtype_t = 26;
pub const MT_BOSSBRAIN: mobjtype_t = 25;
pub const MT_KEEN: mobjtype_t = 24;
pub const MT_WOLFSS: mobjtype_t = 23;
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
    pub doomednum: ::core::ffi::c_int,
    pub spawnstate: ::core::ffi::c_int,
    pub spawnhealth: ::core::ffi::c_int,
    pub seestate: ::core::ffi::c_int,
    pub seesound: ::core::ffi::c_int,
    pub reactiontime: ::core::ffi::c_int,
    pub attacksound: ::core::ffi::c_int,
    pub painstate: ::core::ffi::c_int,
    pub painchance: ::core::ffi::c_int,
    pub painsound: ::core::ffi::c_int,
    pub meleestate: ::core::ffi::c_int,
    pub missilestate: ::core::ffi::c_int,
    pub deathstate: ::core::ffi::c_int,
    pub xdeathstate: ::core::ffi::c_int,
    pub deathsound: ::core::ffi::c_int,
    pub speed: ::core::ffi::c_int,
    pub radius: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub mass: ::core::ffi::c_int,
    pub damage: ::core::ffi::c_int,
    pub activesound: ::core::ffi::c_int,
    pub flags: ::core::ffi::c_int,
    pub raisestate: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mobj_s {
    pub thinker: thinker_t,
    pub x: fixed_t,
    pub y: fixed_t,
    pub z: fixed_t,
    pub snext: *mut mobj_s,
    pub sprev: *mut mobj_s,
    pub angle: angle_t,
    pub sprite: spritenum_t,
    pub frame: ::core::ffi::c_int,
    pub bnext: *mut mobj_s,
    pub bprev: *mut mobj_s,
    pub subsector: *mut subsector_s,
    pub floorz: fixed_t,
    pub ceilingz: fixed_t,
    pub radius: fixed_t,
    pub height: fixed_t,
    pub momx: fixed_t,
    pub momy: fixed_t,
    pub momz: fixed_t,
    pub validcount: ::core::ffi::c_int,
    pub type_0: mobjtype_t,
    pub info: *mut mobjinfo_t,
    pub tics: ::core::ffi::c_int,
    pub state: *mut state_t,
    pub flags: ::core::ffi::c_int,
    pub health: ::core::ffi::c_int,
    pub movedir: ::core::ffi::c_int,
    pub movecount: ::core::ffi::c_int,
    pub target: *mut mobj_s,
    pub reactiontime: ::core::ffi::c_int,
    pub threshold: ::core::ffi::c_int,
    pub player: *mut player_s,
    pub lastlook: ::core::ffi::c_int,
    pub spawnpoint: mapthing_t,
    pub tracer: *mut mobj_s,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct player_s {
    pub mo: *mut mobj_t,
    pub playerstate: playerstate_t,
    pub cmd: ticcmd_t,
    pub viewz: fixed_t,
    pub viewheight: fixed_t,
    pub deltaviewheight: fixed_t,
    pub bob: fixed_t,
    pub health: ::core::ffi::c_int,
    pub armorpoints: ::core::ffi::c_int,
    pub armortype: ::core::ffi::c_int,
    pub powers: [::core::ffi::c_int; 6],
    pub cards: [boolean; 6],
    pub backpack: boolean,
    pub frags: [::core::ffi::c_int; 4],
    pub readyweapon: weapontype_t,
    pub pendingweapon: weapontype_t,
    pub weaponowned: [boolean; 9],
    pub ammo: [::core::ffi::c_int; 4],
    pub maxammo: [::core::ffi::c_int; 4],
    pub attackdown: ::core::ffi::c_int,
    pub usedown: ::core::ffi::c_int,
    pub cheats: ::core::ffi::c_int,
    pub refire: ::core::ffi::c_int,
    pub killcount: ::core::ffi::c_int,
    pub itemcount: ::core::ffi::c_int,
    pub secretcount: ::core::ffi::c_int,
    pub message: *mut ::core::ffi::c_char,
    pub damagecount: ::core::ffi::c_int,
    pub bonuscount: ::core::ffi::c_int,
    pub attacker: *mut mobj_t,
    pub extralight: ::core::ffi::c_int,
    pub fixedcolormap: ::core::ffi::c_int,
    pub colormap: ::core::ffi::c_int,
    pub psprites: [pspdef_t; 2],
    pub didsecret: boolean,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pspdef_t {
    pub state: *mut state_t,
    pub tics: ::core::ffi::c_int,
    pub sx: fixed_t,
    pub sy: fixed_t,
}
pub type mobj_t = mobj_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ticcmd_t {
    pub forwardmove: ::core::ffi::c_schar,
    pub sidemove: ::core::ffi::c_schar,
    pub angleturn: ::core::ffi::c_short,
    pub chatchar: byte,
    pub buttons: byte,
    pub consistancy: byte,
    pub buttons2: byte,
    pub inventory: ::core::ffi::c_int,
    pub lookfly: byte,
    pub arti: byte,
}
pub type playerstate_t = ::core::ffi::c_uint;
pub const PST_REBORN: playerstate_t = 2;
pub const PST_DEAD: playerstate_t = 1;
pub const PST_LIVE: playerstate_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct subsector_s {
    pub sector: *mut sector_t,
    pub numlines: ::core::ffi::c_short,
    pub firstline: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sector_t {
    pub floorheight: fixed_t,
    pub ceilingheight: fixed_t,
    pub floorpic: ::core::ffi::c_short,
    pub ceilingpic: ::core::ffi::c_short,
    pub lightlevel: ::core::ffi::c_short,
    pub special: ::core::ffi::c_short,
    pub tag: ::core::ffi::c_short,
    pub soundtraversed: ::core::ffi::c_int,
    pub soundtarget: *mut mobj_t,
    pub blockbox: [::core::ffi::c_int; 4],
    pub soundorg: degenmobj_t,
    pub validcount: ::core::ffi::c_int,
    pub thinglist: *mut mobj_t,
    pub specialdata: *mut ::core::ffi::c_void,
    pub linecount: ::core::ffi::c_int,
    pub lines: *mut *mut line_s,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct line_s {
    pub v1: *mut vertex_t,
    pub v2: *mut vertex_t,
    pub dx: fixed_t,
    pub dy: fixed_t,
    pub flags: ::core::ffi::c_short,
    pub special: ::core::ffi::c_short,
    pub tag: ::core::ffi::c_short,
    pub sidenum: [::core::ffi::c_short; 2],
    pub bbox: [fixed_t; 4],
    pub slopetype: slopetype_t,
    pub frontsector: *mut sector_t,
    pub backsector: *mut sector_t,
    pub validcount: ::core::ffi::c_int,
    pub specialdata: *mut ::core::ffi::c_void,
}
pub type slopetype_t = ::core::ffi::c_uint;
pub const ST_NEGATIVE: slopetype_t = 3;
pub const ST_POSITIVE: slopetype_t = 2;
pub const ST_VERTICAL: slopetype_t = 1;
pub const ST_HORIZONTAL: slopetype_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vertex_t {
    pub x: fixed_t,
    pub y: fixed_t,
}
#[derive(Copy, Clone)]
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
    pub width: ::core::ffi::c_short,
    pub height: ::core::ffi::c_short,
    pub leftoffset: ::core::ffi::c_short,
    pub topoffset: ::core::ffi::c_short,
    pub columnofs: [::core::ffi::c_int; 8],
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
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
}
pub const RIGHT: C2RustUnnamed_RIGHT = 2;
pub const LEFT: C2RustUnnamed_RIGHT = 1;
pub const BOTTOM: C2RustUnnamed_RIGHT = 4;
pub const TOP: C2RustUnnamed_RIGHT = 8;
pub type C2RustUnnamed_RIGHT = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct islope_t {
    pub slp: fixed_t,
    pub islp: fixed_t,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const MAXPLAYERS: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const FRACBITS: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const FRACUNIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << FRACBITS;
pub const ANGLETOFINESHIFT: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const ML_SECRET: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const ML_DONTDRAW: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const ML_MAPPED: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const SCREENWIDTH: ::core::ffi::c_int = 320 as ::core::ffi::c_int;
pub const SCREENHEIGHT: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const MAPBLOCKUNITS: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const AM_MSGHEADER: ::core::ffi::c_int =
    (('a' as i32) << 24 as ::core::ffi::c_int) + (('m' as i32) << 16 as ::core::ffi::c_int);
pub const REDS: ::core::ffi::c_int =
    256 as ::core::ffi::c_int - 5 as ::core::ffi::c_int * 16 as ::core::ffi::c_int;
pub const REDRANGE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const GREENS: ::core::ffi::c_int = 7 as ::core::ffi::c_int * 16 as ::core::ffi::c_int;
pub const GREENRANGE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const GRAYS: ::core::ffi::c_int = 6 as ::core::ffi::c_int * 16 as ::core::ffi::c_int;
pub const GRAYSRANGE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const BROWNS: ::core::ffi::c_int = 4 as ::core::ffi::c_int * 16 as ::core::ffi::c_int;
pub const YELLOWS: ::core::ffi::c_int =
    256 as ::core::ffi::c_int - 32 as ::core::ffi::c_int + 7 as ::core::ffi::c_int;
pub const BLACK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const WHITE: ::core::ffi::c_int = 256 as ::core::ffi::c_int - 47 as ::core::ffi::c_int;
pub const BACKGROUND: ::core::ffi::c_int = BLACK;
pub const WALLCOLORS: ::core::ffi::c_int = REDS;
pub const WALLRANGE: ::core::ffi::c_int = REDRANGE;
pub const TSWALLCOLORS: ::core::ffi::c_int = GRAYS;
pub const FDWALLCOLORS: ::core::ffi::c_int = BROWNS;
pub const CDWALLCOLORS: ::core::ffi::c_int = YELLOWS;
pub const THINGCOLORS: ::core::ffi::c_int = GREENS;
pub const THINGRANGE: ::core::ffi::c_int = GREENRANGE;
pub const SECRETWALLCOLORS: ::core::ffi::c_int = WALLCOLORS;
pub const GRIDCOLORS: ::core::ffi::c_int = GRAYS + GRAYSRANGE / 2 as ::core::ffi::c_int;
pub const XHAIRCOLORS: ::core::ffi::c_int = GRAYS;
pub const AM_NUMMARKPOINTS: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const INITSCALEMTOF: ::core::ffi::c_double = 0.2f64 * FRACUNIT as ::core::ffi::c_double;
pub const M_ZOOMIN: ::core::ffi::c_int =
    (1.02f64 * FRACUNIT as ::core::ffi::c_double) as ::core::ffi::c_int;
pub const M_ZOOMOUT: ::core::ffi::c_int =
    (FRACUNIT as ::core::ffi::c_double / 1.02f64) as ::core::ffi::c_int;
pub const LINE_NEVERSEE: ::core::ffi::c_int = ML_DONTDRAW;
pub const R_0: ::core::ffi::c_int =
    8 as ::core::ffi::c_int * 16 as ::core::ffi::c_int * FRACUNIT / 7 as ::core::ffi::c_int;
pub const R_1: ::core::ffi::c_int =
    8 as ::core::ffi::c_int * 16 as ::core::ffi::c_int * FRACUNIT / 7 as ::core::ffi::c_int;
pub const R_2: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << FRACBITS;
pub const R: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << FRACBITS;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MAXEVENTS: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub type ammotype_t = ::core::ffi::c_uint;
pub const am_noammo: ammotype_t = 5;
pub const NUMAMMO: ammotype_t = 4;
pub const am_misl: ammotype_t = 3;
pub const am_cell: ammotype_t = 2;
pub const am_shell: ammotype_t = 1;
pub const am_clip: ammotype_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct weaponinfo_t {
    pub ammo: ammotype_t,
    pub upstate: ::core::ffi::c_int,
    pub downstate: ::core::ffi::c_int,
    pub readystate: ::core::ffi::c_int,
    pub atkstate: ::core::ffi::c_int,
    pub flashstate: ::core::ffi::c_int,
}
pub type GameMission_t = ::core::ffi::c_uint;
pub const none: GameMission_t = 9;
pub const strife: GameMission_t = 8;
pub const hexen: GameMission_t = 7;
pub const heretic: GameMission_t = 6;
pub const pack_hacx: GameMission_t = 5;
pub const pack_chex: GameMission_t = 4;
pub const pack_plut: GameMission_t = 3;
pub const pack_tnt: GameMission_t = 2;
pub const doom2: GameMission_t = 1;
pub const doom: GameMission_t = 0;
pub type GameMode_t = ::core::ffi::c_uint;
pub const indetermined: GameMode_t = 4;
pub const retail: GameMode_t = 3;
pub const commercial: GameMode_t = 2;
pub const registered: GameMode_t = 1;
pub const shareware: GameMode_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct iwad_t {
    pub name: *mut ::core::ffi::c_char,
    pub mission: GameMission_t,
    pub mode: GameMode_t,
    pub description: *mut ::core::ffi::c_char,
}
pub const FILES_DIR: [::core::ffi::c_char; 2] =
    unsafe { ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b".\0") };
pub const DIR_SEPARATOR: ::core::ffi::c_int = '/' as i32;
pub const DIR_SEPARATOR_S: [::core::ffi::c_char; 2] =
    unsafe { ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b"/\0") };
pub const MAX_IWAD_DIRS: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub type C2RustUnnamed_BTS_SAVESHIFT = ::core::ffi::c_uint;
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
    pub gamemode: ::core::ffi::c_int,
    pub gamemission: ::core::ffi::c_int,
    pub lowres_turn: ::core::ffi::c_int,
    pub drone: ::core::ffi::c_int,
    pub max_players: ::core::ffi::c_int,
    pub is_freedoom: ::core::ffi::c_int,
    pub wad_sha1sum: sha1_digest_t,
    pub deh_sha1sum: sha1_digest_t,
    pub player_class: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct net_gamesettings_t {
    pub ticdup: ::core::ffi::c_int,
    pub extratics: ::core::ffi::c_int,
    pub deathmatch: ::core::ffi::c_int,
    pub episode: ::core::ffi::c_int,
    pub nomonsters: ::core::ffi::c_int,
    pub fast_monsters: ::core::ffi::c_int,
    pub respawn_monsters: ::core::ffi::c_int,
    pub map: ::core::ffi::c_int,
    pub skill: ::core::ffi::c_int,
    pub gameversion: ::core::ffi::c_int,
    pub lowres_turn: ::core::ffi::c_int,
    pub new_sync: ::core::ffi::c_int,
    pub timelimit: ::core::ffi::c_int,
    pub loadgame: ::core::ffi::c_int,
    pub random: ::core::ffi::c_int,
    pub num_players: ::core::ffi::c_int,
    pub consoleplayer: ::core::ffi::c_int,
    pub player_classes: [::core::ffi::c_int; 8],
}
pub type netgame_startup_callback_t =
    Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int, ::core::ffi::c_int) -> boolean>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct loop_interface_t {
    pub ProcessEvents: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
    pub BuildTiccmd: Option<unsafe extern "C" fn(&mut GameState, *mut ticcmd_t, ::core::ffi::c_int) -> ()>,
    pub RunTic: Option<unsafe extern "C" fn(&mut GameState, *mut ticcmd_t, *mut boolean) -> ()>,
    pub RunMenu: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ticcmd_set_t {
    pub cmds: [ticcmd_t; 8],
    pub ingame: [boolean; 8],
}
pub type atexit_func_t = Option<unsafe extern "C" fn(&mut GameState) -> ()>;
pub const NET_MAXPLAYERS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const BACKUPTICS: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const TICRATE: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
pub type C2RustUnnamed__ISalnum = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed__ISalnum = 8;
pub const _ISpunct: C2RustUnnamed__ISalnum = 4;
pub const _IScntrl: C2RustUnnamed__ISalnum = 2;
pub const _ISblank: C2RustUnnamed__ISalnum = 1;
pub const _ISgraph: C2RustUnnamed__ISalnum = 32768;
pub const _ISprint: C2RustUnnamed__ISalnum = 16384;
pub const _ISspace: C2RustUnnamed__ISalnum = 8192;
pub const _ISxdigit: C2RustUnnamed__ISalnum = 4096;
pub const _ISdigit: C2RustUnnamed__ISalnum = 2048;
pub const _ISalpha: C2RustUnnamed__ISalnum = 1024;
pub const _ISlower: C2RustUnnamed__ISalnum = 512;
pub const _ISupper: C2RustUnnamed__ISalnum = 256;
pub type GameVersion_t = ::core::ffi::c_uint;
pub const exe_strife_1_31: GameVersion_t = 13;
pub const exe_strife_1_2: GameVersion_t = 12;
pub const exe_hexen_1_1: GameVersion_t = 11;
pub const exe_heretic_1_3: GameVersion_t = 10;
pub const exe_chex: GameVersion_t = 9;
pub const exe_final2: GameVersion_t = 8;
pub const exe_final: GameVersion_t = 7;
pub const exe_ultimate: GameVersion_t = 6;
pub const exe_hacx: GameVersion_t = 5;
pub const exe_doom_1_9: GameVersion_t = 4;
pub const exe_doom_1_8: GameVersion_t = 3;
pub const exe_doom_1_7: GameVersion_t = 2;
pub const exe_doom_1_666: GameVersion_t = 1;
pub const exe_doom_1_2: GameVersion_t = 0;
pub type skill_t = ::core::ffi::c_int;
pub const sk_nightmare: skill_t = 4;
pub const sk_hard: skill_t = 3;
pub const sk_medium: skill_t = 2;
pub const sk_easy: skill_t = 1;
pub const sk_baby: skill_t = 0;
pub const sk_noitems: skill_t = -1;
pub type gamestate_t = ::core::ffi::c_uint;
pub const GS_DEMOSCREEN: gamestate_t = 3;
pub const GS_FINALE: gamestate_t = 2;
pub const GS_INTERMISSION: gamestate_t = 1;
pub const GS_LEVEL: gamestate_t = 0;
pub type gameaction_t = ::core::ffi::c_uint;
pub const ga_screenshot: gameaction_t = 9;
pub const ga_worlddone: gameaction_t = 8;
pub const ga_victory: gameaction_t = 7;
pub const ga_completed: gameaction_t = 6;
pub const ga_playdemo: gameaction_t = 5;
pub const ga_savegame: gameaction_t = 4;
pub const ga_loadgame: gameaction_t = 3;
pub const ga_newgame: gameaction_t = 2;
pub const ga_loadlevel: gameaction_t = 1;
pub const ga_nothing: gameaction_t = 0;
pub type C2RustUnnamed_NUMMUSIC = ::core::ffi::c_uint;
pub const NUMMUSIC: C2RustUnnamed_NUMMUSIC = 68;
pub const mus_dm2int: C2RustUnnamed_NUMMUSIC = 67;
pub const mus_dm2ttl: C2RustUnnamed_NUMMUSIC = 66;
pub const mus_read_m: C2RustUnnamed_NUMMUSIC = 65;
pub const mus_ultima: C2RustUnnamed_NUMMUSIC = 64;
pub const mus_evil: C2RustUnnamed_NUMMUSIC = 63;
pub const mus_openin: C2RustUnnamed_NUMMUSIC = 62;
pub const mus_shawn3: C2RustUnnamed_NUMMUSIC = 61;
pub const mus_tense: C2RustUnnamed_NUMMUSIC = 60;
pub const mus_romer2: C2RustUnnamed_NUMMUSIC = 59;
pub const mus_messg2: C2RustUnnamed_NUMMUSIC = 58;
pub const mus_adrian: C2RustUnnamed_NUMMUSIC = 57;
pub const mus_theda3: C2RustUnnamed_NUMMUSIC = 56;
pub const mus_ampie: C2RustUnnamed_NUMMUSIC = 55;
pub const mus_ddtbl3: C2RustUnnamed_NUMMUSIC = 54;
pub const mus_count2: C2RustUnnamed_NUMMUSIC = 53;
pub const mus_messag: C2RustUnnamed_NUMMUSIC = 52;
pub const mus_shawn2: C2RustUnnamed_NUMMUSIC = 51;
pub const mus_romero: C2RustUnnamed_NUMMUSIC = 50;
pub const mus_stlks3: C2RustUnnamed_NUMMUSIC = 49;
pub const mus_dead2: C2RustUnnamed_NUMMUSIC = 48;
pub const mus_runni2: C2RustUnnamed_NUMMUSIC = 47;
pub const mus_ddtbl2: C2RustUnnamed_NUMMUSIC = 46;
pub const mus_doom2: C2RustUnnamed_NUMMUSIC = 45;
pub const mus_theda2: C2RustUnnamed_NUMMUSIC = 44;
pub const mus_stlks2: C2RustUnnamed_NUMMUSIC = 43;
pub const mus_dead: C2RustUnnamed_NUMMUSIC = 42;
pub const mus_in_cit: C2RustUnnamed_NUMMUSIC = 41;
pub const mus_ddtblu: C2RustUnnamed_NUMMUSIC = 40;
pub const mus_shawn: C2RustUnnamed_NUMMUSIC = 39;
pub const mus_the_da: C2RustUnnamed_NUMMUSIC = 38;
pub const mus_doom: C2RustUnnamed_NUMMUSIC = 37;
pub const mus_betwee: C2RustUnnamed_NUMMUSIC = 36;
pub const mus_countd: C2RustUnnamed_NUMMUSIC = 35;
pub const mus_stalks: C2RustUnnamed_NUMMUSIC = 34;
pub const mus_runnin: C2RustUnnamed_NUMMUSIC = 33;
pub const mus_introa: C2RustUnnamed_NUMMUSIC = 32;
pub const mus_victor: C2RustUnnamed_NUMMUSIC = 31;
pub const mus_bunny: C2RustUnnamed_NUMMUSIC = 30;
pub const mus_intro: C2RustUnnamed_NUMMUSIC = 29;
pub const mus_inter: C2RustUnnamed_NUMMUSIC = 28;
pub const mus_e3m9: C2RustUnnamed_NUMMUSIC = 27;
pub const mus_e3m8: C2RustUnnamed_NUMMUSIC = 26;
pub const mus_e3m7: C2RustUnnamed_NUMMUSIC = 25;
pub const mus_e3m6: C2RustUnnamed_NUMMUSIC = 24;
pub const mus_e3m5: C2RustUnnamed_NUMMUSIC = 23;
pub const mus_e3m4: C2RustUnnamed_NUMMUSIC = 22;
pub const mus_e3m3: C2RustUnnamed_NUMMUSIC = 21;
pub const mus_e3m2: C2RustUnnamed_NUMMUSIC = 20;
pub const mus_e3m1: C2RustUnnamed_NUMMUSIC = 19;
pub const mus_e2m9: C2RustUnnamed_NUMMUSIC = 18;
pub const mus_e2m8: C2RustUnnamed_NUMMUSIC = 17;
pub const mus_e2m7: C2RustUnnamed_NUMMUSIC = 16;
pub const mus_e2m6: C2RustUnnamed_NUMMUSIC = 15;
pub const mus_e2m5: C2RustUnnamed_NUMMUSIC = 14;
pub const mus_e2m4: C2RustUnnamed_NUMMUSIC = 13;
pub const mus_e2m3: C2RustUnnamed_NUMMUSIC = 12;
pub const mus_e2m2: C2RustUnnamed_NUMMUSIC = 11;
pub const mus_e2m1: C2RustUnnamed_NUMMUSIC = 10;
pub const mus_e1m9: C2RustUnnamed_NUMMUSIC = 9;
pub const mus_e1m8: C2RustUnnamed_NUMMUSIC = 8;
pub const mus_e1m7: C2RustUnnamed_NUMMUSIC = 7;
pub const mus_e1m6: C2RustUnnamed_NUMMUSIC = 6;
pub const mus_e1m5: C2RustUnnamed_NUMMUSIC = 5;
pub const mus_e1m4: C2RustUnnamed_NUMMUSIC = 4;
pub const mus_e1m3: C2RustUnnamed_NUMMUSIC = 3;
pub const mus_e1m2: C2RustUnnamed_NUMMUSIC = 2;
pub const mus_e1m1: C2RustUnnamed_NUMMUSIC = 1;
pub const mus_None: C2RustUnnamed_NUMMUSIC = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _wad_file_s {
    pub file_class: *mut wad_file_class_t,
    pub mapped: *mut byte,
    pub length: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wad_file_class_t {
    pub OpenFile: Option<unsafe extern "C" fn(&mut GameState, *mut ::core::ffi::c_char) -> *mut wad_file_t>,
    pub CloseFile: Option<unsafe extern "C" fn(&mut GameState, *mut wad_file_t) -> ()>,
    pub Read: Option<
        unsafe extern "C" fn(&mut GameState, 
            *mut wad_file_t,
            ::core::ffi::c_uint,
            *mut ::core::ffi::c_void,
            size_t,
        ) -> size_t,
    >,
}
pub type wad_file_t = _wad_file_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lumpinfo_s {
    pub name: [::core::ffi::c_char; 8],
    pub wad_file: *mut wad_file_t,
    pub position: ::core::ffi::c_int,
    pub size: ::core::ffi::c_int,
    pub cache: *mut ::core::ffi::c_void,
    pub next: *mut lumpinfo_t,
}
pub type lumpinfo_t = lumpinfo_s;
pub type C2RustUnnamed_wipe_NUMWIPES = ::core::ffi::c_uint;
pub const wipe_NUMWIPES: C2RustUnnamed_wipe_NUMWIPES = 2;
pub const wipe_Melt: C2RustUnnamed_wipe_NUMWIPES = 1;
pub const wipe_ColorXForm: C2RustUnnamed_wipe_NUMWIPES = 0;
pub type grabmouse_callback_t = Option<unsafe extern "C" fn(&mut GameState) -> boolean>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4ec6a346 {
    pub name: *mut ::core::ffi::c_char,
    pub mission: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_5521963f {
    pub description: *mut ::core::ffi::c_char,
    pub cmdline: *mut ::core::ffi::c_char,
    pub version: GameVersion_t,
}
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const PACKAGE_STRING: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"Doom Generic 0.1\0")
};
pub const D_DEVSTR: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"Development mode ON.\n\0")
};
pub const HUSTR_KEYGREEN: ::core::ffi::c_int = 'g' as i32;
pub const HUSTR_KEYINDIGO: ::core::ffi::c_int = 'i' as i32;
pub const HUSTR_KEYBROWN: ::core::ffi::c_int = 'b' as i32;
pub const HUSTR_KEYRED: ::core::ffi::c_int = 'r' as i32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_37c25b23 {
    pub mission: GameMission_t,
    pub mode: GameMode_t,
    pub episode: ::core::ffi::c_int,
    pub map: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_e0fa9b9a {
    pub mission: GameMission_t,
    pub version: GameVersion_t,
}
pub const ANG90: ::core::ffi::c_int = 0x40000000 as ::core::ffi::c_int;
pub const ANG270: ::core::ffi::c_uint = 0xc0000000 as ::core::ffi::c_uint;
pub type __uint32_t = u32;
pub type uint32_t = __uint32_t;
pub type pixel_t = uint32_t;
pub const DOOMGENERIC_RESX: ::core::ffi::c_int = 640 as ::core::ffi::c_int;
pub const DOOMGENERIC_RESY: ::core::ffi::c_int = 400 as ::core::ffi::c_int;
pub type __uint64_t = u64;
pub type uint64_t = __uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_c8b2ca9f {
    pub name: *const ::core::ffi::c_char,
    pub key: ::core::ffi::c_int,
}
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const KEY_RIGHTARROW: ::core::ffi::c_int = 0xae as ::core::ffi::c_int;
pub const KEY_LEFTARROW: ::core::ffi::c_int = 0xac as ::core::ffi::c_int;
pub const KEY_UPARROW: ::core::ffi::c_int = 0xad as ::core::ffi::c_int;
pub const KEY_DOWNARROW: ::core::ffi::c_int = 0xaf as ::core::ffi::c_int;
pub const KEY_STRAFE_L: ::core::ffi::c_int = 0xa0 as ::core::ffi::c_int;
pub const KEY_STRAFE_R: ::core::ffi::c_int = 0xa1 as ::core::ffi::c_int;
pub const KEY_USE: ::core::ffi::c_int = 0xa2 as ::core::ffi::c_int;
pub const KEY_FIRE: ::core::ffi::c_int = 0xa3 as ::core::ffi::c_int;
pub const KEY_ESCAPE: ::core::ffi::c_int = 27 as ::core::ffi::c_int;
pub const KEY_TAB: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const KEY_F1: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3b as ::core::ffi::c_int;
pub const KEY_F2: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3c as ::core::ffi::c_int;
pub const KEY_F3: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3d as ::core::ffi::c_int;
pub const KEY_F4: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3e as ::core::ffi::c_int;
pub const KEY_F5: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3f as ::core::ffi::c_int;
pub const KEY_F6: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x40 as ::core::ffi::c_int;
pub const KEY_F7: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x41 as ::core::ffi::c_int;
pub const KEY_F8: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x42 as ::core::ffi::c_int;
pub const KEY_F9: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x43 as ::core::ffi::c_int;
pub const KEY_F10: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x44 as ::core::ffi::c_int;
pub const KEY_F11: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x57 as ::core::ffi::c_int;
pub const KEY_F12: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x58 as ::core::ffi::c_int;
pub const KEY_RSHIFT: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x36 as ::core::ffi::c_int;
pub const KEY_RCTRL: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x1d as ::core::ffi::c_int;
pub const KEY_RALT: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x38 as ::core::ffi::c_int;
pub type __int32_t = i32;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct post_t {
    pub topdelta: byte,
    pub length: byte,
}
pub type column_t = post_t;
pub type C2RustUnnamed_NUMSFX = ::core::ffi::c_uint;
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
pub const sfx_chgun: C2RustUnnamed_NUMSFX = 86;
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
pub const sfx_skldth: C2RustUnnamed_NUMSFX = 66;
pub const sfx_cacdth: C2RustUnnamed_NUMSFX = 65;
pub const sfx_sgtdth: C2RustUnnamed_NUMSFX = 64;
pub const sfx_bgdth2: C2RustUnnamed_NUMSFX = 63;
pub const sfx_bgdth1: C2RustUnnamed_NUMSFX = 62;
pub const sfx_podth3: C2RustUnnamed_NUMSFX = 61;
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
pub const sfx_bgsit2: C2RustUnnamed_NUMSFX = 40;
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
    pub rotate: boolean,
    pub lump: [::core::ffi::c_short; 8],
    pub flip: [byte; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct spritedef_t {
    pub numframes: ::core::ffi::c_int,
    pub spriteframes: *mut spriteframe_t,
}
pub type finalestage_t = ::core::ffi::c_uint;
pub const F_STAGE_CAST: finalestage_t = 2;
pub const F_STAGE_ARTSCREEN: finalestage_t = 1;
pub const F_STAGE_TEXT: finalestage_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct textscreen_t {
    pub mission: GameMission_t,
    pub episode: ::core::ffi::c_int,
    pub level: ::core::ffi::c_int,
    pub background: *mut ::core::ffi::c_char,
    pub text: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct castinfo_t {
    pub name: *mut ::core::ffi::c_char,
    pub type_0: mobjtype_t,
}
pub const E1TEXT: [::core::ffi::c_char; 441] = unsafe {
    ::core::mem::transmute::<
        [u8; 441],
        [::core::ffi::c_char; 441],
    >(
        *b"Once you beat the big badasses and\nclean out the moon base you're supposed\nto win, aren't you? Aren't you? Where's\nyour fat reward and ticket home? What\nthe hell is this? It's not supposed to\nend this way!\n\nIt stinks like rotten meat, but looks\nlike the lost Deimos base.  Looks like\nyou're stuck on The Shores of Hell.\nThe only way out is through.\n\nTo continue the DOOM experience, play\nThe Shores of Hell and its amazing\nsequel, Inferno!\n\0",
    )
};
pub const E2TEXT: [::core::ffi::c_char; 467] = unsafe {
    ::core::mem::transmute::<
        [u8; 467],
        [::core::ffi::c_char; 467],
    >(
        *b"You've done it! The hideous cyber-\ndemon lord that ruled the lost Deimos\nmoon base has been slain and you\nare triumphant! But ... where are\nyou? You clamber to the edge of the\nmoon and look down to see the awful\ntruth.\n\nDeimos floats above Hell itself!\nYou've never heard of anyone escaping\nfrom Hell, but you'll make the bastards\nsorry they ever heard of you! Quickly,\nyou rappel down to  the surface of\nHell.\n\nNow, it's on to the final chapter of\nDOOM! -- Inferno.\0",
    )
};
pub const E3TEXT: [::core::ffi::c_char; 493] = unsafe {
    ::core::mem::transmute::<
        [u8; 493],
        [::core::ffi::c_char; 493],
    >(
        *b"The loathsome spiderdemon that\nmasterminded the invasion of the moon\nbases and caused so much death has had\nits ass kicked for all time.\n\nA hidden doorway opens and you enter.\nYou've proven too tough for Hell to\ncontain, and now Hell at last plays\nfair -- for you emerge from the door\nto see the green fields of Earth!\nHome at last.\n\nYou wonder what's been happening on\nEarth while you were battling evil\nunleashed. It's good that no Hell-\nspawn could have come through that\ndoor with you ...\0",
    )
};
pub const E4TEXT: [::core::ffi::c_char; 504] = unsafe {
    ::core::mem::transmute::<
        [u8; 504],
        [::core::ffi::c_char; 504],
    >(
        *b"the spider mastermind must have sent forth\nits legions of hellspawn before your\nfinal confrontation with that terrible\nbeast from hell.  but you stepped forward\nand brought forth eternal damnation and\nsuffering upon the horde as a true hero\nwould in the face of something so evil.\n\nbesides, someone was gonna pay for what\nhappened to daisy, your pet rabbit.\n\nbut now, you see spread before you more\npotential pain and gibbitude as a nation\nof demons run amok among our cities.\n\nnext stop, hell on earth!\0",
    )
};
pub const C1TEXT: [::core::ffi::c_char; 406] = unsafe {
    ::core::mem::transmute::<
        [u8; 406],
        [::core::ffi::c_char; 406],
    >(
        *b"YOU HAVE ENTERED DEEPLY INTO THE INFESTED\nSTARPORT. BUT SOMETHING IS WRONG. THE\nMONSTERS HAVE BROUGHT THEIR OWN REALITY\nWITH THEM, AND THE STARPORT'S TECHNOLOGY\nIS BEING SUBVERTED BY THEIR PRESENCE.\n\nAHEAD, YOU SEE AN OUTPOST OF HELL, A\nFORTIFIED ZONE. IF YOU CAN GET PAST IT,\nYOU CAN PENETRATE INTO THE HAUNTED HEART\nOF THE STARBASE AND FIND THE CONTROLLING\nSWITCH WHICH HOLDS EARTH'S POPULATION\nHOSTAGE.\0",
    )
};
pub const C2TEXT: [::core::ffi::c_char; 618] = unsafe {
    ::core::mem::transmute::<
        [u8; 618],
        [::core::ffi::c_char; 618],
    >(
        *b"YOU HAVE WON! YOUR VICTORY HAS ENABLED\nHUMANKIND TO EVACUATE EARTH AND ESCAPE\nTHE NIGHTMARE.  NOW YOU ARE THE ONLY\nHUMAN LEFT ON THE FACE OF THE PLANET.\nCANNIBAL MUTATIONS, CARNIVOROUS ALIENS,\nAND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.\nYOU SIT BACK AND WAIT FOR DEATH, CONTENT\nTHAT YOU HAVE SAVED YOUR SPECIES.\n\nBUT THEN, EARTH CONTROL BEAMS DOWN A\nMESSAGE FROM SPACE: \"SENSORS HAVE LOCATED\nTHE SOURCE OF THE ALIEN INVASION. IF YOU\nGO THERE, YOU MAY BE ABLE TO BLOCK THEIR\nENTRY.  THE ALIEN BASE IS IN THE HEART OF\nYOUR OWN HOME CITY, NOT FAR FROM THE\nSTARPORT.\" SLOWLY AND PAINFULLY YOU GET\nUP AND RETURN TO THE FRAY.\0",
    )
};
pub const C3TEXT: [::core::ffi::c_char; 313] = unsafe {
    ::core::mem::transmute::<
        [u8; 313],
        [::core::ffi::c_char; 313],
    >(
        *b"YOU ARE AT THE CORRUPT HEART OF THE CITY,\nSURROUNDED BY THE CORPSES OF YOUR ENEMIES.\nYOU SEE NO WAY TO DESTROY THE CREATURES'\nENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR\nTEETH AND PLUNGE THROUGH IT.\n\nTHERE MUST BE A WAY TO CLOSE IT ON THE\nOTHER SIDE. WHAT DO YOU CARE IF YOU'VE\nGOT TO GO THROUGH HELL TO GET TO IT?\0",
    )
};
pub const C4TEXT: [::core::ffi::c_char; 495] = unsafe {
    ::core::mem::transmute::<
        [u8; 495],
        [::core::ffi::c_char; 495],
    >(
        *b"THE HORRENDOUS VISAGE OF THE BIGGEST\nDEMON YOU'VE EVER SEEN CRUMBLES BEFORE\nYOU, AFTER YOU PUMP YOUR ROCKETS INTO\nHIS EXPOSED BRAIN. THE MONSTER SHRIVELS\nUP AND DIES, ITS THRASHING LIMBS\nDEVASTATING UNTOLD MILES OF HELL'S\nSURFACE.\n\nYOU'VE DONE IT. THE INVASION IS OVER.\nEARTH IS SAVED. HELL IS A WRECK. YOU\nWONDER WHERE BAD FOLKS WILL GO WHEN THEY\nDIE, NOW. WIPING THE SWEAT FROM YOUR\nFOREHEAD YOU BEGIN THE LONG TREK BACK\nHOME. REBUILDING EARTH OUGHT TO BE A\nLOT MORE FUN THAN RUINING IT WAS.\n\0",
    )
};
pub const C5TEXT: [::core::ffi::c_char; 165] = unsafe {
    ::core::mem::transmute::<
        [u8; 165],
        [::core::ffi::c_char; 165],
    >(
        *b"CONGRATULATIONS, YOU'VE FOUND THE SECRET\nLEVEL! LOOKS LIKE IT'S BEEN BUILT BY\nHUMANS, RATHER THAN DEMONS. YOU WONDER\nWHO THE INMATES OF THIS CORNER OF HELL\nWILL BE.\0",
    )
};
pub const C6TEXT: [::core::ffi::c_char; 93] = unsafe {
    ::core::mem::transmute::<
        [u8; 93],
        [::core::ffi::c_char; 93],
    >(
        *b"CONGRATULATIONS, YOU'VE FOUND THE\nSUPER SECRET LEVEL!  YOU'D BETTER\nBLAZE THROUGH THIS ONE!\n\0",
    )
};
pub const P1TEXT: [::core::ffi::c_char; 434] = unsafe {
    ::core::mem::transmute::<
        [u8; 434],
        [::core::ffi::c_char; 434],
    >(
        *b"You gloat over the steaming carcass of the\nGuardian.  With its death, you've wrested\nthe Accelerator from the stinking claws\nof Hell.  You relax and glance around the\nroom.  Damn!  There was supposed to be at\nleast one working prototype, but you can't\nsee it. The demons must have taken it.\n\nYou must find the prototype, or all your\nstruggles will have been wasted. Keep\nmoving, keep fighting, keep killing.\nOh yes, keep living, too.\0",
    )
};
pub const P2TEXT: [::core::ffi::c_char; 194] = unsafe {
    ::core::mem::transmute::<
        [u8; 194],
        [::core::ffi::c_char; 194],
    >(
        *b"Even the deadly Arch-Vile labyrinth could\nnot stop you, and you've gotten to the\nprototype Accelerator which is soon\nefficiently and permanently deactivated.\n\nYou're good at that kind of thing.\0",
    )
};
pub const P3TEXT: [::core::ffi::c_char; 329] = unsafe {
    ::core::mem::transmute::<
        [u8; 329],
        [::core::ffi::c_char; 329],
    >(
        *b"You've bashed and battered your way into\nthe heart of the devil-hive.  Time for a\nSearch-and-Destroy mission, aimed at the\nGatekeeper, whose foul offspring is\ncascading to Earth.  Yeah, he's bad. But\nyou know who's worse!\n\nGrinning evilly, you check your gear, and\nget ready to give the bastard a little Hell\nof your own making!\0",
    )
};
pub const P4TEXT: [::core::ffi::c_char; 461] = unsafe {
    ::core::mem::transmute::<
        [u8; 461],
        [::core::ffi::c_char; 461],
    >(
        *b"The Gatekeeper's evil face is splattered\nall over the place.  As its tattered corpse\ncollapses, an inverted Gate forms and\nsucks down the shards of the last\nprototype Accelerator, not to mention the\nfew remaining demons.  You're done. Hell\nhas gone back to pounding bad dead folks \ninstead of good live ones.  Remember to\ntell your grandkids to put a rocket\nlauncher in your coffin. If you go to Hell\nwhen you die, you'll need it for some\nfinal cleaning-up ...\0",
    )
};
pub const P5TEXT: [::core::ffi::c_char; 160] = unsafe {
    ::core::mem::transmute::<
        [u8; 160],
        [::core::ffi::c_char; 160],
    >(
        *b"You've found the second-hardest level we\ngot. Hope you have a saved game a level or\ntwo previous.  If not, be prepared to die\naplenty. For master marines only.\0",
    )
};
pub const P6TEXT: [::core::ffi::c_char; 107] = unsafe {
    ::core::mem::transmute::<
        [u8; 107],
        [::core::ffi::c_char; 107],
    >(
        *b"Betcha wondered just what WAS the hardest\nlevel we had ready for ya?  Now you know.\nNo one gets out alive.\0",
    )
};
pub const T1TEXT: [::core::ffi::c_char; 390] = unsafe {
    ::core::mem::transmute::<
        [u8; 390],
        [::core::ffi::c_char; 390],
    >(
        *b"You've fought your way out of the infested\nexperimental labs.   It seems that UAC has\nonce again gulped it down.  With their\nhigh turnover, it must be hard for poor\nold UAC to buy corporate health insurance\nnowadays..\n\nAhead lies the military complex, now\nswarming with diseased horrors hot to get\ntheir teeth into you. With luck, the\ncomplex still has some warlike ordnance\nlaying around.\0",
    )
};
pub const T2TEXT: [::core::ffi::c_char; 311] = unsafe {
    ::core::mem::transmute::<
        [u8; 311],
        [::core::ffi::c_char; 311],
    >(
        *b"You hear the grinding of heavy machinery\nahead.  You sure hope they're not stamping\nout new hellspawn, but you're ready to\nream out a whole herd if you have to.\nThey might be planning a blood feast, but\nyou feel about as mean as two thousand\nmaniacs packed into one mad killer.\n\nYou don't plan to go down easy.\0",
    )
};
pub const T3TEXT: [::core::ffi::c_char; 310] = unsafe {
    ::core::mem::transmute::<
        [u8; 310],
        [::core::ffi::c_char; 310],
    >(
        *b"The vista opening ahead looks real damn\nfamiliar. Smells familiar, too -- like\nfried excrement. You didn't like this\nplace before, and you sure as hell ain't\nplanning to like it now. The more you\nbrood on it, the madder you get.\nHefting your gun, an evil grin trickles\nonto your face. Time to take some names.\0",
    )
};
pub const T4TEXT: [::core::ffi::c_char; 386] = unsafe {
    ::core::mem::transmute::<
        [u8; 386],
        [::core::ffi::c_char; 386],
    >(
        *b"Suddenly, all is silent, from one horizon\nto the other. The agonizing echo of Hell\nfades away, the nightmare sky turns to\nblue, the heaps of monster corpses start \nto evaporate along with the evil stench \nthat filled the air. Jeeze, maybe you've\ndone it. Have you really won?\n\nSomething rumbles in the distance.\nA blue light begins to glow inside the\nruined skull of the demon-spitter.\0",
    )
};
pub const T5TEXT: [::core::ffi::c_char; 174] = unsafe {
    ::core::mem::transmute::<
        [u8; 174],
        [::core::ffi::c_char; 174],
    >(
        *b"What now? Looks totally different. Kind\nof like King Tut's condo. Well,\nwhatever's here can't be any worse\nthan usual. Can it?  Or maybe it's best\nto let sleeping gods lie..\0",
    )
};
pub const T6TEXT: [::core::ffi::c_char; 354] = unsafe {
    ::core::mem::transmute::<
        [u8; 354],
        [::core::ffi::c_char; 354],
    >(
        *b"Time for a vacation. You've burst the\nbowels of hell and by golly you're ready\nfor a break. You mutter to yourself,\nMaybe someone else can kick Hell's ass\nnext time around. Ahead lies a quiet town,\nwith peaceful flowing water, quaint\nbuildings, and presumably no Hellspawn.\n\nAs you step off the transport, you hear\nthe stomp of a cyberdemon's iron shoe.\0",
    )
};
pub const CC_ZOMBIE: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ZOMBIEMAN\0") };
pub const CC_SHOTGUN: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"SHOTGUN GUY\0") };
pub const CC_HEAVY: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"HEAVY WEAPON DUDE\0")
};
pub const CC_IMP: [::core::ffi::c_char; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"IMP\0") };
pub const CC_DEMON: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"DEMON\0") };
pub const CC_LOST: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"LOST SOUL\0") };
pub const CC_CACO: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"CACODEMON\0") };
pub const CC_HELL: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"HELL KNIGHT\0") };
pub const CC_BARON: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"BARON OF HELL\0") };
pub const CC_ARACH: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"ARACHNOTRON\0") };
pub const CC_PAIN: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"PAIN ELEMENTAL\0") };
pub const CC_REVEN: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"REVENANT\0") };
pub const CC_MANCU: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"MANCUBUS\0") };
pub const CC_ARCH: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ARCH-VILE\0") };
pub const CC_SPIDER: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"THE SPIDER MASTERMIND\0")
};
pub const CC_CYBER: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"THE CYBERDEMON\0") };
pub const CC_HERO: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"OUR HERO\0") };
pub const FF_FRAMEMASK: ::core::ffi::c_int = 0x7fff as ::core::ffi::c_int;
pub const TEXTSPEED: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const TEXTWAIT: ::core::ffi::c_int = 250 as ::core::ffi::c_int;
pub const HU_FONTSTART: ::core::ffi::c_int = '!' as i32;
pub const HU_FONTEND: ::core::ffi::c_int = '_' as i32;
pub const HU_FONTSIZE: ::core::ffi::c_int = HU_FONTEND - HU_FONTSTART + 1 as ::core::ffi::c_int;
pub type C2RustUnnamed_MF_TRANSSHIFT = ::core::ffi::c_uint;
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
pub const MF_SLIDE: C2RustUnnamed_MF_TRANSSHIFT = 8192;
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
    pub in_0: boolean,
    pub skills: ::core::ffi::c_int,
    pub sitems: ::core::ffi::c_int,
    pub ssecret: ::core::ffi::c_int,
    pub stime: ::core::ffi::c_int,
    pub frags: [::core::ffi::c_int; 4],
    pub score: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wbstartstruct_t {
    pub epsd: ::core::ffi::c_int,
    pub didsecret: boolean,
    pub last: ::core::ffi::c_int,
    pub next: ::core::ffi::c_int,
    pub maxkills: ::core::ffi::c_int,
    pub maxitems: ::core::ffi::c_int,
    pub maxsecret: ::core::ffi::c_int,
    pub maxfrags: ::core::ffi::c_int,
    pub partime: ::core::ffi::c_int,
    pub pnum: ::core::ffi::c_int,
    pub plyr: [wbplayerstruct_t; 4],
}
pub type subsector_t = subsector_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8f3a1846 {
    pub weapon: weapontype_t,
    pub weapon_num: weapontype_t,
}
pub const DEH_DEFAULT_INITIAL_HEALTH: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const DEH_DEFAULT_INITIAL_BULLETS: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const deh_initial_health: ::core::ffi::c_int = DEH_DEFAULT_INITIAL_HEALTH;
pub const deh_initial_bullets: ::core::ffi::c_int = DEH_DEFAULT_INITIAL_BULLETS;
pub const DOOM_191_VERSION: ::core::ffi::c_int = 111 as ::core::ffi::c_int;
pub const ANG45: ::core::ffi::c_int = 0x20000000 as ::core::ffi::c_int;
pub const SAVEGAMESIZE: ::core::ffi::c_int = 0x2c000 as ::core::ffi::c_int;
pub const TURBOTHRESHOLD: ::core::ffi::c_int = 0x32 as ::core::ffi::c_int;
pub const SLOWTURNTICS: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const NUMKEYS: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const MAX_JOY_BUTTONS: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const BODYQUESIZE: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const DEMOMARKER: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const MAX_MOUSE_BUTTONS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hu_textline_t {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub f: *mut *mut patch_t,
    pub sc: ::core::ffi::c_int,
    pub l: [::core::ffi::c_char; 81],
    pub len: ::core::ffi::c_int,
    pub needsupdate: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hu_stext_t {
    pub l: [hu_textline_t; 4],
    pub h: ::core::ffi::c_int,
    pub cl: ::core::ffi::c_int,
    pub on: *mut boolean,
    pub laston: boolean,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hu_itext_t {
    pub l: hu_textline_t,
    pub lm: ::core::ffi::c_int,
    pub on: *mut boolean,
    pub laston: boolean,
}
pub const HU_MAXLINELENGTH: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
pub const KEY_LALT: ::core::ffi::c_int = KEY_RALT;
pub const HU_BROADCAST: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const HU_MSGX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const HU_MSGY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const HU_MSGHEIGHT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const HU_MSGTIMEOUT: ::core::ffi::c_int = 4 as ::core::ffi::c_int * TICRATE;
pub const HUSTR_E1M1: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"E1M1: Hangar\0") };
pub const HUSTR_E1M2: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"E1M2: Nuclear Plant\0")
};
pub const HUSTR_E1M3: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"E1M3: Toxin Refinery\0")
};
pub const HUSTR_E1M4: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"E1M4: Command Control\0")
};
pub const HUSTR_E1M5: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"E1M5: Phobos Lab\0")
};
pub const HUSTR_E1M6: [::core::ffi::c_char; 25] = unsafe {
    ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(*b"E1M6: Central Processing\0")
};
pub const HUSTR_E1M7: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"E1M7: Computer Station\0")
};
pub const HUSTR_E1M8: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"E1M8: Phobos Anomaly\0")
};
pub const HUSTR_E1M9: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"E1M9: Military Base\0")
};
pub const HUSTR_E2M1: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"E2M1: Deimos Anomaly\0")
};
pub const HUSTR_E2M2: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"E2M2: Containment Area\0")
};
pub const HUSTR_E2M3: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"E2M3: Refinery\0") };
pub const HUSTR_E2M4: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"E2M4: Deimos Lab\0")
};
pub const HUSTR_E2M5: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"E2M5: Command Center\0")
};
pub const HUSTR_E2M6: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"E2M6: Halls of the Damned\0")
};
pub const HUSTR_E2M7: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"E2M7: Spawning Vats\0")
};
pub const HUSTR_E2M8: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"E2M8: Tower of Babel\0")
};
pub const HUSTR_E2M9: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"E2M9: Fortress of Mystery\0")
};
pub const HUSTR_E3M1: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"E3M1: Hell Keep\0") };
pub const HUSTR_E3M2: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"E3M2: Slough of Despair\0")
};
pub const HUSTR_E3M3: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"E3M3: Pandemonium\0")
};
pub const HUSTR_E3M4: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"E3M4: House of Pain\0")
};
pub const HUSTR_E3M5: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"E3M5: Unholy Cathedral\0")
};
pub const HUSTR_E3M6: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"E3M6: Mt. Erebus\0")
};
pub const HUSTR_E3M7: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"E3M7: Limbo\0") };
pub const HUSTR_E3M8: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"E3M8: Dis\0") };
pub const HUSTR_E3M9: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"E3M9: Warrens\0") };
pub const HUSTR_E4M1: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"E4M1: Hell Beneath\0")
};
pub const HUSTR_E4M2: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"E4M2: Perfect Hatred\0")
};
pub const HUSTR_E4M3: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"E4M3: Sever The Wicked\0")
};
pub const HUSTR_E4M4: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"E4M4: Unruly Evil\0")
};
pub const HUSTR_E4M5: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"E4M5: They Will Repent\0")
};
pub const HUSTR_E4M6: [::core::ffi::c_char; 28] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_char; 28]>(*b"E4M6: Against Thee Wickedly\0")
};
pub const HUSTR_E4M7: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"E4M7: And Hell Followed\0")
};
pub const HUSTR_E4M8: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"E4M8: Unto The Cruel\0")
};
pub const HUSTR_E4M9: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"E4M9: Fear\0") };
pub const HUSTR_1: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 1: entryway\0")
};
pub const HUSTR_2: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 2: underhalls\0")
};
pub const HUSTR_3: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 3: the gantlet\0")
};
pub const HUSTR_4: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"level 4: the focus\0")
};
pub const HUSTR_5: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"level 5: the waste tunnels\0")
};
pub const HUSTR_6: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 6: the crusher\0")
};
pub const HUSTR_7: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 7: dead simple\0")
};
pub const HUSTR_8: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"level 8: tricks and traps\0")
};
pub const HUSTR_9: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"level 9: the pit\0")
};
pub const HUSTR_10: [::core::ffi::c_char; 25] = unsafe {
    ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(*b"level 10: refueling base\0")
};
pub const HUSTR_11: [::core::ffi::c_char; 30] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_char; 30]>(
        *b"level 11: 'o' of destruction!\0",
    )
};
pub const HUSTR_12: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 12: the factory\0")
};
pub const HUSTR_13: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"level 13: downtown\0")
};
pub const HUSTR_14: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"level 14: the inmost dens\0")
};
pub const HUSTR_15: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"level 15: industrial zone\0")
};
pub const HUSTR_16: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 16: suburbs\0")
};
pub const HUSTR_17: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 17: tenements\0")
};
pub const HUSTR_18: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"level 18: the courtyard\0")
};
pub const HUSTR_19: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 19: the citadel\0")
};
pub const HUSTR_20: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 20: gotcha!\0")
};
pub const HUSTR_21: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 21: nirvana\0")
};
pub const HUSTR_22: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"level 22: the catacombs\0")
};
pub const HUSTR_23: [::core::ffi::c_char; 25] = unsafe {
    ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(*b"level 23: barrels o' fun\0")
};
pub const HUSTR_24: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 24: the chasm\0")
};
pub const HUSTR_25: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 25: bloodfalls\0")
};
pub const HUSTR_26: [::core::ffi::c_char; 30] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_char; 30]>(
        *b"level 26: the abandoned mines\0",
    )
};
pub const HUSTR_27: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"level 27: monster condo\0")
};
pub const HUSTR_28: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"level 28: the spirit world\0")
};
pub const HUSTR_29: [::core::ffi::c_char; 25] = unsafe {
    ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(*b"level 29: the living end\0")
};
pub const HUSTR_30: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 30: icon of sin\0")
};
pub const HUSTR_31: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 31: wolfenstein\0")
};
pub const HUSTR_32: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"level 32: grosse\0")
};
pub const PHUSTR_1: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"level 1: congo\0") };
pub const PHUSTR_2: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"level 2: well of souls\0")
};
pub const PHUSTR_3: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"level 3: aztec\0") };
pub const PHUSTR_4: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"level 4: caged\0") };
pub const PHUSTR_5: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 5: ghost town\0")
};
pub const PHUSTR_6: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 6: baron's lair\0")
};
pub const PHUSTR_7: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 7: caughtyard\0")
};
pub const PHUSTR_8: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"level 8: realm\0") };
pub const PHUSTR_9: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"level 9: abattoire\0")
};
pub const PHUSTR_10: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 10: onslaught\0")
};
pub const PHUSTR_11: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"level 11: hunted\0")
};
pub const PHUSTR_12: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"level 12: speed\0") };
pub const PHUSTR_13: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 13: the crypt\0")
};
pub const PHUSTR_14: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 14: genesis\0")
};
pub const PHUSTR_15: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"level 15: the twilight\0")
};
pub const PHUSTR_16: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"level 16: the omen\0")
};
pub const PHUSTR_17: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"level 17: compound\0")
};
pub const PHUSTR_18: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 18: neurosphere\0")
};
pub const PHUSTR_19: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"level 19: nme\0") };
pub const PHUSTR_20: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"level 20: the death domain\0")
};
pub const PHUSTR_21: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"level 21: slayer\0")
};
pub const PHUSTR_22: [::core::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<[u8; 29], [::core::ffi::c_char; 29]>(
        *b"level 22: impossible mission\0",
    )
};
pub const PHUSTR_23: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 23: tombstone\0")
};
pub const PHUSTR_24: [::core::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<[u8; 29], [::core::ffi::c_char; 29]>(
        *b"level 24: the final frontier\0",
    )
};
pub const PHUSTR_25: [::core::ffi::c_char; 33] = unsafe {
    ::core::mem::transmute::<[u8; 33], [::core::ffi::c_char; 33]>(
        *b"level 25: the temple of darkness\0",
    )
};
pub const PHUSTR_26: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"level 26: bunker\0")
};
pub const PHUSTR_27: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 27: anti-christ\0")
};
pub const PHUSTR_28: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 28: the sewers\0")
};
pub const PHUSTR_29: [::core::ffi::c_char; 28] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_char; 28]>(*b"level 29: odyssey of noises\0")
};
pub const PHUSTR_30: [::core::ffi::c_char; 30] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_char; 30]>(
        *b"level 30: the gateway of hell\0",
    )
};
pub const PHUSTR_31: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"level 31: cyberden\0")
};
pub const PHUSTR_32: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 32: go 2 it\0")
};
pub const THUSTR_1: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"level 1: system control\0")
};
pub const THUSTR_2: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"level 2: human bbq\0")
};
pub const THUSTR_3: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"level 3: power control\0")
};
pub const THUSTR_4: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 4: wormhole\0")
};
pub const THUSTR_5: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"level 5: hanger\0") };
pub const THUSTR_6: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 6: open season\0")
};
pub const THUSTR_7: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"level 7: prison\0") };
pub const THUSTR_8: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"level 8: metal\0") };
pub const THUSTR_9: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 9: stronghold\0")
};
pub const THUSTR_10: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 10: redemption\0")
};
pub const THUSTR_11: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"level 11: storage facility\0")
};
pub const THUSTR_12: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"level 12: crater\0")
};
pub const THUSTR_13: [::core::ffi::c_char; 28] = unsafe {
    ::core::mem::transmute::<[u8; 28], [::core::ffi::c_char; 28]>(*b"level 13: nukage processing\0")
};
pub const THUSTR_14: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 14: steel works\0")
};
pub const THUSTR_15: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 15: dead zone\0")
};
pub const THUSTR_16: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"level 16: deepest reaches\0")
};
pub const THUSTR_17: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"level 17: processing area\0")
};
pub const THUSTR_18: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"level 18: mill\0") };
pub const THUSTR_19: [::core::ffi::c_char; 30] = unsafe {
    ::core::mem::transmute::<[u8; 30], [::core::ffi::c_char; 30]>(
        *b"level 19: shipping/respawning\0",
    )
};
pub const THUSTR_20: [::core::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<[u8; 29], [::core::ffi::c_char; 29]>(
        *b"level 20: central processing\0",
    )
};
pub const THUSTR_21: [::core::ffi::c_char; 32] = unsafe {
    ::core::mem::transmute::<[u8; 32], [::core::ffi::c_char; 32]>(
        *b"level 21: administration center\0",
    )
};
pub const THUSTR_22: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 22: habitat\0")
};
pub const THUSTR_23: [::core::ffi::c_char; 31] = unsafe {
    ::core::mem::transmute::<[u8; 31], [::core::ffi::c_char; 31]>(
        *b"level 23: lunar mining project\0",
    )
};
pub const THUSTR_24: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"level 24: quarry\0")
};
pub const THUSTR_25: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"level 25: baron's den\0")
};
pub const THUSTR_26: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 26: ballistyx\0")
};
pub const THUSTR_27: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 27: mount pain\0")
};
pub const THUSTR_28: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"level 28: heck\0") };
pub const THUSTR_29: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"level 29: river styx\0")
};
pub const THUSTR_30: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 30: last call\0")
};
pub const THUSTR_31: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"level 31: pharaoh\0")
};
pub const THUSTR_32: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"level 32: caribbean\0")
};
pub const HUSTR_CHATMACRO1: [::core::ffi::c_char; 24] = unsafe {
    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"I'm ready to kick butt!\0")
};
pub const HUSTR_CHATMACRO2: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"I'm OK.\0") };
pub const HUSTR_CHATMACRO3: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"I'm not looking too good!\0")
};
pub const HUSTR_CHATMACRO4: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"Help!\0") };
pub const HUSTR_CHATMACRO5: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"You suck!\0") };
pub const HUSTR_CHATMACRO6: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"Next time, scumbag...\0")
};
pub const HUSTR_CHATMACRO7: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"Come here!\0") };
pub const HUSTR_CHATMACRO8: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"I'll take care of it.\0")
};
pub const HUSTR_CHATMACRO9: [::core::ffi::c_char; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"Yes\0") };
pub const HUSTR_CHATMACRO0: [::core::ffi::c_char; 3] =
    unsafe { ::core::mem::transmute::<[u8; 3], [::core::ffi::c_char; 3]>(*b"No\0") };
pub const HUSTR_PLRGREEN: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"Green: \0") };
pub const HUSTR_PLRINDIGO: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"Indigo: \0") };
pub const HUSTR_PLRBROWN: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"Brown: \0") };
pub const HUSTR_PLRRED: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"Red: \0") };
pub const HU_TITLEX: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const HU_INPUTX: ::core::ffi::c_int = HU_MSGX;
pub const QUEUESIZE: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const NUM_VIRTUAL_BUTTONS: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct screen_mode_t {
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub InitMode: Option<unsafe extern "C" fn(&mut GameState, *mut byte) -> ()>,
    pub DrawScreen: Option<
        unsafe extern "C" fn(&mut GameState, 
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
        ) -> boolean,
    >,
    pub poor_quality: boolean,
}
pub const SCREENWIDTH_4_3: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const SCREENHEIGHT_4_3: ::core::ffi::c_int = 240 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sfxinfo_struct {
    pub tagname: *mut ::core::ffi::c_char,
    pub name: [::core::ffi::c_char; 9],
    pub priority: ::core::ffi::c_int,
    pub link: *mut sfxinfo_t,
    pub pitch: ::core::ffi::c_int,
    pub volume: ::core::ffi::c_int,
    pub usefulness: ::core::ffi::c_int,
    pub lumpnum: ::core::ffi::c_int,
    pub numchannels: ::core::ffi::c_int,
    pub driver_data: *mut ::core::ffi::c_void,
}
pub type sfxinfo_t = sfxinfo_struct;
pub type snddevice_t = ::core::ffi::c_uint;
pub const SNDDEVICE_CD: snddevice_t = 10;
pub const SNDDEVICE_AWE32: snddevice_t = 9;
pub const SNDDEVICE_GENMIDI: snddevice_t = 8;
pub const SNDDEVICE_SOUNDCANVAS: snddevice_t = 7;
pub const SNDDEVICE_WAVEBLASTER: snddevice_t = 6;
pub const SNDDEVICE_GUS: snddevice_t = 5;
pub const SNDDEVICE_PAS: snddevice_t = 4;
pub const SNDDEVICE_SB: snddevice_t = 3;
pub const SNDDEVICE_ADLIB: snddevice_t = 2;
pub const SNDDEVICE_PCSPEAKER: snddevice_t = 1;
pub const SNDDEVICE_NONE: snddevice_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sound_module_t {
    pub sound_devices: *mut snddevice_t,
    pub num_sound_devices: ::core::ffi::c_int,
    pub Init: Option<unsafe extern "C" fn(&mut GameState, boolean) -> boolean>,
    pub Shutdown: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
    pub GetSfxLumpNum: Option<unsafe extern "C" fn(&mut GameState, *mut sfxinfo_t) -> ::core::ffi::c_int>,
    pub Update: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
    pub UpdateSoundParams: Option<
        unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int, ::core::ffi::c_int, ::core::ffi::c_int) -> (),
    >,
    pub StartSound: Option<
        unsafe extern "C" fn(&mut GameState, 
            *mut sfxinfo_t,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub StopSound: Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
    pub SoundIsPlaying: Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> boolean>,
    pub CacheSounds: Option<unsafe extern "C" fn(&mut GameState, *mut sfxinfo_t, ::core::ffi::c_int) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct music_module_t {
    pub sound_devices: *mut snddevice_t,
    pub num_sound_devices: ::core::ffi::c_int,
    pub Init: Option<unsafe extern "C" fn(&mut GameState) -> boolean>,
    pub Shutdown: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
    pub SetMusicVolume: Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
    pub PauseMusic: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
    pub ResumeMusic: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
    pub RegisterSong: Option<
        unsafe extern "C" fn(&mut GameState, 
            *mut ::core::ffi::c_void,
            ::core::ffi::c_int,
        ) -> *mut ::core::ffi::c_void,
    >,
    pub UnRegisterSong: Option<unsafe extern "C" fn(&mut GameState, *mut ::core::ffi::c_void) -> ()>,
    pub PlaySong: Option<unsafe extern "C" fn(&mut GameState, *mut ::core::ffi::c_void, boolean) -> ()>,
    pub StopSong: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
    pub MusicIsPlaying: Option<unsafe extern "C" fn(&mut GameState) -> boolean>,
    pub Poll: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
pub type atexit_listentry_t = atexit_listentry_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct atexit_listentry_s {
    pub func: atexit_func_t,
    pub run_on_error: boolean,
    pub next: *mut atexit_listentry_t,
}
pub const DEFAULT_RAM: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const MIN_RAM: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ZENITY_BINARY: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"/usr/bin/zenity\0") };
pub const DOS_MEM_DUMP_SIZE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub type __uint16_t = u16;
pub type uint16_t = __uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FB_ScreenInfo {
    pub xres: uint32_t,
    pub yres: uint32_t,
    pub xres_virtual: uint32_t,
    pub yres_virtual: uint32_t,
    pub bits_per_pixel: uint32_t,
    pub red: FB_BitField,
    pub green: FB_BitField,
    pub blue: FB_BitField,
    pub transp: FB_BitField,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FB_BitField {
    pub offset: uint32_t,
    pub length: uint32_t,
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
pub type C2RustUnnamed_BOXRIGHT = ::core::ffi::c_uint;
pub const BOXRIGHT: C2RustUnnamed_BOXRIGHT = 3;
pub const BOXLEFT: C2RustUnnamed_BOXRIGHT = 2;
pub const BOXBOTTOM: C2RustUnnamed_BOXRIGHT = 1;
pub const BOXTOP: C2RustUnnamed_BOXRIGHT = 0;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub type default_type_t = ::core::ffi::c_uint;
pub const DEFAULT_KEY: default_type_t = 4;
pub const DEFAULT_FLOAT: default_type_t = 3;
pub const DEFAULT_STRING: default_type_t = 2;
pub const DEFAULT_INT_HEX: default_type_t = 1;
pub const DEFAULT_INT: default_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct default_t {
    pub name: *mut ::core::ffi::c_char,
    pub location: *mut ::core::ffi::c_void,
    pub type_0: default_type_t,
    pub untranslated: ::core::ffi::c_int,
    pub original_translated: ::core::ffi::c_int,
    pub bound: boolean,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct default_collection_t {
    pub defaults: *mut default_t,
    pub numdefaults: ::core::ffi::c_int,
    pub filename: *mut ::core::ffi::c_char,
}
pub const KEY_PAUSE: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const KEY_MINUS: ::core::ffi::c_int = 0x2d as ::core::ffi::c_int;
pub const KEY_CAPSLOCK: ::core::ffi::c_int =
    0x80 as ::core::ffi::c_int + 0x3a as ::core::ffi::c_int;
pub const KEY_SCRLCK: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x46 as ::core::ffi::c_int;
pub const KEY_PRTSCR: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x59 as ::core::ffi::c_int;
pub const KEY_HOME: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x47 as ::core::ffi::c_int;
pub const KEY_END: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x4f as ::core::ffi::c_int;
pub const KEY_PGUP: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x49 as ::core::ffi::c_int;
pub const KEY_PGDN: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x51 as ::core::ffi::c_int;
pub const KEY_INS: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x52 as ::core::ffi::c_int;
pub const KEY_DEL: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x53 as ::core::ffi::c_int;
pub const KEYP_5: ::core::ffi::c_int = '5' as i32;
pub const KEYP_PLUS: ::core::ffi::c_int = '+' as i32;
pub const KEYP_MULTIPLY: ::core::ffi::c_int = '*' as i32;
pub const KEY_EQUALS: ::core::ffi::c_int = 0x3d as ::core::ffi::c_int;
pub type __int64_t = i64;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct menuitem_t {
    pub status: ::core::ffi::c_short,
    pub name: [::core::ffi::c_char; 10],
    pub routine: Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
    pub alphaKey: ::core::ffi::c_char,
}
pub type menu_t = menu_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct menu_s {
    pub numitems: ::core::ffi::c_short,
    pub prevMenu: *mut menu_s,
    pub menuitems: *mut menuitem_t,
    pub routine: Option<unsafe extern "C" fn(&mut GameState) -> ()>,
    pub x: ::core::ffi::c_short,
    pub y: ::core::ffi::c_short,
    pub lastOn: ::core::ffi::c_short,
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
pub type C2RustUnnamed_main_end = ::core::ffi::c_uint;
pub const savegame: C2RustUnnamed_main_end = 3;
pub const loadgame: C2RustUnnamed_main_end = 2;
pub const options: C2RustUnnamed_main_end = 1;
pub const newgame: C2RustUnnamed_main_end = 0;
pub type C2RustUnnamed_ep1 = ::core::ffi::c_uint;
pub const ep4: C2RustUnnamed_ep1 = 3;
pub const ep3: C2RustUnnamed_ep1 = 2;
pub const ep2: C2RustUnnamed_ep1 = 1;
pub type C2RustUnnamed_hurtme = ::core::ffi::c_uint;
pub const violence: C2RustUnnamed_hurtme = 3;
pub const toorough: C2RustUnnamed_hurtme = 1;
pub const killthings: C2RustUnnamed_hurtme = 0;
pub type C2RustUnnamed_scrnsize = ::core::ffi::c_uint;
pub const soundvol: C2RustUnnamed_scrnsize = 7;
pub const option_empty2: C2RustUnnamed_scrnsize = 6;
pub const option_empty1: C2RustUnnamed_scrnsize = 4;
pub const endgame: C2RustUnnamed_scrnsize = 0;
pub type C2RustUnnamed_read1_end = ::core::ffi::c_uint;
pub const rdthsempty1: C2RustUnnamed_read1_end = 0;
pub type C2RustUnnamed_read2_end = ::core::ffi::c_uint;
pub const rdthsempty2: C2RustUnnamed_read2_end = 0;
pub type C2RustUnnamed_music_vol = ::core::ffi::c_uint;
pub const sfx_empty2: C2RustUnnamed_music_vol = 3;
pub const sfx_empty1: C2RustUnnamed_music_vol = 1;
pub type C2RustUnnamed_load_end = ::core::ffi::c_uint;
pub const load6: C2RustUnnamed_load_end = 5;
pub const load5: C2RustUnnamed_load_end = 4;
pub const load4: C2RustUnnamed_load_end = 3;
pub const load3: C2RustUnnamed_load_end = 2;
pub const load2: C2RustUnnamed_load_end = 1;
pub const load1: C2RustUnnamed_load_end = 0;
pub const KEY_NUMLOCK: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x45 as ::core::ffi::c_int;
pub const GAMMALVL0: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(
        *b"Gamma correction OFF\0\0\0\0\0\0",
    )
};
pub const GAMMALVL1: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"Gamma correction level 1\0\0")
};
pub const GAMMALVL2: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"Gamma correction level 2\0\0")
};
pub const GAMMALVL3: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"Gamma correction level 3\0\0")
};
pub const GAMMALVL4: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"Gamma correction level 4\0\0")
};
pub const EMPTYSTRING: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"empty slot\0") };
pub const NUM_QUITMESSAGES: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const SAVESTRINGSIZE: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const SKULLXOFF: ::core::ffi::c_int = -(32 as ::core::ffi::c_int);
pub const LINEHEIGHT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub type __mode_t = ::core::ffi::c_uint;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SEEK_END: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EISDIR: ::core::ffi::c_int = 21 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _MEMFILE {
    pub buf: *mut ::core::ffi::c_uchar,
    pub buflen: size_t,
    pub alloced: size_t,
    pub position: ::core::ffi::c_uint,
    pub mode: memfile_mode_t,
}
pub type memfile_mode_t = ::core::ffi::c_uint;
pub const MODE_WRITE: memfile_mode_t = 1;
pub const MODE_READ: memfile_mode_t = 0;
pub type MEMFILE = _MEMFILE;
pub type mem_rel_t = ::core::ffi::c_uint;
pub const MEM_SEEK_END: mem_rel_t = 2;
pub const MEM_SEEK_CUR: mem_rel_t = 1;
pub const MEM_SEEK_SET: mem_rel_t = 0;
pub type card_t = ::core::ffi::c_uint;
pub const NUMCARDS: card_t = 6;
pub const it_redskull: card_t = 5;
pub const it_yellowskull: card_t = 4;
pub const it_blueskull: card_t = 3;
pub const it_redcard: card_t = 2;
pub const it_yellowcard: card_t = 1;
pub const it_bluecard: card_t = 0;
pub type ceiling_e = ::core::ffi::c_uint;
pub const silentCrushAndRaise: ceiling_e = 5;
pub const fastCrushAndRaise: ceiling_e = 4;
pub const crushAndRaise: ceiling_e = 3;
pub const lowerAndCrush: ceiling_e = 2;
pub const raiseToHighest: ceiling_e = 1;
pub const lowerToFloor: ceiling_e = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ceiling_t {
    pub thinker: thinker_t,
    pub type_0: ceiling_e,
    pub sector: *mut sector_t,
    pub bottomheight: fixed_t,
    pub topheight: fixed_t,
    pub speed: fixed_t,
    pub crush: boolean,
    pub direction: ::core::ffi::c_int,
    pub tag: ::core::ffi::c_int,
    pub olddirection: ::core::ffi::c_int,
}
pub const crushed: result_e = 1;
pub type result_e = ::core::ffi::c_uint;
pub const pastdest: result_e = 2;
pub const ok: result_e = 0;
pub const CEILSPEED: ::core::ffi::c_int = FRACUNIT;
pub const MAXCEILINGS: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct side_t {
    pub textureoffset: fixed_t,
    pub rowoffset: fixed_t,
    pub toptexture: ::core::ffi::c_short,
    pub bottomtexture: ::core::ffi::c_short,
    pub midtexture: ::core::ffi::c_short,
    pub sector: *mut sector_t,
}
pub type plat_e = ::core::ffi::c_uint;
pub const in_stasis: plat_e = 3;
pub const waiting: plat_e = 2;
pub const down: plat_e = 1;
pub const up: plat_e = 0;
pub type plattype_e = ::core::ffi::c_uint;
pub const blazeDWUS: plattype_e = 4;
pub const raiseToNearestAndChange: plattype_e = 3;
pub const raiseAndChange: plattype_e = 2;
pub const downWaitUpStay: plattype_e = 1;
pub const perpetualRaise: plattype_e = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct plat_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub speed: fixed_t,
    pub low: fixed_t,
    pub high: fixed_t,
    pub wait: ::core::ffi::c_int,
    pub count: ::core::ffi::c_int,
    pub status: plat_e,
    pub oldstatus: plat_e,
    pub crush: boolean,
    pub tag: ::core::ffi::c_int,
    pub type_0: plattype_e,
}
pub type vldoor_e = ::core::ffi::c_uint;
pub const vld_blazeClose: vldoor_e = 7;
pub const vld_blazeOpen: vldoor_e = 6;
pub const vld_blazeRaise: vldoor_e = 5;
pub const vld_raiseIn5Mins: vldoor_e = 4;
pub const vld_open: vldoor_e = 3;
pub const vld_close: vldoor_e = 2;
pub const vld_close30ThenOpen: vldoor_e = 1;
pub const vld_normal: vldoor_e = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vldoor_t {
    pub thinker: thinker_t,
    pub type_0: vldoor_e,
    pub sector: *mut sector_t,
    pub topheight: fixed_t,
    pub speed: fixed_t,
    pub direction: ::core::ffi::c_int,
    pub topwait: ::core::ffi::c_int,
    pub topcountdown: ::core::ffi::c_int,
}
pub const VDOORWAIT: ::core::ffi::c_int = 150 as ::core::ffi::c_int;
pub type floor_e = ::core::ffi::c_uint;
pub const raiseFloor512: floor_e = 12;
pub const donutRaise: floor_e = 11;
pub const raiseFloorTurbo: floor_e = 10;
pub const raiseFloorCrush: floor_e = 9;
pub const raiseFloor24AndChange: floor_e = 8;
pub const raiseFloor24: floor_e = 7;
pub const lowerAndChange: floor_e = 6;
pub const raiseToTexture: floor_e = 5;
pub const raiseFloorToNearest: floor_e = 4;
pub const raiseFloor: floor_e = 3;
pub const turboLower: floor_e = 2;
pub const lowerFloorToLowest: floor_e = 1;
pub const lowerFloor: floor_e = 0;
pub type dirtype_t = ::core::ffi::c_uint;
pub const NUMDIRS: dirtype_t = 9;
pub const DI_NODIR: dirtype_t = 8;
pub const DI_SOUTHEAST: dirtype_t = 7;
pub const DI_SOUTH: dirtype_t = 6;
pub const DI_SOUTHWEST: dirtype_t = 5;
pub const DI_WEST: dirtype_t = 4;
pub const DI_NORTHWEST: dirtype_t = 3;
pub const DI_NORTH: dirtype_t = 2;
pub const DI_NORTHEAST: dirtype_t = 1;
pub const DI_EAST: dirtype_t = 0;
pub const ANG180: ::core::ffi::c_uint = 0x80000000 as ::core::ffi::c_uint;
pub const ML_TWOSIDED: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ML_SOUNDBLOCK: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const FLOATSPEED: ::core::ffi::c_int = FRACUNIT * 4 as ::core::ffi::c_int;
pub const MAPBLOCKSHIFT: ::core::ffi::c_int = FRACBITS + 7 as ::core::ffi::c_int;
pub const MELEERANGE: ::core::ffi::c_int = 64 as ::core::ffi::c_int * FRACUNIT;
pub const MISSILERANGE: ::core::ffi::c_int =
    32 as ::core::ffi::c_int * 64 as ::core::ffi::c_int * FRACUNIT;
pub const FATSPREAD: ::core::ffi::c_int = ANG90 / 8 as ::core::ffi::c_int;
pub const SKULLSPEED: ::core::ffi::c_int = 20 as ::core::ffi::c_int * FRACUNIT;
pub type stair_e = ::core::ffi::c_uint;
pub const turbo16: stair_e = 1;
pub const build8: stair_e = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct floormove_t {
    pub thinker: thinker_t,
    pub type_0: floor_e,
    pub crush: boolean,
    pub sector: *mut sector_t,
    pub direction: ::core::ffi::c_int,
    pub newspecial: ::core::ffi::c_int,
    pub texture: ::core::ffi::c_short,
    pub floordestheight: fixed_t,
    pub speed: fixed_t,
}
pub const FLOORSPEED: ::core::ffi::c_int = FRACUNIT;
pub type C2RustUnnamed_IRONTICS = ::core::ffi::c_uint;
pub const IRONTICS: C2RustUnnamed_IRONTICS = 2100;
pub const INFRATICS: C2RustUnnamed_IRONTICS = 4200;
pub const INVISTICS: C2RustUnnamed_IRONTICS = 2100;
pub const INVULNTICS: C2RustUnnamed_IRONTICS = 1050;
pub type C2RustUnnamed_CF_NOMOMENTUM = ::core::ffi::c_uint;
pub const CF_NOMOMENTUM: C2RustUnnamed_CF_NOMOMENTUM = 4;
pub const CF_GODMODE: C2RustUnnamed_CF_NOMOMENTUM = 2;
pub const CF_NOCLIP: C2RustUnnamed_CF_NOMOMENTUM = 1;
pub const DEH_DEFAULT_MAX_HEALTH: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const DEH_DEFAULT_MAX_ARMOR: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const DEH_DEFAULT_GREEN_ARMOR_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const DEH_DEFAULT_BLUE_ARMOR_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DEH_DEFAULT_MAX_SOULSPHERE: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const DEH_DEFAULT_SOULSPHERE_HEALTH: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const DEH_DEFAULT_MEGASPHERE_HEALTH: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const deh_max_health: ::core::ffi::c_int = DEH_DEFAULT_MAX_HEALTH;
pub const deh_max_armor: ::core::ffi::c_int = DEH_DEFAULT_MAX_ARMOR;
pub const deh_green_armor_class: ::core::ffi::c_int = DEH_DEFAULT_GREEN_ARMOR_CLASS;
pub const deh_blue_armor_class: ::core::ffi::c_int = DEH_DEFAULT_BLUE_ARMOR_CLASS;
pub const deh_max_soulsphere: ::core::ffi::c_int = DEH_DEFAULT_MAX_SOULSPHERE;
pub const deh_soulsphere_health: ::core::ffi::c_int = DEH_DEFAULT_SOULSPHERE_HEALTH;
pub const deh_megasphere_health: ::core::ffi::c_int = DEH_DEFAULT_MEGASPHERE_HEALTH;
pub const MAXHEALTH: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const BASETHRESHOLD: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const ONFLOORZ: ::core::ffi::c_int = INT_MIN;
pub const BONUSADD: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fireflicker_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub count: ::core::ffi::c_int,
    pub maxlight: ::core::ffi::c_int,
    pub minlight: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lightflash_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub count: ::core::ffi::c_int,
    pub maxlight: ::core::ffi::c_int,
    pub minlight: ::core::ffi::c_int,
    pub maxtime: ::core::ffi::c_int,
    pub mintime: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct strobe_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub count: ::core::ffi::c_int,
    pub minlight: ::core::ffi::c_int,
    pub maxlight: ::core::ffi::c_int,
    pub darktime: ::core::ffi::c_int,
    pub brighttime: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct glow_t {
    pub thinker: thinker_t,
    pub sector: *mut sector_t,
    pub minlight: ::core::ffi::c_int,
    pub maxlight: ::core::ffi::c_int,
    pub direction: ::core::ffi::c_int,
}
pub const GLOWSPEED: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const STROBEBRIGHT: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const SLOWDARK: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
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
    pub isaline: boolean,
    pub d: C2RustUnnamed_98e6d6ff,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_98e6d6ff {
    pub thing: *mut mobj_t,
    pub line: *mut line_t,
}
pub const DEH_DEFAULT_SPECIES_INFIGHTING: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const deh_species_infighting: ::core::ffi::c_int = DEH_DEFAULT_SPECIES_INFIGHTING;
pub const ML_BLOCKING: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ML_BLOCKMONSTERS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const USERANGE: ::core::ffi::c_int = 64 as ::core::ffi::c_int * FRACUNIT;
pub const PT_ADDLINES: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PT_ADDTHINGS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const MAXSPECIALCROSS_ORIGINAL: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const DEFAULT_SPECHIT_MAGIC: ::core::ffi::c_int = 0x1c09c98 as ::core::ffi::c_int;
pub type traverser_t = Option<unsafe extern "C" fn(&mut GameState, *mut intercept_t) -> boolean>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct intercepts_overrun_t {
    pub len: ::core::ffi::c_int,
    pub addr: *mut ::core::ffi::c_void,
    pub int16_array: boolean,
}
pub const MAPBLOCKSIZE: ::core::ffi::c_int = MAPBLOCKUNITS * FRACUNIT;
pub const MAPBTOFRAC: ::core::ffi::c_int = MAPBLOCKSHIFT - FRACBITS;
pub const MAXINTERCEPTS_ORIGINAL: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const PT_EARLYOUT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const MTF_AMBUSH: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const VIEWHEIGHT: ::core::ffi::c_int = 41 as ::core::ffi::c_int * FRACUNIT;
pub const GRAVITY: ::core::ffi::c_int = FRACUNIT;
pub const MAXMOVE: ::core::ffi::c_int = 30 as ::core::ffi::c_int * FRACUNIT;
pub const ONCEILINGZ: ::core::ffi::c_int = INT_MAX;
pub const ITEMQUESIZE: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const STOPSPEED: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const FRICTION: ::core::ffi::c_int = 0xe800 as ::core::ffi::c_int;
pub const PLATWAIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const PLATSPEED: ::core::ffi::c_int = FRACUNIT;
pub const MAXPLATS: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
pub type C2RustUnnamed_NUMPSPRITES = ::core::ffi::c_uint;
pub const NUMPSPRITES: C2RustUnnamed_NUMPSPRITES = 2;
pub const ps_flash: C2RustUnnamed_NUMPSPRITES = 1;
pub const ps_weapon: C2RustUnnamed_NUMPSPRITES = 0;
pub const DEH_DEFAULT_BFG_CELLS_PER_SHOT: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const deh_bfg_cells_per_shot: ::core::ffi::c_int = DEH_DEFAULT_BFG_CELLS_PER_SHOT;
pub const FINEANGLES: ::core::ffi::c_int = 8192 as ::core::ffi::c_int;
pub const FINEMASK: ::core::ffi::c_int = FINEANGLES - 1 as ::core::ffi::c_int;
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
pub type C2RustUnnamed_tc_end = ::core::ffi::c_uint;
pub type C2RustUnnamed_tc_endspecials = ::core::ffi::c_uint;
pub const SAVEGAME_EOF: ::core::ffi::c_int = 0x1d as ::core::ffi::c_int;
pub const VERSIONSIZE: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub type C2RustUnnamed_ML_BLOCKMAP = ::core::ffi::c_uint;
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
pub const ML_LABEL: C2RustUnnamed_ML_BLOCKMAP = 0;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapvertex_t {
    pub x: ::core::ffi::c_short,
    pub y: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapsidedef_t {
    pub textureoffset: ::core::ffi::c_short,
    pub rowoffset: ::core::ffi::c_short,
    pub toptexture: [::core::ffi::c_char; 8],
    pub bottomtexture: [::core::ffi::c_char; 8],
    pub midtexture: [::core::ffi::c_char; 8],
    pub sector: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct maplinedef_t {
    pub v1: ::core::ffi::c_short,
    pub v2: ::core::ffi::c_short,
    pub flags: ::core::ffi::c_short,
    pub special: ::core::ffi::c_short,
    pub tag: ::core::ffi::c_short,
    pub sidenum: [::core::ffi::c_short; 2],
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapsector_t {
    pub floorheight: ::core::ffi::c_short,
    pub ceilingheight: ::core::ffi::c_short,
    pub floorpic: [::core::ffi::c_char; 8],
    pub ceilingpic: [::core::ffi::c_char; 8],
    pub lightlevel: ::core::ffi::c_short,
    pub special: ::core::ffi::c_short,
    pub tag: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapsubsector_t {
    pub numsegs: ::core::ffi::c_short,
    pub firstseg: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapseg_t {
    pub v1: ::core::ffi::c_short,
    pub v2: ::core::ffi::c_short,
    pub angle: ::core::ffi::c_short,
    pub linedef: ::core::ffi::c_short,
    pub side: ::core::ffi::c_short,
    pub offset: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mapnode_t {
    pub x: ::core::ffi::c_short,
    pub y: ::core::ffi::c_short,
    pub dx: ::core::ffi::c_short,
    pub dy: ::core::ffi::c_short,
    pub bbox: [[::core::ffi::c_short; 4]; 2],
    pub children: [::core::ffi::c_ushort; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct seg_t {
    pub v1: *mut vertex_t,
    pub v2: *mut vertex_t,
    pub offset: fixed_t,
    pub angle: angle_t,
    pub sidedef: *mut side_t,
    pub linedef: *mut line_t,
    pub frontsector: *mut sector_t,
    pub backsector: *mut sector_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct node_t {
    pub x: fixed_t,
    pub y: fixed_t,
    pub dx: fixed_t,
    pub dy: fixed_t,
    pub bbox: [[fixed_t; 4]; 2],
    pub children: [::core::ffi::c_ushort; 2],
}
pub const NF_SUBSECTOR: ::core::ffi::c_int = 0x8000 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct animdef_t {
    pub istexture: ::core::ffi::c_int,
    pub endname: [::core::ffi::c_char; 9],
    pub startname: [::core::ffi::c_char; 9],
    pub speed: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct button_t {
    pub line: *mut line_t,
    pub where_0: bwhere_e,
    pub btexture: ::core::ffi::c_int,
    pub btimer: ::core::ffi::c_int,
    pub soundorg: *mut degenmobj_t,
}
pub type bwhere_e = ::core::ffi::c_uint;
pub const bottom: bwhere_e = 2;
pub const middle: bwhere_e = 1;
pub const top: bwhere_e = 0;
pub const FASTDARK: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const MAXBUTTONS: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const MAXLINEANIMS: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const MAX_ADJOINING_SECTORS: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const DONUT_FLOORHEIGHT_DEFAULT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const DONUT_FLOORPIC_DEFAULT: ::core::ffi::c_int = 0x16 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct switchlist_t {
    pub name1: [::core::ffi::c_char; 9],
    pub name2: [::core::ffi::c_char; 9],
    pub episode: ::core::ffi::c_short,
}
pub const MAXSWITCHES: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const BUTTONTIME: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
pub const INVERSECOLORMAP: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const MAXBOB: ::core::ffi::c_int = 0x100000 as ::core::ffi::c_int;
pub const ANG5: ::core::ffi::c_int = ANG90 / 18 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct drawseg_s {
    pub curline: *mut seg_t,
    pub x1: ::core::ffi::c_int,
    pub x2: ::core::ffi::c_int,
    pub scale1: fixed_t,
    pub scale2: fixed_t,
    pub scalestep: fixed_t,
    pub silhouette: ::core::ffi::c_int,
    pub bsilheight: fixed_t,
    pub tsilheight: fixed_t,
    pub sprtopclip: *mut ::core::ffi::c_short,
    pub sprbottomclip: *mut ::core::ffi::c_short,
    pub maskedtexturecol: *mut ::core::ffi::c_short,
}
pub type drawseg_t = drawseg_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct visplane_t {
    pub height: fixed_t,
    pub picnum: ::core::ffi::c_int,
    pub lightlevel: ::core::ffi::c_int,
    pub minx: ::core::ffi::c_int,
    pub maxx: ::core::ffi::c_int,
    pub pad1: byte,
    pub top: [byte; 320],
    pub pad2: byte,
    pub pad3: byte,
    pub bottom: [byte; 320],
    pub pad4: byte,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cliprange_t {
    pub first: ::core::ffi::c_int,
    pub last: ::core::ffi::c_int,
}
pub type lighttable_t = byte;
pub type texture_t = texture_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct texture_s {
    pub name: [::core::ffi::c_char; 8],
    pub width: ::core::ffi::c_short,
    pub height: ::core::ffi::c_short,
    pub index: ::core::ffi::c_int,
    pub next: *mut texture_t,
    pub patchcount: ::core::ffi::c_short,
    pub patches: [texpatch_t; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct texpatch_t {
    pub originx: ::core::ffi::c_short,
    pub originy: ::core::ffi::c_short,
    pub patch: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct mappatch_t {
    pub originx: ::core::ffi::c_short,
    pub originy: ::core::ffi::c_short,
    pub patch: ::core::ffi::c_short,
    pub stepdir: ::core::ffi::c_short,
    pub colormap: ::core::ffi::c_short,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct maptexture_t {
    pub name: [::core::ffi::c_char; 8],
    pub masked: ::core::ffi::c_int,
    pub width: ::core::ffi::c_short,
    pub height: ::core::ffi::c_short,
    pub obsolete: ::core::ffi::c_int,
    pub patchcount: ::core::ffi::c_short,
    pub patches: [mappatch_t; 1],
}
pub const SBARHEIGHT: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const FUZZTABLE: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const FUZZOFF: ::core::ffi::c_int = 320 as ::core::ffi::c_int;
pub const SLOPEBITS: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const DBITS: ::core::ffi::c_int = FRACBITS - SLOPEBITS;
pub const FIELDOFVIEW: ::core::ffi::c_int = 2048 as ::core::ffi::c_int;
pub const DISTMAP: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LIGHTLEVELS: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const MAXLIGHTSCALE: ::core::ffi::c_int = 48 as ::core::ffi::c_int;
pub const LIGHTSCALESHIFT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const MAXLIGHTZ: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const LIGHTZSHIFT: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const NUMCOLORMAPS: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub type planefunction_t =
    Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int, ::core::ffi::c_int) -> ()>;
pub const MAXDRAWSEGS: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const LIGHTSEGSHIFT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ANGLETOSKYSHIFT: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const MAXVISPLANES: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const SHRT_MAX: ::core::ffi::c_int = __SHRT_MAX__;
pub const ML_DONTPEGTOP: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ML_DONTPEGBOTTOM: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const SIL_BOTTOM: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SIL_TOP: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SIL_BOTH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const HEIGHTBITS: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const HEIGHTUNIT: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << HEIGHTBITS;
pub const __SHRT_MAX__: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vissprite_s {
    pub prev: *mut vissprite_s,
    pub next: *mut vissprite_s,
    pub x1: ::core::ffi::c_int,
    pub x2: ::core::ffi::c_int,
    pub gx: fixed_t,
    pub gy: fixed_t,
    pub gz: fixed_t,
    pub gzt: fixed_t,
    pub startfrac: fixed_t,
    pub scale: fixed_t,
    pub xiscale: fixed_t,
    pub texturemid: fixed_t,
    pub patch: ::core::ffi::c_int,
    pub colormap: *mut lighttable_t,
    pub mobjflags: ::core::ffi::c_int,
}
pub type vissprite_t = vissprite_s;
pub const FF_FULLBRIGHT: ::core::ffi::c_int = 0x8000 as ::core::ffi::c_int;
pub const MAXVISSPRITES: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
pub const MINZ: ::core::ffi::c_int = FRACUNIT * 4 as ::core::ffi::c_int;
pub const BASEYCENTER: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct musicinfo_t {
    pub name: *mut ::core::ffi::c_char,
    pub lumpnum: ::core::ffi::c_int,
    pub data: *mut ::core::ffi::c_void,
    pub handle: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct channel_t {
    pub sfxinfo: *mut sfxinfo_t,
    pub origin: *mut mobj_t,
    pub handle: ::core::ffi::c_int,
}
pub const S_CLIPPING_DIST: ::core::ffi::c_int = 1200 as ::core::ffi::c_int * FRACUNIT;
pub const S_CLOSE_DIST: ::core::ffi::c_int = 200 as ::core::ffi::c_int * FRACUNIT;
pub const S_ATTENUATOR: ::core::ffi::c_int = S_CLIPPING_DIST - S_CLOSE_DIST >> FRACBITS;
pub const S_STEREO_SWING: ::core::ffi::c_int = 96 as ::core::ffi::c_int * FRACUNIT;
pub const NORM_SEP: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sha1_context_s {
    pub h0: uint32_t,
    pub h1: uint32_t,
    pub h2: uint32_t,
    pub h3: uint32_t,
    pub h4: uint32_t,
    pub nblocks: uint32_t,
    pub buf: [byte; 64],
    pub count: ::core::ffi::c_int,
}
pub type sha1_context_t = sha1_context_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_number_t {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub oldnum: ::core::ffi::c_int,
    pub num: *mut ::core::ffi::c_int,
    pub on: *mut boolean,
    pub p: *mut *mut patch_t,
    pub data: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_percent_t {
    pub n: st_number_t,
    pub p: *mut patch_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_multicon_t {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub oldinum: ::core::ffi::c_int,
    pub inum: *mut ::core::ffi::c_int,
    pub on: *mut boolean,
    pub p: *mut *mut patch_t,
    pub data: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_binicon_t {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub oldval: boolean,
    pub val: *mut boolean,
    pub on: *mut boolean,
    pub p: *mut patch_t,
    pub data: ::core::ffi::c_int,
}
pub const ST_HEIGHT: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const ST_Y: ::core::ffi::c_int = SCREENHEIGHT - ST_HEIGHT;
pub type st_stateenum_t = ::core::ffi::c_uint;
pub const FirstPersonState: st_stateenum_t = 1;
pub const AutomapState: st_stateenum_t = 0;
pub type st_chatstateenum_t = ::core::ffi::c_uint;
pub const GetChatState: st_chatstateenum_t = 2;
pub const WaitDestState: st_chatstateenum_t = 1;
pub const StartChatState: st_chatstateenum_t = 0;
pub type load_callback_t =
    Option<unsafe extern "C" fn(&mut GameState, *mut ::core::ffi::c_char, *mut *mut patch_t) -> ()>;
pub const DEH_DEFAULT_GOD_MODE_HEALTH: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const DEH_DEFAULT_IDFA_ARMOR: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const DEH_DEFAULT_IDFA_ARMOR_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const DEH_DEFAULT_IDKFA_ARMOR: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const DEH_DEFAULT_IDKFA_ARMOR_CLASS: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const deh_god_mode_health: ::core::ffi::c_int = DEH_DEFAULT_GOD_MODE_HEALTH;
pub const deh_idfa_armor: ::core::ffi::c_int = DEH_DEFAULT_IDFA_ARMOR;
pub const deh_idfa_armor_class: ::core::ffi::c_int = DEH_DEFAULT_IDFA_ARMOR_CLASS;
pub const deh_idkfa_armor: ::core::ffi::c_int = DEH_DEFAULT_IDKFA_ARMOR;
pub const deh_idkfa_armor_class: ::core::ffi::c_int = DEH_DEFAULT_IDKFA_ARMOR_CLASS;
pub const ST_WIDTH: ::core::ffi::c_int = SCREENWIDTH;
pub const STARTREDPALS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STARTBONUSPALS: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const NUMREDPALS: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const NUMBONUSPALS: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const RADIATIONPAL: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const ST_X: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ST_FX: ::core::ffi::c_int = 143 as ::core::ffi::c_int;
pub const ST_NUMPAINFACES: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ST_NUMSTRAIGHTFACES: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ST_NUMTURNFACES: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ST_NUMSPECIALFACES: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ST_FACESTRIDE: ::core::ffi::c_int =
    ST_NUMSTRAIGHTFACES + ST_NUMTURNFACES + ST_NUMSPECIALFACES;
pub const ST_TURNOFFSET: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ST_OUCHOFFSET: ::core::ffi::c_int = ST_TURNOFFSET + ST_NUMTURNFACES;
pub const ST_EVILGRINOFFSET: ::core::ffi::c_int = ST_OUCHOFFSET + 1 as ::core::ffi::c_int;
pub const ST_RAMPAGEOFFSET: ::core::ffi::c_int = ST_EVILGRINOFFSET + 1 as ::core::ffi::c_int;
pub const ST_GODFACE: ::core::ffi::c_int = ST_NUMPAINFACES * ST_FACESTRIDE;
pub const ST_DEADFACE: ::core::ffi::c_int = ST_GODFACE + 1 as ::core::ffi::c_int;
pub const ST_FACESX: ::core::ffi::c_int = 143 as ::core::ffi::c_int;
pub const ST_FACESY: ::core::ffi::c_int = 168 as ::core::ffi::c_int;
pub const ST_EVILGRINCOUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int * TICRATE;
pub const ST_STRAIGHTFACECOUNT: ::core::ffi::c_int = TICRATE / 2 as ::core::ffi::c_int;
pub const ST_TURNCOUNT: ::core::ffi::c_int = 1 as ::core::ffi::c_int * TICRATE;
pub const ST_RAMPAGEDELAY: ::core::ffi::c_int = 2 as ::core::ffi::c_int * TICRATE;
pub const ST_MUCHPAIN: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const ST_AMMOWIDTH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ST_AMMOX: ::core::ffi::c_int = 44 as ::core::ffi::c_int;
pub const ST_AMMOY: ::core::ffi::c_int = 171 as ::core::ffi::c_int;
pub const ST_HEALTHX: ::core::ffi::c_int = 90 as ::core::ffi::c_int;
pub const ST_HEALTHY: ::core::ffi::c_int = 171 as ::core::ffi::c_int;
pub const ST_ARMSX: ::core::ffi::c_int = 111 as ::core::ffi::c_int;
pub const ST_ARMSY: ::core::ffi::c_int = 172 as ::core::ffi::c_int;
pub const ST_ARMSBGX: ::core::ffi::c_int = 104 as ::core::ffi::c_int;
pub const ST_ARMSBGY: ::core::ffi::c_int = 168 as ::core::ffi::c_int;
pub const ST_ARMSXSPACE: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const ST_ARMSYSPACE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const ST_FRAGSX: ::core::ffi::c_int = 138 as ::core::ffi::c_int;
pub const ST_FRAGSY: ::core::ffi::c_int = 171 as ::core::ffi::c_int;
pub const ST_FRAGSWIDTH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ST_ARMORX: ::core::ffi::c_int = 221 as ::core::ffi::c_int;
pub const ST_ARMORY: ::core::ffi::c_int = 171 as ::core::ffi::c_int;
pub const ST_KEY0X: ::core::ffi::c_int = 239 as ::core::ffi::c_int;
pub const ST_KEY0Y: ::core::ffi::c_int = 171 as ::core::ffi::c_int;
pub const ST_KEY1X: ::core::ffi::c_int = 239 as ::core::ffi::c_int;
pub const ST_KEY1Y: ::core::ffi::c_int = 181 as ::core::ffi::c_int;
pub const ST_KEY2X: ::core::ffi::c_int = 239 as ::core::ffi::c_int;
pub const ST_KEY2Y: ::core::ffi::c_int = 191 as ::core::ffi::c_int;
pub const ST_AMMO0WIDTH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ST_AMMO0X: ::core::ffi::c_int = 288 as ::core::ffi::c_int;
pub const ST_AMMO0Y: ::core::ffi::c_int = 173 as ::core::ffi::c_int;
pub const ST_AMMO1WIDTH: ::core::ffi::c_int = ST_AMMO0WIDTH;
pub const ST_AMMO1X: ::core::ffi::c_int = 288 as ::core::ffi::c_int;
pub const ST_AMMO1Y: ::core::ffi::c_int = 179 as ::core::ffi::c_int;
pub const ST_AMMO2WIDTH: ::core::ffi::c_int = ST_AMMO0WIDTH;
pub const ST_AMMO2X: ::core::ffi::c_int = 288 as ::core::ffi::c_int;
pub const ST_AMMO2Y: ::core::ffi::c_int = 191 as ::core::ffi::c_int;
pub const ST_AMMO3WIDTH: ::core::ffi::c_int = ST_AMMO0WIDTH;
pub const ST_AMMO3X: ::core::ffi::c_int = 288 as ::core::ffi::c_int;
pub const ST_AMMO3Y: ::core::ffi::c_int = 185 as ::core::ffi::c_int;
pub const ST_MAXAMMO0WIDTH: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ST_MAXAMMO0X: ::core::ffi::c_int = 314 as ::core::ffi::c_int;
pub const ST_MAXAMMO0Y: ::core::ffi::c_int = 173 as ::core::ffi::c_int;
pub const ST_MAXAMMO1WIDTH: ::core::ffi::c_int = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO1X: ::core::ffi::c_int = 314 as ::core::ffi::c_int;
pub const ST_MAXAMMO1Y: ::core::ffi::c_int = 179 as ::core::ffi::c_int;
pub const ST_MAXAMMO2WIDTH: ::core::ffi::c_int = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO2X: ::core::ffi::c_int = 314 as ::core::ffi::c_int;
pub const ST_MAXAMMO2Y: ::core::ffi::c_int = 191 as ::core::ffi::c_int;
pub const ST_MAXAMMO3WIDTH: ::core::ffi::c_int = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO3X: ::core::ffi::c_int = 314 as ::core::ffi::c_int;
pub const ST_MAXAMMO3Y: ::core::ffi::c_int = 185 as ::core::ffi::c_int;
pub const MAX_CAPTURES: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const SLOPERANGE: ::core::ffi::c_int = 2048 as ::core::ffi::c_int;
pub type vpatchclipfunc_t =
    Option<unsafe extern "C" fn(&mut GameState, *mut patch_t, ::core::ffi::c_int, ::core::ffi::c_int) -> boolean>;
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct pcx_t {
    pub manufacturer: ::core::ffi::c_char,
    pub version: ::core::ffi::c_char,
    pub encoding: ::core::ffi::c_char,
    pub bits_per_pixel: ::core::ffi::c_char,
    pub xmin: ::core::ffi::c_ushort,
    pub ymin: ::core::ffi::c_ushort,
    pub xmax: ::core::ffi::c_ushort,
    pub ymax: ::core::ffi::c_ushort,
    pub hres: ::core::ffi::c_ushort,
    pub vres: ::core::ffi::c_ushort,
    pub palette: [::core::ffi::c_uchar; 48],
    pub reserved: ::core::ffi::c_char,
    pub color_planes: ::core::ffi::c_char,
    pub bytes_per_line: ::core::ffi::c_ushort,
    pub palette_type: ::core::ffi::c_ushort,
    pub filler: [::core::ffi::c_char; 58],
    pub data: ::core::ffi::c_uchar,
}
pub const MOUSE_SPEED_BOX_WIDTH: ::core::ffi::c_int = 120 as ::core::ffi::c_int;
pub const MOUSE_SPEED_BOX_HEIGHT: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stdc_wad_file_t {
    pub wad: wad_file_t,
    pub fstream: *mut FILE,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct filelump_t {
    pub filepos: ::core::ffi::c_int,
    pub size: ::core::ffi::c_int,
    pub name: [::core::ffi::c_char; 8],
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct wadinfo_t {
    pub identification: [::core::ffi::c_char; 4],
    pub numlumps: ::core::ffi::c_int,
    pub infotableofs: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3b60098b {
    pub mission: GameMission_t,
    pub lumpname: *mut ::core::ffi::c_char,
}
pub const PROGRAM_PREFIX: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"doomgeneric\0") };
pub type stateenum_t = ::core::ffi::c_int;
pub const ShowNextLoc: stateenum_t = 1;
pub const StatCount: stateenum_t = 0;
pub const NoState: stateenum_t = -1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct point_t {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
}
pub type animenum_t = ::core::ffi::c_uint;
pub const ANIM_LEVEL: animenum_t = 2;
pub const ANIM_RANDOM: animenum_t = 1;
pub const ANIM_ALWAYS: animenum_t = 0;
pub const NUMMAPS: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const WI_TITLEY: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const WI_SPACINGY: ::core::ffi::c_int = 33 as ::core::ffi::c_int;
pub const SP_STATSX: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const SP_STATSY: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const SP_TIMEX: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const SP_TIMEY: ::core::ffi::c_int = SCREENHEIGHT - 32 as ::core::ffi::c_int;
pub const NG_STATSY: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const NG_SPACINGX: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const DM_MATRIXX: ::core::ffi::c_int = 42 as ::core::ffi::c_int;
pub const DM_MATRIXY: ::core::ffi::c_int = 68 as ::core::ffi::c_int;
pub const DM_SPACINGX: ::core::ffi::c_int = 40 as ::core::ffi::c_int;
pub const DM_TOTALSX: ::core::ffi::c_int = 269 as ::core::ffi::c_int;
pub const DM_KILLERSX: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const DM_KILLERSY: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const DM_VICTIMSX: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const DM_VICTIMSY: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const SHOWNEXTLOCDELAY: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct memzone_t {
    pub size: ::core::ffi::c_int,
    pub blocklist: memblock_t,
    pub rover: *mut memblock_t,
}
pub type memblock_t = memblock_s;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct memblock_s {
    pub size: ::core::ffi::c_int,
    pub user: *mut *mut ::core::ffi::c_void,
    pub tag: ::core::ffi::c_int,
    pub id: ::core::ffi::c_int,
    pub next: *mut memblock_s,
    pub prev: *mut memblock_s,
}
pub const MEM_ALIGN: usize = ::core::mem::size_of::<*mut ::core::ffi::c_void>();
pub const ZONEID: ::core::ffi::c_int = 0x1d4a11 as ::core::ffi::c_int;
pub const MINFRAGMENT: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
