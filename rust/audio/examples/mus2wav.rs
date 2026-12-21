//! Renders a music lump (and optionally a sound effect) of a WAD to a WAV file:
//! `cargo run --release -p doom-audio --example mus2wav -- Doom1.WAD D_E1M1 out.wav [seconds]`
use doom_audio::Audio;
use doom_engine::host::SoundCmd;

fn lump<'a>(wad: &'a [u8], name: &str) -> Option<&'a [u8]> {
    let n = u32::from_le_bytes(wad[4..8].try_into().unwrap()) as usize;
    let dir = u32::from_le_bytes(wad[8..12].try_into().unwrap()) as usize;
    (0..n).rev().find_map(|i| {
        let e = &wad[dir + i * 16..dir + i * 16 + 16];
        let nm = e[8..16].split(|&c| c == 0).next().unwrap();
        (nm == name.as_bytes()).then(|| {
            let pos = u32::from_le_bytes(e[0..4].try_into().unwrap()) as usize;
            let size = u32::from_le_bytes(e[4..8].try_into().unwrap()) as usize;
            &wad[pos..pos + size]
        })
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let wad = std::fs::read(&a[1]).expect("wad");
    let secs: usize = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(20);
    let rate = 44100;
    let mut audio = Audio::new(rate);
    audio.command(SoundCmd::InitMusic {
        genmidi: lump(&wad, "GENMIDI").expect("GENMIDI"),
    });
    if a[2].starts_with("DS") {
        audio.command(SoundCmd::StartSfx {
            channel: 0,
            lump: 1,
            data: lump(&wad, &a[2]).expect("sfx"),
            vol: 127,
            sep: 128,
        });
    } else {
        let file;
        let data = if let Some(f) = a[2].strip_prefix("file:") {
            file = std::fs::read(f).expect("mus file");
            &file[..]
        } else {
            lump(&wad, &a[2]).expect("music")
        };
        audio.command(SoundCmd::PlaySong {
            data,
            looping: true,
        });
    }
    let pcm = audio.render_vec(rate as usize * secs);
    let peak = pcm.iter().map(|&s| (s as i32).abs()).max().unwrap();
    let rms = (pcm.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / pcm.len() as f64).sqrt();
    println!("peak {peak} rms {rms:.0}");
    let mut out = Vec::new();
    let dl = (pcm.len() * 2) as u32;
    out.extend(b"RIFF");
    out.extend((36 + dl).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 4).to_le_bytes());
    out.extend(4u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(dl.to_le_bytes());
    for s in &pcm {
        out.extend(s.to_le_bytes());
    }
    std::fs::write(&a[3], out).unwrap();
}
