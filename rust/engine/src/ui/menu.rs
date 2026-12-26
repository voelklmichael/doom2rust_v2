//! The menu in the program: what it gets to know, and what is done when the player chose something.
use crate::game::GameState;
use crate::game::exit::quit;
use crate::game::flow::GameAction;
use crate::game::savegame::{read_description, save_game_file};
use crate::host::Host;
use crate::prelude::*;
use crate::sound::channels::play_cues;
use crate::ui::screens::start_title;
use crate::ui::view::chosen_size;
use doom_input::controls::{KEY_MENU_ACTIVATE, KEY_MENU_QUIT};
use doom_menus::menu::{Program, Reaction, Request, Surroundings};

/// The host, as the menu sees it.
struct Outside<'a>(&'a mut dyn Host);

impl Program for Outside<'_> {
    fn saved_game(&mut self, slot: usize) -> Option<String> {
        read_description(&self.0.read_file(&save_game_file(slot))?)
    }
    fn warn(&mut self, text: &str) {
        self.0.eprint(text);
    }
}

/// Lets the menu react to an event; false if it has no use for it.
pub fn respond_menu(g: &mut GameState, event: &Event) -> bool {
    if g.config.test_controls {
        let quits = matches!(
            *event,
            Event::Quit
                | Event::KeyDown {
                    key: KEY_MENU_ACTIVATE | KEY_MENU_QUIT,
                    ..
                }
        );
        if quits {
            quit(g);
        }
        return quits;
    }
    let now = g.time();
    let mut around = Surroundings {
        rules: &g.rules,
        edition: &g.edition,
        is_devparm: g.config.is_devparm,
        is_user_game: g.flow.is_user_game,
        in_level: g.flow.state == Showing::Level,
        is_demo: g.demo.is_playing(),
        gametic: g.world.gametic,
        size_keys_taken: g.ui.automap.is_active() || g.ui.hud.is_chatting(),
        font: &g.ui.font,
        wad: &g.wad,
        program: &mut Outside(&mut *g.host),
        cues: &mut g.cues,
    };
    match g.ui.menu.respond(event, now, &mut around) {
        Reaction::Ignored => false,
        Reaction::Used(request) => {
            if let Some(request) = request {
                carry_out(g, request);
            }
            true
        }
    }
}

/// Does what the player asked for in the menu.
fn carry_out(g: &mut GameState, request: Request) {
    let menu = &g.ui.menu;
    let player = &mut g.world.roster.players[g.rules.console_player];
    match request {
        Request::NewGame { skill, episode } => {
            g.flow.new_game(skill, episode, 1);
        }
        Request::Load(slot) => {
            let file = save_game_file(slot);
            g.flow.action = Some(GameAction::LoadGame(file));
        }
        Request::Save { slot, description } => g.flow.save_game(slot, &description),
        Request::EndGame => start_title(g),
        Request::Quit => {
            // The quit sound has to get to the host, and be heard before the program ends: vanilla
            // waits for 105 frames of a 70 Hz screen. A host with a virtual clock does not wait.
            if !g.rules.netgame {
                play_cues(g);
                g.host.sleep_ms(105 * 1000 / 70);
            }
            quit(g)
        }
        Request::ScreenShot => g.flow.action = Some(GameAction::Screenshot),
        Request::ResizeView => g.renderer.new_size = Some(chosen_size(menu)),
        Request::ChangeDetail => {
            g.renderer.new_size = Some(chosen_size(menu));
            let detail = if menu.is_low_detail() {
                "Low detail"
            } else {
                "High detail"
            };
            player.message = Some(detail.into());
        }
        Request::AnnounceMessages => {
            let state = if menu.show_messages() {
                "Messages ON"
            } else {
                "Messages OFF"
            };
            player.message = Some(state.into());
            g.ui.hud.force_message();
        }
        Request::NextGamma => {
            let gamma = (g.video.gamma + 1) % GAMMA_MESSAGES.len();
            g.video.gamma = gamma;
            player.message = Some(GAMMA_MESSAGES[gamma].into());
            g.video.set_palette(g.wad.data_of("PLAYPAL"));
        }
    }
}

/// Draws the menu or the message over the frame.
pub fn draw_menu(g: &mut GameState) {
    let mut canvas = g.video.canvas(&g.wad);
    g.ui.menu.draw(&mut canvas, &g.ui.font, &g.edition);
}

const GAMMA_MESSAGES: [&str; 5] = [
    "Gamma correction OFF",
    "Gamma correction level 1",
    "Gamma correction level 2",
    "Gamma correction level 3",
    "Gamma correction level 4",
];
