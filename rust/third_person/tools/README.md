# Pictures and models for the style `hd`

These scripts build the folder for `-textures`. They need Python 3 with numpy and Pillow. Together they take about two minutes.

The sources are free packs by [Quaternius](https://quaternius.com) (CC0). Put the zips into one folder, as they are:

- Downtown City MegaKit (Standard), Modular SciFi MegaKit (Standard) and Sci-Fi Essentials Kit (Standard)

In `rust/`, with that folder as `PACKS`. `../.private` is ignored by git: everything that comes from the game or from others has to stay there.

    T=third_person/tools
    X=../.private/textures
    mkdir -p $X/props
    python3 $T/extract_assets.py Doom1.WAD $X/wad
    python3 $T/build_textures.py $X/wad PACKS $X
    cargo run --release -p doom-sdl -- -iwad Doom1.WAD -third -textures $X

| script | what it makes |
|---|---|
| `extract_assets.py` | The pictures of a WAD as PNG. The next one takes sizes and colors from them. |
| `build_textures.py` | Walls and floors of E1M1, the tops of walls, and the barrel. Everything else keeps the look of the WAD. |
| `build_cast.py` | Drafts of ten characters of our own, as glTF. The game does not show them yet. |
| `build_ghoul.py` | One more, worked out further: the Gallwretch, in the role of the imp. The game does not show it yet. |
| `build_models.py` | Monsters that move, and the marine, from rigged characters. It uses `looks.py` and `paint.py`. |
| `repaint.py` | Paints the zombieman, the shotgun guy and the marine more like their sprites. Run it before `build_models.py`. |
| `contact_sheets.py` | Sheets of original pictures for an image model to redraw, with [prompts](sheet_prompts.md). |
| `wall_sheets.py` | The same for all walls and floors, with [prompts](wall_prompts.md), and what puts the redrawn ones together. |
| `learn_walls.py` | Fine detail for the walls and floors that nobody has redrawn, learned from those that were. |
| `cut_sheets.py` | Cuts the redrawn sheets into pictures: faces, digits and icons of the status bar, the font, and some items. |
| `icons.py` | Pictures for the weapon bar, drawn from the models of the items and the weapons in the hands. |
| `effects.py` | Finer fire, explosions, plasma, blood and smoke, made from the original pictures. |
| `build_items.py` | Ammunition, medikits, armor, keys and weapons on the ground, as models. |
| `build_props.py` | Skull keys, power-ups, the barrel, lamps, torches, trees, columns and bodies, as models. It uses `solid.py`, `bodies.py` and `wear.py`. |
| `weapons/build_weapons.py` | The weapons in the hands, for the first person. |

`build_cast.py` and `build_ghoul.py` need no packs: `python3 $T/build_cast.py $X/prototypes`.

## Monsters that move

    python3 $T/build_models.py CHARACTERS $X
    cargo run --release -p doom-sdl -- -iwad Doom1.WAD -textures $X

`CHARACTERS` is a folder with rigged characters as `.glb`, which are not part of this repo. The table `MONSTERS` in the script says
which file and which of its animations stand for which monster. To add one, add a line: the game shows any `models/NAME.model`
whose name is that of the sprites. A monster without one keeps its sprites. The script takes a few seconds for each.
`looks.py` makes them look more like their sprites: it dyes parts or takes them away, bends and resizes limbs, adds horns, and blood
that only the dead have. Some burst when they die. The marine has clips for each weapon, such as `walk3` for the chaingun.
A text with the same name as the character, such as `CacoC.txt` for `CacoC.glb`, is its license and goes with the model as `NAME.txt`.

## Status bar and font

    python3 $T/contact_sheets.py DOOM.WAD $X/sheets
    (redraw the sheets with an image model, into $X/sheets/redrawn)
    python3 $T/cut_sheets.py DOOM.WAD $X/sheets $X
    python3 $T/effects.py DOOM.WAD $X
    python3 $T/icons.py $X    # after the models and the weapons

What is not redrawn stays upscaled. Any picture of the WAD can be replaced by a `sprites/NAME.rgba`.

## Things to pick up

    blender -b --factory-startup -P $T/build_items.py -- PACKS $X

This takes about five minutes; with the names of sprites at the end, such as `MEDI ARM1`, it makes only those. With `DRAFT=1` in the
environment the light is rougher and it is much faster. `PACKS` needs these zips by Quaternius, whatever their names are:

- Sci-Fi Essentials Kit (Standard), Survival Pack, Ultimate Modular Men

The weapons are those of `weapons/build_weapons.py`, with the parts that the hands hide. The others get the colors of the original, and
shapes of our own stand in for what the packs do not have. `wear.py` adds dirt, rust and scratches. `tones.py` corrects the pictures so that
each thing is as bright and as colorful as its sprite. The table `ITEMS`
says what stands for which sprite. What it does not make, and what no other script made either, keeps its
sprites.

## Power-ups and decoration

    blender -b --factory-startup -P $T/build_props.py -- $X

This needs no packs: the script makes all shapes. With the names of sprites at the end, such as `SOUL BAR1`, it makes only those; all
of them take about twenty minutes, or five if several run at once. The table `PROPS` says what stands for which sprite and how big it is.
Fire moves. `wear.py` makes everything look used: rust, dirt, scratches, soot. With `DRAFT=1` in the environment the light is rougher and
it is faster.

## Weapons

The original weapons are photographs of models. These are too, only that the models are built by the script. It needs
[Blender](https://www.blender.org) 4.0; the build from there can use a graphics card, that of Ubuntu cannot. The hands come from the
[human base meshes](https://download.blender.org/demo/asset-bundles/human-base-meshes/) of Blender: version 1.0.0, unpacked.

    blender -b --factory-startup -P $T/weapons/build_weapons.py -- human_base_meshes_bundle.blend $X/weapons 100 32 \
        fist pistol shotgun chaingun rocket plasma bfg chainsaw supershotgun

This takes about 10 seconds for each of the 160 pictures. A weapon without pictures looks as in the original.
A name like `shotgun_attack_017` means: the picture of the shotgun from the 17th tic of a shot on, until the next one.

Nothing in `.private/` may get into git: `textures/wad`, for example, is data of the game.
