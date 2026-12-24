//! The menus: their items, and what these do (C: m_menu.c).
use crate::game::edition::Edition;
use crate::prelude::*;

pub const LINE_HEIGHT: i32 = 16;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum MenuId {
    Main,
    Episode,
    Skill,
    Options,
    /// The two help screens are menus with one invisible item.
    Help1,
    Help2,
    Sound,
    Load,
    Save,
}

impl MenuId {
    pub const COUNT: usize = MenuId::Save as usize + 1;

    pub fn menu(self, edition: &Edition) -> &'static Menu {
        let commercial = edition.mode == GameMode::Commercial;
        match self {
            MenuId::Main if commercial => &MAIN_MENU_COMMERCIAL,
            MenuId::Main => &MAIN_MENU,
            MenuId::Episode if edition.version < GameVersion::Ultimate => &THREE_EPISODES_MENU,
            MenuId::Episode => &EPISODE_MENU,
            MenuId::Skill if commercial => &SKILL_MENU_COMMERCIAL,
            MenuId::Skill => &SKILL_MENU,
            MenuId::Options => &OPTIONS_MENU,
            MenuId::Help1 => match edition.version {
                GameVersion::Doom1_666
                | GameVersion::Doom1_7
                | GameVersion::Doom1_8
                | GameVersion::Doom1_9
                | GameVersion::Hacx => {
                    if commercial {
                        &HELP1_MENU_COMMERCIAL
                    } else {
                        &HELP1_MENU_DOOM1
                    }
                }
                GameVersion::Ultimate | GameVersion::Chex => &HELP1_MENU,
                GameVersion::Final | GameVersion::Final2 => &HELP1_MENU_FINAL,
            },
            MenuId::Help2 => &HELP2_MENU,
            MenuId::Sound => &SOUND_MENU,
            MenuId::Load => &LOAD_MENU,
            MenuId::Save => &SAVE_MENU,
        }
    }
}

pub struct Menu {
    /// Where the back key leads.
    pub previous: Option<MenuId>,
    pub x: i32,
    pub y: i32,
    /// Pictures above the items: position and name.
    pub titles: &'static [(i32, i32, &'static str)],
    pub items: &'static [Item],
}

pub struct Item {
    /// The lump with the text of the item.
    pub picture: Option<&'static str>,
    /// Moves the cursor here.
    pub hotkey: u8,
    pub kind: ItemKind,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ItemKind {
    /// A line that the cursor skips.
    Spacer,
    Button(Action),
    /// Changed with the left and right keys; drawn on the line below.
    Slider(Setting),
}

/// What a button does.
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Action {
    NewGame,
    Options,
    LoadGame,
    SaveGame,
    ReadThis,
    Quit,
    Episode(usize),
    Skill(Skill),
    EndGame,
    ToggleMessages,
    ToggleDetail,
    SoundVolume,
    NextHelp,
    LeaveHelp,
    LoadSlot(usize),
    SaveSlot(usize),
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Setting {
    ScreenSize,
    MouseSensitivity,
    SfxVolume,
    MusicVolume,
}

impl Setting {
    /// The settings go from 0 to this.
    pub fn max(self) -> i32 {
        match self {
            Setting::ScreenSize => 8,
            Setting::MouseSensitivity => 9,
            Setting::SfxVolume | Setting::MusicVolume => 15,
        }
    }
}

const fn button(picture: &'static str, hotkey: u8, action: Action) -> Item {
    Item {
        picture: Some(picture),
        hotkey,
        kind: ItemKind::Button(action),
    }
}

const fn slider(picture: &'static str, hotkey: u8, setting: Setting) -> Item {
    Item {
        picture: Some(picture),
        hotkey,
        kind: ItemKind::Slider(setting),
    }
}

/// A button without a picture.
const fn invisible(hotkey: u8, action: Action) -> Item {
    Item {
        picture: None,
        hotkey,
        kind: ItemKind::Button(action),
    }
}

const SPACER: Item = Item {
    picture: None,
    hotkey: 0,
    kind: ItemKind::Spacer,
};

const MAIN_MENU: Menu = Menu {
    previous: None,
    x: 97,
    y: 64,
    titles: &[(94, 2, "M_DOOM")],
    items: &[
        button("M_NGAME", b'n', Action::NewGame),
        button("M_OPTION", b'o', Action::Options),
        button("M_LOADG", b'l', Action::LoadGame),
        button("M_SAVEG", b's', Action::SaveGame),
        button("M_RDTHIS", b'r', Action::ReadThis),
        button("M_QUITG", b'q', Action::Quit),
    ],
};

const MAIN_MENU_COMMERCIAL: Menu = Menu {
    y: 72,
    items: &[
        button("M_NGAME", b'n', Action::NewGame),
        button("M_OPTION", b'o', Action::Options),
        button("M_LOADG", b'l', Action::LoadGame),
        button("M_SAVEG", b's', Action::SaveGame),
        button("M_QUITG", b'q', Action::Quit),
    ],
    ..MAIN_MENU
};

const EPISODE_MENU: Menu = Menu {
    previous: Some(MenuId::Main),
    x: 48,
    y: 63,
    titles: &[(54, 38, "M_EPISOD")],
    items: &[
        button("M_EPI1", b'k', Action::Episode(1)),
        button("M_EPI2", b't', Action::Episode(2)),
        button("M_EPI3", b'i', Action::Episode(3)),
        button("M_EPI4", b't', Action::Episode(4)),
    ],
};

const THREE_EPISODES_MENU: Menu = Menu {
    items: &[
        button("M_EPI1", b'k', Action::Episode(1)),
        button("M_EPI2", b't', Action::Episode(2)),
        button("M_EPI3", b'i', Action::Episode(3)),
    ],
    ..EPISODE_MENU
};

const SKILL_MENU: Menu = Menu {
    previous: Some(MenuId::Episode),
    x: 48,
    y: 63,
    titles: &[(96, 14, "M_NEWG"), (54, 38, "M_SKILL")],
    items: &[
        button("M_JKILL", b'i', Action::Skill(Skill::Baby)),
        button("M_ROUGH", b'h', Action::Skill(Skill::Easy)),
        button("M_HURT", b'h', Action::Skill(Skill::Medium)),
        button("M_ULTRA", b'u', Action::Skill(Skill::Hard)),
        button("M_NMARE", b'n', Action::Skill(Skill::Nightmare)),
    ],
};

/// "Hurt me plenty"
pub const DEFAULT_SKILL_ITEM: usize = 2;

const SKILL_MENU_COMMERCIAL: Menu = Menu {
    previous: Some(MenuId::Main),
    ..SKILL_MENU
};

const OPTIONS_MENU: Menu = Menu {
    previous: Some(MenuId::Main),
    x: 60,
    y: 37,
    titles: &[(108, 15, "M_OPTTTL")],
    items: &[
        button("M_ENDGAM", b'e', Action::EndGame),
        button("M_MESSG", b'm', Action::ToggleMessages),
        button("M_DETAIL", b'g', Action::ToggleDetail),
        slider("M_SCRNSZ", b's', Setting::ScreenSize),
        SPACER,
        slider("M_MSENS", b'm', Setting::MouseSensitivity),
        SPACER,
        button("M_SVOL", b's', Action::SoundVolume),
    ],
};

const HELP1_MENU: Menu = Menu {
    previous: Some(MenuId::Main),
    x: 330,
    y: 175,
    titles: &[(0, 0, "HELP1")],
    items: &[invisible(0, Action::NextHelp)],
};

const HELP1_MENU_COMMERCIAL: Menu = Menu {
    y: 165,
    titles: &[(0, 0, "HELP")],
    ..HELP1_MENU
};

/// Versions up to 1.9 show their second help screen first.
const HELP1_MENU_DOOM1: Menu = Menu {
    x: 280,
    y: 185,
    titles: &[(0, 0, "HELP2")],
    ..HELP1_MENU
};

const HELP1_MENU_FINAL: Menu = Menu {
    titles: &[(0, 0, "HELP")],
    ..HELP1_MENU
};

const HELP2_MENU: Menu = Menu {
    previous: Some(MenuId::Help1),
    x: 330,
    y: 175,
    titles: &[(0, 0, "HELP1")],
    items: &[invisible(0, Action::LeaveHelp)],
};

const SOUND_MENU: Menu = Menu {
    previous: Some(MenuId::Options),
    x: 80,
    y: 64,
    titles: &[(60, 38, "M_SVOL")],
    items: &[
        slider("M_SFXVOL", b's', Setting::SfxVolume),
        SPACER,
        slider("M_MUSVOL", b'm', Setting::MusicVolume),
        SPACER,
    ],
};

const LOAD_MENU: Menu = Menu {
    previous: Some(MenuId::Main),
    x: 80,
    y: 54,
    titles: &[(72, 28, "M_LOADG")],
    items: &[
        invisible(b'1', Action::LoadSlot(0)),
        invisible(b'2', Action::LoadSlot(1)),
        invisible(b'3', Action::LoadSlot(2)),
        invisible(b'4', Action::LoadSlot(3)),
        invisible(b'5', Action::LoadSlot(4)),
        invisible(b'6', Action::LoadSlot(5)),
    ],
};

const SAVE_MENU: Menu = Menu {
    titles: &[(72, 28, "M_SAVEG")],
    items: &[
        invisible(b'1', Action::SaveSlot(0)),
        invisible(b'2', Action::SaveSlot(1)),
        invisible(b'3', Action::SaveSlot(2)),
        invisible(b'4', Action::SaveSlot(3)),
        invisible(b'5', Action::SaveSlot(4)),
        invisible(b'6', Action::SaveSlot(5)),
    ],
    ..LOAD_MENU
};
