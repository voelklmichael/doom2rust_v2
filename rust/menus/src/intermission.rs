//! Intermission: the statistics of the finished level and the way to the next one (C: wi_stuff.c).
use crate::prelude::*;
use doom_pictures::canvas::Canvas;
use doom_sim::cues::Cues;
use doom_sim::random::RandomState;
use doom_sim::roster::RosterState;
use doom_sim::rules::GameRules;
use doom_wad::{Patch, Wad};

/// How a level ended, for the intermission.
#[derive(Copy, Clone)]
pub struct FinishedLevel {
    pub episode: usize,
    pub map: usize,
    pub next_map: usize,
    pub secret_exit: bool,
    /// The player has been on the secret level of this episode.
    pub did_secret: bool,
    /// How much there was in the level.
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    /// In tics, as `time`.
    pub par_time: i32,
    pub time: i32,
    pub player: usize,
    pub players: [PlayerResult; MAX_PLAYERS],
}

#[derive(Copy, Clone)]
pub struct PlayerResult {
    pub in_game: bool,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub frags: [i32; MAX_PLAYERS],
}

impl FinishedLevel {
    pub const fn new() -> Self {
        Self {
            episode: 1,
            map: 1,
            next_map: 1,
            secret_exit: false,
            did_secret: false,
            kills: 0,
            items: 0,
            secrets: 0,
            par_time: 0,
            time: 0,
            player: 0,
            players: [PlayerResult {
                in_game: false,
                kills: 0,
                items: 0,
                secrets: 0,
                frags: [0; MAX_PLAYERS],
            }; MAX_PLAYERS],
        }
    }
}

const TITLE_Y: i32 = 2;
/// Between the rows of the players.
const ROW_HEIGHT: i32 = 33;

const SOLO_AT: (i32, i32) = (50, 50);
const SOLO_TIME_AT: (i32, i32) = (16, SCREEN_HEIGHT - 32);

const COOP_Y: i32 = 50;
const COOP_COLUMN_WIDTH: i32 = 64;

const DEATHMATCH_AT: (i32, i32) = (42, 68);
const DEATHMATCH_COLUMN_WIDTH: i32 = 40;
const TOTALS_X: i32 = 269;
const KILLERS_AT: (i32, i32) = (10, 100);
const VICTIMS_AT: (i32, i32) = (5, 50);

/// How long the way to the next level is shown, and the last screen after that.
const NEXT_LEVEL_TICS: i32 = 4 * TICRATE;
const LEAVING_TICS: i32 = 10;
/// Between two columns of the statistics.
const PAUSE_TICS: i32 = TICRATE;

/// Where the levels are on the maps of the first three episodes.
static LEVELS_AT: [[(i32, i32); 9]; 3] = [
    [
        (185, 164),
        (148, 143),
        (69, 122),
        (209, 102),
        (116, 89),
        (166, 55),
        (71, 56),
        (135, 29),
        (71, 24),
    ],
    [
        (254, 25),
        (97, 50),
        (188, 64),
        (128, 78),
        (214, 92),
        (133, 130),
        (208, 136),
        (148, 140),
        (235, 158),
    ],
    [
        (156, 168),
        (48, 154),
        (174, 95),
        (265, 75),
        (130, 48),
        (279, 23),
        (198, 48),
        (140, 25),
        (281, 136),
    ],
];

/// Something that moves on the map of an episode.
struct Animation {
    at: (i32, i32),
    frames: usize,
    /// Tics for each frame.
    period: i32,
    /// It plays only on the way to this level, once; without a level it always plays, over and over.
    level: Option<usize>,
}
const fn always(x: i32, y: i32) -> Animation {
    Animation {
        at: (x, y),
        frames: 3,
        period: TICRATE / 3,
        level: None,
    }
}
const fn before(level: usize, x: i32, y: i32, frames: usize) -> Animation {
    Animation {
        at: (x, y),
        frames,
        period: TICRATE / 3,
        level: Some(level),
    }
}
static ANIMATIONS: [&[Animation]; 3] = [
    &[
        always(224, 104),
        always(184, 160),
        always(112, 136),
        always(72, 112),
        always(88, 96),
        always(64, 48),
        always(192, 40),
        always(136, 16),
        always(80, 16),
        always(64, 24),
    ],
    &[
        before(1, 128, 136, 1),
        before(2, 128, 136, 1),
        before(3, 128, 136, 1),
        before(4, 128, 136, 1),
        before(5, 128, 136, 1),
        before(6, 128, 136, 1),
        before(7, 128, 136, 1),
        before(8, 192, 144, 3),
        before(8, 128, 136, 1),
    ],
    &[
        always(104, 168),
        always(40, 136),
        always(160, 96),
        always(104, 80),
        always(120, 32),
        Animation {
            at: (40, 0),
            frames: 3,
            period: TICRATE / 4,
            level: None,
        },
    ],
];

/// An [`Animation`] while it plays.
struct Playing {
    animation: &'static Animation,
    patches: Vec<Patch>,
    /// None until it starts.
    frame: Option<usize>,
    next_tic: i32,
}
impl Playing {
    fn load(wad: &Wad, episode: usize) -> Vec<Self> {
        let Some(animations) = ANIMATIONS.get(episode) else {
            return Vec::new();
        };
        let load = |(i, animation): (usize, &'static Animation)| {
            // The last one of the second episode looks like another one.
            let i = if (episode, i) == (1, 8) { 4 } else { i };
            Self {
                animation,
                patches: (0..animation.frames)
                    .map(|frame| wad.patch(&format!("WIA{episode}{i:02}{frame:02}")))
                    .collect(),
                frame: None,
                next_tic: 0,
            }
        };
        animations.iter().enumerate().map(load).collect()
    }

    fn restart(&mut self, tic: i32, random: &mut RandomState) {
        self.frame = None;
        self.next_tic = tic + 1;
        if self.animation.level.is_none() {
            self.next_tic += random.show_random() % self.animation.period;
        }
    }

    fn tick(&mut self, tic: i32, next_level: usize) {
        let Animation { frames, level, .. } = *self.animation;
        if tic != self.next_tic || level.is_some_and(|level| level != next_level) {
            return;
        }
        let frame = self.frame.map_or(0, |frame| frame + 1);
        self.frame = Some(match level {
            None => frame % frames,
            Some(_) => frame.min(frames - 1),
        });
        self.next_tic = tic + self.animation.period;
    }
}

/// How a counter moves in each tic.
#[derive(Copy, Clone)]
enum Pace {
    /// Up by so much.
    Up(i32),
    /// By one towards the goal, up or down, but not beyond two digits.
    Frags,
    /// To the goal at once, or as near as two digits go.
    Total,
}

struct Counter {
    /// None while it is not shown.
    value: Option<i32>,
    goal: i32,
    pace: Pace,
}
impl Counter {
    const TWO_DIGITS: (i32, i32) = (-99, 99);

    /// A counter that shows up when it starts to count.
    fn hidden(goal: i32, step: i32) -> Self {
        Self {
            value: None,
            goal,
            pace: Pace::Up(step),
        }
    }

    fn at_zero(goal: i32, pace: Pace) -> Self {
        Self {
            value: Some(0),
            goal,
            pace,
        }
    }

    /// One tic; returns whether the counter is done.
    fn advance(&mut self) -> bool {
        let value = self.value.unwrap_or(-1);
        let (low, high) = Self::TWO_DIGITS;
        let (value, done) = match self.pace {
            Pace::Up(step) => ((value + step).min(self.goal), value + step >= self.goal),
            Pace::Frags if value == self.goal => (value, true),
            Pace::Frags => ((value + self.goal.signum()).clamp(low, high), false),
            Pace::Total => (self.goal.clamp(low, high), true),
        };
        self.value = Some(value);
        done
    }
}

/// Counters that run at the same time.
struct Column {
    counters: Vec<Counter>,
    /// Played when all of them are done.
    sound: Sfx,
}

enum Step {
    /// Waits for so many tics.
    Pause(i32),
    Count,
    /// Everything is shown. Waits for a key.
    Done,
}

/// What the rows and the columns of the statistics are.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Layout {
    /// Kills, items, secrets, and the time together with the par time.
    Solo,
    /// Kills, items, secrets and, if there are any, frags. Each has a counter for each player.
    Coop,
    /// One column with the frags of the first player and their total, those of the second, ...
    Deathmatch,
}

/// The statistics, which are counted up column by column.
struct Statistics {
    layout: Layout,
    columns: Vec<Column>,
    /// The next one to be counted.
    column: usize,
    step: Step,
}
impl Statistics {
    fn new(level: &FinishedLevel, rules: &GameRules) -> Self {
        let (layout, columns) = if rules.deathmatch != 0 {
            (Layout::Deathmatch, vec![deathmatch_column(level)])
        } else if rules.netgame {
            (Layout::Coop, coop_columns(level))
        } else {
            (Layout::Solo, solo_columns(level))
        };
        Self {
            layout,
            columns,
            column: 0,
            step: Step::Pause(PAUSE_TICS),
        }
    }

    /// One tic. `hurry` shows everything at once; when everything is shown, it leaves the statistics:
    /// then this returns true.
    fn tick(&mut self, tic: i32, hurry: bool, cues: &mut Cues) -> bool {
        match &mut self.step {
            Step::Done => {
                if hurry {
                    cues.start(match self.layout {
                        Layout::Deathmatch => Sfx::Slop,
                        Layout::Solo | Layout::Coop => Sfx::Sgcock,
                    });
                }
                return hurry;
            }
            _ if hurry => {
                for counter in self.columns.iter_mut().flat_map(|c| &mut c.counters) {
                    counter.value = Some(counter.goal);
                }
                cues.start(Sfx::Barexp);
                self.step = Step::Done;
            }
            Step::Pause(tics) => {
                *tics -= 1;
                if *tics == 0 {
                    self.step = if self.column < self.columns.len() {
                        Step::Count
                    } else {
                        Step::Done
                    };
                }
            }
            Step::Count => {
                if tic & 3 == 0 {
                    cues.start(Sfx::Pistol);
                }
                let column = &mut self.columns[self.column];
                let mut done = true;
                for counter in &mut column.counters {
                    done &= counter.advance();
                }
                if done {
                    cues.start(column.sound);
                    self.column += 1;
                    self.step = Step::Pause(PAUSE_TICS);
                }
            }
        }
        false
    }

    fn value(&self, column: usize, row: usize) -> Option<i32> {
        self.columns[column].counters[row].value
    }
}

/// The numbers of the players who were in the level.
fn players(level: &FinishedLevel) -> impl Iterator<Item = usize> {
    (0..MAX_PLAYERS).filter(|&i| level.players[i].in_game)
}

/// Kills, items and secrets of a player in percent.
fn percentages(level: &FinishedLevel, player: usize) -> [i32; 3] {
    let player = &level.players[player];
    [
        (player.kills, level.kills),
        (player.items, level.items),
        (player.secrets, level.secrets),
    ]
    .map(|(count, max)| count * 100 / if max == 0 { 1 } else { max })
}

/// The kills of other players less the own deaths by accident.
fn total_frags(level: &FinishedLevel, player: usize) -> i32 {
    let frags = &level.players[player].frags;
    let sum: i32 = players(level)
        .filter(|&victim| victim != player)
        .map(|victim| frags[victim])
        .sum();
    sum - frags[player]
}

fn solo_columns(level: &FinishedLevel) -> Vec<Column> {
    let percentages = percentages(level, level.player).map(|goal| vec![Counter::hidden(goal, 2)]);
    let times = [level.time, level.par_time]
        .map(|tics| Counter::hidden(tics / TICRATE, 3))
        .into_iter()
        .collect();
    percentages
        .into_iter()
        .chain([times])
        .map(|counters| Column {
            counters,
            sound: Sfx::Barexp,
        })
        .collect()
}

fn coop_columns(level: &FinishedLevel) -> Vec<Column> {
    let mut columns: Vec<Column> = (0..3)
        .map(|column| Column {
            counters: players(level)
                .map(|i| Counter::at_zero(percentages(level, i)[column], Pace::Up(2)))
                .collect(),
            sound: Sfx::Barexp,
        })
        .collect();
    let frags: Vec<i32> = players(level).map(|i| total_frags(level, i)).collect();
    if frags.iter().sum::<i32>() != 0 {
        columns.push(Column {
            counters: frags
                .into_iter()
                .map(|goal| Counter::at_zero(goal, Pace::Up(1)))
                .collect(),
            sound: Sfx::Pldeth,
        });
    }
    columns
}

fn deathmatch_column(level: &FinishedLevel) -> Column {
    let mut counters = Vec::new();
    for killer in players(level) {
        let frags = &level.players[killer].frags;
        counters.extend(players(level).map(|i| Counter::at_zero(frags[i], Pace::Frags)));
        counters.push(Counter::at_zero(total_frags(level, killer), Pace::Total));
    }
    Column {
        counters,
        sound: Sfx::Barexp,
    }
}

struct Pictures {
    background: Patch,
    /// The names of the levels.
    levels: Vec<Patch>,
    finished: Patch,
    entering: Patch,
    /// Marks the next level; the second one is for levels too near to the edge for the first one.
    you_are_here: Vec<Patch>,
    /// Marks a finished level.
    splat: Vec<Patch>,

    digits: [Patch; 10],
    minus: Patch,
    percent: Patch,
    colon: Patch,

    kills: Patch,
    items: Patch,
    secret: Patch,
    solo_secret: Patch,
    frags: Patch,
    time: Patch,
    par: Patch,
    /// Instead of a time of more than an hour.
    sucks: Patch,

    killers: Patch,
    victims: Patch,
    total: Patch,
    /// Boxes in the colors of the players.
    players: [Patch; MAX_PLAYERS],
    /// Faces that mark the console player.
    live_face: Patch,
    dead_face: Patch,
}
impl Pictures {
    /// `episode` is None in Doom II.
    fn load(wad: &Wad, episode: Option<usize>, coop: bool) -> Self {
        let background = match episode {
            Some(episode) if episode < LEVELS_AT.len() => wad.patch(&format!("WIMAP{episode}")),
            _ => wad.patch("INTERPIC"),
        };
        let levels = match episode {
            Some(episode) => (0..9)
                .map(|i| wad.patch(&format!("WILV{episode}{i}")))
                .collect(),
            None => (0..32)
                .map(|i| wad.patch(&format!("CWILV{i:02}")))
                .collect(),
        };
        // Doom II has no map to draw these on.
        let marks = |names: &[&str]| match episode {
            Some(_) => names.iter().map(|name| wad.patch(name)).collect(),
            None => Vec::new(),
        };
        // The French WAD has another title for coop games.
        let items = if coop && wad.has("WIOBJ") {
            "WIOBJ"
        } else {
            "WIOSTI"
        };
        Self {
            background,
            levels,
            finished: wad.patch("WIF"),
            entering: wad.patch("WIENTER"),
            you_are_here: marks(&["WIURH0", "WIURH1"]),
            splat: marks(&["WISPLAT"]),
            digits: core::array::from_fn(|i| wad.patch(&format!("WINUM{i}"))),
            minus: wad.patch("WIMINUS"),
            percent: wad.patch("WIPCNT"),
            colon: wad.patch("WICOLON"),
            kills: wad.patch("WIOSTK"),
            items: wad.patch(items),
            secret: wad.patch("WIOSTS"),
            solo_secret: wad.patch("WISCRT2"),
            frags: wad.patch("WIFRGS"),
            time: wad.patch("WITIME"),
            par: wad.patch("WIPAR"),
            sucks: wad.patch("WISUCKS"),
            killers: wad.patch("WIKILRS"),
            victims: wad.patch("WIVCTMS"),
            total: wad.patch("WIMSTT"),
            players: core::array::from_fn(|i| wad.patch(&format!("STPB{i}"))),
            live_face: wad.patch("STFST01"),
            dead_face: wad.patch("STFDEAD0"),
        }
    }

    /// Draws `number` with its right edge at `x`, with as many digits as it has or with exactly `digits`.
    /// Returns its left edge.
    fn draw_number(
        &self,
        canvas: &mut Canvas,
        (mut x, y): (i32, i32),
        number: i32,
        digits: Option<u32>,
    ) -> i32 {
        /// Vanilla takes this number for one that is not to be shown.
        const NOTHING: i32 = 1994;
        let mut rest = number.abs();
        if rest == NOTHING {
            return 0;
        }
        let digits = digits.unwrap_or(rest.checked_ilog10().unwrap_or(0) + 1);
        let width = canvas.wad.patch_width(self.digits[0]);
        for _ in 0..digits {
            x -= width;
            canvas.draw(x, y, self.digits[(rest % 10) as usize]);
            rest /= 10;
        }
        if number < 0 {
            x -= 8;
            canvas.draw(x, y, self.minus);
        }
        x
    }

    /// Draws a percentage; the sign is right of `x`.
    fn draw_percent(&self, canvas: &mut Canvas, (x, y): (i32, i32), percent: Option<i32>) {
        if let Some(percent) = percent {
            canvas.draw(x, y, self.percent);
            self.draw_number(canvas, (x, y), percent, None);
        }
    }

    /// Draws a time in minutes and seconds, with its right edge at `x`.
    fn draw_time(&self, canvas: &mut Canvas, (mut x, y): (i32, i32), seconds: Option<i32>) {
        let Some(seconds) = seconds else {
            return;
        };
        if seconds > 61 * 59 {
            canvas.draw(x - canvas.wad.patch_width(self.sucks), y, self.sucks);
            return;
        }
        let colon_width = canvas.wad.patch_width(self.colon);
        x = self.draw_number(canvas, (x, y), seconds % 60, Some(2)) - colon_width;
        canvas.draw(x, y, self.colon);
        let minutes = seconds / 60;
        if minutes != 0 {
            self.draw_number(canvas, (x, y), minutes % 60, Some(2));
        }
    }
}

fn draw_centered(canvas: &mut Canvas, y: i32, patch: Patch) {
    let x = (SCREEN_WIDTH - canvas.wad.patch_width(patch)) / 2;
    canvas.draw(x, y, patch);
}

/// Where the second line of a title is, if one of its lines is the name of a level.
fn second_line(wad: &Wad, name: Patch) -> i32 {
    TITLE_Y + 5 * wad.patch_height(name) / 4
}

/// Draws the first of the `marks` that fits on the screen.
fn mark_level(canvas: &mut Canvas, (x, y): (i32, i32), marks: &[Patch]) {
    let wad = canvas.wad;
    let fits = |&&mark: &&Patch| {
        let left = x - wad.patch_left_offset(mark);
        let top = y - wad.patch_top_offset(mark);
        left >= 0
            && left + wad.patch_width(mark) < SCREEN_WIDTH
            && top >= 0
            && top + wad.patch_height(mark) < SCREEN_HEIGHT
    };
    if let Some(&mark) = marks.iter().find(fits) {
        canvas.draw(x, y, mark);
    }
}

enum Screen {
    Statistics(Statistics),
    /// The way to the next level, for so many tics.
    NextLevel(i32),
    /// The same for a moment, while the level is about to start.
    Leaving(i32),
}

pub struct Intermission {
    /// The finished level.
    level: FinishedLevel,
    /// Counted from 0; None in Doom II.
    episode: Option<usize>,
    pictures: Pictures,
    animations: Vec<Playing>,
    tic: i32,
    screen: Screen,
    /// Is the next level marked? The mark blinks.
    marked: bool,
}

impl Intermission {
    /// `marked` is the state that the last intermission left behind: it shows for one tic.
    pub fn new(
        level: &FinishedLevel,
        rules: &GameRules,
        mode: GameMode,
        wad: &Wad,
        random: &mut RandomState,
        marked: bool,
    ) -> Self {
        let episode = match mode {
            GameMode::Commercial => None,
            GameMode::Retail => Some(level.episode - 1),
            // Only Ultimate Doom has pictures for a fourth episode.
            _ if level.episode > 3 => Some(level.episode - 4),
            _ => Some(level.episode - 1),
        };
        let coop = rules.netgame && rules.deathmatch == 0;
        let mut intermission = Self {
            level: *level,
            episode,
            pictures: Pictures::load(wad, episode, coop),
            animations: episode.map_or(Vec::new(), |episode| Playing::load(wad, episode)),
            tic: 0,
            screen: Screen::Statistics(Statistics::new(level, rules)),
            marked,
        };
        intermission.restart_animations(random);
        intermission
    }

    /// Is the next level marked at the moment?
    pub fn is_marked(&self) -> bool {
        self.marked
    }

    fn restart_animations(&mut self, random: &mut RandomState) {
        for playing in &mut self.animations {
            playing.restart(self.tic, random);
        }
    }

    /// One tic; returns true when the intermission is over.
    pub fn tick(
        &mut self,
        roster: &mut RosterState,
        cues: &mut Cues,
        random: &mut RandomState,
    ) -> bool {
        self.tic += 1;
        if self.tic == 1 {
            let doom2 = self.episode.is_none();
            cues.music(if doom2 { Music::Dm2int } else { Music::Inter }, true);
        }
        let hurry = key_pressed(roster);
        let counting = matches!(self.screen, Screen::Statistics(_));
        for (i, playing) in self.animations.iter_mut().enumerate() {
            // The tower of the second episode is not built before the way to it is shown.
            if !(counting && i == 7 && playing.animation.level.is_some()) {
                playing.tick(self.tic, self.level.next_map - 1);
            }
        }
        match &mut self.screen {
            Screen::Statistics(statistics) => {
                if statistics.tick(self.tic, hurry, cues) {
                    if self.episode.is_none() {
                        self.leave();
                    } else {
                        self.screen = Screen::NextLevel(NEXT_LEVEL_TICS);
                        self.restart_animations(random);
                    }
                }
            }
            Screen::NextLevel(tics) => {
                *tics -= 1;
                self.marked = *tics & 31 < 20;
                if *tics == 0 || hurry {
                    self.leave();
                }
            }
            Screen::Leaving(tics) => {
                *tics -= 1;
                return *tics == 0;
            }
        }
        false
    }

    fn leave(&mut self) {
        self.screen = Screen::Leaving(LEAVING_TICS);
        self.marked = true;
    }

    pub fn draw(&self, canvas: &mut Canvas) {
        canvas.draw(0, 0, self.pictures.background);
        for playing in &self.animations {
            if let Some(frame) = playing.frame {
                let (x, y) = playing.animation.at;
                canvas.draw(x, y, playing.patches[frame]);
            }
        }
        match &self.screen {
            Screen::Statistics(statistics) => {
                self.draw_finished(canvas);
                match statistics.layout {
                    Layout::Solo => self.draw_solo(canvas, statistics),
                    Layout::Coop => self.draw_coop(canvas, statistics),
                    Layout::Deathmatch => self.draw_deathmatch(canvas, statistics),
                }
            }
            Screen::NextLevel(_) | Screen::Leaving(_) => self.draw_next_level(canvas),
        }
    }

    /// "... finished". Level 33 of Doom II has no picture of its name, and no title.
    fn draw_finished(&self, canvas: &mut Canvas) {
        let last = self.level.map - 1;
        if self.episode.is_none() && last >= self.pictures.levels.len() {
            return;
        }
        let name = self.pictures.levels[last];
        draw_centered(canvas, TITLE_Y, name);
        let y = second_line(canvas.wad, name);
        draw_centered(canvas, y, self.pictures.finished);
    }

    fn draw_next_level(&self, canvas: &mut Canvas) {
        let (last, next) = (self.level.map - 1, self.level.next_map - 1);
        if let Some(at) = self.episode.and_then(|episode| LEVELS_AT.get(episode)) {
            // After the secret level, only those before the next one are finished for sure.
            let finished = if last == 8 { next } else { last + 1 };
            for &at in &at[..finished] {
                mark_level(canvas, at, &self.pictures.splat);
            }
            if self.level.did_secret {
                mark_level(canvas, at[8], &self.pictures.splat);
            }
            if self.marked {
                mark_level(canvas, at[next], &self.pictures.you_are_here);
            }
        }
        // The first secret level of Doom II is not announced.
        if self.episode.is_some() || next != 30 {
            let name = self.pictures.levels[next];
            draw_centered(canvas, TITLE_Y, self.pictures.entering);
            let y = second_line(canvas.wad, name);
            draw_centered(canvas, y, name);
        }
    }

    fn draw_solo(&self, canvas: &mut Canvas, statistics: &Statistics) {
        let pictures = &self.pictures;
        let line_height = 3 * canvas.wad.patch_height(pictures.digits[0]) / 2;
        let (left, mut y) = SOLO_AT;
        let titles = [pictures.kills, pictures.items, pictures.solo_secret];
        for (column, title) in titles.into_iter().enumerate() {
            canvas.draw(left, y, title);
            let percent = statistics.value(column, 0);
            pictures.draw_percent(canvas, (SCREEN_WIDTH - left, y), percent);
            y += line_height;
        }
        let (left, y) = SOLO_TIME_AT;
        let middle = SCREEN_WIDTH / 2;
        canvas.draw(left, y, pictures.time);
        pictures.draw_time(canvas, (middle - left, y), statistics.value(3, 0));
        // There are no par times for the fourth episode.
        if self.episode.is_none_or(|episode| episode < 3) {
            canvas.draw(middle + left, y, pictures.par);
            pictures.draw_time(canvas, (SCREEN_WIDTH - left, y), statistics.value(3, 1));
        }
    }

    fn draw_coop(&self, canvas: &mut Canvas, statistics: &Statistics) {
        let pictures = &self.pictures;
        let wad = canvas.wad;
        let titles = [
            pictures.kills,
            pictures.items,
            pictures.secret,
            pictures.frags,
        ];
        let columns = statistics.columns.len();
        let has_frags = columns == titles.len();
        let left = 32 + wad.patch_width(pictures.live_face) / 2 + if has_frags { 0 } else { 32 };
        let right_edge = |column: usize| left + (column as i32 + 1) * COOP_COLUMN_WIDTH;
        for (column, &title) in titles[..columns].iter().enumerate() {
            let x = right_edge(column) - wad.patch_width(title);
            canvas.draw(x, COOP_Y, title);
        }
        let mut y = COOP_Y + wad.patch_height(pictures.kills);
        let percent_width = wad.patch_width(pictures.percent);
        for (row, player) in players(&self.level).enumerate() {
            let x = left - wad.patch_width(pictures.players[player]);
            canvas.draw(x, y, pictures.players[player]);
            if player == self.level.player {
                canvas.draw(x, y, pictures.live_face);
            }
            for column in 0..3 {
                let at = (right_edge(column) - percent_width, y + 10);
                pictures.draw_percent(canvas, at, statistics.value(column, row));
            }
            if has_frags && let Some(frags) = statistics.value(3, row) {
                pictures.draw_number(canvas, (right_edge(3), y + 10), frags, None);
            }
            y += ROW_HEIGHT;
        }
    }

    fn draw_deathmatch(&self, canvas: &mut Canvas, statistics: &Statistics) {
        let pictures = &self.pictures;
        let wad = canvas.wad;
        let (left, top) = DEATHMATCH_AT;
        let title_y = top - ROW_HEIGHT;
        let x = TOTALS_X - wad.patch_width(pictures.total) / 2;
        canvas.draw(x, title_y + 10, pictures.total);
        canvas.draw(KILLERS_AT.0, KILLERS_AT.1, pictures.killers);
        canvas.draw(VICTIMS_AT.0, VICTIMS_AT.1, pictures.victims);

        let column_x = |player: usize| left + (player as i32 + 1) * DEATHMATCH_COLUMN_WIDTH;
        let row_y = |player: usize| top + player as i32 * ROW_HEIGHT;
        for player in players(&self.level) {
            let patch = pictures.players[player];
            let half = wad.patch_width(patch) / 2;
            let (x, y) = (column_x(player) - half, row_y(player));
            canvas.draw(x, title_y, patch);
            canvas.draw(left - half, y, patch);
            if player == self.level.player {
                canvas.draw(x, title_y, pictures.dead_face);
                canvas.draw(left - half, y, pictures.live_face);
            }
        }

        let digit_width = wad.patch_width(pictures.digits[0]);
        let mut counters = statistics.columns[0].counters.iter();
        for killer in players(&self.level) {
            let xs = players(&self.level).map(column_x).chain([TOTALS_X]);
            for (x, counter) in xs.zip(&mut counters) {
                let at = (x + digit_width, row_y(killer) + 10);
                pictures.draw_number(canvas, at, counter.value.unwrap_or(0), Some(2));
            }
        }
    }
}

/// Has a player just pressed fire or use?
fn key_pressed(roster: &mut RosterState) -> bool {
    let mut pressed = false;
    for (player, in_game) in roster.players.iter_mut().zip(roster.in_game) {
        if in_game {
            let attack = player.cmd.buttons & BT_ATTACK != 0;
            let using = player.cmd.buttons & BT_USE != 0;
            pressed |= attack && !player.attack_down || using && !player.use_down;
            player.attack_down = attack;
            player.use_down = using;
        }
    }
    pressed
}
