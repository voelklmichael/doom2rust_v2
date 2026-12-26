//! For trying out the program without a person: keys and clicks from a file, and pictures of the window.
//!
//! `DG_INPUT` names a file with lines `<tic> <down|up> <key>` as for the headless runner, here also `<tic> click <left|right>
//! <x> <y>`; the clock then runs as fast as the program can. `DG_SHOTS=<tic>,<tic>...:<prefix>` saves the window at these tics
//! as `<prefix><tic>.ppm`, and ends the program after the last one.
use doom_engine::*;
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub enum Input {
    Key { is_down: bool, key: u8 },
    Click { is_right: bool, x: i32, y: i32 },
}

/// The inputs of a script, each with its tic.
pub type Script = VecDeque<(i32, Input)>;

pub fn script_from_environment() -> Result<Option<Script>, String> {
    let Ok(path) = std::env::var("DG_INPUT") else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let lines = text
        .lines()
        .map(|line| line.split('#').next().unwrap_or(""));
    let lines = lines.filter(|line| !line.trim().is_empty());
    lines
        .map(|line| parse(line).ok_or_else(|| format!("{path}: bad line: {line}")))
        .collect::<Result<_, _>>()
        .map(Some)
}

fn parse(line: &str) -> Option<(i32, Input)> {
    let words: Vec<&str> = line.split_ascii_whitespace().collect();
    let tic = words.first()?.parse().ok()?;
    let input = match words[1..] {
        ["down", key] => Input::Key {
            is_down: true,
            key: key_of(key)?,
        },
        ["up", key] => Input::Key {
            is_down: false,
            key: key_of(key)?,
        },
        ["click", button @ ("left" | "right"), x, y] => Input::Click {
            is_right: button == "right",
            x: x.parse().ok()?,
            y: y.parse().ok()?,
        },
        _ => return None,
    };
    Some((tic, input))
}

fn key_of(name: &str) -> Option<u8> {
    Some(match name {
        "up" => KEY_UP_ARROW,
        "down" => KEY_DOWN_ARROW,
        "left" => KEY_LEFT_ARROW,
        "right" => KEY_RIGHT_ARROW,
        "fire" => KEY_FIRE,
        "use" => KEY_USE,
        "strafel" => KEY_STRAFE_L,
        "strafer" => KEY_STRAFE_R,
        "enter" => KEY_ENTER,
        "escape" => KEY_ESCAPE,
        "tab" => KEY_TAB,
        "space" => b' ',
        "backspace" => KEY_BACKSPACE,
        "shift" => KEY_SHIFT,
        "alt" => KEY_ALT,
        _ => match *name.as_bytes() {
            [key] => key,
            _ => return None,
        },
    })
}

/// Pictures to be taken of the window.
pub struct Shot {
    tics: Vec<i32>,
    prefix: String,
}

impl Shot {
    pub fn from_environment() -> Result<Option<Self>, String> {
        let Ok(text) = std::env::var("DG_SHOTS") else {
            return Ok(None);
        };
        let shot = text.split_once(':').and_then(|(tics, prefix)| {
            let tics = tics.split(',').map(|tic| tic.parse().ok());
            Some(Self {
                tics: tics.collect::<Option<_>>()?,
                prefix: prefix.to_string(),
            })
        });
        shot.map(Some)
            .ok_or_else(|| format!("DG_SHOTS: not <tic>,<tic>...:<prefix>: {text}"))
    }

    /// Saves the picture that `read` returns, if one is to be taken now: rows of three bytes, the bottom one first.
    pub fn take(&self, tic: i32, (width, height): (usize, usize), read: impl Fn() -> Vec<u8>) {
        if self.tics.contains(&tic) {
            let mut file = format!("P6 {width} {height} 255\n").into_bytes();
            for row in read().rchunks(width * 3) {
                file.extend(row);
            }
            let path = format!("{}{tic}.ppm", self.prefix);
            if let Err(e) = std::fs::write(&path, file) {
                eprintln!("{path}: {e}");
            }
        }
        if self.tics.iter().all(|&last| last <= tic) {
            std::process::exit(0);
        }
    }
}
