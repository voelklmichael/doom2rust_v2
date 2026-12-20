use crate::types::*;
use crate::src::m_config::{M_BindVariable};
use crate::src::m_misc::{M_snprintf};
use crate::src::game::{GameState};
pub const KEY_ENTER: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const KEY_BACKSPACE: ::core::ffi::c_int = 0x7f as ::core::ffi::c_int;
#[no_mangle]
pub static mut key_weapon1: ::core::ffi::c_int = '1' as i32;
#[no_mangle]
pub static mut key_weapon2: ::core::ffi::c_int = '2' as i32;
#[no_mangle]
pub static mut key_weapon3: ::core::ffi::c_int = '3' as i32;
#[no_mangle]
pub static mut key_weapon4: ::core::ffi::c_int = '4' as i32;
#[no_mangle]
pub static mut key_weapon5: ::core::ffi::c_int = '5' as i32;
#[no_mangle]
pub static mut key_weapon6: ::core::ffi::c_int = '6' as i32;
#[no_mangle]
pub static mut key_weapon7: ::core::ffi::c_int = '7' as i32;
#[no_mangle]
pub static mut key_weapon8: ::core::ffi::c_int = '8' as i32;
#[no_mangle]
pub unsafe extern "C" fn M_BindBaseControls(g: &mut GameState) {
    M_BindVariable(g.alias(), 
        b"key_right\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_right as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_left\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_left as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_up\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_up as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_down\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_down as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_strafeleft\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_strafeleft as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_straferight\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_straferight as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_fire\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_fire as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_use\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_use as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_strafe\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_strafe as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_speed\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_speed as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_fire\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebfire as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_strafe\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebstrafe as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_forward\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebforward as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_fire\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybfire as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_strafe\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybstrafe as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_use\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybuse as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_speed\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybspeed as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_menu_activate\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybmenu as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_strafeleft\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybstrafeleft as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_straferight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybstraferight as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_strafeleft\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebstrafeleft as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_straferight\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebstraferight as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_use\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebuse as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_backward\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebbackward as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"dclick_use\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.dclick_use as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_pause\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_pause as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_message_refresh\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_message_refresh as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_BindHereticControls(g: &mut GameState) {
    M_BindVariable(g.alias(), 
        b"key_flyup\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_flyup as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_flydown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_flydown as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_flycenter\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_flycenter as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_lookup\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_lookup as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_lookdown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_lookdown as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_lookcenter\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_lookcenter as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invleft\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invleft as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invright\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invright as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_useartifact\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_useartifact as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_BindHexenControls(g: &mut GameState) {
    M_BindVariable(g.alias(), 
        b"key_jump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_jump as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_jump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebjump as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_jump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybjump as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_arti_all\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_arti_all as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_arti_health\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_arti_health as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_arti_poisonbag\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_arti_poisonbag as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_arti_blastradius\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_arti_blastradius as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_arti_teleport\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_arti_teleport as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_arti_teleportother\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_arti_teleportother as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_arti_egg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_arti_egg as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_arti_invulnerability\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_arti_invulnerability as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_BindStrifeControls(g: &mut GameState) {
    g.m_controls.key_message_refresh = '/' as i32;
    g.m_controls.key_jump = 'a' as i32;
    g.m_controls.key_lookup = KEY_PGUP;
    g.m_controls.key_lookdown = KEY_PGDN;
    g.m_controls.key_invleft = KEY_INS;
    g.m_controls.key_invright = KEY_DEL;
    M_BindVariable(g.alias(), 
        b"key_jump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_jump as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_lookUp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_lookup as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_lookDown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_lookdown as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invLeft\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invleft as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invRight\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invright as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_useHealth\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_usehealth as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invquery\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invquery as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_mission\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_mission as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invPop\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invpop as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invKey\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invkey as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invHome\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invhome as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invEnd\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invend as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invUse\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invuse as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_invDrop\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_invdrop as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_jump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebjump as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_jump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybjump as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_BindWeaponControls(g: &mut GameState) {
    M_BindVariable(g, 
        b"key_weapon1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut key_weapon1 as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g, 
        b"key_weapon2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut key_weapon2 as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g, 
        b"key_weapon3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut key_weapon3 as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g, 
        b"key_weapon4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut key_weapon4 as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g, 
        b"key_weapon5\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut key_weapon5 as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g, 
        b"key_weapon6\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut key_weapon6 as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g, 
        b"key_weapon7\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut key_weapon7 as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g, 
        b"key_weapon8\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut key_weapon8 as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_prevweapon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_prevweapon as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_nextweapon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_nextweapon as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_prevweapon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybprevweapon as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"joyb_nextweapon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.joybnextweapon as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_prevweapon\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebprevweapon as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"mouseb_nextweapon\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.mousebnextweapon as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_BindMapControls(g: &mut GameState) {
    M_BindVariable(g.alias(), 
        b"key_map_north\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_north as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_south\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_south as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_east\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_east as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_west\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_west as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_zoomin\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_zoomin as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_zoomout\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_zoomout as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_toggle\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_toggle as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_maxzoom\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_maxzoom as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_follow\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_follow as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_grid\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_grid as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_mark\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_mark as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_map_clearmark\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_map_clearmark as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_BindMenuControls(g: &mut GameState) {
    M_BindVariable(g.alias(), 
        b"key_menu_activate\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_activate as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_up\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_up as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_down\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_down as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_left\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_left as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_right\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_right as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_back\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_back as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_forward\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_forward as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_confirm\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_confirm as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_abort\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_abort as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_help\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_help as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_save\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_save as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_load\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_load as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_volume\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_volume as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_detail\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_detail as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_qsave\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_qsave as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_endgame\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_endgame as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_messages\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_messages as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_qload\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_qload as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_quit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_quit as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_gamma\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_gamma as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_incscreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_incscreen as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_decscreen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_decscreen as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_menu_screenshot\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_menu_screenshot as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_demo_quit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_demo_quit as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"key_spy\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_spy as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_BindChatControls(g: &mut GameState, mut num_players: ::core::ffi::c_uint) {
    let mut name: [::core::ffi::c_char; 32] = [0; 32];
    let mut i: ::core::ffi::c_uint = 0;
    M_BindVariable(g.alias(), 
        b"key_multi_msg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_controls.key_multi_msg as *mut ::core::ffi::c_void,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < num_players {
        M_snprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
            b"key_multi_msgplayer%i\0" as *const u8 as *const ::core::ffi::c_char,
            i.wrapping_add(1 as ::core::ffi::c_uint),
        );
        M_BindVariable(g.alias(), 
            &raw mut name as *mut ::core::ffi::c_char,
            (&raw mut g.m_controls.key_multi_msgplayer as *mut ::core::ffi::c_int).offset(i as isize)
                as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_ApplyPlatformDefaults() {}

pub struct MControlsState {
    pub key_right: ::core::ffi::c_int,
    pub key_left: ::core::ffi::c_int,
    pub key_up: ::core::ffi::c_int,
    pub key_down: ::core::ffi::c_int,
    pub key_strafeleft: ::core::ffi::c_int,
    pub key_straferight: ::core::ffi::c_int,
    pub key_fire: ::core::ffi::c_int,
    pub key_use: ::core::ffi::c_int,
    pub key_strafe: ::core::ffi::c_int,
    pub key_speed: ::core::ffi::c_int,
    pub key_flyup: ::core::ffi::c_int,
    pub key_flydown: ::core::ffi::c_int,
    pub key_flycenter: ::core::ffi::c_int,
    pub key_lookup: ::core::ffi::c_int,
    pub key_lookdown: ::core::ffi::c_int,
    pub key_lookcenter: ::core::ffi::c_int,
    pub key_invleft: ::core::ffi::c_int,
    pub key_invright: ::core::ffi::c_int,
    pub key_useartifact: ::core::ffi::c_int,
    pub key_jump: ::core::ffi::c_int,
    pub key_arti_all: ::core::ffi::c_int,
    pub key_arti_health: ::core::ffi::c_int,
    pub key_arti_poisonbag: ::core::ffi::c_int,
    pub key_arti_blastradius: ::core::ffi::c_int,
    pub key_arti_teleport: ::core::ffi::c_int,
    pub key_arti_teleportother: ::core::ffi::c_int,
    pub key_arti_egg: ::core::ffi::c_int,
    pub key_arti_invulnerability: ::core::ffi::c_int,
    pub key_usehealth: ::core::ffi::c_int,
    pub key_invquery: ::core::ffi::c_int,
    pub key_mission: ::core::ffi::c_int,
    pub key_invpop: ::core::ffi::c_int,
    pub key_invkey: ::core::ffi::c_int,
    pub key_invhome: ::core::ffi::c_int,
    pub key_invend: ::core::ffi::c_int,
    pub key_invuse: ::core::ffi::c_int,
    pub key_invdrop: ::core::ffi::c_int,
    pub mousebfire: ::core::ffi::c_int,
    pub mousebstrafe: ::core::ffi::c_int,
    pub mousebforward: ::core::ffi::c_int,
    pub mousebjump: ::core::ffi::c_int,
    pub mousebstrafeleft: ::core::ffi::c_int,
    pub mousebstraferight: ::core::ffi::c_int,
    pub mousebbackward: ::core::ffi::c_int,
    pub mousebuse: ::core::ffi::c_int,
    pub mousebprevweapon: ::core::ffi::c_int,
    pub mousebnextweapon: ::core::ffi::c_int,
    pub key_message_refresh: ::core::ffi::c_int,
    pub key_pause: ::core::ffi::c_int,
    pub key_demo_quit: ::core::ffi::c_int,
    pub key_spy: ::core::ffi::c_int,
    pub key_multi_msg: ::core::ffi::c_int,
    pub key_multi_msgplayer: [::core::ffi::c_int; 8],
    pub key_prevweapon: ::core::ffi::c_int,
    pub key_nextweapon: ::core::ffi::c_int,
    pub key_map_north: ::core::ffi::c_int,
    pub key_map_south: ::core::ffi::c_int,
    pub key_map_east: ::core::ffi::c_int,
    pub key_map_west: ::core::ffi::c_int,
    pub key_map_zoomin: ::core::ffi::c_int,
    pub key_map_zoomout: ::core::ffi::c_int,
    pub key_map_toggle: ::core::ffi::c_int,
    pub key_map_maxzoom: ::core::ffi::c_int,
    pub key_map_follow: ::core::ffi::c_int,
    pub key_map_grid: ::core::ffi::c_int,
    pub key_map_mark: ::core::ffi::c_int,
    pub key_map_clearmark: ::core::ffi::c_int,
    pub key_menu_activate: ::core::ffi::c_int,
    pub key_menu_up: ::core::ffi::c_int,
    pub key_menu_down: ::core::ffi::c_int,
    pub key_menu_left: ::core::ffi::c_int,
    pub key_menu_right: ::core::ffi::c_int,
    pub key_menu_back: ::core::ffi::c_int,
    pub key_menu_forward: ::core::ffi::c_int,
    pub key_menu_confirm: ::core::ffi::c_int,
    pub key_menu_abort: ::core::ffi::c_int,
    pub key_menu_help: ::core::ffi::c_int,
    pub key_menu_save: ::core::ffi::c_int,
    pub key_menu_load: ::core::ffi::c_int,
    pub key_menu_volume: ::core::ffi::c_int,
    pub key_menu_detail: ::core::ffi::c_int,
    pub key_menu_qsave: ::core::ffi::c_int,
    pub key_menu_endgame: ::core::ffi::c_int,
    pub key_menu_messages: ::core::ffi::c_int,
    pub key_menu_qload: ::core::ffi::c_int,
    pub key_menu_quit: ::core::ffi::c_int,
    pub key_menu_gamma: ::core::ffi::c_int,
    pub key_menu_incscreen: ::core::ffi::c_int,
    pub key_menu_decscreen: ::core::ffi::c_int,
    pub key_menu_screenshot: ::core::ffi::c_int,
    pub joybfire: ::core::ffi::c_int,
    pub joybstrafe: ::core::ffi::c_int,
    pub joybuse: ::core::ffi::c_int,
    pub joybspeed: ::core::ffi::c_int,
    pub joybstrafeleft: ::core::ffi::c_int,
    pub joybstraferight: ::core::ffi::c_int,
    pub joybjump: ::core::ffi::c_int,
    pub joybprevweapon: ::core::ffi::c_int,
    pub joybnextweapon: ::core::ffi::c_int,
    pub joybmenu: ::core::ffi::c_int,
    pub dclick_use: ::core::ffi::c_int,
}
impl MControlsState {
    pub const fn new() -> Self {
        Self {
            key_right: KEY_RIGHTARROW,
            key_left: KEY_LEFTARROW,
            key_up: KEY_UPARROW,
            key_down: KEY_DOWNARROW,
            key_strafeleft: KEY_STRAFE_L,
            key_straferight: KEY_STRAFE_R,
            key_fire: KEY_FIRE,
            key_use: KEY_USE,
            key_strafe: KEY_RALT,
            key_speed: KEY_RSHIFT,
            key_flyup: KEY_PGUP,
            key_flydown: KEY_INS,
            key_flycenter: KEY_HOME,
            key_lookup: KEY_PGDN,
            key_lookdown: KEY_DEL,
            key_lookcenter: KEY_END,
            key_invleft: '[' as i32,
            key_invright: ']' as i32,
            key_useartifact: KEY_ENTER,
            key_jump: '/' as i32,
            key_arti_all: KEY_BACKSPACE,
            key_arti_health: '\\' as i32,
            key_arti_poisonbag: '0' as i32,
            key_arti_blastradius: '9' as i32,
            key_arti_teleport: '8' as i32,
            key_arti_teleportother: '7' as i32,
            key_arti_egg: '6' as i32,
            key_arti_invulnerability: '5' as i32,
            key_usehealth: 'h' as i32,
            key_invquery: 'q' as i32,
            key_mission: 'w' as i32,
            key_invpop: 'z' as i32,
            key_invkey: 'k' as i32,
            key_invhome: KEY_HOME,
            key_invend: KEY_END,
            key_invuse: KEY_ENTER,
            key_invdrop: KEY_BACKSPACE,
            mousebfire: 0 as ::core::ffi::c_int,
            mousebstrafe: 1 as ::core::ffi::c_int,
            mousebforward: 2 as ::core::ffi::c_int,
            mousebjump: -(1 as ::core::ffi::c_int),
            mousebstrafeleft: -(1 as ::core::ffi::c_int),
            mousebstraferight: -(1 as ::core::ffi::c_int),
            mousebbackward: -(1 as ::core::ffi::c_int),
            mousebuse: -(1 as ::core::ffi::c_int),
            mousebprevweapon: -(1 as ::core::ffi::c_int),
            mousebnextweapon: -(1 as ::core::ffi::c_int),
            key_message_refresh: KEY_ENTER,
            key_pause: KEY_PAUSE,
            key_demo_quit: 'q' as i32,
            key_spy: KEY_F12,
            key_multi_msg: 't' as i32,
            key_multi_msgplayer: [0; 8],
            key_prevweapon: 0 as ::core::ffi::c_int,
            key_nextweapon: 0 as ::core::ffi::c_int,
            key_map_north: KEY_UPARROW,
            key_map_south: KEY_DOWNARROW,
            key_map_east: KEY_RIGHTARROW,
            key_map_west: KEY_LEFTARROW,
            key_map_zoomin: '=' as i32,
            key_map_zoomout: '-' as i32,
            key_map_toggle: KEY_TAB,
            key_map_maxzoom: '0' as i32,
            key_map_follow: 'f' as i32,
            key_map_grid: 'g' as i32,
            key_map_mark: 'm' as i32,
            key_map_clearmark: 'c' as i32,
            key_menu_activate: KEY_ESCAPE,
            key_menu_up: KEY_UPARROW,
            key_menu_down: KEY_DOWNARROW,
            key_menu_left: KEY_LEFTARROW,
            key_menu_right: KEY_RIGHTARROW,
            key_menu_back: KEY_BACKSPACE,
            key_menu_forward: KEY_ENTER,
            key_menu_confirm: 'y' as i32,
            key_menu_abort: 'n' as i32,
            key_menu_help: KEY_F1,
            key_menu_save: KEY_F2,
            key_menu_load: KEY_F3,
            key_menu_volume: KEY_F4,
            key_menu_detail: KEY_F5,
            key_menu_qsave: KEY_F6,
            key_menu_endgame: KEY_F7,
            key_menu_messages: KEY_F8,
            key_menu_qload: KEY_F9,
            key_menu_quit: KEY_F10,
            key_menu_gamma: KEY_F11,
            key_menu_incscreen: KEY_EQUALS,
            key_menu_decscreen: KEY_MINUS,
            key_menu_screenshot: 0 as ::core::ffi::c_int,
            joybfire: 0 as ::core::ffi::c_int,
            joybstrafe: 1 as ::core::ffi::c_int,
            joybuse: 3 as ::core::ffi::c_int,
            joybspeed: 2 as ::core::ffi::c_int,
            joybstrafeleft: -(1 as ::core::ffi::c_int),
            joybstraferight: -(1 as ::core::ffi::c_int),
            joybjump: -(1 as ::core::ffi::c_int),
            joybprevweapon: -(1 as ::core::ffi::c_int),
            joybnextweapon: -(1 as ::core::ffi::c_int),
            joybmenu: -(1 as ::core::ffi::c_int),
            dclick_use: 1 as ::core::ffi::c_int,
        }
    }
}
