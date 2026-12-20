use crate::types::*;
extern "C" {
    static mut weaponinfo: [weaponinfo_t; 9];
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static mut states: [state_t; 967];
    static mut gamemode: GameMode_t;
    static mut gameversion: GameVersion_t;
    static mut gameskill: skill_t;
    static mut netgame: boolean;
    static mut deathmatch: ::core::ffi::c_int;
    static mut automapactive: boolean;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut players: [player_t; 4];
    fn P_Random() -> ::core::ffi::c_int;
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn I_Tactile(on: ::core::ffi::c_int, off: ::core::ffi::c_int, total: ::core::ffi::c_int);
    fn AM_Stop();
    fn R_PointToAngle2(x1: fixed_t, y1: fixed_t, x2: fixed_t, y2: fixed_t) -> angle_t;
    fn P_DropWeapon(player: *mut player_t);
    fn P_SpawnMobj(x: fixed_t, y: fixed_t, z: fixed_t, type_0: mobjtype_t) -> *mut mobj_t;
    fn P_RemoveMobj(th: *mut mobj_t);
    fn P_SetMobjState(mobj: *mut mobj_t, state: statenum_t) -> boolean;
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
}
#[no_mangle]
pub static mut maxammo: [::core::ffi::c_int; 4] = [
    200 as ::core::ffi::c_int,
    50 as ::core::ffi::c_int,
    300 as ::core::ffi::c_int,
    50 as ::core::ffi::c_int,
];
#[no_mangle]
pub static mut clipammo: [::core::ffi::c_int; 4] = [
    10 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    20 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
];
#[no_mangle]
pub unsafe extern "C" fn P_GiveAmmo(
    mut player: *mut player_t,
    mut ammo: ammotype_t,
    mut num: ::core::ffi::c_int,
) -> boolean {
    let mut oldammo: ::core::ffi::c_int = 0;
    if ammo as ::core::ffi::c_uint == am_noammo as ::core::ffi::c_int as ::core::ffi::c_uint {
        return false_0 as boolean;
    }
    if ammo as ::core::ffi::c_uint > NUMAMMO as ::core::ffi::c_int as ::core::ffi::c_uint {
        I_Error(
            b"P_GiveAmmo: bad type %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            ammo as ::core::ffi::c_uint,
        );
    }
    if (*player).ammo[ammo as usize] == (*player).maxammo[ammo as usize] {
        return false_0 as boolean;
    }
    if num != 0 {
        num *= clipammo[ammo as usize];
    } else {
        num = clipammo[ammo as usize] / 2 as ::core::ffi::c_int;
    }
    if gameskill as ::core::ffi::c_int == sk_baby as ::core::ffi::c_int
        || gameskill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int
    {
        num <<= 1 as ::core::ffi::c_int;
    }
    oldammo = (*player).ammo[ammo as usize];
    (*player).ammo[ammo as usize] += num;
    if (*player).ammo[ammo as usize] > (*player).maxammo[ammo as usize] {
        (*player).ammo[ammo as usize] = (*player).maxammo[ammo as usize];
    }
    if oldammo != 0 {
        return true_0 as boolean;
    }
    match ammo as ::core::ffi::c_uint {
        0 => {
            if (*player).readyweapon as ::core::ffi::c_uint
                == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if (*player).weaponowned[wp_chaingun as ::core::ffi::c_int as usize] != 0 {
                    (*player).pendingweapon = wp_chaingun;
                } else {
                    (*player).pendingweapon = wp_pistol;
                }
            }
        }
        1 => {
            if (*player).readyweapon as ::core::ffi::c_uint
                == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*player).readyweapon as ::core::ffi::c_uint
                    == wp_pistol as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if (*player).weaponowned[wp_shotgun as ::core::ffi::c_int as usize] != 0 {
                    (*player).pendingweapon = wp_shotgun;
                }
            }
        }
        2 => {
            if (*player).readyweapon as ::core::ffi::c_uint
                == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*player).readyweapon as ::core::ffi::c_uint
                    == wp_pistol as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if (*player).weaponowned[wp_plasma as ::core::ffi::c_int as usize] != 0 {
                    (*player).pendingweapon = wp_plasma;
                }
            }
        }
        3 => {
            if (*player).readyweapon as ::core::ffi::c_uint
                == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if (*player).weaponowned[wp_missile as ::core::ffi::c_int as usize] != 0 {
                    (*player).pendingweapon = wp_missile;
                }
            }
        }
        _ => {}
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GiveWeapon(
    mut player: *mut player_t,
    mut weapon: weapontype_t,
    mut dropped: boolean,
) -> boolean {
    let mut gaveammo: boolean = 0;
    let mut gaveweapon: boolean = 0;
    if netgame != 0 && deathmatch != 2 as ::core::ffi::c_int && dropped == 0 {
        if (*player).weaponowned[weapon as usize] != 0 {
            return false_0 as boolean;
        }
        (*player).bonuscount += BONUSADD;
        (*player).weaponowned[weapon as usize] = true_0 as boolean;
        if deathmatch != 0 {
            P_GiveAmmo(
                player,
                weaponinfo[weapon as usize].ammo,
                5 as ::core::ffi::c_int,
            );
        } else {
            P_GiveAmmo(
                player,
                weaponinfo[weapon as usize].ammo,
                2 as ::core::ffi::c_int,
            );
        }
        (*player).pendingweapon = weapon;
        if player
            == (&raw mut players as *mut player_t).offset(consoleplayer as isize) as *mut player_t
        {
            S_StartSound(NULL, sfx_wpnup as ::core::ffi::c_int);
        }
        return false_0 as boolean;
    }
    if weaponinfo[weapon as usize].ammo as ::core::ffi::c_uint
        != am_noammo as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if dropped != 0 {
            gaveammo = P_GiveAmmo(
                player,
                weaponinfo[weapon as usize].ammo,
                1 as ::core::ffi::c_int,
            );
        } else {
            gaveammo = P_GiveAmmo(
                player,
                weaponinfo[weapon as usize].ammo,
                2 as ::core::ffi::c_int,
            );
        }
    } else {
        gaveammo = false_0 as boolean;
    }
    if (*player).weaponowned[weapon as usize] != 0 {
        gaveweapon = false_0 as boolean;
    } else {
        gaveweapon = true_0 as boolean;
        (*player).weaponowned[weapon as usize] = true_0 as boolean;
        (*player).pendingweapon = weapon;
    }
    return (gaveweapon != 0 || gaveammo != 0) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GiveBody(
    mut player: *mut player_t,
    mut num: ::core::ffi::c_int,
) -> boolean {
    if (*player).health >= MAXHEALTH {
        return false_0 as boolean;
    }
    (*player).health += num;
    if (*player).health > MAXHEALTH {
        (*player).health = MAXHEALTH;
    }
    (*(*player).mo).health = (*player).health;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GiveArmor(
    mut player: *mut player_t,
    mut armortype: ::core::ffi::c_int,
) -> boolean {
    let mut hits: ::core::ffi::c_int = 0;
    hits = armortype * 100 as ::core::ffi::c_int;
    if (*player).armorpoints >= hits {
        return false_0 as boolean;
    }
    (*player).armortype = armortype;
    (*player).armorpoints = hits;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GiveCard(mut player: *mut player_t, mut card: card_t) {
    if (*player).cards[card as usize] != 0 {
        return;
    }
    (*player).bonuscount = BONUSADD;
    (*player).cards[card as usize] = 1 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GivePower(
    mut player: *mut player_t,
    mut power: ::core::ffi::c_int,
) -> boolean {
    if power == pw_invulnerability as ::core::ffi::c_int {
        (*player).powers[power as usize] = INVULNTICS as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if power == pw_invisibility as ::core::ffi::c_int {
        (*player).powers[power as usize] = INVISTICS as ::core::ffi::c_int;
        (*(*player).mo).flags |= MF_SHADOW as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if power == pw_infrared as ::core::ffi::c_int {
        (*player).powers[power as usize] = INFRATICS as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if power == pw_ironfeet as ::core::ffi::c_int {
        (*player).powers[power as usize] = IRONTICS as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if power == pw_strength as ::core::ffi::c_int {
        P_GiveBody(player, 100 as ::core::ffi::c_int);
        (*player).powers[power as usize] = 1 as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if (*player).powers[power as usize] != 0 {
        return false_0 as boolean;
    }
    (*player).powers[power as usize] = 1 as ::core::ffi::c_int;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_TouchSpecialThing(mut special: *mut mobj_t, mut toucher: *mut mobj_t) {
    let mut player: *mut player_t = ::core::ptr::null_mut::<player_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut delta: fixed_t = 0;
    let mut sound: ::core::ffi::c_int = 0;
    delta = (*special).z - (*toucher).z;
    if delta > (*toucher).height || delta < -(8 as ::core::ffi::c_int) * FRACUNIT {
        return;
    }
    sound = sfx_itemup as ::core::ffi::c_int;
    player = (*toucher).player as *mut player_t;
    if (*toucher).health <= 0 as ::core::ffi::c_int {
        return;
    }
    match (*special).sprite as ::core::ffi::c_uint {
        55 => {
            if P_GiveArmor(player, deh_green_armor_class) == 0 {
                return;
            }
            (*player).message = b"Picked up the armor.\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        56 => {
            if P_GiveArmor(player, deh_blue_armor_class) == 0 {
                return;
            }
            (*player).message = b"Picked up the MegaArmor!\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        60 => {
            (*player).health += 1;
            if (*player).health > deh_max_health {
                (*player).health = deh_max_health;
            }
            (*(*player).mo).health = (*player).health;
            (*player).message = b"Picked up a health bonus.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        61 => {
            (*player).armorpoints += 1;
            if (*player).armorpoints > deh_max_armor {
                (*player).armorpoints = deh_max_armor;
            }
            if (*player).armortype == 0 {
                (*player).armortype = 1 as ::core::ffi::c_int;
            }
            (*player).message = b"Picked up an armor bonus.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        70 => {
            (*player).health += deh_soulsphere_health;
            if (*player).health > deh_max_soulsphere {
                (*player).health = deh_max_soulsphere;
            }
            (*(*player).mo).health = (*player).health;
            (*player).message = b"Supercharge!\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        74 => {
            if gamemode as ::core::ffi::c_uint
                != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return;
            }
            (*player).health = deh_megasphere_health;
            (*(*player).mo).health = (*player).health;
            P_GiveArmor(player, 2 as ::core::ffi::c_int);
            (*player).message = b"MegaSphere!\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        62 => {
            if (*player).cards[it_bluecard as ::core::ffi::c_int as usize] == 0 {
                (*player).message = b"Picked up a blue keycard.\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            P_GiveCard(player, it_bluecard);
            if !(netgame == 0) {
                return;
            }
        }
        64 => {
            if (*player).cards[it_yellowcard as ::core::ffi::c_int as usize] == 0 {
                (*player).message = b"Picked up a yellow keycard.\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            P_GiveCard(player, it_yellowcard);
            if !(netgame == 0) {
                return;
            }
        }
        63 => {
            if (*player).cards[it_redcard as ::core::ffi::c_int as usize] == 0 {
                (*player).message = b"Picked up a red keycard.\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            P_GiveCard(player, it_redcard);
            if !(netgame == 0) {
                return;
            }
        }
        65 => {
            if (*player).cards[it_blueskull as ::core::ffi::c_int as usize] == 0 {
                (*player).message = b"Picked up a blue skull key.\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            P_GiveCard(player, it_blueskull);
            if !(netgame == 0) {
                return;
            }
        }
        67 => {
            if (*player).cards[it_yellowskull as ::core::ffi::c_int as usize] == 0 {
                (*player).message = b"Picked up a yellow skull key.\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            P_GiveCard(player, it_yellowskull);
            if !(netgame == 0) {
                return;
            }
        }
        66 => {
            if (*player).cards[it_redskull as ::core::ffi::c_int as usize] == 0 {
                (*player).message = b"Picked up a red skull key.\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            P_GiveCard(player, it_redskull);
            if !(netgame == 0) {
                return;
            }
        }
        68 => {
            if P_GiveBody(player, 10 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up a stimpack.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        69 => {
            if P_GiveBody(player, 25 as ::core::ffi::c_int) == 0 {
                return;
            }
            if (*player).health < 25 as ::core::ffi::c_int {
                (*player).message = b"Picked up a medikit that you REALLY need!\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                (*player).message = b"Picked up a medikit.\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        }
        71 => {
            if P_GivePower(player, pw_invulnerability as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Invulnerability!\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        72 => {
            if P_GivePower(player, pw_strength as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Berserk!\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            if (*player).readyweapon as ::core::ffi::c_uint
                != wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*player).pendingweapon = wp_fist;
            }
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        73 => {
            if P_GivePower(player, pw_invisibility as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Partial Invisibility\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        75 => {
            if P_GivePower(player, pw_ironfeet as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Radiation Shielding Suit\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        76 => {
            if P_GivePower(player, pw_allmap as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Computer Area Map\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        77 => {
            if P_GivePower(player, pw_infrared as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Light Amplification Visor\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        78 => {
            if (*special).flags & MF_DROPPED as ::core::ffi::c_int != 0 {
                if P_GiveAmmo(player, am_clip, 0 as ::core::ffi::c_int) == 0 {
                    return;
                }
            } else if P_GiveAmmo(player, am_clip, 1 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up a clip.\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        79 => {
            if P_GiveAmmo(player, am_clip, 5 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up a box of bullets.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        80 => {
            if P_GiveAmmo(player, am_misl, 1 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up a rocket.\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        81 => {
            if P_GiveAmmo(player, am_misl, 5 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up a box of rockets.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        82 => {
            if P_GiveAmmo(player, am_cell, 1 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up an energy cell.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        83 => {
            if P_GiveAmmo(player, am_cell, 5 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up an energy cell pack.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        84 => {
            if P_GiveAmmo(player, am_shell, 1 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up 4 shotgun shells.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        85 => {
            if P_GiveAmmo(player, am_shell, 5 as ::core::ffi::c_int) == 0 {
                return;
            }
            (*player).message = b"Picked up a box of shotgun shells.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        86 => {
            if (*player).backpack == 0 {
                i = 0 as ::core::ffi::c_int;
                while i < NUMAMMO as ::core::ffi::c_int {
                    (*player).maxammo[i as usize] *= 2 as ::core::ffi::c_int;
                    i += 1;
                }
                (*player).backpack = true_0 as boolean;
            }
            i = 0 as ::core::ffi::c_int;
            while i < NUMAMMO as ::core::ffi::c_int {
                P_GiveAmmo(player, i as ammotype_t, 1 as ::core::ffi::c_int);
                i += 1;
            }
            (*player).message = b"Picked up a backpack full of ammo!\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        87 => {
            if P_GiveWeapon(player, wp_bfg, false_0 as boolean) == 0 {
                return;
            }
            (*player).message = b"You got the BFG9000!  Oh, yes.\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        88 => {
            if P_GiveWeapon(
                player,
                wp_chaingun,
                ((*special).flags & MF_DROPPED as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as boolean,
            ) == 0
            {
                return;
            }
            (*player).message = b"You got the chaingun!\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        89 => {
            if P_GiveWeapon(player, wp_chainsaw, false_0 as boolean) == 0 {
                return;
            }
            (*player).message = b"A chainsaw!  Find some meat!\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        90 => {
            if P_GiveWeapon(player, wp_missile, false_0 as boolean) == 0 {
                return;
            }
            (*player).message = b"You got the rocket launcher!\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        91 => {
            if P_GiveWeapon(player, wp_plasma, false_0 as boolean) == 0 {
                return;
            }
            (*player).message = b"You got the plasma gun!\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        92 => {
            if P_GiveWeapon(
                player,
                wp_shotgun,
                ((*special).flags & MF_DROPPED as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as boolean,
            ) == 0
            {
                return;
            }
            (*player).message = b"You got the shotgun!\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        93 => {
            if P_GiveWeapon(
                player,
                wp_supershotgun,
                ((*special).flags & MF_DROPPED as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as boolean,
            ) == 0
            {
                return;
            }
            (*player).message = b"You got the super shotgun!\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        _ => {
            I_Error(
                b"P_SpecialThing: Unknown gettable thing\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
    }
    if (*special).flags & MF_COUNTITEM as ::core::ffi::c_int != 0 {
        (*player).itemcount += 1;
    }
    P_RemoveMobj(special);
    (*player).bonuscount += BONUSADD;
    if player == (&raw mut players as *mut player_t).offset(consoleplayer as isize) as *mut player_t
    {
        S_StartSound(NULL, sound);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_KillMobj(mut source: *mut mobj_t, mut target: *mut mobj_t) {
    let mut item: mobjtype_t = MT_PLAYER;
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    (*target).flags &= !(MF_SHOOTABLE as ::core::ffi::c_int
        | MF_FLOAT as ::core::ffi::c_int
        | MF_SKULLFLY as ::core::ffi::c_int);
    if (*target).type_0 as ::core::ffi::c_uint
        != MT_SKULL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*target).flags &= !(MF_NOGRAVITY as ::core::ffi::c_int);
    }
    (*target).flags |= MF_CORPSE as ::core::ffi::c_int | MF_DROPOFF as ::core::ffi::c_int;
    (*target).height >>= 2 as ::core::ffi::c_int;
    if !source.is_null() && !(*source).player.is_null() {
        if (*target).flags & MF_COUNTKILL as ::core::ffi::c_int != 0 {
            (*(*source).player).killcount += 1;
        }
        if !(*target).player.is_null() {
            (*(*source).player).frags[(*target)
                .player
                .offset_from(&raw mut players as *mut player_t)
                as ::core::ffi::c_long as usize] += 1;
        }
    } else if netgame == 0 && (*target).flags & MF_COUNTKILL as ::core::ffi::c_int != 0 {
        players[0 as ::core::ffi::c_int as usize].killcount += 1;
    }
    if !(*target).player.is_null() {
        if source.is_null() {
            (*(*target).player).frags[(*target)
                .player
                .offset_from(&raw mut players as *mut player_t)
                as ::core::ffi::c_long as usize] += 1;
        }
        (*target).flags &= !(MF_SOLID as ::core::ffi::c_int);
        (*(*target).player).playerstate = PST_DEAD;
        P_DropWeapon((*target).player as *mut player_t);
        if (*target).player
            == (&raw mut players as *mut player_t).offset(consoleplayer as isize) as *mut player_t
            && automapactive != 0
        {
            AM_Stop();
        }
    }
    if (*target).health < -(*(*target).info).spawnhealth && (*(*target).info).xdeathstate != 0 {
        P_SetMobjState(target, (*(*target).info).xdeathstate as statenum_t);
    } else {
        P_SetMobjState(target, (*(*target).info).deathstate as statenum_t);
    }
    (*target).tics -= P_Random() & 3 as ::core::ffi::c_int;
    if (*target).tics < 1 as ::core::ffi::c_int {
        (*target).tics = 1 as ::core::ffi::c_int;
    }
    if gameversion as ::core::ffi::c_uint == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    match (*target).type_0 as ::core::ffi::c_uint {
        23 | 1 => {
            item = MT_CLIP;
        }
        2 => {
            item = MT_SHOTGUN;
        }
        10 => {
            item = MT_CHAINGUN;
        }
        _ => return,
    }
    mo = P_SpawnMobj((*target).x, (*target).y, ONFLOORZ, item);
    (*mo).flags |= MF_DROPPED as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_DamageMobj(
    mut target: *mut mobj_t,
    mut inflictor: *mut mobj_t,
    mut source: *mut mobj_t,
    mut damage: ::core::ffi::c_int,
) {
    let mut ang: ::core::ffi::c_uint = 0;
    let mut saved: ::core::ffi::c_int = 0;
    let mut player: *mut player_t = ::core::ptr::null_mut::<player_t>();
    let mut thrust: fixed_t = 0;
    let mut temp: ::core::ffi::c_int = 0;
    if (*target).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
        return;
    }
    if (*target).health <= 0 as ::core::ffi::c_int {
        return;
    }
    if (*target).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
        (*target).momz = 0 as ::core::ffi::c_int as fixed_t;
        (*target).momy = (*target).momz;
        (*target).momx = (*target).momy;
    }
    player = (*target).player as *mut player_t;
    if !player.is_null() && gameskill as ::core::ffi::c_int == sk_baby as ::core::ffi::c_int {
        damage >>= 1 as ::core::ffi::c_int;
    }
    if !inflictor.is_null()
        && (*target).flags & MF_NOCLIP as ::core::ffi::c_int == 0
        && (source.is_null()
            || (*source).player.is_null()
            || (*(*source).player).readyweapon as ::core::ffi::c_uint
                != wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        ang = R_PointToAngle2((*inflictor).x, (*inflictor).y, (*target).x, (*target).y)
            as ::core::ffi::c_uint;
        thrust = (damage * (FRACUNIT >> 3 as ::core::ffi::c_int) * 100 as ::core::ffi::c_int
            / (*(*target).info).mass) as fixed_t;
        if damage < 40 as ::core::ffi::c_int
            && damage > (*target).health
            && (*target).z - (*inflictor).z > 64 as ::core::ffi::c_int * FRACUNIT
            && P_Random() & 1 as ::core::ffi::c_int != 0
        {
            ang = ang.wrapping_add(ANG180);
            thrust *= 4 as ::core::ffi::c_int;
        }
        ang >>= ANGLETOFINESHIFT;
        (*target).momx += FixedMul(thrust, *finecosine.offset(ang as isize));
        (*target).momy += FixedMul(thrust, finesine[ang as usize]);
    }
    if !player.is_null() {
        if (*(*(*target).subsector).sector).special as ::core::ffi::c_int
            == 11 as ::core::ffi::c_int
            && damage >= (*target).health
        {
            damage = (*target).health - 1 as ::core::ffi::c_int;
        }
        if damage < 1000 as ::core::ffi::c_int
            && ((*player).cheats & CF_GODMODE as ::core::ffi::c_int != 0
                || (*player).powers[pw_invulnerability as ::core::ffi::c_int as usize] != 0)
        {
            return;
        }
        if (*player).armortype != 0 {
            if (*player).armortype == 1 as ::core::ffi::c_int {
                saved = damage / 3 as ::core::ffi::c_int;
            } else {
                saved = damage / 2 as ::core::ffi::c_int;
            }
            if (*player).armorpoints <= saved {
                saved = (*player).armorpoints;
                (*player).armortype = 0 as ::core::ffi::c_int;
            }
            (*player).armorpoints -= saved;
            damage -= saved;
        }
        (*player).health -= damage;
        if (*player).health < 0 as ::core::ffi::c_int {
            (*player).health = 0 as ::core::ffi::c_int;
        }
        (*player).attacker = source;
        (*player).damagecount += damage;
        if (*player).damagecount > 100 as ::core::ffi::c_int {
            (*player).damagecount = 100 as ::core::ffi::c_int;
        }
        temp = if damage < 100 as ::core::ffi::c_int {
            damage
        } else {
            100 as ::core::ffi::c_int
        };
        if player
            == (&raw mut players as *mut player_t).offset(consoleplayer as isize) as *mut player_t
        {
            I_Tactile(
                40 as ::core::ffi::c_int,
                10 as ::core::ffi::c_int,
                40 as ::core::ffi::c_int + temp * 2 as ::core::ffi::c_int,
            );
        }
    }
    (*target).health -= damage;
    if (*target).health <= 0 as ::core::ffi::c_int {
        P_KillMobj(source, target);
        return;
    }
    if P_Random() < (*(*target).info).painchance
        && (*target).flags & MF_SKULLFLY as ::core::ffi::c_int == 0
    {
        (*target).flags |= MF_JUSTHIT as ::core::ffi::c_int;
        P_SetMobjState(target, (*(*target).info).painstate as statenum_t);
    }
    (*target).reactiontime = 0 as ::core::ffi::c_int;
    if ((*target).threshold == 0
        || (*target).type_0 as ::core::ffi::c_uint
            == MT_VILE as ::core::ffi::c_int as ::core::ffi::c_uint)
        && !source.is_null()
        && source != target
        && (*source).type_0 as ::core::ffi::c_uint
            != MT_VILE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*target).target = source as *mut mobj_s;
        (*target).threshold = BASETHRESHOLD;
        if (*target).state
            == (&raw mut states as *mut state_t).offset((*(*target).info).spawnstate as isize)
                as *mut state_t
            && (*(*target).info).seestate != S_NULL as ::core::ffi::c_int
        {
            P_SetMobjState(target, (*(*target).info).seestate as statenum_t);
        }
    }
}
