//! Screenshots as PCX files (C: v_video.c).
use crate::game::GameState;
use crate::game::exit::fail;
use crate::prelude::*;

/// `pixels` as a PCX file; there are `scale` times as many as on the screen in both directions.
fn pcx_file(pixels: &[u8], scale: usize, palette: &[u8]) -> Vec<u8> {
    let (width, height) = (
        SCREEN_WIDTH as u16 * scale as u16,
        SCREEN_HEIGHT as u16 * scale as u16,
    );
    let mut file = vec![0; 128];
    // manufacturer, version, run length encoding, bits per pixel
    file[..4].copy_from_slice(&[10, 5, 1, 8]);
    file[8..10].copy_from_slice(&(width - 1).to_le_bytes());
    file[10..12].copy_from_slice(&(height - 1).to_le_bytes());
    file[12..14].copy_from_slice(&width.to_le_bytes());
    file[14..16].copy_from_slice(&height.to_le_bytes());
    // colour planes, bytes per line, palette type
    file[65] = 1;
    file[66..68].copy_from_slice(&width.to_le_bytes());
    file[68..70].copy_from_slice(&2_u16.to_le_bytes());
    for &pixel in pixels {
        // A byte with the two highest bits set is a count: here always 1.
        if pixel & 0xc0 == 0xc0 {
            file.push(0xc1);
        }
        file.push(pixel);
    }
    file.push(0xc);
    file.extend_from_slice(&palette[..768]);
    file
}

/// Saves the frame under the first free name.
pub fn save_screen_shot(g: &mut GameState) {
    let name = (0..=99)
        .map(|n| format!("DOOM{n:02}.pcx"))
        .find(|name| !g.host.file_exists(name));
    let Some(name) = name else {
        fail(g, "V_ScreenShot: Couldn't create a PCX");
    };
    let palette = g.wad.data_of("PLAYPAL");
    let file = pcx_file(&g.video.pixels, g.video.scale, palette);
    g.host.write_file(&name, &file);
}
