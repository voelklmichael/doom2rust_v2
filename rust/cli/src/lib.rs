//! Command line to engine [`Config`]: reads the WAD and demo files named on the command line.
use doom_engine::*;
use doom_engine::{Config, DemoFile, WadFile};

fn read(path: &str) -> Result<WadFile, String> {
    std::fs::read(path)
        .map(|data| WadFile {
            name: path.to_string(),
            data,
        })
        .map_err(|e| format!("{}: {}", path, e))
}

/// The first of `names` that exists in the current directory (`-iwad` not given).
fn find_iwad() -> Result<WadFile, String> {
    const NAMES: [&str; 9] = [
        "doom2.wad",
        "plutonia.wad",
        "tnt.wad",
        "doom.wad",
        "doom1.wad",
        "chex.wad",
        "hacx.wad",
        "freedoom2.wad",
        "freedoom1.wad",
    ];
    for n in NAMES {
        if std::path::Path::new(n).exists() {
            return read(n);
        }
    }
    Err("No IWAD file was found. Specify one with '-iwad'.".into())
}

fn atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let end = t
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+'))))
        .map_or(t.len(), |(i, _)| i);
    t[..end].parse().unwrap_or(0)
}

fn first_digit(s: &str) -> i32 {
    s.bytes().next().unwrap_or(0) as i32 - b'0' as i32
}

/// A map or episode number; anything negative counts as 0 (the game then clamps it).
fn level_number(n: i32) -> usize {
    usize::try_from(n).unwrap_or(0)
}

fn demo_file(arg: &str, timedemo: bool) -> Result<DemoFile, String> {
    let path = if arg.ends_with(".lmp") {
        arg.to_string()
    } else {
        format!("{}.lmp", arg)
    };
    Ok(DemoFile {
        file: read(&path)?,
        timedemo,
    })
}

/// Parses a Chocolate-Doom style command line (`args[0]` is the program name).
pub fn parse(args: &[String]) -> Result<Config, String> {
    let find = |name: &str, n: usize| {
        (1..args.len().saturating_sub(n)).find(|&i| args[i].eq_ignore_ascii_case(name))
    };
    let has = |name: &str| find(name, 0).is_some();
    let arg = |name: &str| find(name, 1).map(|i| args[i + 1].as_str());

    let iwad = match arg("-iwad") {
        Some(p) => read(p)?,
        None => find_iwad()?,
    };
    let mut c = Config::new(iwad);
    if let Some(i) = find("-file", 1) {
        c.pwads = args[i + 1..]
            .iter()
            .take_while(|a| !a.starts_with('-'))
            .map(|p| read(p))
            .collect::<Result<_, _>>()?;
    }
    if let Some(p) = arg("-playdemo") {
        c.demo = Some(demo_file(p, false)?);
    } else if let Some(p) = arg("-timedemo") {
        c.demo = Some(demo_file(p, true)?);
    }
    c.record = arg("-record").map(String::from);
    if let Some(s) = arg("-skill") {
        let number = level_number(first_digit(s)).wrapping_sub(1);
        let skill = Skill::ALL.get(number);
        c.skill = Some(*skill.ok_or_else(|| format!("Unknown skill '{s}' (1 to 5)"))?);
    }
    c.episode = arg("-episode").map(|s| level_number(first_digit(s)));
    if let Some(i) = find("-warp", 1) {
        let second = args.get(i + 2).map_or(1, |s| first_digit(s));
        c.warp = Some((level_number(atoi(&args[i + 1])), level_number(second)));
    }
    c.loadgame = arg("-loadgame").and_then(|s| usize::try_from(atoi(s)).ok());
    c.pack = match arg("-pack") {
        None => None,
        Some(p) => Some(match p.to_ascii_lowercase().as_str() {
            "doom2" => GameMission::Doom2,
            "tnt" => GameMission::PackTnt,
            "plutonia" => GameMission::PackPlut,
            _ => {
                return Err(format!(
                    "Unknown mission pack name: {} (doom2, tnt, plutonia)",
                    p
                ));
            }
        }),
    };
    c.version = match arg("-gameversion") {
        None => None,
        Some(v) => Some(match v {
            "1.666" => GameVersion::Doom1_666,
            "1.7" => GameVersion::Doom1_7,
            "1.8" => GameVersion::Doom1_8,
            "1.9" => GameVersion::Doom1_9,
            "hacx" => GameVersion::Hacx,
            "ultimate" => GameVersion::Ultimate,
            "final" => GameVersion::Final,
            "final2" => GameVersion::Final2,
            "chex" => GameVersion::Chex,
            _ => return Err(format!("Unknown game version '{}'", v)),
        }),
    };
    c.no_monsters = has("-nomonsters");
    c.respawn = has("-respawn");
    c.fast = has("-fast");
    c.is_devparm = has("-devparm");
    if has("-deathmatch") {
        c.deathmatch = 1;
    }
    if has("-altdeath") {
        c.deathmatch = 2;
    }
    if let Some(i) = find("-turbo", 0) {
        c.turbo = Some(args.get(i + 1).map_or(200, |s| atoi(s)));
    }
    if let Some(t) = arg("-timer") {
        c.time_limit = atoi(t);
    }
    if has("-avg") {
        c.time_limit = 20;
    }
    c.long_turns = has("-longtics");
    c.no_draw = has("-nodraw");
    c.test_controls = has("-testcontrols");
    c.scale = match arg("-scale") {
        None => 1,
        Some(s) => match s.parse() {
            Ok(scale @ 1..=4) => scale,
            _ => return Err(format!("Unknown scale '{s}' (1 to 4)")),
        },
    };
    Ok(c)
}
