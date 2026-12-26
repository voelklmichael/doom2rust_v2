//! What things look like and how they behave: the states of things and weapons, and the kinds of things
//! (C: info.c).
use crate::play::action::Action;
use crate::play::sounds::Sfx;
use crate::prelude::*;
use serde::{Deserialize, Serialize};

/// One step of an animation, and what happens when it starts.
pub struct State {
    pub sprite: SpriteNum,
    /// Frame of the sprite, plus [`BRIGHT`].
    pub frame: i32,
    /// How long the step lasts; -1 is forever.
    pub tics: i32,
    pub action: Action,
    /// The step after this one; without one the thing disappears.
    pub next: Option<StateId>,
}
/// Added to the frame of a state that is drawn at full brightness.
pub const BRIGHT: i32 = 0x8000;

/// What all things of a kind have in common.
pub struct MobjInfo {
    /// Number of the kind in maps, -1 if maps cannot contain it.
    editor_number: i32,
    pub spawn_state: Option<StateId>,
    pub spawn_health: i32,
    pub see_state: Option<StateId>,
    pub see_sound: Option<Sfx>,
    pub reaction_time: i32,
    pub attack_sound: Option<Sfx>,
    pub pain_state: Option<StateId>,
    /// Out of 256.
    pub pain_chance: i32,
    pub pain_sound: Option<Sfx>,
    pub melee_state: Option<StateId>,
    pub missile_state: Option<StateId>,
    pub death_state: Option<StateId>,
    pub gib_state: Option<StateId>,
    pub death_sound: Option<Sfx>,
    /// Map units per step of a monster, or the [`Fixed`] speed of a missile as its raw value.
    pub speed: i32,
    pub radius: Fixed,
    pub height: Fixed,
    pub mass: i32,
    pub damage: i32,
    pub active_sound: Option<Sfx>,
    pub flags: MobjFlags,
    pub raise_state: Option<StateId>,
}
/// The values that most kinds share.
const COMMON: MobjInfo = MobjInfo {
    editor_number: -1,
    spawn_state: None,
    spawn_health: 1000,
    see_state: None,
    see_sound: None,
    reaction_time: 8,
    attack_sound: None,
    pain_state: None,
    pain_chance: 0,
    pain_sound: None,
    melee_state: None,
    missile_state: None,
    death_state: None,
    gib_state: None,
    death_sound: None,
    speed: 0,
    radius: Fixed::from_int(20),
    height: Fixed::from_int(16),
    mass: 100,
    damage: 0,
    active_sound: None,
    flags: MobjFlags::empty(),
    raise_state: None,
};

/// `Name: sprite, frame, tics, action => next;` defines [`StateId`] and its table together.
macro_rules! states {
    ($($id:ident: $sprite:ident, $frame:expr, $tics:expr, $action:ident => $next:expr;)*) => {
        #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Debug, Serialize, Deserialize)]
        pub enum StateId {
            $($id),*
        }
        impl StateId {
            const ALL: &[StateId] = &[$(StateId::$id),*];
            /// The state `n` places after this one in the table.
            pub fn plus(self, n: usize) -> StateId {
                Self::ALL[self as usize + n]
            }
            pub fn info(self) -> &'static State {
                &STATES[self as usize]
            }
            /// How long the state lasts; demons are twice as fast with fast monsters.
            pub fn tics(self, fast_monsters: bool) -> i32 {
                let tics = self.info().tics;
                let demon = (StateId::SargRun1..=StateId::SargPain2).contains(&self);
                if demon && fast_monsters { tics >> 1 } else { tics }
            }
        }
        static STATES: [State; StateId::ALL.len()] = {
            use StateId::*;
            [$(State {
                sprite: SpriteNum::$sprite,
                frame: $frame,
                tics: $tics,
                action: Action::$action,
                next: $next,
            }),*]
        };
    };
}
/// `Name { fields that are not common }` defines [`MobjKind`] and its table together.
macro_rules! kinds {
    ($($(#[$default:meta])? $id:ident { $($field:ident: $value:expr,)* })*) => {
        #[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
        pub enum MobjKind {
            $($(#[$default])? $id),*
        }
        impl MobjKind {
            /// All kinds in table order.
            const ALL: &[MobjKind] = &[$(MobjKind::$id),*];
            pub fn info(self) -> &'static MobjInfo {
                &KINDS[self as usize]
            }
            /// The kind with this number in maps.
            pub fn from_doomednum(editor_number: i32) -> Option<MobjKind> {
                Self::ALL.iter().copied().find(|kind| kind.info().editor_number == editor_number)
            }
            /// Speed of a missile; some are faster with fast monsters.
            pub fn missile_speed(self, fast_monsters: bool) -> Fixed {
                match self {
                    MobjKind::Bruisershot | MobjKind::Headshot | MobjKind::Troopshot
                        if fast_monsters =>
                    {
                        Fixed::from_int(20)
                    }
                    _ => Fixed(self.info().speed),
                }
            }
        }
        static KINDS: [MobjInfo; MobjKind::ALL.len()] = [
            $(MobjInfo { $($field: $value,)* ..COMMON }),*
        ];
    };
}
macro_rules! flags {
    ($first:ident $(| $flag:ident)*) => {
        MobjFlags::$first$(.union(MobjFlags::$flag))*
    };
}

/// The pictures of things. The names of their lumps start with the variant's name in capitals.
macro_rules! sprites {
    ($first:ident $($id:ident)*) => {
        #[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
        pub enum SpriteNum {
            #[default]
            $first,
            $($id),*
        }
        impl SpriteNum {
            pub const NAMES: &[&str] = &[stringify!($first), $(stringify!($id)),*];
        }
    };
}
sprites! {
    Troo Shtg Pung Pisg Pisf Shtf Sht2 Chgg Chgf Misg Misf Sawg Plsg Plsf Bfgg Bfgf
    Blud Puff Bal1 Bal2 Plss Plse Misl Bfs1 Bfe1 Bfe2 Tfog Ifog Play Poss Spos Vile
    Fire Fatb Fbxp Skel Manf Fatt Cpos Sarg Head Bal7 Boss Bos2 Skul Spid Bspi Apls
    Apbx Cybr Pain Sswv Keen Bbrn Bosf Arm1 Arm2 Bar1 Bexp Fcan Bon1 Bon2 Bkey Rkey
    Ykey Bsku Rsku Ysku Stim Medi Soul Pinv Pstr Pins Mega Suit Pmap Pvis Clip Ammo
    Rock Brok Cell Celp Shel Sbox Bpak Bfug Mgun Csaw Laun Plas Shot Sgn2 Colu Smt2
    Gor1 Pol2 Pol5 Pol4 Pol3 Pol1 Pol6 Gor2 Gor3 Gor4 Gor5 Smit Col1 Col2 Col3 Col4
    Cand Cbra Col6 Tre1 Tre2 Elec Ceye Fsku Col5 Tblu Tgrn Tred Smbt Smgt Smrt Hdb1
    Hdb2 Hdb3 Hdb4 Hdb5 Hdb6 Pob1 Pob2 Brs1 Tlmp Tlp2
}

states! {
    Lightdone: Shtg, 4, 0, Light0 => None;
    Punch: Pung, 0, 1, WeaponReady => Some(Punch);
    Punchdown: Pung, 0, 1, Lower => Some(Punchdown);
    Punchup: Pung, 0, 1, Raise => Some(Punchup);
    Punch1: Pung, 1, 4, None => Some(Punch2);
    Punch2: Pung, 2, 4, Punch => Some(Punch3);
    Punch3: Pung, 3, 5, None => Some(Punch4);
    Punch4: Pung, 2, 4, None => Some(Punch5);
    Punch5: Pung, 1, 5, ReFire => Some(Punch);
    Pistol: Pisg, 0, 1, WeaponReady => Some(Pistol);
    Pistoldown: Pisg, 0, 1, Lower => Some(Pistoldown);
    Pistolup: Pisg, 0, 1, Raise => Some(Pistolup);
    Pistol1: Pisg, 0, 4, None => Some(Pistol2);
    Pistol2: Pisg, 1, 6, FirePistol => Some(Pistol3);
    Pistol3: Pisg, 2, 4, None => Some(Pistol4);
    Pistol4: Pisg, 1, 5, ReFire => Some(Pistol);
    Pistolflash: Pisf, BRIGHT, 7, Light1 => Some(Lightdone);
    Sgun: Shtg, 0, 1, WeaponReady => Some(Sgun);
    Sgundown: Shtg, 0, 1, Lower => Some(Sgundown);
    Sgunup: Shtg, 0, 1, Raise => Some(Sgunup);
    Sgun1: Shtg, 0, 3, None => Some(Sgun2);
    Sgun2: Shtg, 0, 7, FireShotgun => Some(Sgun3);
    Sgun3: Shtg, 1, 5, None => Some(Sgun4);
    Sgun4: Shtg, 2, 5, None => Some(Sgun5);
    Sgun5: Shtg, 3, 4, None => Some(Sgun6);
    Sgun6: Shtg, 2, 5, None => Some(Sgun7);
    Sgun7: Shtg, 1, 5, None => Some(Sgun8);
    Sgun8: Shtg, 0, 3, None => Some(Sgun9);
    Sgun9: Shtg, 0, 7, ReFire => Some(Sgun);
    Sgunflash1: Shtf, BRIGHT, 4, Light1 => Some(Sgunflash2);
    Sgunflash2: Shtf, BRIGHT + 1, 3, Light2 => Some(Lightdone);
    Dsgun: Sht2, 0, 1, WeaponReady => Some(Dsgun);
    Dsgundown: Sht2, 0, 1, Lower => Some(Dsgundown);
    Dsgunup: Sht2, 0, 1, Raise => Some(Dsgunup);
    Dsgun1: Sht2, 0, 3, None => Some(Dsgun2);
    Dsgun2: Sht2, 0, 7, FireShotgun2 => Some(Dsgun3);
    Dsgun3: Sht2, 1, 7, None => Some(Dsgun4);
    Dsgun4: Sht2, 2, 7, CheckReload => Some(Dsgun5);
    Dsgun5: Sht2, 3, 7, OpenShotgun2 => Some(Dsgun6);
    Dsgun6: Sht2, 4, 7, None => Some(Dsgun7);
    Dsgun7: Sht2, 5, 7, LoadShotgun2 => Some(Dsgun8);
    Dsgun8: Sht2, 6, 6, None => Some(Dsgun9);
    Dsgun9: Sht2, 7, 6, CloseShotgun2 => Some(Dsgun10);
    Dsgun10: Sht2, 0, 5, ReFire => Some(Dsgun);
    Dsnr1: Sht2, 1, 7, None => Some(Dsnr2);
    Dsnr2: Sht2, 0, 3, None => Some(Dsgundown);
    Dsgunflash1: Sht2, BRIGHT + 8, 5, Light1 => Some(Dsgunflash2);
    Dsgunflash2: Sht2, BRIGHT + 9, 4, Light2 => Some(Lightdone);
    Chain: Chgg, 0, 1, WeaponReady => Some(Chain);
    Chaindown: Chgg, 0, 1, Lower => Some(Chaindown);
    Chainup: Chgg, 0, 1, Raise => Some(Chainup);
    Chain1: Chgg, 0, 4, FireCGun => Some(Chain2);
    Chain2: Chgg, 1, 4, FireCGun => Some(Chain3);
    Chain3: Chgg, 1, 0, ReFire => Some(Chain);
    Chainflash1: Chgf, BRIGHT, 5, Light1 => Some(Lightdone);
    Chainflash2: Chgf, BRIGHT + 1, 5, Light2 => Some(Lightdone);
    Missile: Misg, 0, 1, WeaponReady => Some(Missile);
    Missiledown: Misg, 0, 1, Lower => Some(Missiledown);
    Missileup: Misg, 0, 1, Raise => Some(Missileup);
    Missile1: Misg, 1, 8, GunFlash => Some(Missile2);
    Missile2: Misg, 1, 12, FireMissile => Some(Missile3);
    Missile3: Misg, 1, 0, ReFire => Some(Missile);
    Missileflash1: Misf, BRIGHT, 3, Light1 => Some(Missileflash2);
    Missileflash2: Misf, BRIGHT + 1, 4, None => Some(Missileflash3);
    Missileflash3: Misf, BRIGHT + 2, 4, Light2 => Some(Missileflash4);
    Missileflash4: Misf, BRIGHT + 3, 4, Light2 => Some(Lightdone);
    Saw: Sawg, 2, 4, WeaponReady => Some(Sawb);
    Sawb: Sawg, 3, 4, WeaponReady => Some(Saw);
    Sawdown: Sawg, 2, 1, Lower => Some(Sawdown);
    Sawup: Sawg, 2, 1, Raise => Some(Sawup);
    Saw1: Sawg, 0, 4, Saw => Some(Saw2);
    Saw2: Sawg, 1, 4, Saw => Some(Saw3);
    Saw3: Sawg, 1, 0, ReFire => Some(Saw);
    Plasma: Plsg, 0, 1, WeaponReady => Some(Plasma);
    Plasmadown: Plsg, 0, 1, Lower => Some(Plasmadown);
    Plasmaup: Plsg, 0, 1, Raise => Some(Plasmaup);
    Plasma1: Plsg, 0, 3, FirePlasma => Some(Plasma2);
    Plasma2: Plsg, 1, 20, ReFire => Some(Plasma);
    Plasmaflash1: Plsf, BRIGHT, 4, Light1 => Some(Lightdone);
    Plasmaflash2: Plsf, BRIGHT + 1, 4, Light1 => Some(Lightdone);
    Bfg: Bfgg, 0, 1, WeaponReady => Some(Bfg);
    Bfgdown: Bfgg, 0, 1, Lower => Some(Bfgdown);
    Bfgup: Bfgg, 0, 1, Raise => Some(Bfgup);
    Bfg1: Bfgg, 0, 20, BFGsound => Some(Bfg2);
    Bfg2: Bfgg, 1, 10, GunFlash => Some(Bfg3);
    Bfg3: Bfgg, 1, 10, FireBFG => Some(Bfg4);
    Bfg4: Bfgg, 1, 20, ReFire => Some(Bfg);
    Bfgflash1: Bfgf, BRIGHT, 11, Light1 => Some(Bfgflash2);
    Bfgflash2: Bfgf, BRIGHT + 1, 6, Light2 => Some(Lightdone);
    Blood1: Blud, 2, 8, None => Some(Blood2);
    Blood2: Blud, 1, 8, None => Some(Blood3);
    Blood3: Blud, 0, 8, None => None;
    Puff1: Puff, BRIGHT, 4, None => Some(Puff2);
    Puff2: Puff, 1, 4, None => Some(Puff3);
    Puff3: Puff, 2, 4, None => Some(Puff4);
    Puff4: Puff, 3, 4, None => None;
    Tball1: Bal1, BRIGHT, 4, None => Some(Tball2);
    Tball2: Bal1, BRIGHT + 1, 4, None => Some(Tball1);
    Tballx1: Bal1, BRIGHT + 2, 6, None => Some(Tballx2);
    Tballx2: Bal1, BRIGHT + 3, 6, None => Some(Tballx3);
    Tballx3: Bal1, BRIGHT + 4, 6, None => None;
    Rball1: Bal2, BRIGHT, 4, None => Some(Rball2);
    Rball2: Bal2, BRIGHT + 1, 4, None => Some(Rball1);
    Rballx1: Bal2, BRIGHT + 2, 6, None => Some(Rballx2);
    Rballx2: Bal2, BRIGHT + 3, 6, None => Some(Rballx3);
    Rballx3: Bal2, BRIGHT + 4, 6, None => None;
    Plasball: Plss, BRIGHT, 6, None => Some(Plasball2);
    Plasball2: Plss, BRIGHT + 1, 6, None => Some(Plasball);
    Plasexp: Plse, BRIGHT, 4, None => Some(Plasexp2);
    Plasexp2: Plse, BRIGHT + 1, 4, None => Some(Plasexp3);
    Plasexp3: Plse, BRIGHT + 2, 4, None => Some(Plasexp4);
    Plasexp4: Plse, BRIGHT + 3, 4, None => Some(Plasexp5);
    Plasexp5: Plse, BRIGHT + 4, 4, None => None;
    Rocket: Misl, BRIGHT, 1, None => Some(Rocket);
    Bfgshot: Bfs1, BRIGHT, 4, None => Some(Bfgshot2);
    Bfgshot2: Bfs1, BRIGHT + 1, 4, None => Some(Bfgshot);
    Bfgland: Bfe1, BRIGHT, 8, None => Some(Bfgland2);
    Bfgland2: Bfe1, BRIGHT + 1, 8, None => Some(Bfgland3);
    Bfgland3: Bfe1, BRIGHT + 2, 8, BFGSpray => Some(Bfgland4);
    Bfgland4: Bfe1, BRIGHT + 3, 8, None => Some(Bfgland5);
    Bfgland5: Bfe1, BRIGHT + 4, 8, None => Some(Bfgland6);
    Bfgland6: Bfe1, BRIGHT + 5, 8, None => None;
    Bfgexp: Bfe2, BRIGHT, 8, None => Some(Bfgexp2);
    Bfgexp2: Bfe2, BRIGHT + 1, 8, None => Some(Bfgexp3);
    Bfgexp3: Bfe2, BRIGHT + 2, 8, None => Some(Bfgexp4);
    Bfgexp4: Bfe2, BRIGHT + 3, 8, None => None;
    Explode1: Misl, BRIGHT + 1, 8, Explode => Some(Explode2);
    Explode2: Misl, BRIGHT + 2, 6, None => Some(Explode3);
    Explode3: Misl, BRIGHT + 3, 4, None => None;
    Tfog: Tfog, BRIGHT, 6, None => Some(Tfog01);
    Tfog01: Tfog, BRIGHT + 1, 6, None => Some(Tfog02);
    Tfog02: Tfog, BRIGHT, 6, None => Some(Tfog2);
    Tfog2: Tfog, BRIGHT + 1, 6, None => Some(Tfog3);
    Tfog3: Tfog, BRIGHT + 2, 6, None => Some(Tfog4);
    Tfog4: Tfog, BRIGHT + 3, 6, None => Some(Tfog5);
    Tfog5: Tfog, BRIGHT + 4, 6, None => Some(Tfog6);
    Tfog6: Tfog, BRIGHT + 5, 6, None => Some(Tfog7);
    Tfog7: Tfog, BRIGHT + 6, 6, None => Some(Tfog8);
    Tfog8: Tfog, BRIGHT + 7, 6, None => Some(Tfog9);
    Tfog9: Tfog, BRIGHT + 8, 6, None => Some(Tfog10);
    Tfog10: Tfog, BRIGHT + 9, 6, None => None;
    Ifog: Ifog, BRIGHT, 6, None => Some(Ifog01);
    Ifog01: Ifog, BRIGHT + 1, 6, None => Some(Ifog02);
    Ifog02: Ifog, BRIGHT, 6, None => Some(Ifog2);
    Ifog2: Ifog, BRIGHT + 1, 6, None => Some(Ifog3);
    Ifog3: Ifog, BRIGHT + 2, 6, None => Some(Ifog4);
    Ifog4: Ifog, BRIGHT + 3, 6, None => Some(Ifog5);
    Ifog5: Ifog, BRIGHT + 4, 6, None => None;
    Play: Play, 0, -1, None => None;
    PlayRun1: Play, 0, 4, None => Some(PlayRun2);
    PlayRun2: Play, 1, 4, None => Some(PlayRun3);
    PlayRun3: Play, 2, 4, None => Some(PlayRun4);
    PlayRun4: Play, 3, 4, None => Some(PlayRun1);
    PlayAtk1: Play, 4, 12, None => Some(Play);
    PlayAtk2: Play, BRIGHT + 5, 6, None => Some(PlayAtk1);
    PlayPain: Play, 6, 4, None => Some(PlayPain2);
    PlayPain2: Play, 6, 4, Pain => Some(Play);
    PlayDie1: Play, 7, 10, None => Some(PlayDie2);
    PlayDie2: Play, 8, 10, PlayerScream => Some(PlayDie3);
    PlayDie3: Play, 9, 10, Fall => Some(PlayDie4);
    PlayDie4: Play, 10, 10, None => Some(PlayDie5);
    PlayDie5: Play, 11, 10, None => Some(PlayDie6);
    PlayDie6: Play, 12, 10, None => Some(PlayDie7);
    PlayDie7: Play, 13, -1, None => None;
    PlayXdie1: Play, 14, 5, None => Some(PlayXdie2);
    PlayXdie2: Play, 15, 5, XScream => Some(PlayXdie3);
    PlayXdie3: Play, 16, 5, Fall => Some(PlayXdie4);
    PlayXdie4: Play, 17, 5, None => Some(PlayXdie5);
    PlayXdie5: Play, 18, 5, None => Some(PlayXdie6);
    PlayXdie6: Play, 19, 5, None => Some(PlayXdie7);
    PlayXdie7: Play, 20, 5, None => Some(PlayXdie8);
    PlayXdie8: Play, 21, 5, None => Some(PlayXdie9);
    PlayXdie9: Play, 22, -1, None => None;
    PossStnd: Poss, 0, 10, Look => Some(PossStnd2);
    PossStnd2: Poss, 1, 10, Look => Some(PossStnd);
    PossRun1: Poss, 0, 4, Chase => Some(PossRun2);
    PossRun2: Poss, 0, 4, Chase => Some(PossRun3);
    PossRun3: Poss, 1, 4, Chase => Some(PossRun4);
    PossRun4: Poss, 1, 4, Chase => Some(PossRun5);
    PossRun5: Poss, 2, 4, Chase => Some(PossRun6);
    PossRun6: Poss, 2, 4, Chase => Some(PossRun7);
    PossRun7: Poss, 3, 4, Chase => Some(PossRun8);
    PossRun8: Poss, 3, 4, Chase => Some(PossRun1);
    PossAtk1: Poss, 4, 10, FaceTarget => Some(PossAtk2);
    PossAtk2: Poss, 5, 8, PosAttack => Some(PossAtk3);
    PossAtk3: Poss, 4, 8, None => Some(PossRun1);
    PossPain: Poss, 6, 3, None => Some(PossPain2);
    PossPain2: Poss, 6, 3, Pain => Some(PossRun1);
    PossDie1: Poss, 7, 5, None => Some(PossDie2);
    PossDie2: Poss, 8, 5, Scream => Some(PossDie3);
    PossDie3: Poss, 9, 5, Fall => Some(PossDie4);
    PossDie4: Poss, 10, 5, None => Some(PossDie5);
    PossDie5: Poss, 11, -1, None => None;
    PossXdie1: Poss, 12, 5, None => Some(PossXdie2);
    PossXdie2: Poss, 13, 5, XScream => Some(PossXdie3);
    PossXdie3: Poss, 14, 5, Fall => Some(PossXdie4);
    PossXdie4: Poss, 15, 5, None => Some(PossXdie5);
    PossXdie5: Poss, 16, 5, None => Some(PossXdie6);
    PossXdie6: Poss, 17, 5, None => Some(PossXdie7);
    PossXdie7: Poss, 18, 5, None => Some(PossXdie8);
    PossXdie8: Poss, 19, 5, None => Some(PossXdie9);
    PossXdie9: Poss, 20, -1, None => None;
    PossRaise1: Poss, 10, 5, None => Some(PossRaise2);
    PossRaise2: Poss, 9, 5, None => Some(PossRaise3);
    PossRaise3: Poss, 8, 5, None => Some(PossRaise4);
    PossRaise4: Poss, 7, 5, None => Some(PossRun1);
    SposStnd: Spos, 0, 10, Look => Some(SposStnd2);
    SposStnd2: Spos, 1, 10, Look => Some(SposStnd);
    SposRun1: Spos, 0, 3, Chase => Some(SposRun2);
    SposRun2: Spos, 0, 3, Chase => Some(SposRun3);
    SposRun3: Spos, 1, 3, Chase => Some(SposRun4);
    SposRun4: Spos, 1, 3, Chase => Some(SposRun5);
    SposRun5: Spos, 2, 3, Chase => Some(SposRun6);
    SposRun6: Spos, 2, 3, Chase => Some(SposRun7);
    SposRun7: Spos, 3, 3, Chase => Some(SposRun8);
    SposRun8: Spos, 3, 3, Chase => Some(SposRun1);
    SposAtk1: Spos, 4, 10, FaceTarget => Some(SposAtk2);
    SposAtk2: Spos, BRIGHT + 5, 10, SPosAttack => Some(SposAtk3);
    SposAtk3: Spos, 4, 10, None => Some(SposRun1);
    SposPain: Spos, 6, 3, None => Some(SposPain2);
    SposPain2: Spos, 6, 3, Pain => Some(SposRun1);
    SposDie1: Spos, 7, 5, None => Some(SposDie2);
    SposDie2: Spos, 8, 5, Scream => Some(SposDie3);
    SposDie3: Spos, 9, 5, Fall => Some(SposDie4);
    SposDie4: Spos, 10, 5, None => Some(SposDie5);
    SposDie5: Spos, 11, -1, None => None;
    SposXdie1: Spos, 12, 5, None => Some(SposXdie2);
    SposXdie2: Spos, 13, 5, XScream => Some(SposXdie3);
    SposXdie3: Spos, 14, 5, Fall => Some(SposXdie4);
    SposXdie4: Spos, 15, 5, None => Some(SposXdie5);
    SposXdie5: Spos, 16, 5, None => Some(SposXdie6);
    SposXdie6: Spos, 17, 5, None => Some(SposXdie7);
    SposXdie7: Spos, 18, 5, None => Some(SposXdie8);
    SposXdie8: Spos, 19, 5, None => Some(SposXdie9);
    SposXdie9: Spos, 20, -1, None => None;
    SposRaise1: Spos, 11, 5, None => Some(SposRaise2);
    SposRaise2: Spos, 10, 5, None => Some(SposRaise3);
    SposRaise3: Spos, 9, 5, None => Some(SposRaise4);
    SposRaise4: Spos, 8, 5, None => Some(SposRaise5);
    SposRaise5: Spos, 7, 5, None => Some(SposRun1);
    VileStnd: Vile, 0, 10, Look => Some(VileStnd2);
    VileStnd2: Vile, 1, 10, Look => Some(VileStnd);
    VileRun1: Vile, 0, 2, VileChase => Some(VileRun2);
    VileRun2: Vile, 0, 2, VileChase => Some(VileRun3);
    VileRun3: Vile, 1, 2, VileChase => Some(VileRun4);
    VileRun4: Vile, 1, 2, VileChase => Some(VileRun5);
    VileRun5: Vile, 2, 2, VileChase => Some(VileRun6);
    VileRun6: Vile, 2, 2, VileChase => Some(VileRun7);
    VileRun7: Vile, 3, 2, VileChase => Some(VileRun8);
    VileRun8: Vile, 3, 2, VileChase => Some(VileRun9);
    VileRun9: Vile, 4, 2, VileChase => Some(VileRun10);
    VileRun10: Vile, 4, 2, VileChase => Some(VileRun11);
    VileRun11: Vile, 5, 2, VileChase => Some(VileRun12);
    VileRun12: Vile, 5, 2, VileChase => Some(VileRun1);
    VileAtk1: Vile, BRIGHT + 6, 0, VileStart => Some(VileAtk2);
    VileAtk2: Vile, BRIGHT + 6, 10, FaceTarget => Some(VileAtk3);
    VileAtk3: Vile, BRIGHT + 7, 8, VileTarget => Some(VileAtk4);
    VileAtk4: Vile, BRIGHT + 8, 8, FaceTarget => Some(VileAtk5);
    VileAtk5: Vile, BRIGHT + 9, 8, FaceTarget => Some(VileAtk6);
    VileAtk6: Vile, BRIGHT + 10, 8, FaceTarget => Some(VileAtk7);
    VileAtk7: Vile, BRIGHT + 11, 8, FaceTarget => Some(VileAtk8);
    VileAtk8: Vile, BRIGHT + 12, 8, FaceTarget => Some(VileAtk9);
    VileAtk9: Vile, BRIGHT + 13, 8, FaceTarget => Some(VileAtk10);
    VileAtk10: Vile, BRIGHT + 14, 8, VileAttack => Some(VileAtk11);
    VileAtk11: Vile, BRIGHT + 15, 20, None => Some(VileRun1);
    VileHeal1: Vile, BRIGHT + 26, 10, None => Some(VileHeal2);
    VileHeal2: Vile, BRIGHT + 27, 10, None => Some(VileHeal3);
    VileHeal3: Vile, BRIGHT + 28, 10, None => Some(VileRun1);
    VilePain: Vile, 16, 5, None => Some(VilePain2);
    VilePain2: Vile, 16, 5, Pain => Some(VileRun1);
    VileDie1: Vile, 16, 7, None => Some(VileDie2);
    VileDie2: Vile, 17, 7, Scream => Some(VileDie3);
    VileDie3: Vile, 18, 7, Fall => Some(VileDie4);
    VileDie4: Vile, 19, 7, None => Some(VileDie5);
    VileDie5: Vile, 20, 7, None => Some(VileDie6);
    VileDie6: Vile, 21, 7, None => Some(VileDie7);
    VileDie7: Vile, 22, 7, None => Some(VileDie8);
    VileDie8: Vile, 23, 5, None => Some(VileDie9);
    VileDie9: Vile, 24, 5, None => Some(VileDie10);
    VileDie10: Vile, 25, -1, None => None;
    Fire1: Fire, BRIGHT, 2, StartFire => Some(Fire2);
    Fire2: Fire, BRIGHT + 1, 2, Fire => Some(Fire3);
    Fire3: Fire, BRIGHT, 2, Fire => Some(Fire4);
    Fire4: Fire, BRIGHT + 1, 2, Fire => Some(Fire5);
    Fire5: Fire, BRIGHT + 2, 2, FireCrackle => Some(Fire6);
    Fire6: Fire, BRIGHT + 1, 2, Fire => Some(Fire7);
    Fire7: Fire, BRIGHT + 2, 2, Fire => Some(Fire8);
    Fire8: Fire, BRIGHT + 1, 2, Fire => Some(Fire9);
    Fire9: Fire, BRIGHT + 2, 2, Fire => Some(Fire10);
    Fire10: Fire, BRIGHT + 3, 2, Fire => Some(Fire11);
    Fire11: Fire, BRIGHT + 2, 2, Fire => Some(Fire12);
    Fire12: Fire, BRIGHT + 3, 2, Fire => Some(Fire13);
    Fire13: Fire, BRIGHT + 2, 2, Fire => Some(Fire14);
    Fire14: Fire, BRIGHT + 3, 2, Fire => Some(Fire15);
    Fire15: Fire, BRIGHT + 4, 2, Fire => Some(Fire16);
    Fire16: Fire, BRIGHT + 3, 2, Fire => Some(Fire17);
    Fire17: Fire, BRIGHT + 4, 2, Fire => Some(Fire18);
    Fire18: Fire, BRIGHT + 3, 2, Fire => Some(Fire19);
    Fire19: Fire, BRIGHT + 4, 2, FireCrackle => Some(Fire20);
    Fire20: Fire, BRIGHT + 5, 2, Fire => Some(Fire21);
    Fire21: Fire, BRIGHT + 4, 2, Fire => Some(Fire22);
    Fire22: Fire, BRIGHT + 5, 2, Fire => Some(Fire23);
    Fire23: Fire, BRIGHT + 4, 2, Fire => Some(Fire24);
    Fire24: Fire, BRIGHT + 5, 2, Fire => Some(Fire25);
    Fire25: Fire, BRIGHT + 6, 2, Fire => Some(Fire26);
    Fire26: Fire, BRIGHT + 7, 2, Fire => Some(Fire27);
    Fire27: Fire, BRIGHT + 6, 2, Fire => Some(Fire28);
    Fire28: Fire, BRIGHT + 7, 2, Fire => Some(Fire29);
    Fire29: Fire, BRIGHT + 6, 2, Fire => Some(Fire30);
    Fire30: Fire, BRIGHT + 7, 2, Fire => None;
    Smoke1: Puff, 1, 4, None => Some(Smoke2);
    Smoke2: Puff, 2, 4, None => Some(Smoke3);
    Smoke3: Puff, 1, 4, None => Some(Smoke4);
    Smoke4: Puff, 2, 4, None => Some(Smoke5);
    Smoke5: Puff, 3, 4, None => None;
    Tracer: Fatb, BRIGHT, 2, Tracer => Some(Tracer2);
    Tracer2: Fatb, BRIGHT + 1, 2, Tracer => Some(Tracer);
    Traceexp1: Fbxp, BRIGHT, 8, None => Some(Traceexp2);
    Traceexp2: Fbxp, BRIGHT + 1, 6, None => Some(Traceexp3);
    Traceexp3: Fbxp, BRIGHT + 2, 4, None => None;
    SkelStnd: Skel, 0, 10, Look => Some(SkelStnd2);
    SkelStnd2: Skel, 1, 10, Look => Some(SkelStnd);
    SkelRun1: Skel, 0, 2, Chase => Some(SkelRun2);
    SkelRun2: Skel, 0, 2, Chase => Some(SkelRun3);
    SkelRun3: Skel, 1, 2, Chase => Some(SkelRun4);
    SkelRun4: Skel, 1, 2, Chase => Some(SkelRun5);
    SkelRun5: Skel, 2, 2, Chase => Some(SkelRun6);
    SkelRun6: Skel, 2, 2, Chase => Some(SkelRun7);
    SkelRun7: Skel, 3, 2, Chase => Some(SkelRun8);
    SkelRun8: Skel, 3, 2, Chase => Some(SkelRun9);
    SkelRun9: Skel, 4, 2, Chase => Some(SkelRun10);
    SkelRun10: Skel, 4, 2, Chase => Some(SkelRun11);
    SkelRun11: Skel, 5, 2, Chase => Some(SkelRun12);
    SkelRun12: Skel, 5, 2, Chase => Some(SkelRun1);
    SkelFist1: Skel, 6, 0, FaceTarget => Some(SkelFist2);
    SkelFist2: Skel, 6, 6, SkelWhoosh => Some(SkelFist3);
    SkelFist3: Skel, 7, 6, FaceTarget => Some(SkelFist4);
    SkelFist4: Skel, 8, 6, SkelFist => Some(SkelRun1);
    SkelMiss1: Skel, BRIGHT + 9, 0, FaceTarget => Some(SkelMiss2);
    SkelMiss2: Skel, BRIGHT + 9, 10, FaceTarget => Some(SkelMiss3);
    SkelMiss3: Skel, 10, 10, SkelMissile => Some(SkelMiss4);
    SkelMiss4: Skel, 10, 10, FaceTarget => Some(SkelRun1);
    SkelPain: Skel, 11, 5, None => Some(SkelPain2);
    SkelPain2: Skel, 11, 5, Pain => Some(SkelRun1);
    SkelDie1: Skel, 11, 7, None => Some(SkelDie2);
    SkelDie2: Skel, 12, 7, None => Some(SkelDie3);
    SkelDie3: Skel, 13, 7, Scream => Some(SkelDie4);
    SkelDie4: Skel, 14, 7, Fall => Some(SkelDie5);
    SkelDie5: Skel, 15, 7, None => Some(SkelDie6);
    SkelDie6: Skel, 16, -1, None => None;
    SkelRaise1: Skel, 16, 5, None => Some(SkelRaise2);
    SkelRaise2: Skel, 15, 5, None => Some(SkelRaise3);
    SkelRaise3: Skel, 14, 5, None => Some(SkelRaise4);
    SkelRaise4: Skel, 13, 5, None => Some(SkelRaise5);
    SkelRaise5: Skel, 12, 5, None => Some(SkelRaise6);
    SkelRaise6: Skel, 11, 5, None => Some(SkelRun1);
    Fatshot1: Manf, BRIGHT, 4, None => Some(Fatshot2);
    Fatshot2: Manf, BRIGHT + 1, 4, None => Some(Fatshot1);
    Fatshotx1: Misl, BRIGHT + 1, 8, None => Some(Fatshotx2);
    Fatshotx2: Misl, BRIGHT + 2, 6, None => Some(Fatshotx3);
    Fatshotx3: Misl, BRIGHT + 3, 4, None => None;
    FattStnd: Fatt, 0, 15, Look => Some(FattStnd2);
    FattStnd2: Fatt, 1, 15, Look => Some(FattStnd);
    FattRun1: Fatt, 0, 4, Chase => Some(FattRun2);
    FattRun2: Fatt, 0, 4, Chase => Some(FattRun3);
    FattRun3: Fatt, 1, 4, Chase => Some(FattRun4);
    FattRun4: Fatt, 1, 4, Chase => Some(FattRun5);
    FattRun5: Fatt, 2, 4, Chase => Some(FattRun6);
    FattRun6: Fatt, 2, 4, Chase => Some(FattRun7);
    FattRun7: Fatt, 3, 4, Chase => Some(FattRun8);
    FattRun8: Fatt, 3, 4, Chase => Some(FattRun9);
    FattRun9: Fatt, 4, 4, Chase => Some(FattRun10);
    FattRun10: Fatt, 4, 4, Chase => Some(FattRun11);
    FattRun11: Fatt, 5, 4, Chase => Some(FattRun12);
    FattRun12: Fatt, 5, 4, Chase => Some(FattRun1);
    FattAtk1: Fatt, 6, 20, FatRaise => Some(FattAtk2);
    FattAtk2: Fatt, BRIGHT + 7, 10, FatAttack1 => Some(FattAtk3);
    FattAtk3: Fatt, 8, 5, FaceTarget => Some(FattAtk4);
    FattAtk4: Fatt, 6, 5, FaceTarget => Some(FattAtk5);
    FattAtk5: Fatt, BRIGHT + 7, 10, FatAttack2 => Some(FattAtk6);
    FattAtk6: Fatt, 8, 5, FaceTarget => Some(FattAtk7);
    FattAtk7: Fatt, 6, 5, FaceTarget => Some(FattAtk8);
    FattAtk8: Fatt, BRIGHT + 7, 10, FatAttack3 => Some(FattAtk9);
    FattAtk9: Fatt, 8, 5, FaceTarget => Some(FattAtk10);
    FattAtk10: Fatt, 6, 5, FaceTarget => Some(FattRun1);
    FattPain: Fatt, 9, 3, None => Some(FattPain2);
    FattPain2: Fatt, 9, 3, Pain => Some(FattRun1);
    FattDie1: Fatt, 10, 6, None => Some(FattDie2);
    FattDie2: Fatt, 11, 6, Scream => Some(FattDie3);
    FattDie3: Fatt, 12, 6, Fall => Some(FattDie4);
    FattDie4: Fatt, 13, 6, None => Some(FattDie5);
    FattDie5: Fatt, 14, 6, None => Some(FattDie6);
    FattDie6: Fatt, 15, 6, None => Some(FattDie7);
    FattDie7: Fatt, 16, 6, None => Some(FattDie8);
    FattDie8: Fatt, 17, 6, None => Some(FattDie9);
    FattDie9: Fatt, 18, 6, None => Some(FattDie10);
    FattDie10: Fatt, 19, -1, BossDeath => None;
    FattRaise1: Fatt, 17, 5, None => Some(FattRaise2);
    FattRaise2: Fatt, 16, 5, None => Some(FattRaise3);
    FattRaise3: Fatt, 15, 5, None => Some(FattRaise4);
    FattRaise4: Fatt, 14, 5, None => Some(FattRaise5);
    FattRaise5: Fatt, 13, 5, None => Some(FattRaise6);
    FattRaise6: Fatt, 12, 5, None => Some(FattRaise7);
    FattRaise7: Fatt, 11, 5, None => Some(FattRaise8);
    FattRaise8: Fatt, 10, 5, None => Some(FattRun1);
    CposStnd: Cpos, 0, 10, Look => Some(CposStnd2);
    CposStnd2: Cpos, 1, 10, Look => Some(CposStnd);
    CposRun1: Cpos, 0, 3, Chase => Some(CposRun2);
    CposRun2: Cpos, 0, 3, Chase => Some(CposRun3);
    CposRun3: Cpos, 1, 3, Chase => Some(CposRun4);
    CposRun4: Cpos, 1, 3, Chase => Some(CposRun5);
    CposRun5: Cpos, 2, 3, Chase => Some(CposRun6);
    CposRun6: Cpos, 2, 3, Chase => Some(CposRun7);
    CposRun7: Cpos, 3, 3, Chase => Some(CposRun8);
    CposRun8: Cpos, 3, 3, Chase => Some(CposRun1);
    CposAtk1: Cpos, 4, 10, FaceTarget => Some(CposAtk2);
    CposAtk2: Cpos, BRIGHT + 5, 4, CPosAttack => Some(CposAtk3);
    CposAtk3: Cpos, BRIGHT + 4, 4, CPosAttack => Some(CposAtk4);
    CposAtk4: Cpos, 5, 1, CPosRefire => Some(CposAtk2);
    CposPain: Cpos, 6, 3, None => Some(CposPain2);
    CposPain2: Cpos, 6, 3, Pain => Some(CposRun1);
    CposDie1: Cpos, 7, 5, None => Some(CposDie2);
    CposDie2: Cpos, 8, 5, Scream => Some(CposDie3);
    CposDie3: Cpos, 9, 5, Fall => Some(CposDie4);
    CposDie4: Cpos, 10, 5, None => Some(CposDie5);
    CposDie5: Cpos, 11, 5, None => Some(CposDie6);
    CposDie6: Cpos, 12, 5, None => Some(CposDie7);
    CposDie7: Cpos, 13, -1, None => None;
    CposXdie1: Cpos, 14, 5, None => Some(CposXdie2);
    CposXdie2: Cpos, 15, 5, XScream => Some(CposXdie3);
    CposXdie3: Cpos, 16, 5, Fall => Some(CposXdie4);
    CposXdie4: Cpos, 17, 5, None => Some(CposXdie5);
    CposXdie5: Cpos, 18, 5, None => Some(CposXdie6);
    CposXdie6: Cpos, 19, -1, None => None;
    CposRaise1: Cpos, 13, 5, None => Some(CposRaise2);
    CposRaise2: Cpos, 12, 5, None => Some(CposRaise3);
    CposRaise3: Cpos, 11, 5, None => Some(CposRaise4);
    CposRaise4: Cpos, 10, 5, None => Some(CposRaise5);
    CposRaise5: Cpos, 9, 5, None => Some(CposRaise6);
    CposRaise6: Cpos, 8, 5, None => Some(CposRaise7);
    CposRaise7: Cpos, 7, 5, None => Some(CposRun1);
    TrooStnd: Troo, 0, 10, Look => Some(TrooStnd2);
    TrooStnd2: Troo, 1, 10, Look => Some(TrooStnd);
    TrooRun1: Troo, 0, 3, Chase => Some(TrooRun2);
    TrooRun2: Troo, 0, 3, Chase => Some(TrooRun3);
    TrooRun3: Troo, 1, 3, Chase => Some(TrooRun4);
    TrooRun4: Troo, 1, 3, Chase => Some(TrooRun5);
    TrooRun5: Troo, 2, 3, Chase => Some(TrooRun6);
    TrooRun6: Troo, 2, 3, Chase => Some(TrooRun7);
    TrooRun7: Troo, 3, 3, Chase => Some(TrooRun8);
    TrooRun8: Troo, 3, 3, Chase => Some(TrooRun1);
    TrooAtk1: Troo, 4, 8, FaceTarget => Some(TrooAtk2);
    TrooAtk2: Troo, 5, 8, FaceTarget => Some(TrooAtk3);
    TrooAtk3: Troo, 6, 6, TroopAttack => Some(TrooRun1);
    TrooPain: Troo, 7, 2, None => Some(TrooPain2);
    TrooPain2: Troo, 7, 2, Pain => Some(TrooRun1);
    TrooDie1: Troo, 8, 8, None => Some(TrooDie2);
    TrooDie2: Troo, 9, 8, Scream => Some(TrooDie3);
    TrooDie3: Troo, 10, 6, None => Some(TrooDie4);
    TrooDie4: Troo, 11, 6, Fall => Some(TrooDie5);
    TrooDie5: Troo, 12, -1, None => None;
    TrooXdie1: Troo, 13, 5, None => Some(TrooXdie2);
    TrooXdie2: Troo, 14, 5, XScream => Some(TrooXdie3);
    TrooXdie3: Troo, 15, 5, None => Some(TrooXdie4);
    TrooXdie4: Troo, 16, 5, Fall => Some(TrooXdie5);
    TrooXdie5: Troo, 17, 5, None => Some(TrooXdie6);
    TrooXdie6: Troo, 18, 5, None => Some(TrooXdie7);
    TrooXdie7: Troo, 19, 5, None => Some(TrooXdie8);
    TrooXdie8: Troo, 20, -1, None => None;
    TrooRaise1: Troo, 12, 8, None => Some(TrooRaise2);
    TrooRaise2: Troo, 11, 8, None => Some(TrooRaise3);
    TrooRaise3: Troo, 10, 6, None => Some(TrooRaise4);
    TrooRaise4: Troo, 9, 6, None => Some(TrooRaise5);
    TrooRaise5: Troo, 8, 6, None => Some(TrooRun1);
    SargStnd: Sarg, 0, 10, Look => Some(SargStnd2);
    SargStnd2: Sarg, 1, 10, Look => Some(SargStnd);
    SargRun1: Sarg, 0, 2, Chase => Some(SargRun2);
    SargRun2: Sarg, 0, 2, Chase => Some(SargRun3);
    SargRun3: Sarg, 1, 2, Chase => Some(SargRun4);
    SargRun4: Sarg, 1, 2, Chase => Some(SargRun5);
    SargRun5: Sarg, 2, 2, Chase => Some(SargRun6);
    SargRun6: Sarg, 2, 2, Chase => Some(SargRun7);
    SargRun7: Sarg, 3, 2, Chase => Some(SargRun8);
    SargRun8: Sarg, 3, 2, Chase => Some(SargRun1);
    SargAtk1: Sarg, 4, 8, FaceTarget => Some(SargAtk2);
    SargAtk2: Sarg, 5, 8, FaceTarget => Some(SargAtk3);
    SargAtk3: Sarg, 6, 8, SargAttack => Some(SargRun1);
    SargPain: Sarg, 7, 2, None => Some(SargPain2);
    SargPain2: Sarg, 7, 2, Pain => Some(SargRun1);
    SargDie1: Sarg, 8, 8, None => Some(SargDie2);
    SargDie2: Sarg, 9, 8, Scream => Some(SargDie3);
    SargDie3: Sarg, 10, 4, None => Some(SargDie4);
    SargDie4: Sarg, 11, 4, Fall => Some(SargDie5);
    SargDie5: Sarg, 12, 4, None => Some(SargDie6);
    SargDie6: Sarg, 13, -1, None => None;
    SargRaise1: Sarg, 13, 5, None => Some(SargRaise2);
    SargRaise2: Sarg, 12, 5, None => Some(SargRaise3);
    SargRaise3: Sarg, 11, 5, None => Some(SargRaise4);
    SargRaise4: Sarg, 10, 5, None => Some(SargRaise5);
    SargRaise5: Sarg, 9, 5, None => Some(SargRaise6);
    SargRaise6: Sarg, 8, 5, None => Some(SargRun1);
    HeadStnd: Head, 0, 10, Look => Some(HeadStnd);
    HeadRun1: Head, 0, 3, Chase => Some(HeadRun1);
    HeadAtk1: Head, 1, 5, FaceTarget => Some(HeadAtk2);
    HeadAtk2: Head, 2, 5, FaceTarget => Some(HeadAtk3);
    HeadAtk3: Head, BRIGHT + 3, 5, HeadAttack => Some(HeadRun1);
    HeadPain: Head, 4, 3, None => Some(HeadPain2);
    HeadPain2: Head, 4, 3, Pain => Some(HeadPain3);
    HeadPain3: Head, 5, 6, None => Some(HeadRun1);
    HeadDie1: Head, 6, 8, None => Some(HeadDie2);
    HeadDie2: Head, 7, 8, Scream => Some(HeadDie3);
    HeadDie3: Head, 8, 8, None => Some(HeadDie4);
    HeadDie4: Head, 9, 8, None => Some(HeadDie5);
    HeadDie5: Head, 10, 8, Fall => Some(HeadDie6);
    HeadDie6: Head, 11, -1, None => None;
    HeadRaise1: Head, 11, 8, None => Some(HeadRaise2);
    HeadRaise2: Head, 10, 8, None => Some(HeadRaise3);
    HeadRaise3: Head, 9, 8, None => Some(HeadRaise4);
    HeadRaise4: Head, 8, 8, None => Some(HeadRaise5);
    HeadRaise5: Head, 7, 8, None => Some(HeadRaise6);
    HeadRaise6: Head, 6, 8, None => Some(HeadRun1);
    Brball1: Bal7, BRIGHT, 4, None => Some(Brball2);
    Brball2: Bal7, BRIGHT + 1, 4, None => Some(Brball1);
    Brballx1: Bal7, BRIGHT + 2, 6, None => Some(Brballx2);
    Brballx2: Bal7, BRIGHT + 3, 6, None => Some(Brballx3);
    Brballx3: Bal7, BRIGHT + 4, 6, None => None;
    BossStnd: Boss, 0, 10, Look => Some(BossStnd2);
    BossStnd2: Boss, 1, 10, Look => Some(BossStnd);
    BossRun1: Boss, 0, 3, Chase => Some(BossRun2);
    BossRun2: Boss, 0, 3, Chase => Some(BossRun3);
    BossRun3: Boss, 1, 3, Chase => Some(BossRun4);
    BossRun4: Boss, 1, 3, Chase => Some(BossRun5);
    BossRun5: Boss, 2, 3, Chase => Some(BossRun6);
    BossRun6: Boss, 2, 3, Chase => Some(BossRun7);
    BossRun7: Boss, 3, 3, Chase => Some(BossRun8);
    BossRun8: Boss, 3, 3, Chase => Some(BossRun1);
    BossAtk1: Boss, 4, 8, FaceTarget => Some(BossAtk2);
    BossAtk2: Boss, 5, 8, FaceTarget => Some(BossAtk3);
    BossAtk3: Boss, 6, 8, BruisAttack => Some(BossRun1);
    BossPain: Boss, 7, 2, None => Some(BossPain2);
    BossPain2: Boss, 7, 2, Pain => Some(BossRun1);
    BossDie1: Boss, 8, 8, None => Some(BossDie2);
    BossDie2: Boss, 9, 8, Scream => Some(BossDie3);
    BossDie3: Boss, 10, 8, None => Some(BossDie4);
    BossDie4: Boss, 11, 8, Fall => Some(BossDie5);
    BossDie5: Boss, 12, 8, None => Some(BossDie6);
    BossDie6: Boss, 13, 8, None => Some(BossDie7);
    BossDie7: Boss, 14, -1, BossDeath => None;
    BossRaise1: Boss, 14, 8, None => Some(BossRaise2);
    BossRaise2: Boss, 13, 8, None => Some(BossRaise3);
    BossRaise3: Boss, 12, 8, None => Some(BossRaise4);
    BossRaise4: Boss, 11, 8, None => Some(BossRaise5);
    BossRaise5: Boss, 10, 8, None => Some(BossRaise6);
    BossRaise6: Boss, 9, 8, None => Some(BossRaise7);
    BossRaise7: Boss, 8, 8, None => Some(BossRun1);
    Bos2Stnd: Bos2, 0, 10, Look => Some(Bos2Stnd2);
    Bos2Stnd2: Bos2, 1, 10, Look => Some(Bos2Stnd);
    Bos2Run1: Bos2, 0, 3, Chase => Some(Bos2Run2);
    Bos2Run2: Bos2, 0, 3, Chase => Some(Bos2Run3);
    Bos2Run3: Bos2, 1, 3, Chase => Some(Bos2Run4);
    Bos2Run4: Bos2, 1, 3, Chase => Some(Bos2Run5);
    Bos2Run5: Bos2, 2, 3, Chase => Some(Bos2Run6);
    Bos2Run6: Bos2, 2, 3, Chase => Some(Bos2Run7);
    Bos2Run7: Bos2, 3, 3, Chase => Some(Bos2Run8);
    Bos2Run8: Bos2, 3, 3, Chase => Some(Bos2Run1);
    Bos2Atk1: Bos2, 4, 8, FaceTarget => Some(Bos2Atk2);
    Bos2Atk2: Bos2, 5, 8, FaceTarget => Some(Bos2Atk3);
    Bos2Atk3: Bos2, 6, 8, BruisAttack => Some(Bos2Run1);
    Bos2Pain: Bos2, 7, 2, None => Some(Bos2Pain2);
    Bos2Pain2: Bos2, 7, 2, Pain => Some(Bos2Run1);
    Bos2Die1: Bos2, 8, 8, None => Some(Bos2Die2);
    Bos2Die2: Bos2, 9, 8, Scream => Some(Bos2Die3);
    Bos2Die3: Bos2, 10, 8, None => Some(Bos2Die4);
    Bos2Die4: Bos2, 11, 8, Fall => Some(Bos2Die5);
    Bos2Die5: Bos2, 12, 8, None => Some(Bos2Die6);
    Bos2Die6: Bos2, 13, 8, None => Some(Bos2Die7);
    Bos2Die7: Bos2, 14, -1, None => None;
    Bos2Raise1: Bos2, 14, 8, None => Some(Bos2Raise2);
    Bos2Raise2: Bos2, 13, 8, None => Some(Bos2Raise3);
    Bos2Raise3: Bos2, 12, 8, None => Some(Bos2Raise4);
    Bos2Raise4: Bos2, 11, 8, None => Some(Bos2Raise5);
    Bos2Raise5: Bos2, 10, 8, None => Some(Bos2Raise6);
    Bos2Raise6: Bos2, 9, 8, None => Some(Bos2Raise7);
    Bos2Raise7: Bos2, 8, 8, None => Some(Bos2Run1);
    SkullStnd: Skul, BRIGHT, 10, Look => Some(SkullStnd2);
    SkullStnd2: Skul, BRIGHT + 1, 10, Look => Some(SkullStnd);
    SkullRun1: Skul, BRIGHT, 6, Chase => Some(SkullRun2);
    SkullRun2: Skul, BRIGHT + 1, 6, Chase => Some(SkullRun1);
    SkullAtk1: Skul, BRIGHT + 2, 10, FaceTarget => Some(SkullAtk2);
    SkullAtk2: Skul, BRIGHT + 3, 4, SkullAttack => Some(SkullAtk3);
    SkullAtk3: Skul, BRIGHT + 2, 4, None => Some(SkullAtk4);
    SkullAtk4: Skul, BRIGHT + 3, 4, None => Some(SkullAtk3);
    SkullPain: Skul, BRIGHT + 4, 3, None => Some(SkullPain2);
    SkullPain2: Skul, BRIGHT + 4, 3, Pain => Some(SkullRun1);
    SkullDie1: Skul, BRIGHT + 5, 6, None => Some(SkullDie2);
    SkullDie2: Skul, BRIGHT + 6, 6, Scream => Some(SkullDie3);
    SkullDie3: Skul, BRIGHT + 7, 6, None => Some(SkullDie4);
    SkullDie4: Skul, BRIGHT + 8, 6, Fall => Some(SkullDie5);
    SkullDie5: Skul, 9, 6, None => Some(SkullDie6);
    SkullDie6: Skul, 10, 6, None => None;
    SpidStnd: Spid, 0, 10, Look => Some(SpidStnd2);
    SpidStnd2: Spid, 1, 10, Look => Some(SpidStnd);
    SpidRun1: Spid, 0, 3, Metal => Some(SpidRun2);
    SpidRun2: Spid, 0, 3, Chase => Some(SpidRun3);
    SpidRun3: Spid, 1, 3, Chase => Some(SpidRun4);
    SpidRun4: Spid, 1, 3, Chase => Some(SpidRun5);
    SpidRun5: Spid, 2, 3, Metal => Some(SpidRun6);
    SpidRun6: Spid, 2, 3, Chase => Some(SpidRun7);
    SpidRun7: Spid, 3, 3, Chase => Some(SpidRun8);
    SpidRun8: Spid, 3, 3, Chase => Some(SpidRun9);
    SpidRun9: Spid, 4, 3, Metal => Some(SpidRun10);
    SpidRun10: Spid, 4, 3, Chase => Some(SpidRun11);
    SpidRun11: Spid, 5, 3, Chase => Some(SpidRun12);
    SpidRun12: Spid, 5, 3, Chase => Some(SpidRun1);
    SpidAtk1: Spid, BRIGHT, 20, FaceTarget => Some(SpidAtk2);
    SpidAtk2: Spid, BRIGHT + 6, 4, SPosAttack => Some(SpidAtk3);
    SpidAtk3: Spid, BRIGHT + 7, 4, SPosAttack => Some(SpidAtk4);
    SpidAtk4: Spid, BRIGHT + 7, 1, SpidRefire => Some(SpidAtk2);
    SpidPain: Spid, 8, 3, None => Some(SpidPain2);
    SpidPain2: Spid, 8, 3, Pain => Some(SpidRun1);
    SpidDie1: Spid, 9, 20, Scream => Some(SpidDie2);
    SpidDie2: Spid, 10, 10, Fall => Some(SpidDie3);
    SpidDie3: Spid, 11, 10, None => Some(SpidDie4);
    SpidDie4: Spid, 12, 10, None => Some(SpidDie5);
    SpidDie5: Spid, 13, 10, None => Some(SpidDie6);
    SpidDie6: Spid, 14, 10, None => Some(SpidDie7);
    SpidDie7: Spid, 15, 10, None => Some(SpidDie8);
    SpidDie8: Spid, 16, 10, None => Some(SpidDie9);
    SpidDie9: Spid, 17, 10, None => Some(SpidDie10);
    SpidDie10: Spid, 18, 30, None => Some(SpidDie11);
    SpidDie11: Spid, 18, -1, BossDeath => None;
    BspiStnd: Bspi, 0, 10, Look => Some(BspiStnd2);
    BspiStnd2: Bspi, 1, 10, Look => Some(BspiStnd);
    BspiSight: Bspi, 0, 20, None => Some(BspiRun1);
    BspiRun1: Bspi, 0, 3, BabyMetal => Some(BspiRun2);
    BspiRun2: Bspi, 0, 3, Chase => Some(BspiRun3);
    BspiRun3: Bspi, 1, 3, Chase => Some(BspiRun4);
    BspiRun4: Bspi, 1, 3, Chase => Some(BspiRun5);
    BspiRun5: Bspi, 2, 3, Chase => Some(BspiRun6);
    BspiRun6: Bspi, 2, 3, Chase => Some(BspiRun7);
    BspiRun7: Bspi, 3, 3, BabyMetal => Some(BspiRun8);
    BspiRun8: Bspi, 3, 3, Chase => Some(BspiRun9);
    BspiRun9: Bspi, 4, 3, Chase => Some(BspiRun10);
    BspiRun10: Bspi, 4, 3, Chase => Some(BspiRun11);
    BspiRun11: Bspi, 5, 3, Chase => Some(BspiRun12);
    BspiRun12: Bspi, 5, 3, Chase => Some(BspiRun1);
    BspiAtk1: Bspi, BRIGHT, 20, FaceTarget => Some(BspiAtk2);
    BspiAtk2: Bspi, BRIGHT + 6, 4, BspiAttack => Some(BspiAtk3);
    BspiAtk3: Bspi, BRIGHT + 7, 4, None => Some(BspiAtk4);
    BspiAtk4: Bspi, BRIGHT + 7, 1, SpidRefire => Some(BspiAtk2);
    BspiPain: Bspi, 8, 3, None => Some(BspiPain2);
    BspiPain2: Bspi, 8, 3, Pain => Some(BspiRun1);
    BspiDie1: Bspi, 9, 20, Scream => Some(BspiDie2);
    BspiDie2: Bspi, 10, 7, Fall => Some(BspiDie3);
    BspiDie3: Bspi, 11, 7, None => Some(BspiDie4);
    BspiDie4: Bspi, 12, 7, None => Some(BspiDie5);
    BspiDie5: Bspi, 13, 7, None => Some(BspiDie6);
    BspiDie6: Bspi, 14, 7, None => Some(BspiDie7);
    BspiDie7: Bspi, 15, -1, BossDeath => None;
    BspiRaise1: Bspi, 15, 5, None => Some(BspiRaise2);
    BspiRaise2: Bspi, 14, 5, None => Some(BspiRaise3);
    BspiRaise3: Bspi, 13, 5, None => Some(BspiRaise4);
    BspiRaise4: Bspi, 12, 5, None => Some(BspiRaise5);
    BspiRaise5: Bspi, 11, 5, None => Some(BspiRaise6);
    BspiRaise6: Bspi, 10, 5, None => Some(BspiRaise7);
    BspiRaise7: Bspi, 9, 5, None => Some(BspiRun1);
    ArachPlaz: Apls, BRIGHT, 5, None => Some(ArachPlaz2);
    ArachPlaz2: Apls, BRIGHT + 1, 5, None => Some(ArachPlaz);
    ArachPlex: Apbx, BRIGHT, 5, None => Some(ArachPlex2);
    ArachPlex2: Apbx, BRIGHT + 1, 5, None => Some(ArachPlex3);
    ArachPlex3: Apbx, BRIGHT + 2, 5, None => Some(ArachPlex4);
    ArachPlex4: Apbx, BRIGHT + 3, 5, None => Some(ArachPlex5);
    ArachPlex5: Apbx, BRIGHT + 4, 5, None => None;
    CyberStnd: Cybr, 0, 10, Look => Some(CyberStnd2);
    CyberStnd2: Cybr, 1, 10, Look => Some(CyberStnd);
    CyberRun1: Cybr, 0, 3, Hoof => Some(CyberRun2);
    CyberRun2: Cybr, 0, 3, Chase => Some(CyberRun3);
    CyberRun3: Cybr, 1, 3, Chase => Some(CyberRun4);
    CyberRun4: Cybr, 1, 3, Chase => Some(CyberRun5);
    CyberRun5: Cybr, 2, 3, Chase => Some(CyberRun6);
    CyberRun6: Cybr, 2, 3, Chase => Some(CyberRun7);
    CyberRun7: Cybr, 3, 3, Metal => Some(CyberRun8);
    CyberRun8: Cybr, 3, 3, Chase => Some(CyberRun1);
    CyberAtk1: Cybr, 4, 6, FaceTarget => Some(CyberAtk2);
    CyberAtk2: Cybr, 5, 12, CyberAttack => Some(CyberAtk3);
    CyberAtk3: Cybr, 4, 12, FaceTarget => Some(CyberAtk4);
    CyberAtk4: Cybr, 5, 12, CyberAttack => Some(CyberAtk5);
    CyberAtk5: Cybr, 4, 12, FaceTarget => Some(CyberAtk6);
    CyberAtk6: Cybr, 5, 12, CyberAttack => Some(CyberRun1);
    CyberPain: Cybr, 6, 10, Pain => Some(CyberRun1);
    CyberDie1: Cybr, 7, 10, None => Some(CyberDie2);
    CyberDie2: Cybr, 8, 10, Scream => Some(CyberDie3);
    CyberDie3: Cybr, 9, 10, None => Some(CyberDie4);
    CyberDie4: Cybr, 10, 10, None => Some(CyberDie5);
    CyberDie5: Cybr, 11, 10, None => Some(CyberDie6);
    CyberDie6: Cybr, 12, 10, Fall => Some(CyberDie7);
    CyberDie7: Cybr, 13, 10, None => Some(CyberDie8);
    CyberDie8: Cybr, 14, 10, None => Some(CyberDie9);
    CyberDie9: Cybr, 15, 30, None => Some(CyberDie10);
    CyberDie10: Cybr, 15, -1, BossDeath => None;
    PainStnd: Pain, 0, 10, Look => Some(PainStnd);
    PainRun1: Pain, 0, 3, Chase => Some(PainRun2);
    PainRun2: Pain, 0, 3, Chase => Some(PainRun3);
    PainRun3: Pain, 1, 3, Chase => Some(PainRun4);
    PainRun4: Pain, 1, 3, Chase => Some(PainRun5);
    PainRun5: Pain, 2, 3, Chase => Some(PainRun6);
    PainRun6: Pain, 2, 3, Chase => Some(PainRun1);
    PainAtk1: Pain, 3, 5, FaceTarget => Some(PainAtk2);
    PainAtk2: Pain, 4, 5, FaceTarget => Some(PainAtk3);
    PainAtk3: Pain, BRIGHT + 5, 5, FaceTarget => Some(PainAtk4);
    PainAtk4: Pain, BRIGHT + 5, 0, PainAttack => Some(PainRun1);
    PainPain: Pain, 6, 6, None => Some(PainPain2);
    PainPain2: Pain, 6, 6, Pain => Some(PainRun1);
    PainDie1: Pain, BRIGHT + 7, 8, None => Some(PainDie2);
    PainDie2: Pain, BRIGHT + 8, 8, Scream => Some(PainDie3);
    PainDie3: Pain, BRIGHT + 9, 8, None => Some(PainDie4);
    PainDie4: Pain, BRIGHT + 10, 8, None => Some(PainDie5);
    PainDie5: Pain, BRIGHT + 11, 8, PainDie => Some(PainDie6);
    PainDie6: Pain, BRIGHT + 12, 8, None => None;
    PainRaise1: Pain, 12, 8, None => Some(PainRaise2);
    PainRaise2: Pain, 11, 8, None => Some(PainRaise3);
    PainRaise3: Pain, 10, 8, None => Some(PainRaise4);
    PainRaise4: Pain, 9, 8, None => Some(PainRaise5);
    PainRaise5: Pain, 8, 8, None => Some(PainRaise6);
    PainRaise6: Pain, 7, 8, None => Some(PainRun1);
    SswvStnd: Sswv, 0, 10, Look => Some(SswvStnd2);
    SswvStnd2: Sswv, 1, 10, Look => Some(SswvStnd);
    SswvRun1: Sswv, 0, 3, Chase => Some(SswvRun2);
    SswvRun2: Sswv, 0, 3, Chase => Some(SswvRun3);
    SswvRun3: Sswv, 1, 3, Chase => Some(SswvRun4);
    SswvRun4: Sswv, 1, 3, Chase => Some(SswvRun5);
    SswvRun5: Sswv, 2, 3, Chase => Some(SswvRun6);
    SswvRun6: Sswv, 2, 3, Chase => Some(SswvRun7);
    SswvRun7: Sswv, 3, 3, Chase => Some(SswvRun8);
    SswvRun8: Sswv, 3, 3, Chase => Some(SswvRun1);
    SswvAtk1: Sswv, 4, 10, FaceTarget => Some(SswvAtk2);
    SswvAtk2: Sswv, 5, 10, FaceTarget => Some(SswvAtk3);
    SswvAtk3: Sswv, BRIGHT + 6, 4, CPosAttack => Some(SswvAtk4);
    SswvAtk4: Sswv, 5, 6, FaceTarget => Some(SswvAtk5);
    SswvAtk5: Sswv, BRIGHT + 6, 4, CPosAttack => Some(SswvAtk6);
    SswvAtk6: Sswv, 5, 1, CPosRefire => Some(SswvAtk2);
    SswvPain: Sswv, 7, 3, None => Some(SswvPain2);
    SswvPain2: Sswv, 7, 3, Pain => Some(SswvRun1);
    SswvDie1: Sswv, 8, 5, None => Some(SswvDie2);
    SswvDie2: Sswv, 9, 5, Scream => Some(SswvDie3);
    SswvDie3: Sswv, 10, 5, Fall => Some(SswvDie4);
    SswvDie4: Sswv, 11, 5, None => Some(SswvDie5);
    SswvDie5: Sswv, 12, -1, None => None;
    SswvXdie1: Sswv, 13, 5, None => Some(SswvXdie2);
    SswvXdie2: Sswv, 14, 5, XScream => Some(SswvXdie3);
    SswvXdie3: Sswv, 15, 5, Fall => Some(SswvXdie4);
    SswvXdie4: Sswv, 16, 5, None => Some(SswvXdie5);
    SswvXdie5: Sswv, 17, 5, None => Some(SswvXdie6);
    SswvXdie6: Sswv, 18, 5, None => Some(SswvXdie7);
    SswvXdie7: Sswv, 19, 5, None => Some(SswvXdie8);
    SswvXdie8: Sswv, 20, 5, None => Some(SswvXdie9);
    SswvXdie9: Sswv, 21, -1, None => None;
    SswvRaise1: Sswv, 12, 5, None => Some(SswvRaise2);
    SswvRaise2: Sswv, 11, 5, None => Some(SswvRaise3);
    SswvRaise3: Sswv, 10, 5, None => Some(SswvRaise4);
    SswvRaise4: Sswv, 9, 5, None => Some(SswvRaise5);
    SswvRaise5: Sswv, 8, 5, None => Some(SswvRun1);
    Keenstnd: Keen, 0, -1, None => Some(Keenstnd);
    Commkeen: Keen, 0, 6, None => Some(Commkeen2);
    Commkeen2: Keen, 1, 6, None => Some(Commkeen3);
    Commkeen3: Keen, 2, 6, Scream => Some(Commkeen4);
    Commkeen4: Keen, 3, 6, None => Some(Commkeen5);
    Commkeen5: Keen, 4, 6, None => Some(Commkeen6);
    Commkeen6: Keen, 5, 6, None => Some(Commkeen7);
    Commkeen7: Keen, 6, 6, None => Some(Commkeen8);
    Commkeen8: Keen, 7, 6, None => Some(Commkeen9);
    Commkeen9: Keen, 8, 6, None => Some(Commkeen10);
    Commkeen10: Keen, 9, 6, None => Some(Commkeen11);
    Commkeen11: Keen, 10, 6, KeenDie => Some(Commkeen12);
    Commkeen12: Keen, 11, -1, None => None;
    Keenpain: Keen, 12, 4, None => Some(Keenpain2);
    Keenpain2: Keen, 12, 8, Pain => Some(Keenstnd);
    Brain: Bbrn, 0, -1, None => None;
    BrainPain: Bbrn, 1, 36, BrainPain => Some(Brain);
    BrainDie1: Bbrn, 0, 100, BrainScream => Some(BrainDie2);
    BrainDie2: Bbrn, 0, 10, None => Some(BrainDie3);
    BrainDie3: Bbrn, 0, 10, None => Some(BrainDie4);
    BrainDie4: Bbrn, 0, -1, BrainDie => None;
    Braineye: Sswv, 0, 10, Look => Some(Braineye);
    Braineyesee: Sswv, 0, 181, BrainAwake => Some(Braineye1);
    Braineye1: Sswv, 0, 150, BrainSpit => Some(Braineye1);
    Spawn1: Bosf, BRIGHT, 3, SpawnSound => Some(Spawn2);
    Spawn2: Bosf, BRIGHT + 1, 3, SpawnFly => Some(Spawn3);
    Spawn3: Bosf, BRIGHT + 2, 3, SpawnFly => Some(Spawn4);
    Spawn4: Bosf, BRIGHT + 3, 3, SpawnFly => Some(Spawn1);
    Spawnfire1: Fire, BRIGHT, 4, Fire => Some(Spawnfire2);
    Spawnfire2: Fire, BRIGHT + 1, 4, Fire => Some(Spawnfire3);
    Spawnfire3: Fire, BRIGHT + 2, 4, Fire => Some(Spawnfire4);
    Spawnfire4: Fire, BRIGHT + 3, 4, Fire => Some(Spawnfire5);
    Spawnfire5: Fire, BRIGHT + 4, 4, Fire => Some(Spawnfire6);
    Spawnfire6: Fire, BRIGHT + 5, 4, Fire => Some(Spawnfire7);
    Spawnfire7: Fire, BRIGHT + 6, 4, Fire => Some(Spawnfire8);
    Spawnfire8: Fire, BRIGHT + 7, 4, Fire => None;
    Brainexplode1: Misl, BRIGHT + 1, 10, None => Some(Brainexplode2);
    Brainexplode2: Misl, BRIGHT + 2, 10, None => Some(Brainexplode3);
    Brainexplode3: Misl, BRIGHT + 3, 10, BrainExplode => None;
    Arm1: Arm1, 0, 6, None => Some(Arm1a);
    Arm1a: Arm1, BRIGHT + 1, 7, None => Some(Arm1);
    Arm2: Arm2, 0, 6, None => Some(Arm2a);
    Arm2a: Arm2, BRIGHT + 1, 6, None => Some(Arm2);
    Bar1: Bar1, 0, 6, None => Some(Bar2);
    Bar2: Bar1, 1, 6, None => Some(Bar1);
    Bexp: Bexp, BRIGHT, 5, None => Some(Bexp2);
    Bexp2: Bexp, BRIGHT + 1, 5, Scream => Some(Bexp3);
    Bexp3: Bexp, BRIGHT + 2, 5, None => Some(Bexp4);
    Bexp4: Bexp, BRIGHT + 3, 10, Explode => Some(Bexp5);
    Bexp5: Bexp, BRIGHT + 4, 10, None => None;
    Bbar1: Fcan, BRIGHT, 4, None => Some(Bbar2);
    Bbar2: Fcan, BRIGHT + 1, 4, None => Some(Bbar3);
    Bbar3: Fcan, BRIGHT + 2, 4, None => Some(Bbar1);
    Bon1: Bon1, 0, 6, None => Some(Bon1a);
    Bon1a: Bon1, 1, 6, None => Some(Bon1b);
    Bon1b: Bon1, 2, 6, None => Some(Bon1c);
    Bon1c: Bon1, 3, 6, None => Some(Bon1d);
    Bon1d: Bon1, 2, 6, None => Some(Bon1e);
    Bon1e: Bon1, 1, 6, None => Some(Bon1);
    Bon2: Bon2, 0, 6, None => Some(Bon2a);
    Bon2a: Bon2, 1, 6, None => Some(Bon2b);
    Bon2b: Bon2, 2, 6, None => Some(Bon2c);
    Bon2c: Bon2, 3, 6, None => Some(Bon2d);
    Bon2d: Bon2, 2, 6, None => Some(Bon2e);
    Bon2e: Bon2, 1, 6, None => Some(Bon2);
    Bkey: Bkey, 0, 10, None => Some(Bkey2);
    Bkey2: Bkey, BRIGHT + 1, 10, None => Some(Bkey);
    Rkey: Rkey, 0, 10, None => Some(Rkey2);
    Rkey2: Rkey, BRIGHT + 1, 10, None => Some(Rkey);
    Ykey: Ykey, 0, 10, None => Some(Ykey2);
    Ykey2: Ykey, BRIGHT + 1, 10, None => Some(Ykey);
    Bskull: Bsku, 0, 10, None => Some(Bskull2);
    Bskull2: Bsku, BRIGHT + 1, 10, None => Some(Bskull);
    Rskull: Rsku, 0, 10, None => Some(Rskull2);
    Rskull2: Rsku, BRIGHT + 1, 10, None => Some(Rskull);
    Yskull: Ysku, 0, 10, None => Some(Yskull2);
    Yskull2: Ysku, BRIGHT + 1, 10, None => Some(Yskull);
    Stim: Stim, 0, -1, None => None;
    Medi: Medi, 0, -1, None => None;
    Soul: Soul, BRIGHT, 6, None => Some(Soul2);
    Soul2: Soul, BRIGHT + 1, 6, None => Some(Soul3);
    Soul3: Soul, BRIGHT + 2, 6, None => Some(Soul4);
    Soul4: Soul, BRIGHT + 3, 6, None => Some(Soul5);
    Soul5: Soul, BRIGHT + 2, 6, None => Some(Soul6);
    Soul6: Soul, BRIGHT + 1, 6, None => Some(Soul);
    Pinv: Pinv, BRIGHT, 6, None => Some(Pinv2);
    Pinv2: Pinv, BRIGHT + 1, 6, None => Some(Pinv3);
    Pinv3: Pinv, BRIGHT + 2, 6, None => Some(Pinv4);
    Pinv4: Pinv, BRIGHT + 3, 6, None => Some(Pinv);
    Pstr: Pstr, BRIGHT, -1, None => None;
    Pins: Pins, BRIGHT, 6, None => Some(Pins2);
    Pins2: Pins, BRIGHT + 1, 6, None => Some(Pins3);
    Pins3: Pins, BRIGHT + 2, 6, None => Some(Pins4);
    Pins4: Pins, BRIGHT + 3, 6, None => Some(Pins);
    Mega: Mega, BRIGHT, 6, None => Some(Mega2);
    Mega2: Mega, BRIGHT + 1, 6, None => Some(Mega3);
    Mega3: Mega, BRIGHT + 2, 6, None => Some(Mega4);
    Mega4: Mega, BRIGHT + 3, 6, None => Some(Mega);
    Suit: Suit, BRIGHT, -1, None => None;
    Pmap: Pmap, BRIGHT, 6, None => Some(Pmap2);
    Pmap2: Pmap, BRIGHT + 1, 6, None => Some(Pmap3);
    Pmap3: Pmap, BRIGHT + 2, 6, None => Some(Pmap4);
    Pmap4: Pmap, BRIGHT + 3, 6, None => Some(Pmap5);
    Pmap5: Pmap, BRIGHT + 2, 6, None => Some(Pmap6);
    Pmap6: Pmap, BRIGHT + 1, 6, None => Some(Pmap);
    Pvis: Pvis, BRIGHT, 6, None => Some(Pvis2);
    Pvis2: Pvis, 1, 6, None => Some(Pvis);
    Clip: Clip, 0, -1, None => None;
    Ammo: Ammo, 0, -1, None => None;
    Rock: Rock, 0, -1, None => None;
    Brok: Brok, 0, -1, None => None;
    Cell: Cell, 0, -1, None => None;
    Celp: Celp, 0, -1, None => None;
    Shel: Shel, 0, -1, None => None;
    Sbox: Sbox, 0, -1, None => None;
    Bpak: Bpak, 0, -1, None => None;
    Bfug: Bfug, 0, -1, None => None;
    Mgun: Mgun, 0, -1, None => None;
    Csaw: Csaw, 0, -1, None => None;
    Laun: Laun, 0, -1, None => None;
    Plas: Plas, 0, -1, None => None;
    Shot: Shot, 0, -1, None => None;
    Shot2: Sgn2, 0, -1, None => None;
    Colu: Colu, BRIGHT, -1, None => None;
    Stalag: Smt2, 0, -1, None => None;
    Bloodytwitch: Gor1, 0, 10, None => Some(Bloodytwitch2);
    Bloodytwitch2: Gor1, 1, 15, None => Some(Bloodytwitch3);
    Bloodytwitch3: Gor1, 2, 8, None => Some(Bloodytwitch4);
    Bloodytwitch4: Gor1, 1, 6, None => Some(Bloodytwitch);
    Deadtorso: Play, 13, -1, None => None;
    Deadbottom: Play, 18, -1, None => None;
    Headsonstick: Pol2, 0, -1, None => None;
    Gibs: Pol5, 0, -1, None => None;
    Headonastick: Pol4, 0, -1, None => None;
    Headcandles: Pol3, BRIGHT, 6, None => Some(Headcandles2);
    Headcandles2: Pol3, BRIGHT + 1, 6, None => Some(Headcandles);
    Deadstick: Pol1, 0, -1, None => None;
    Livestick: Pol6, 0, 6, None => Some(Livestick2);
    Livestick2: Pol6, 1, 8, None => Some(Livestick);
    Meat2: Gor2, 0, -1, None => None;
    Meat3: Gor3, 0, -1, None => None;
    Meat4: Gor4, 0, -1, None => None;
    Meat5: Gor5, 0, -1, None => None;
    Stalagtite: Smit, 0, -1, None => None;
    Tallgrncol: Col1, 0, -1, None => None;
    Shrtgrncol: Col2, 0, -1, None => None;
    Tallredcol: Col3, 0, -1, None => None;
    Shrtredcol: Col4, 0, -1, None => None;
    Candlestik: Cand, BRIGHT, -1, None => None;
    Candelabra: Cbra, BRIGHT, -1, None => None;
    Skullcol: Col6, 0, -1, None => None;
    Torchtree: Tre1, 0, -1, None => None;
    Bigtree: Tre2, 0, -1, None => None;
    Techpillar: Elec, 0, -1, None => None;
    Evileye: Ceye, BRIGHT, 6, None => Some(Evileye2);
    Evileye2: Ceye, BRIGHT + 1, 6, None => Some(Evileye3);
    Evileye3: Ceye, BRIGHT + 2, 6, None => Some(Evileye4);
    Evileye4: Ceye, BRIGHT + 1, 6, None => Some(Evileye);
    Floatskull: Fsku, BRIGHT, 6, None => Some(Floatskull2);
    Floatskull2: Fsku, BRIGHT + 1, 6, None => Some(Floatskull3);
    Floatskull3: Fsku, BRIGHT + 2, 6, None => Some(Floatskull);
    Heartcol: Col5, 0, 14, None => Some(Heartcol2);
    Heartcol2: Col5, 1, 14, None => Some(Heartcol);
    Bluetorch: Tblu, BRIGHT, 4, None => Some(Bluetorch2);
    Bluetorch2: Tblu, BRIGHT + 1, 4, None => Some(Bluetorch3);
    Bluetorch3: Tblu, BRIGHT + 2, 4, None => Some(Bluetorch4);
    Bluetorch4: Tblu, BRIGHT + 3, 4, None => Some(Bluetorch);
    Greentorch: Tgrn, BRIGHT, 4, None => Some(Greentorch2);
    Greentorch2: Tgrn, BRIGHT + 1, 4, None => Some(Greentorch3);
    Greentorch3: Tgrn, BRIGHT + 2, 4, None => Some(Greentorch4);
    Greentorch4: Tgrn, BRIGHT + 3, 4, None => Some(Greentorch);
    Redtorch: Tred, BRIGHT, 4, None => Some(Redtorch2);
    Redtorch2: Tred, BRIGHT + 1, 4, None => Some(Redtorch3);
    Redtorch3: Tred, BRIGHT + 2, 4, None => Some(Redtorch4);
    Redtorch4: Tred, BRIGHT + 3, 4, None => Some(Redtorch);
    Btorchshrt: Smbt, BRIGHT, 4, None => Some(Btorchshrt2);
    Btorchshrt2: Smbt, BRIGHT + 1, 4, None => Some(Btorchshrt3);
    Btorchshrt3: Smbt, BRIGHT + 2, 4, None => Some(Btorchshrt4);
    Btorchshrt4: Smbt, BRIGHT + 3, 4, None => Some(Btorchshrt);
    Gtorchshrt: Smgt, BRIGHT, 4, None => Some(Gtorchshrt2);
    Gtorchshrt2: Smgt, BRIGHT + 1, 4, None => Some(Gtorchshrt3);
    Gtorchshrt3: Smgt, BRIGHT + 2, 4, None => Some(Gtorchshrt4);
    Gtorchshrt4: Smgt, BRIGHT + 3, 4, None => Some(Gtorchshrt);
    Rtorchshrt: Smrt, BRIGHT, 4, None => Some(Rtorchshrt2);
    Rtorchshrt2: Smrt, BRIGHT + 1, 4, None => Some(Rtorchshrt3);
    Rtorchshrt3: Smrt, BRIGHT + 2, 4, None => Some(Rtorchshrt4);
    Rtorchshrt4: Smrt, BRIGHT + 3, 4, None => Some(Rtorchshrt);
    Hangnoguts: Hdb1, 0, -1, None => None;
    Hangbnobrain: Hdb2, 0, -1, None => None;
    Hangtlookdn: Hdb3, 0, -1, None => None;
    Hangtskull: Hdb4, 0, -1, None => None;
    Hangtlookup: Hdb5, 0, -1, None => None;
    Hangtnobrain: Hdb6, 0, -1, None => None;
    Colongibs: Pob1, 0, -1, None => None;
    Smallpool: Pob2, 0, -1, None => None;
    Brainstem: Brs1, 0, -1, None => None;
    Techlamp: Tlmp, BRIGHT, 4, None => Some(Techlamp2);
    Techlamp2: Tlmp, BRIGHT + 1, 4, None => Some(Techlamp3);
    Techlamp3: Tlmp, BRIGHT + 2, 4, None => Some(Techlamp4);
    Techlamp4: Tlmp, BRIGHT + 3, 4, None => Some(Techlamp);
    Tech2lamp: Tlp2, BRIGHT, 4, None => Some(Tech2lamp2);
    Tech2lamp2: Tlp2, BRIGHT + 1, 4, None => Some(Tech2lamp3);
    Tech2lamp3: Tlp2, BRIGHT + 2, 4, None => Some(Tech2lamp4);
    Tech2lamp4: Tlp2, BRIGHT + 3, 4, None => Some(Tech2lamp);
}

kinds! {
    #[default]
    Player {
        spawn_state: Some(StateId::Play),
        spawn_health: 100,
        see_state: Some(StateId::PlayRun1),
        reaction_time: 0,
        pain_state: Some(StateId::PlayPain),
        pain_chance: 255,
        pain_sound: Some(Sfx::Plpain),
        missile_state: Some(StateId::PlayAtk1),
        death_state: Some(StateId::PlayDie1),
        gib_state: Some(StateId::PlayXdie1),
        death_sound: Some(Sfx::Pldeth),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(56),
        flags: flags!(SOLID | SHOOTABLE | DROP_OFF | PICKUP | NOT_DEATHMATCH),
    }
    Possessed {
        editor_number: 3004,
        spawn_state: Some(StateId::PossStnd),
        spawn_health: 20,
        see_state: Some(StateId::PossRun1),
        see_sound: Some(Sfx::Posit1),
        attack_sound: Some(Sfx::Pistol),
        pain_state: Some(StateId::PossPain),
        pain_chance: 200,
        pain_sound: Some(Sfx::Popain),
        missile_state: Some(StateId::PossAtk1),
        death_state: Some(StateId::PossDie1),
        gib_state: Some(StateId::PossXdie1),
        death_sound: Some(Sfx::Podth1),
        speed: 8,
        height: Fixed::from_int(56),
        active_sound: Some(Sfx::Posact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::PossRaise1),
    }
    Shotguy {
        editor_number: 9,
        spawn_state: Some(StateId::SposStnd),
        spawn_health: 30,
        see_state: Some(StateId::SposRun1),
        see_sound: Some(Sfx::Posit2),
        pain_state: Some(StateId::SposPain),
        pain_chance: 170,
        pain_sound: Some(Sfx::Popain),
        missile_state: Some(StateId::SposAtk1),
        death_state: Some(StateId::SposDie1),
        gib_state: Some(StateId::SposXdie1),
        death_sound: Some(Sfx::Podth2),
        speed: 8,
        height: Fixed::from_int(56),
        active_sound: Some(Sfx::Posact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::SposRaise1),
    }
    Vile {
        editor_number: 64,
        spawn_state: Some(StateId::VileStnd),
        spawn_health: 700,
        see_state: Some(StateId::VileRun1),
        see_sound: Some(Sfx::Vilsit),
        pain_state: Some(StateId::VilePain),
        pain_chance: 10,
        pain_sound: Some(Sfx::Vipain),
        missile_state: Some(StateId::VileAtk1),
        death_state: Some(StateId::VileDie1),
        death_sound: Some(Sfx::Vildth),
        speed: 15,
        height: Fixed::from_int(56),
        mass: 500,
        active_sound: Some(Sfx::Vilact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
    }
    Fire {
        spawn_state: Some(StateId::Fire1),
        flags: flags!(NO_BLOCKMAP | NO_GRAVITY),
    }
    Undead {
        editor_number: 66,
        spawn_state: Some(StateId::SkelStnd),
        spawn_health: 300,
        see_state: Some(StateId::SkelRun1),
        see_sound: Some(Sfx::Skesit),
        pain_state: Some(StateId::SkelPain),
        pain_chance: 100,
        pain_sound: Some(Sfx::Popain),
        melee_state: Some(StateId::SkelFist1),
        missile_state: Some(StateId::SkelMiss1),
        death_state: Some(StateId::SkelDie1),
        death_sound: Some(Sfx::Skedth),
        speed: 10,
        height: Fixed::from_int(56),
        mass: 500,
        active_sound: Some(Sfx::Skeact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::SkelRaise1),
    }
    Tracer {
        spawn_state: Some(StateId::Tracer),
        see_sound: Some(Sfx::Skeatk),
        death_state: Some(StateId::Traceexp1),
        death_sound: Some(Sfx::Barexp),
        speed: Fixed::from_int(10).0,
        radius: Fixed::from_int(11),
        height: Fixed::from_int(8),
        damage: 10,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Smoke {
        spawn_state: Some(StateId::Smoke1),
        flags: flags!(NO_BLOCKMAP | NO_GRAVITY),
    }
    Fatso {
        editor_number: 67,
        spawn_state: Some(StateId::FattStnd),
        spawn_health: 600,
        see_state: Some(StateId::FattRun1),
        see_sound: Some(Sfx::Mansit),
        pain_state: Some(StateId::FattPain),
        pain_chance: 80,
        pain_sound: Some(Sfx::Mnpain),
        missile_state: Some(StateId::FattAtk1),
        death_state: Some(StateId::FattDie1),
        death_sound: Some(Sfx::Mandth),
        speed: 8,
        radius: Fixed::from_int(48),
        height: Fixed::from_int(64),
        mass: 1000,
        active_sound: Some(Sfx::Posact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::FattRaise1),
    }
    Fatshot {
        spawn_state: Some(StateId::Fatshot1),
        see_sound: Some(Sfx::Firsht),
        death_state: Some(StateId::Fatshotx1),
        death_sound: Some(Sfx::Firxpl),
        speed: Fixed::from_int(20).0,
        radius: Fixed::from_int(6),
        height: Fixed::from_int(8),
        damage: 8,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Chainguy {
        editor_number: 65,
        spawn_state: Some(StateId::CposStnd),
        spawn_health: 70,
        see_state: Some(StateId::CposRun1),
        see_sound: Some(Sfx::Posit2),
        pain_state: Some(StateId::CposPain),
        pain_chance: 170,
        pain_sound: Some(Sfx::Popain),
        missile_state: Some(StateId::CposAtk1),
        death_state: Some(StateId::CposDie1),
        gib_state: Some(StateId::CposXdie1),
        death_sound: Some(Sfx::Podth2),
        speed: 8,
        height: Fixed::from_int(56),
        active_sound: Some(Sfx::Posact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::CposRaise1),
    }
    Troop {
        editor_number: 3001,
        spawn_state: Some(StateId::TrooStnd),
        spawn_health: 60,
        see_state: Some(StateId::TrooRun1),
        see_sound: Some(Sfx::Bgsit1),
        pain_state: Some(StateId::TrooPain),
        pain_chance: 200,
        pain_sound: Some(Sfx::Popain),
        melee_state: Some(StateId::TrooAtk1),
        missile_state: Some(StateId::TrooAtk1),
        death_state: Some(StateId::TrooDie1),
        gib_state: Some(StateId::TrooXdie1),
        death_sound: Some(Sfx::Bgdth1),
        speed: 8,
        height: Fixed::from_int(56),
        active_sound: Some(Sfx::Bgact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::TrooRaise1),
    }
    Sergeant {
        editor_number: 3002,
        spawn_state: Some(StateId::SargStnd),
        spawn_health: 150,
        see_state: Some(StateId::SargRun1),
        see_sound: Some(Sfx::Sgtsit),
        attack_sound: Some(Sfx::Sgtatk),
        pain_state: Some(StateId::SargPain),
        pain_chance: 180,
        pain_sound: Some(Sfx::Dmpain),
        melee_state: Some(StateId::SargAtk1),
        death_state: Some(StateId::SargDie1),
        death_sound: Some(Sfx::Sgtdth),
        speed: 10,
        radius: Fixed::from_int(30),
        height: Fixed::from_int(56),
        mass: 400,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::SargRaise1),
    }
    Shadows {
        editor_number: 58,
        spawn_state: Some(StateId::SargStnd),
        spawn_health: 150,
        see_state: Some(StateId::SargRun1),
        see_sound: Some(Sfx::Sgtsit),
        attack_sound: Some(Sfx::Sgtatk),
        pain_state: Some(StateId::SargPain),
        pain_chance: 180,
        pain_sound: Some(Sfx::Dmpain),
        melee_state: Some(StateId::SargAtk1),
        death_state: Some(StateId::SargDie1),
        death_sound: Some(Sfx::Sgtdth),
        speed: 10,
        radius: Fixed::from_int(30),
        height: Fixed::from_int(56),
        mass: 400,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | SHADOW | COUNT_KILL),
        raise_state: Some(StateId::SargRaise1),
    }
    Head {
        editor_number: 3005,
        spawn_state: Some(StateId::HeadStnd),
        spawn_health: 400,
        see_state: Some(StateId::HeadRun1),
        see_sound: Some(Sfx::Cacsit),
        pain_state: Some(StateId::HeadPain),
        pain_chance: 128,
        pain_sound: Some(Sfx::Dmpain),
        missile_state: Some(StateId::HeadAtk1),
        death_state: Some(StateId::HeadDie1),
        death_sound: Some(Sfx::Cacdth),
        speed: 8,
        radius: Fixed::from_int(31),
        height: Fixed::from_int(56),
        mass: 400,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | FLOAT | NO_GRAVITY | COUNT_KILL),
        raise_state: Some(StateId::HeadRaise1),
    }
    Bruiser {
        editor_number: 3003,
        spawn_state: Some(StateId::BossStnd),
        see_state: Some(StateId::BossRun1),
        see_sound: Some(Sfx::Brssit),
        pain_state: Some(StateId::BossPain),
        pain_chance: 50,
        pain_sound: Some(Sfx::Dmpain),
        melee_state: Some(StateId::BossAtk1),
        missile_state: Some(StateId::BossAtk1),
        death_state: Some(StateId::BossDie1),
        death_sound: Some(Sfx::Brsdth),
        speed: 8,
        radius: Fixed::from_int(24),
        height: Fixed::from_int(64),
        mass: 1000,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::BossRaise1),
    }
    Bruisershot {
        spawn_state: Some(StateId::Brball1),
        see_sound: Some(Sfx::Firsht),
        death_state: Some(StateId::Brballx1),
        death_sound: Some(Sfx::Firxpl),
        speed: Fixed::from_int(15).0,
        radius: Fixed::from_int(6),
        height: Fixed::from_int(8),
        damage: 8,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Knight {
        editor_number: 69,
        spawn_state: Some(StateId::Bos2Stnd),
        spawn_health: 500,
        see_state: Some(StateId::Bos2Run1),
        see_sound: Some(Sfx::Kntsit),
        pain_state: Some(StateId::Bos2Pain),
        pain_chance: 50,
        pain_sound: Some(Sfx::Dmpain),
        melee_state: Some(StateId::Bos2Atk1),
        missile_state: Some(StateId::Bos2Atk1),
        death_state: Some(StateId::Bos2Die1),
        death_sound: Some(Sfx::Kntdth),
        speed: 8,
        radius: Fixed::from_int(24),
        height: Fixed::from_int(64),
        mass: 1000,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::Bos2Raise1),
    }
    Skull {
        editor_number: 3006,
        spawn_state: Some(StateId::SkullStnd),
        spawn_health: 100,
        see_state: Some(StateId::SkullRun1),
        attack_sound: Some(Sfx::Sklatk),
        pain_state: Some(StateId::SkullPain),
        pain_chance: 256,
        pain_sound: Some(Sfx::Dmpain),
        missile_state: Some(StateId::SkullAtk1),
        death_state: Some(StateId::SkullDie1),
        death_sound: Some(Sfx::Firxpl),
        speed: 8,
        radius: Fixed::from_int(16),
        height: Fixed::from_int(56),
        mass: 50,
        damage: 3,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | FLOAT | NO_GRAVITY),
    }
    Spider {
        editor_number: 7,
        spawn_state: Some(StateId::SpidStnd),
        spawn_health: 3000,
        see_state: Some(StateId::SpidRun1),
        see_sound: Some(Sfx::Spisit),
        attack_sound: Some(Sfx::Shotgn),
        pain_state: Some(StateId::SpidPain),
        pain_chance: 40,
        pain_sound: Some(Sfx::Dmpain),
        missile_state: Some(StateId::SpidAtk1),
        death_state: Some(StateId::SpidDie1),
        death_sound: Some(Sfx::Spidth),
        speed: 12,
        radius: Fixed::from_int(128),
        height: Fixed::from_int(100),
        mass: 1000,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
    }
    Baby {
        editor_number: 68,
        spawn_state: Some(StateId::BspiStnd),
        spawn_health: 500,
        see_state: Some(StateId::BspiSight),
        see_sound: Some(Sfx::Bspsit),
        pain_state: Some(StateId::BspiPain),
        pain_chance: 128,
        pain_sound: Some(Sfx::Dmpain),
        missile_state: Some(StateId::BspiAtk1),
        death_state: Some(StateId::BspiDie1),
        death_sound: Some(Sfx::Bspdth),
        speed: 12,
        radius: Fixed::from_int(64),
        height: Fixed::from_int(64),
        mass: 600,
        active_sound: Some(Sfx::Bspact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::BspiRaise1),
    }
    Cyborg {
        editor_number: 16,
        spawn_state: Some(StateId::CyberStnd),
        spawn_health: 4000,
        see_state: Some(StateId::CyberRun1),
        see_sound: Some(Sfx::Cybsit),
        pain_state: Some(StateId::CyberPain),
        pain_chance: 20,
        pain_sound: Some(Sfx::Dmpain),
        missile_state: Some(StateId::CyberAtk1),
        death_state: Some(StateId::CyberDie1),
        death_sound: Some(Sfx::Cybdth),
        speed: 16,
        radius: Fixed::from_int(40),
        height: Fixed::from_int(110),
        mass: 1000,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
    }
    Pain {
        editor_number: 71,
        spawn_state: Some(StateId::PainStnd),
        spawn_health: 400,
        see_state: Some(StateId::PainRun1),
        see_sound: Some(Sfx::Pesit),
        pain_state: Some(StateId::PainPain),
        pain_chance: 128,
        pain_sound: Some(Sfx::Pepain),
        missile_state: Some(StateId::PainAtk1),
        death_state: Some(StateId::PainDie1),
        death_sound: Some(Sfx::Pedth),
        speed: 8,
        radius: Fixed::from_int(31),
        height: Fixed::from_int(56),
        mass: 400,
        active_sound: Some(Sfx::Dmact),
        flags: flags!(SOLID | SHOOTABLE | FLOAT | NO_GRAVITY | COUNT_KILL),
        raise_state: Some(StateId::PainRaise1),
    }
    Wolfss {
        editor_number: 84,
        spawn_state: Some(StateId::SswvStnd),
        spawn_health: 50,
        see_state: Some(StateId::SswvRun1),
        see_sound: Some(Sfx::Sssit),
        pain_state: Some(StateId::SswvPain),
        pain_chance: 170,
        pain_sound: Some(Sfx::Popain),
        missile_state: Some(StateId::SswvAtk1),
        death_state: Some(StateId::SswvDie1),
        gib_state: Some(StateId::SswvXdie1),
        death_sound: Some(Sfx::Ssdth),
        speed: 8,
        height: Fixed::from_int(56),
        active_sound: Some(Sfx::Posact),
        flags: flags!(SOLID | SHOOTABLE | COUNT_KILL),
        raise_state: Some(StateId::SswvRaise1),
    }
    Keen {
        editor_number: 72,
        spawn_state: Some(StateId::Keenstnd),
        spawn_health: 100,
        pain_state: Some(StateId::Keenpain),
        pain_chance: 256,
        pain_sound: Some(Sfx::Keenpn),
        death_state: Some(StateId::Commkeen),
        death_sound: Some(Sfx::Keendt),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(72),
        mass: 10000000,
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY | SHOOTABLE | COUNT_KILL),
    }
    Bossbrain {
        editor_number: 88,
        spawn_state: Some(StateId::Brain),
        spawn_health: 250,
        pain_state: Some(StateId::BrainPain),
        pain_chance: 255,
        pain_sound: Some(Sfx::Bospn),
        death_state: Some(StateId::BrainDie1),
        death_sound: Some(Sfx::Bosdth),
        radius: Fixed::from_int(16),
        mass: 10000000,
        flags: flags!(SOLID | SHOOTABLE),
    }
    Bossspit {
        editor_number: 89,
        spawn_state: Some(StateId::Braineye),
        see_state: Some(StateId::Braineyesee),
        height: Fixed::from_int(32),
        flags: flags!(NO_BLOCKMAP | NO_SECTOR),
    }
    Bosstarget {
        editor_number: 87,
        height: Fixed::from_int(32),
        flags: flags!(NO_BLOCKMAP | NO_SECTOR),
    }
    Spawnshot {
        spawn_state: Some(StateId::Spawn1),
        see_sound: Some(Sfx::Bospit),
        death_sound: Some(Sfx::Firxpl),
        speed: Fixed::from_int(10).0,
        radius: Fixed::from_int(6),
        height: Fixed::from_int(32),
        damage: 3,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY | NO_CLIP),
    }
    Spawnfire {
        spawn_state: Some(StateId::Spawnfire1),
        flags: flags!(NO_BLOCKMAP | NO_GRAVITY),
    }
    Barrel {
        editor_number: 2035,
        spawn_state: Some(StateId::Bar1),
        spawn_health: 20,
        death_state: Some(StateId::Bexp),
        death_sound: Some(Sfx::Barexp),
        radius: Fixed::from_int(10),
        height: Fixed::from_int(42),
        flags: flags!(SOLID | SHOOTABLE | NO_BLOOD),
    }
    Troopshot {
        spawn_state: Some(StateId::Tball1),
        see_sound: Some(Sfx::Firsht),
        death_state: Some(StateId::Tballx1),
        death_sound: Some(Sfx::Firxpl),
        speed: Fixed::from_int(10).0,
        radius: Fixed::from_int(6),
        height: Fixed::from_int(8),
        damage: 3,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Headshot {
        spawn_state: Some(StateId::Rball1),
        see_sound: Some(Sfx::Firsht),
        death_state: Some(StateId::Rballx1),
        death_sound: Some(Sfx::Firxpl),
        speed: Fixed::from_int(10).0,
        radius: Fixed::from_int(6),
        height: Fixed::from_int(8),
        damage: 5,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Rocket {
        spawn_state: Some(StateId::Rocket),
        see_sound: Some(Sfx::Rlaunc),
        death_state: Some(StateId::Explode1),
        death_sound: Some(Sfx::Barexp),
        speed: Fixed::from_int(20).0,
        radius: Fixed::from_int(11),
        height: Fixed::from_int(8),
        damage: 20,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Plasma {
        spawn_state: Some(StateId::Plasball),
        see_sound: Some(Sfx::Plasma),
        death_state: Some(StateId::Plasexp),
        death_sound: Some(Sfx::Firxpl),
        speed: Fixed::from_int(25).0,
        radius: Fixed::from_int(13),
        height: Fixed::from_int(8),
        damage: 5,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Bfg {
        spawn_state: Some(StateId::Bfgshot),
        death_state: Some(StateId::Bfgland),
        death_sound: Some(Sfx::Rxplod),
        speed: Fixed::from_int(25).0,
        radius: Fixed::from_int(13),
        height: Fixed::from_int(8),
        damage: 100,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Arachplaz {
        spawn_state: Some(StateId::ArachPlaz),
        see_sound: Some(Sfx::Plasma),
        death_state: Some(StateId::ArachPlex),
        death_sound: Some(Sfx::Firxpl),
        speed: Fixed::from_int(25).0,
        radius: Fixed::from_int(13),
        height: Fixed::from_int(8),
        damage: 5,
        flags: flags!(NO_BLOCKMAP | MISSILE | DROP_OFF | NO_GRAVITY),
    }
    Puff {
        spawn_state: Some(StateId::Puff1),
        flags: flags!(NO_BLOCKMAP | NO_GRAVITY),
    }
    Blood {
        spawn_state: Some(StateId::Blood1),
        flags: flags!(NO_BLOCKMAP),
    }
    Tfog {
        spawn_state: Some(StateId::Tfog),
        flags: flags!(NO_BLOCKMAP | NO_GRAVITY),
    }
    Ifog {
        spawn_state: Some(StateId::Ifog),
        flags: flags!(NO_BLOCKMAP | NO_GRAVITY),
    }
    Teleportman {
        editor_number: 14,
        flags: flags!(NO_BLOCKMAP | NO_SECTOR),
    }
    Extrabfg {
        spawn_state: Some(StateId::Bfgexp),
        flags: flags!(NO_BLOCKMAP | NO_GRAVITY),
    }
    Misc0 {
        editor_number: 2018,
        spawn_state: Some(StateId::Arm1),
        flags: flags!(SPECIAL),
    }
    Misc1 {
        editor_number: 2019,
        spawn_state: Some(StateId::Arm2),
        flags: flags!(SPECIAL),
    }
    Misc2 {
        editor_number: 2014,
        spawn_state: Some(StateId::Bon1),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Misc3 {
        editor_number: 2015,
        spawn_state: Some(StateId::Bon2),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Misc4 {
        editor_number: 5,
        spawn_state: Some(StateId::Bkey),
        flags: flags!(SPECIAL | NOT_DEATHMATCH),
    }
    Misc5 {
        editor_number: 13,
        spawn_state: Some(StateId::Rkey),
        flags: flags!(SPECIAL | NOT_DEATHMATCH),
    }
    Misc6 {
        editor_number: 6,
        spawn_state: Some(StateId::Ykey),
        flags: flags!(SPECIAL | NOT_DEATHMATCH),
    }
    Misc7 {
        editor_number: 39,
        spawn_state: Some(StateId::Yskull),
        flags: flags!(SPECIAL | NOT_DEATHMATCH),
    }
    Misc8 {
        editor_number: 38,
        spawn_state: Some(StateId::Rskull),
        flags: flags!(SPECIAL | NOT_DEATHMATCH),
    }
    Misc9 {
        editor_number: 40,
        spawn_state: Some(StateId::Bskull),
        flags: flags!(SPECIAL | NOT_DEATHMATCH),
    }
    Misc10 {
        editor_number: 2011,
        spawn_state: Some(StateId::Stim),
        flags: flags!(SPECIAL),
    }
    Misc11 {
        editor_number: 2012,
        spawn_state: Some(StateId::Medi),
        flags: flags!(SPECIAL),
    }
    Misc12 {
        editor_number: 2013,
        spawn_state: Some(StateId::Soul),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Inv {
        editor_number: 2022,
        spawn_state: Some(StateId::Pinv),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Misc13 {
        editor_number: 2023,
        spawn_state: Some(StateId::Pstr),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Ins {
        editor_number: 2024,
        spawn_state: Some(StateId::Pins),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Misc14 {
        editor_number: 2025,
        spawn_state: Some(StateId::Suit),
        flags: flags!(SPECIAL),
    }
    Misc15 {
        editor_number: 2026,
        spawn_state: Some(StateId::Pmap),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Misc16 {
        editor_number: 2045,
        spawn_state: Some(StateId::Pvis),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Mega {
        editor_number: 83,
        spawn_state: Some(StateId::Mega),
        flags: flags!(SPECIAL | COUNT_ITEM),
    }
    Clip {
        editor_number: 2007,
        spawn_state: Some(StateId::Clip),
        flags: flags!(SPECIAL),
    }
    Misc17 {
        editor_number: 2048,
        spawn_state: Some(StateId::Ammo),
        flags: flags!(SPECIAL),
    }
    Misc18 {
        editor_number: 2010,
        spawn_state: Some(StateId::Rock),
        flags: flags!(SPECIAL),
    }
    Misc19 {
        editor_number: 2046,
        spawn_state: Some(StateId::Brok),
        flags: flags!(SPECIAL),
    }
    Misc20 {
        editor_number: 2047,
        spawn_state: Some(StateId::Cell),
        flags: flags!(SPECIAL),
    }
    Misc21 {
        editor_number: 17,
        spawn_state: Some(StateId::Celp),
        flags: flags!(SPECIAL),
    }
    Misc22 {
        editor_number: 2008,
        spawn_state: Some(StateId::Shel),
        flags: flags!(SPECIAL),
    }
    Misc23 {
        editor_number: 2049,
        spawn_state: Some(StateId::Sbox),
        flags: flags!(SPECIAL),
    }
    Misc24 {
        editor_number: 8,
        spawn_state: Some(StateId::Bpak),
        flags: flags!(SPECIAL),
    }
    Misc25 {
        editor_number: 2006,
        spawn_state: Some(StateId::Bfug),
        flags: flags!(SPECIAL),
    }
    Chaingun {
        editor_number: 2002,
        spawn_state: Some(StateId::Mgun),
        flags: flags!(SPECIAL),
    }
    Misc26 {
        editor_number: 2005,
        spawn_state: Some(StateId::Csaw),
        flags: flags!(SPECIAL),
    }
    Misc27 {
        editor_number: 2003,
        spawn_state: Some(StateId::Laun),
        flags: flags!(SPECIAL),
    }
    Misc28 {
        editor_number: 2004,
        spawn_state: Some(StateId::Plas),
        flags: flags!(SPECIAL),
    }
    Shotgun {
        editor_number: 2001,
        spawn_state: Some(StateId::Shot),
        flags: flags!(SPECIAL),
    }
    Supershotgun {
        editor_number: 82,
        spawn_state: Some(StateId::Shot2),
        flags: flags!(SPECIAL),
    }
    Misc29 {
        editor_number: 85,
        spawn_state: Some(StateId::Techlamp),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc30 {
        editor_number: 86,
        spawn_state: Some(StateId::Tech2lamp),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc31 {
        editor_number: 2028,
        spawn_state: Some(StateId::Colu),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc32 {
        editor_number: 30,
        spawn_state: Some(StateId::Tallgrncol),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc33 {
        editor_number: 31,
        spawn_state: Some(StateId::Shrtgrncol),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc34 {
        editor_number: 32,
        spawn_state: Some(StateId::Tallredcol),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc35 {
        editor_number: 33,
        spawn_state: Some(StateId::Shrtredcol),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc36 {
        editor_number: 37,
        spawn_state: Some(StateId::Skullcol),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc37 {
        editor_number: 36,
        spawn_state: Some(StateId::Heartcol),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc38 {
        editor_number: 41,
        spawn_state: Some(StateId::Evileye),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc39 {
        editor_number: 42,
        spawn_state: Some(StateId::Floatskull),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc40 {
        editor_number: 43,
        spawn_state: Some(StateId::Torchtree),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc41 {
        editor_number: 44,
        spawn_state: Some(StateId::Bluetorch),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc42 {
        editor_number: 45,
        spawn_state: Some(StateId::Greentorch),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc43 {
        editor_number: 46,
        spawn_state: Some(StateId::Redtorch),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc44 {
        editor_number: 55,
        spawn_state: Some(StateId::Btorchshrt),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc45 {
        editor_number: 56,
        spawn_state: Some(StateId::Gtorchshrt),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc46 {
        editor_number: 57,
        spawn_state: Some(StateId::Rtorchshrt),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc47 {
        editor_number: 47,
        spawn_state: Some(StateId::Stalagtite),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc48 {
        editor_number: 48,
        spawn_state: Some(StateId::Techpillar),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc49 {
        editor_number: 34,
        spawn_state: Some(StateId::Candlestik),
    }
    Misc50 {
        editor_number: 35,
        spawn_state: Some(StateId::Candelabra),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc51 {
        editor_number: 49,
        spawn_state: Some(StateId::Bloodytwitch),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(68),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc52 {
        editor_number: 50,
        spawn_state: Some(StateId::Meat2),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(84),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc53 {
        editor_number: 51,
        spawn_state: Some(StateId::Meat3),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(84),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc54 {
        editor_number: 52,
        spawn_state: Some(StateId::Meat4),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(68),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc55 {
        editor_number: 53,
        spawn_state: Some(StateId::Meat5),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(52),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc56 {
        editor_number: 59,
        spawn_state: Some(StateId::Meat2),
        height: Fixed::from_int(84),
        flags: flags!(SPAWN_CEILING | NO_GRAVITY),
    }
    Misc57 {
        editor_number: 60,
        spawn_state: Some(StateId::Meat4),
        height: Fixed::from_int(68),
        flags: flags!(SPAWN_CEILING | NO_GRAVITY),
    }
    Misc58 {
        editor_number: 61,
        spawn_state: Some(StateId::Meat3),
        height: Fixed::from_int(52),
        flags: flags!(SPAWN_CEILING | NO_GRAVITY),
    }
    Misc59 {
        editor_number: 62,
        spawn_state: Some(StateId::Meat5),
        height: Fixed::from_int(52),
        flags: flags!(SPAWN_CEILING | NO_GRAVITY),
    }
    Misc60 {
        editor_number: 63,
        spawn_state: Some(StateId::Bloodytwitch),
        height: Fixed::from_int(68),
        flags: flags!(SPAWN_CEILING | NO_GRAVITY),
    }
    Misc61 {
        editor_number: 22,
        spawn_state: Some(StateId::HeadDie6),
    }
    Misc62 {
        editor_number: 15,
        spawn_state: Some(StateId::PlayDie7),
    }
    Misc63 {
        editor_number: 18,
        spawn_state: Some(StateId::PossDie5),
    }
    Misc64 {
        editor_number: 21,
        spawn_state: Some(StateId::SargDie6),
    }
    Misc65 {
        editor_number: 23,
        spawn_state: Some(StateId::SkullDie6),
    }
    Misc66 {
        editor_number: 20,
        spawn_state: Some(StateId::TrooDie5),
    }
    Misc67 {
        editor_number: 19,
        spawn_state: Some(StateId::SposDie5),
    }
    Misc68 {
        editor_number: 10,
        spawn_state: Some(StateId::PlayXdie9),
    }
    Misc69 {
        editor_number: 12,
        spawn_state: Some(StateId::PlayXdie9),
    }
    Misc70 {
        editor_number: 28,
        spawn_state: Some(StateId::Headsonstick),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc71 {
        editor_number: 24,
        spawn_state: Some(StateId::Gibs),
    }
    Misc72 {
        editor_number: 27,
        spawn_state: Some(StateId::Headonastick),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc73 {
        editor_number: 29,
        spawn_state: Some(StateId::Headcandles),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc74 {
        editor_number: 25,
        spawn_state: Some(StateId::Deadstick),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc75 {
        editor_number: 26,
        spawn_state: Some(StateId::Livestick),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc76 {
        editor_number: 54,
        spawn_state: Some(StateId::Bigtree),
        radius: Fixed::from_int(32),
        flags: flags!(SOLID),
    }
    Misc77 {
        editor_number: 70,
        spawn_state: Some(StateId::Bbar1),
        radius: Fixed::from_int(16),
        flags: flags!(SOLID),
    }
    Misc78 {
        editor_number: 73,
        spawn_state: Some(StateId::Hangnoguts),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(88),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc79 {
        editor_number: 74,
        spawn_state: Some(StateId::Hangbnobrain),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(88),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc80 {
        editor_number: 75,
        spawn_state: Some(StateId::Hangtlookdn),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(64),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc81 {
        editor_number: 76,
        spawn_state: Some(StateId::Hangtskull),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(64),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc82 {
        editor_number: 77,
        spawn_state: Some(StateId::Hangtlookup),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(64),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc83 {
        editor_number: 78,
        spawn_state: Some(StateId::Hangtnobrain),
        radius: Fixed::from_int(16),
        height: Fixed::from_int(64),
        flags: flags!(SOLID | SPAWN_CEILING | NO_GRAVITY),
    }
    Misc84 {
        editor_number: 79,
        spawn_state: Some(StateId::Colongibs),
        flags: flags!(NO_BLOCKMAP),
    }
    Misc85 {
        editor_number: 80,
        spawn_state: Some(StateId::Smallpool),
        flags: flags!(NO_BLOCKMAP),
    }
    Misc86 {
        editor_number: 81,
        spawn_state: Some(StateId::Brainstem),
        flags: flags!(NO_BLOCKMAP),
    }
}
