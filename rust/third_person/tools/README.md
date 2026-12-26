# Finer pictures and models for the view from above

These scripts build the folder for `-textures`. They need Python 3 with numpy and Pillow. Together they take about two minutes.

The sources are free packs by [Quaternius](https://quaternius.com) (CC0). Put the zips into one folder, as they are:

- Downtown City MegaKit (Standard), Modular SciFi MegaKit (Standard) and Sci-Fi Essentials Kit (Standard)
- Ultimate Modular Males

In `rust/`, with that folder as `PACKS`:

    T=third_person/tools
    mkdir -p textures/props
    python3 $T/extract_assets.py Doom1.WAD textures/wad
    python3 $T/build_textures.py textures/wad PACKS textures
    python3 $T/build_zombie.py PACKS textures/props/zombieman.gltf
    cargo run --release -p doom-sdl -- -iwad Doom1.WAD -third -textures textures

| script | what it makes |
|---|---|
| `extract_assets.py` | The pictures of a WAD as PNG. The next one takes sizes and colors from them. |
| `build_textures.py` | Walls and floors of E1M1, the tops of walls, and the barrel. Everything else keeps the look of the WAD. |
| `build_zombie.py` | The zombieman with his animations. |
| `build_cast.py` | Drafts of ten characters of our own, as glTF. The game does not show them yet. |
| `build_ghoul.py` | One more, worked out further: the Gallwretch, in the role of the imp. The game does not show it yet. |

The last two need no packs: `python3 $T/build_cast.py textures/prototypes`.

`rust/textures/` is ignored by git, and has to stay out of it: `textures/wad` is data of the game.
