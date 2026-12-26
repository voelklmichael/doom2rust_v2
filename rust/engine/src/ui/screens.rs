//! What is shown instead of a level: when the title, the intermission and the finale start, and what that changes.
use crate::game::GameState;
use crate::prelude::*;
use doom_menus::finale::Finale;
use doom_menus::intermission::Intermission;
use doom_menus::title::Part;

/// Goes back to the title.
pub fn start_title(g: &mut GameState) {
    g.flow.action = None;
    g.title.restart();
}

/// Starts the next part of the title if the last one is over.
pub fn change_part(g: &mut GameState) {
    let Some(part) = g.title.next_part(&g.edition) else {
        return;
    };
    g.world.roster.players[g.rules.console_player].player_state = PlayerState::Live;
    g.flow.is_user_game = false;
    g.flow.paused = false;
    g.flow.action = None;

    let (picture, tics) = match part {
        Part::Demo(lump) => return g.flow.play_demo(lump),
        Part::Picture(picture, tics) => (picture, tics),
    };
    if picture == "TITLEPIC" {
        let is_doom2 = g.edition.mode == GameMode::Commercial;
        let music = if is_doom2 {
            Music::Dm2ttl
        } else {
            Music::Intro
        };
        g.cues.music(music, false);
    }
    g.flow.state = Showing::Demoscreen;
    let is_missing = g.release.is_bfg && !g.wad.has(picture);
    g.title
        .show(if is_missing { "INTERPIC" } else { picture }, tics);
}

/// Starts the intermission for the level that is finished.
pub fn start_intermission(g: &mut GameState) {
    let last = g.ui.intermission.as_ref();
    let marked = last.is_some_and(Intermission::is_marked);
    let (level, mode) = (&g.flow.finished, g.edition.mode);
    let new = Intermission::new(level, &g.rules, mode, &g.wad, &mut g.random, marked);
    g.ui.intermission = Some(new);
}

pub fn start_finale(g: &mut GameState) {
    g.flow.action = None;
    g.flow.state = Showing::Finale;
    g.flow.is_view_active = false;
    g.ui.automap.hide();
    g.cues.music(Finale::music(&g.edition), true);
    let finale = Finale::new(&g.edition, g.rules.episode, g.rules.map);
    g.ui.finale = Some(finale);
}

pub fn draw_finale(g: &mut GameState) {
    if let Some(finale) = &mut g.ui.finale {
        let mut canvas = g.video.canvas(&g.wad);
        finale.draw(&mut canvas, &g.ui.font, &g.assets, &g.wad, &mut g.cues);
    }
}
