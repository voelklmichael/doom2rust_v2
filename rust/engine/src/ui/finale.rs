//! Finale: the text after an episode, its picture, and the cast of Doom II (C: f_finale.c).
use crate::game::GameState;
use crate::play::info::MobjKind;
use crate::play::roster::RosterState;
use crate::prelude::*;
use crate::render::assets::rd_i32;
use crate::sound::channels::Cues;
use crate::types::*;
use crate::ui::canvas::Canvas;
use crate::ui::text::Font;
use crate::wad::Patch;

/// Tics until the next character of the text appears.
const TEXT_SPEED: i32 = 3;
/// How long the complete text stays, except in Doom II, where it waits for a key.
const TEXT_WAIT: i32 = 250;
/// Before this, keys do not end the text of Doom II.
const MINIMUM_TICS: i32 = 50;

/// The last level of Doom II, after which its cast is shown.
const LAST_COMMERCIAL_LEVEL: usize = 30;

/// What the finale wants from the game.
pub enum Request {
    /// The next frame melts into the picture.
    Wipe,
    NextLevel,
}

enum Stage {
    Text,
    /// The picture after the text.
    Art,
    Cast(Cast),
}

pub struct Finale {
    episode: usize,
    map: usize,
    gamemode: GameMode,
    text: &'static str,
    /// The flat behind the text.
    flat: &'static str,
    stage: Stage,
    /// Tics since the text or the picture appeared.
    tics: i32,
    /// The picture of the words "The End" that was shown last.
    end_frame: i32,
}

impl Finale {
    /// One tic.
    pub fn tick(
        &mut self,
        roster: &RosterState,
        fast_monsters: bool,
        cues: &mut Cues,
    ) -> Option<Request> {
        let mut request = None;
        let commercial = self.gamemode == GameMode::Commercial;
        let pressed = || roster.players.iter().any(|p| p.cmd.buttons != 0);
        if commercial && self.tics > MINIMUM_TICS && pressed() {
            if self.map == LAST_COMMERCIAL_LEVEL {
                // Fire and use start the cast again and again.
                self.stage = Stage::Cast(Cast::new(fast_monsters));
                cues.music(Music::Evil, true);
                request = Some(Request::Wipe);
            } else {
                request = Some(Request::NextLevel);
            }
        }
        self.tics += 1;
        match &mut self.stage {
            Stage::Cast(cast) => cast.tick(fast_monsters, cues),
            Stage::Text if !commercial => {
                if self.tics > self.text.len() as i32 * TEXT_SPEED + TEXT_WAIT {
                    self.tics = 0;
                    self.stage = Stage::Art;
                    request = Some(Request::Wipe);
                    if self.episode == 3 {
                        cues.music(Music::Bunny, false);
                    }
                }
            }
            Stage::Text | Stage::Art => {}
        }
        request
    }

    /// Reacts to an event; false if the finale has no use for it.
    pub fn respond(&mut self, event: &Event, fast_monsters: bool, cues: &mut Cues) -> bool {
        match (&mut self.stage, event) {
            (Stage::Cast(cast), Event::KeyDown { .. }) => {
                cast.die(fast_monsters, cues);
                true
            }
            _ => false,
        }
    }

    /// Draws the part of the text that has appeared so far.
    fn draw_text(&self, canvas: &mut Canvas, font: &Font) {
        let wad = canvas.wad;
        let flat = wad.data_of(self.flat);
        for (y, row) in canvas.pixels.chunks_mut(SCREENWIDTH as usize).enumerate() {
            let flat_row = &flat[(y % 64) * 64..][..64];
            for part in row.chunks_mut(64) {
                part.copy_from_slice(flat_row);
            }
        }
        let count = (self.tics - 10).max(0) / TEXT_SPEED;
        let text = self.text.bytes().take(count as usize);
        font.draw(canvas, (10, 10), 11, text);
    }

    fn draw_art(&mut self, canvas: &mut Canvas, cues: &mut Cues) {
        let picture = match self.episode {
            1 if self.gamemode == GameMode::Retail => "CREDIT",
            1 => "HELP2",
            2 => "VICTORY2",
            3 => return self.draw_bunny(canvas, cues),
            4 => "ENDPIC",
            _ => return,
        };
        canvas.draw_named(0, 0, picture);
    }

    /// Scrolls from one picture to another one, and then shoots holes into the words "The End".
    fn draw_bunny(&mut self, canvas: &mut Canvas, cues: &mut Cues) {
        let (left, right) = (canvas.wad.patch("PFUB2"), canvas.wad.patch("PFUB1"));
        let scrolled = (SCREENWIDTH - (self.tics - 230) / 2).clamp(0, SCREENWIDTH);
        for x in 0..SCREENWIDTH {
            let column = x + scrolled;
            if column < SCREENWIDTH {
                draw_column(canvas, x, left, column);
            } else {
                draw_column(canvas, x, right, column - SCREENWIDTH);
            }
        }
        if self.tics < 1130 {
            return;
        }
        let frame = ((self.tics - 1180) / 5).clamp(0, 6);
        if frame > self.end_frame {
            cues.start(Sfx::Pistol);
            self.end_frame = frame;
        }
        let at = ((SCREENWIDTH - 13 * 8) / 2, (SCREENHEIGHT - 8 * 8) / 2);
        canvas.draw_named(at.0, at.1, &format!("END{frame}"));
    }
}

/// Draws one column of a patch that is as high as the screen.
fn draw_column(canvas: &mut Canvas, x: i32, patch: Patch, column: i32) {
    let data = canvas.wad.patch_data(patch);
    let mut post = rd_i32(data, 8 + 4 * column as usize) as usize;
    while data[post] != 0xff {
        let (first_row, length) = (data[post] as usize, data[post + 1] as usize);
        for (i, &pixel) in data[post + 3..][..length].iter().enumerate() {
            canvas.pixels[(first_row + i) * SCREENWIDTH as usize + x as usize] = pixel;
        }
        post += length + 4;
    }
}

/// One member of the cast after the other walks, attacks, and dies when a key is pressed.
struct Cast {
    /// Index in [`CAST`].
    member: usize,
    state: StateId,
    /// Tics until the next state.
    tics: i32,
    dying: bool,
    attacking: bool,
    /// How many states the member has walked or attacked.
    steps: i32,
    /// The next attack is one with the fists, if the member has one.
    melee: bool,
}
impl Cast {
    fn new(fast_monsters: bool) -> Self {
        let state = walk(0);
        Self {
            member: 0,
            state,
            tics: state.tics(fast_monsters),
            dying: false,
            attacking: false,
            steps: 0,
            melee: false,
        }
    }

    fn tick(&mut self, fast_monsters: bool, cues: &mut Cues) {
        self.tics -= 1;
        if self.tics > 0 {
            return;
        }
        let next = self.state.info().next;
        match next.filter(|_| self.state.tics(fast_monsters) != -1) {
            None => {
                self.member = (self.member + 1) % CAST.len();
                self.attacking = false;
                self.dying = false;
                self.walk();
                if let Some(sound) = CAST[self.member].1.info().seesound {
                    cues.start(sound);
                }
            }
            // The hero attacks with a single state.
            Some(_) if self.state == StateId::PlayAtk1 => self.stop_attack(),
            Some(next) => {
                self.state = next;
                self.steps += 1;
                if let Some(sound) = attack_sound(next) {
                    cues.start(sound);
                }
                if self.steps == 12 {
                    self.attacking = true;
                    self.state = attack(self.member, self.melee);
                    self.melee = !self.melee;
                }
                if self.attacking && (self.steps == 24 || self.state == walk(self.member)) {
                    self.stop_attack();
                }
            }
        }
        self.tics = match self.state.tics(fast_monsters) {
            -1 => 15,
            tics => tics,
        };
    }

    fn walk(&mut self) {
        self.state = walk(self.member);
        self.steps = 0;
    }

    fn stop_attack(&mut self) {
        self.attacking = false;
        self.walk();
    }

    fn die(&mut self, fast_monsters: bool, cues: &mut Cues) {
        if self.dying {
            return;
        }
        let info = CAST[self.member].1.info();
        self.dying = true;
        self.state = info.deathstate.expect("all of the cast can die");
        self.tics = self.state.tics(fast_monsters);
        self.steps = 0;
        self.attacking = false;
        if let Some(sound) = info.deathsound {
            cues.start(sound);
        }
    }

    /// Draws the member, of which `sprite` is the picture, mirrored if `flipped`.
    fn draw(&self, canvas: &mut Canvas, font: &Font, sprite: Patch, flipped: bool) {
        canvas.draw_named(0, 0, "BOSSBACK");
        let name = CAST[self.member].0;
        let left = SCREENWIDTH / 2 - font.text_width(canvas.wad, name) / 2;
        font.draw(canvas, (left, 180), 0, name.bytes());
        if flipped {
            canvas.draw_flipped(160, 170, sprite);
        } else {
            canvas.draw(160, 170, sprite);
        }
    }
}

/// The state a member of the cast walks in.
fn walk(member: usize) -> StateId {
    let state = CAST[member].1.info().seestate;
    state.expect("all of the cast can walk")
}

/// The state a member of the cast attacks in, with its fists if it can and `melee` is set.
fn attack(member: usize, melee: bool) -> StateId {
    let info = CAST[member].1.info();
    let state = if melee {
        info.meleestate.or(info.missilestate)
    } else {
        info.missilestate.or(info.meleestate)
    };
    state.expect("all of the cast can attack")
}

/// The sound a member of the cast makes when it gets into this state.
fn attack_sound(state: StateId) -> Option<Sfx> {
    Some(match state {
        StateId::PlayAtk1 => Sfx::Dshtgn,
        StateId::PossAtk2 => Sfx::Pistol,
        StateId::SposAtk2 => Sfx::Shotgn,
        StateId::VileAtk2 => Sfx::Vilatk,
        StateId::SkelFist2 => Sfx::Skeswg,
        StateId::SkelFist4 => Sfx::Skepch,
        StateId::SkelMiss2 => Sfx::Skeatk,
        StateId::FattAtk8 | StateId::FattAtk5 | StateId::FattAtk2 => Sfx::Firsht,
        StateId::CposAtk2 | StateId::CposAtk3 | StateId::CposAtk4 => Sfx::Shotgn,
        StateId::TrooAtk3 => Sfx::Claw,
        StateId::SargAtk2 => Sfx::Sgtatk,
        StateId::BossAtk2 | StateId::Bos2Atk2 | StateId::HeadAtk2 => Sfx::Firsht,
        StateId::SkullAtk2 => Sfx::Sklatk,
        StateId::SpidAtk2 | StateId::SpidAtk3 => Sfx::Shotgn,
        StateId::BspiAtk2 => Sfx::Plasma,
        StateId::CyberAtk2 | StateId::CyberAtk4 | StateId::CyberAtk6 => Sfx::Rlaunc,
        StateId::PainAtk3 => Sfx::Sklatk,
        _ => return None,
    })
}

pub fn start_finale(g: &mut GameState) {
    g.requests.action = None;
    g.g_game.gamestate = GameStateKind::Finale;
    g.g_game.viewactive = false;
    g.ui.automap.hide();
    let mission = g.edition.mission.base();
    let doom = mission == GameMission::Doom;
    g.cues
        .music(if doom { Music::Victor } else { Music::ReadM }, true);
    let (episode, map) = (g.rules.gameepisode, g.rules.gamemap);
    let (flat, text) = text_after(mission, episode, map).expect("there is a text for each finale");
    g.ui.finale = Some(Finale {
        episode,
        map,
        gamemode: g.edition.mode,
        text,
        flat,
        stage: Stage::Text,
        tics: 0,
        end_frame: 0,
    });
}

pub fn draw_finale(g: &mut GameState) {
    let Some(finale) = &mut g.ui.finale else {
        return;
    };
    let mut canvas = Canvas {
        pixels: &mut g.i_video.video,
        wad: &g.w_wad,
    };
    match &finale.stage {
        Stage::Text => finale.draw_text(&mut canvas, &g.ui.font),
        Stage::Art => finale.draw_art(&mut canvas, &mut g.cues),
        Stage::Cast(cast) => {
            let state = cast.state.info();
            let frame = g.assets.sprite_frame(state.sprite, state.frame);
            let sprite = g
                .w_wad
                .patch_of_lump(frame.lump[0] + g.assets.firstspritelump);
            cast.draw(&mut canvas, &g.ui.font, sprite, frame.flip[0]);
        }
    }
}

/// The flat and the text for the end of a level.
fn text_after(
    mission: GameMission,
    episode: usize,
    map: usize,
) -> Option<(&'static str, &'static str)> {
    let texts = match mission {
        GameMission::Doom => return DOOM_TEXTS.get(episode - 1).copied(),
        GameMission::Doom2 => &DOOM2_TEXTS,
        GameMission::PackTnt => &TNT_TEXTS,
        GameMission::PackPlut => &PLUTONIA_TEXTS,
        _ => return None,
    };
    let i = COMMERCIAL_TEXTS_AFTER
        .iter()
        .position(|&(level, _)| level == map)?;
    Some((COMMERCIAL_TEXTS_AFTER[i].1, texts[i]))
}

/// The cast in the order of appearance.
static CAST: [(&str, MobjKind); 17] = [
    ("ZOMBIEMAN", MobjKind::Possessed),
    ("SHOTGUN GUY", MobjKind::Shotguy),
    ("HEAVY WEAPON DUDE", MobjKind::Chainguy),
    ("IMP", MobjKind::Troop),
    ("DEMON", MobjKind::Sergeant),
    ("LOST SOUL", MobjKind::Skull),
    ("CACODEMON", MobjKind::Head),
    ("HELL KNIGHT", MobjKind::Knight),
    ("BARON OF HELL", MobjKind::Bruiser),
    ("ARACHNOTRON", MobjKind::Baby),
    ("PAIN ELEMENTAL", MobjKind::Pain),
    ("REVENANT", MobjKind::Undead),
    ("MANCUBUS", MobjKind::Fatso),
    ("ARCH-VILE", MobjKind::Vile),
    ("THE SPIDER MASTERMIND", MobjKind::Spider),
    ("THE CYBERDEMON", MobjKind::Cyborg),
    ("OUR HERO", MobjKind::Player),
];

/// Flats and texts for the episodes of Doom.
static DOOM_TEXTS: [(&str, &str); 4] = [
    (
        "FLOOR4_8",
        "Once you beat the big badasses and\nclean out the moon base you're supposed\nto win, aren't you? Aren't you? Where's\nyour fat reward and ticket home? What\nthe hell is this? It's not supposed to\nend this way!\n\nIt stinks like rotten meat, but looks\nlike the lost Deimos base.  Looks like\nyou're stuck on The Shores of Hell.\nThe only way out is through.\n\nTo continue the DOOM experience, play\nThe Shores of Hell and its amazing\nsequel, Inferno!\n",
    ),
    (
        "SFLR6_1",
        "You've done it! The hideous cyber-\ndemon lord that ruled the lost Deimos\nmoon base has been slain and you\nare triumphant! But ... where are\nyou? You clamber to the edge of the\nmoon and look down to see the awful\ntruth.\n\nDeimos floats above Hell itself!\nYou've never heard of anyone escaping\nfrom Hell, but you'll make the bastards\nsorry they ever heard of you! Quickly,\nyou rappel down to  the surface of\nHell.\n\nNow, it's on to the final chapter of\nDOOM! -- Inferno.",
    ),
    (
        "MFLR8_4",
        "The loathsome spiderdemon that\nmasterminded the invasion of the moon\nbases and caused so much death has had\nits ass kicked for all time.\n\nA hidden doorway opens and you enter.\nYou've proven too tough for Hell to\ncontain, and now Hell at last plays\nfair -- for you emerge from the door\nto see the green fields of Earth!\nHome at last.\n\nYou wonder what's been happening on\nEarth while you were battling evil\nunleashed. It's good that no Hell-\nspawn could have come through that\ndoor with you ...",
    ),
    (
        "MFLR8_3",
        "the spider mastermind must have sent forth\nits legions of hellspawn before your\nfinal confrontation with that terrible\nbeast from hell.  but you stepped forward\nand brought forth eternal damnation and\nsuffering upon the horde as a true hero\nwould in the face of something so evil.\n\nbesides, someone was gonna pay for what\nhappened to daisy, your pet rabbit.\n\nbut now, you see spread before you more\npotential pain and gibbitude as a nation\nof demons run amok among our cities.\n\nnext stop, hell on earth!",
    ),
];

/// The levels of Doom II, TNT and Plutonia that a text follows, with the flat behind it. The last two are
/// for the secret exits.
const COMMERCIAL_TEXTS_AFTER: [(usize, &str); 6] = [
    (6, "SLIME16"),
    (11, "RROCK14"),
    (20, "RROCK07"),
    (LAST_COMMERCIAL_LEVEL, "RROCK17"),
    (15, "RROCK13"),
    (31, "RROCK19"),
];
static DOOM2_TEXTS: [&str; 6] = [
    "YOU HAVE ENTERED DEEPLY INTO THE INFESTED\nSTARPORT. BUT SOMETHING IS WRONG. THE\nMONSTERS HAVE BROUGHT THEIR OWN REALITY\nWITH THEM, AND THE STARPORT'S TECHNOLOGY\nIS BEING SUBVERTED BY THEIR PRESENCE.\n\nAHEAD, YOU SEE AN OUTPOST OF HELL, A\nFORTIFIED ZONE. IF YOU CAN GET PAST IT,\nYOU CAN PENETRATE INTO THE HAUNTED HEART\nOF THE STARBASE AND FIND THE CONTROLLING\nSWITCH WHICH HOLDS EARTH'S POPULATION\nHOSTAGE.",
    "YOU HAVE WON! YOUR VICTORY HAS ENABLED\nHUMANKIND TO EVACUATE EARTH AND ESCAPE\nTHE NIGHTMARE.  NOW YOU ARE THE ONLY\nHUMAN LEFT ON THE FACE OF THE PLANET.\nCANNIBAL MUTATIONS, CARNIVOROUS ALIENS,\nAND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.\nYOU SIT BACK AND WAIT FOR DEATH, CONTENT\nTHAT YOU HAVE SAVED YOUR SPECIES.\n\nBUT THEN, EARTH CONTROL BEAMS DOWN A\nMESSAGE FROM SPACE: \"SENSORS HAVE LOCATED\nTHE SOURCE OF THE ALIEN INVASION. IF YOU\nGO THERE, YOU MAY BE ABLE TO BLOCK THEIR\nENTRY.  THE ALIEN BASE IS IN THE HEART OF\nYOUR OWN HOME CITY, NOT FAR FROM THE\nSTARPORT.\" SLOWLY AND PAINFULLY YOU GET\nUP AND RETURN TO THE FRAY.",
    "YOU ARE AT THE CORRUPT HEART OF THE CITY,\nSURROUNDED BY THE CORPSES OF YOUR ENEMIES.\nYOU SEE NO WAY TO DESTROY THE CREATURES'\nENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR\nTEETH AND PLUNGE THROUGH IT.\n\nTHERE MUST BE A WAY TO CLOSE IT ON THE\nOTHER SIDE. WHAT DO YOU CARE IF YOU'VE\nGOT TO GO THROUGH HELL TO GET TO IT?",
    "THE HORRENDOUS VISAGE OF THE BIGGEST\nDEMON YOU'VE EVER SEEN CRUMBLES BEFORE\nYOU, AFTER YOU PUMP YOUR ROCKETS INTO\nHIS EXPOSED BRAIN. THE MONSTER SHRIVELS\nUP AND DIES, ITS THRASHING LIMBS\nDEVASTATING UNTOLD MILES OF HELL'S\nSURFACE.\n\nYOU'VE DONE IT. THE INVASION IS OVER.\nEARTH IS SAVED. HELL IS A WRECK. YOU\nWONDER WHERE BAD FOLKS WILL GO WHEN THEY\nDIE, NOW. WIPING THE SWEAT FROM YOUR\nFOREHEAD YOU BEGIN THE LONG TREK BACK\nHOME. REBUILDING EARTH OUGHT TO BE A\nLOT MORE FUN THAN RUINING IT WAS.\n",
    "CONGRATULATIONS, YOU'VE FOUND THE SECRET\nLEVEL! LOOKS LIKE IT'S BEEN BUILT BY\nHUMANS, RATHER THAN DEMONS. YOU WONDER\nWHO THE INMATES OF THIS CORNER OF HELL\nWILL BE.",
    "CONGRATULATIONS, YOU'VE FOUND THE\nSUPER SECRET LEVEL!  YOU'D BETTER\nBLAZE THROUGH THIS ONE!\n",
];
static TNT_TEXTS: [&str; 6] = [
    "You've fought your way out of the infested\nexperimental labs.   It seems that UAC has\nonce again gulped it down.  With their\nhigh turnover, it must be hard for poor\nold UAC to buy corporate health insurance\nnowadays..\n\nAhead lies the military complex, now\nswarming with diseased horrors hot to get\ntheir teeth into you. With luck, the\ncomplex still has some warlike ordnance\nlaying around.",
    "You hear the grinding of heavy machinery\nahead.  You sure hope they're not stamping\nout new hellspawn, but you're ready to\nream out a whole herd if you have to.\nThey might be planning a blood feast, but\nyou feel about as mean as two thousand\nmaniacs packed into one mad killer.\n\nYou don't plan to go down easy.",
    "The vista opening ahead looks real damn\nfamiliar. Smells familiar, too -- like\nfried excrement. You didn't like this\nplace before, and you sure as hell ain't\nplanning to like it now. The more you\nbrood on it, the madder you get.\nHefting your gun, an evil grin trickles\nonto your face. Time to take some names.",
    "Suddenly, all is silent, from one horizon\nto the other. The agonizing echo of Hell\nfades away, the nightmare sky turns to\nblue, the heaps of monster corpses start \nto evaporate along with the evil stench \nthat filled the air. Jeeze, maybe you've\ndone it. Have you really won?\n\nSomething rumbles in the distance.\nA blue light begins to glow inside the\nruined skull of the demon-spitter.",
    "What now? Looks totally different. Kind\nof like King Tut's condo. Well,\nwhatever's here can't be any worse\nthan usual. Can it?  Or maybe it's best\nto let sleeping gods lie..",
    "Time for a vacation. You've burst the\nbowels of hell and by golly you're ready\nfor a break. You mutter to yourself,\nMaybe someone else can kick Hell's ass\nnext time around. Ahead lies a quiet town,\nwith peaceful flowing water, quaint\nbuildings, and presumably no Hellspawn.\n\nAs you step off the transport, you hear\nthe stomp of a cyberdemon's iron shoe.",
];
static PLUTONIA_TEXTS: [&str; 6] = [
    "You gloat over the steaming carcass of the\nGuardian.  With its death, you've wrested\nthe Accelerator from the stinking claws\nof Hell.  You relax and glance around the\nroom.  Damn!  There was supposed to be at\nleast one working prototype, but you can't\nsee it. The demons must have taken it.\n\nYou must find the prototype, or all your\nstruggles will have been wasted. Keep\nmoving, keep fighting, keep killing.\nOh yes, keep living, too.",
    "Even the deadly Arch-Vile labyrinth could\nnot stop you, and you've gotten to the\nprototype Accelerator which is soon\nefficiently and permanently deactivated.\n\nYou're good at that kind of thing.",
    "You've bashed and battered your way into\nthe heart of the devil-hive.  Time for a\nSearch-and-Destroy mission, aimed at the\nGatekeeper, whose foul offspring is\ncascading to Earth.  Yeah, he's bad. But\nyou know who's worse!\n\nGrinning evilly, you check your gear, and\nget ready to give the bastard a little Hell\nof your own making!",
    "The Gatekeeper's evil face is splattered\nall over the place.  As its tattered corpse\ncollapses, an inverted Gate forms and\nsucks down the shards of the last\nprototype Accelerator, not to mention the\nfew remaining demons.  You're done. Hell\nhas gone back to pounding bad dead folks \ninstead of good live ones.  Remember to\ntell your grandkids to put a rocket\nlauncher in your coffin. If you go to Hell\nwhen you die, you'll need it for some\nfinal cleaning-up ...",
    "You've found the second-hardest level we\ngot. Hope you have a saved game a level or\ntwo previous.  If not, be prepared to die\naplenty. For master marines only.",
    "Betcha wondered just what WAS the hardest\nlevel we had ready for ya?  Now you know.\nNo one gets out alive.",
];
