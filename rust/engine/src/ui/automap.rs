//! The automap in the program: which key presses it gets, and what else they change.
use crate::game::GameState;
use crate::prelude::*;
use crate::ui::cheats::type_cheat;
use doom_first_person::automap::KeyUse;
use doom_input::controls::KEY_MAP_TOGGLE;

/// Lets the automap react to an event; false if it has no use for it.
pub fn respond_automap(g: &mut GameState, event: &Event) -> bool {
    let automap = &mut g.ui.automap;
    let (key, typed) = match *event {
        Event::KeyDown { key, typed } => (key, typed),
        Event::KeyUp { key } => {
            if automap.is_active() {
                automap.release(key);
            }
            return false;
        }
        _ => return false,
    };
    if !automap.is_active() {
        if key == KEY_MAP_TOGGLE {
            open(g);
            g.flow.is_view_active = false;
        }
        return key == KEY_MAP_TOGGLE;
    }
    let mut used = true;
    match automap.press(key, &g.world) {
        KeyUse::Unused => used = false,
        KeyUse::Used => {}
        KeyUse::Says(message) => {
            g.world.roster.players[automap.player()].message = Some(message);
        }
        KeyUse::Closes => {
            g.flow.is_view_active = true;
            close(g);
        }
    }
    if g.rules.deathmatch == 0 && g.ui.automap.type_cheat(typed) {
        used = false;
    }
    used
}

fn open(g: &mut GameState) {
    if g.ui.automap.needs_close() {
        close(g);
    }
    g.ui.automap.open(&g.world, &g.rules);
    g.ui.status_bar.redraw();
}

/// Goes back to the 3D view.
pub fn close(g: &mut GameState) {
    g.ui.automap.close();
    // Vanilla fills the event that tells the status bar about it in the wrong order. What arrives is a
    // key press, which breaks off half-typed cheats.
    type_cheat(g, 0);
}
