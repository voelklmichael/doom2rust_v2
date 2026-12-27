# Prompts for the walls and floors

    python3 $T/wall_sheets.py make DOOM1.WAD textures/sheets
    python3 $T/wall_sheets.py assemble DOOM1.WAD textures/sheets textures

`make` writes `walls_1` to `walls_17` and `floors_1` to `floors_6`, what is seen most first. For each sheet, give the image model
the sheet as the reference image, and the prompt below with the line for that sheet at its end.

- The sheets are square. Ask for 1:1 at the largest size the model has (2K or 4K).
- Save the result under the same name in `textures/sheets/redrawn/`, e.g. `redrawn/walls_1.png`.
- Start with `walls_1` and `floors_1`. When they are good, attach them as a second image for the others, with the sentence "The
  second image shows the finished style."
- `assemble` can run at any time. It takes the sheets that are there, and walls whose pieces are not all there yet keep their look.
  It names the regions that are hardly like the original: look at those, and redraw the sheet if they are wrong.
- Shifts of up to three pixels of the original do not matter, and the colors are corrected.

## The prompt

> Redraw this contact sheet in high definition. It shows surfaces of a 1993 sci-fi action game as rectangles on a flat gray
> background. Keep every rectangle exactly in its place, with the same size and straight edges, and keep every panel line, seam,
> rivet, pipe, stripe, letter, lamp and stain where it is in the reference: each new picture has to fit exactly over the old one. Do
> not add objects and do not leave any out. Style: realistic, gritty material with fine detail: worn paint, brushed and rusted
> metal, rough concrete and stone, scratches, grime, seams with depth. Deep parts are dark and raised parts are light. Same colors
> and brightness as the reference. Flat front view without perspective, even light, no cast shadows from outside, no glow over the
> edges. The gray background stays flat (#808080). No new text, no frames, no pixels, no blur. The sheet shows:

## The line for each sheet

| Sheet | What it shows |
| --- | --- |
| `walls_1` | brown stained metal walls with a row of short ribs at the top, dark green metal, a steel support, dark hexagonal stone, steps, a red EXIT sign |
| `walls_2` | gray and orange-brown metal panels, gray concrete with a ledge, a door track, a computer strip, narrow blue, yellow and red lights, steps |
| `walls_3` | gray and green metal panels, a wall of dark green slabs, dark stone blocks, gray concrete, a border of green slime, a blue light |
| `walls_4` | a dark wall of computer cabinets with vents, open circuits and hazard stripes, a strip of machinery, brown metal, switches with red lamps |
| `walls_5` | brown metal panels with a small grille, dark machinery, rusty brown metal, a long white lamp, three small switches |
| `walls_6` | rusty brown metal, green metal panels, dark stone blocks with green moss, brown metal panels, a concrete panel, blue lights |
| `walls_7` | gray metal panels, gray concrete with a red stripe, a long computer strip, a yellow POISON sign with a skull, four switches |
| `walls_8` | dense dark machinery with pipes and hoses, brown pipes, dark green slabs, a dark cabinet, brown metal with slime at the top |
| `walls_9` | a blue carpet panel in a dark frame, brown machinery with many pipes, smooth steel, a computer screen, a brown grate |
| `walls_10` | a heavy gray machine door with pistons and hazard stripes, engine parts, three screens with planets and maps, brown grates |
| `walls_11` | the same heavy machine door in brown, a bright red metal wall, two screens with planets, a steel door with a handle |
| `walls_12` | brown metal grates with diagonal bars; behind the bars it is pure black |
| `walls_13` | a dark lift door between two copper pistons, gray concrete, dark machinery, a panel of computers |
| `walls_14` | a wall of rusty brown pipes, a steel door with a brown UAC sign, a panel of computers |
| `walls_15` | dense dark machinery, computers in a gray wall, green slime that runs out of a drain in dark green slabs, a computer screen |
| `walls_16` | green and blue computer screens in a steel wall, green slime that runs out of a drain in dark green slabs, a computer desk |
| `walls_17` | a computer desk, a door with a gray cross brace, orange-brown metal, green slime from a drain in dark green slabs, a switch |
| `floors_1` | nine floors and ceilings: dark concrete slabs, two of hexagonal steel plates, rough gray concrete, gray tiles, green marble, dark brown and black metal |
| `floors_2` | nine floors and ceilings: blue carpet, brown carpet, brown hexagonal tiles, four red lamps, worn plaster, dark slabs, four yellow lamps, brown tiles |
| `floors_3` | nine floors and ceilings: a white diamond lamp, brown grilles, brown tiles, black gravel, gray slabs, brushed steel, a blue round plate |
| `floors_4` | nine floors and ceilings: gray slabs, a blue emblem, two consoles, brown gravel, brown tiles, red gravel, a yellow diamond lamp, dark blue |
| `floors_5` | nine floors: a console, brown stone, a red lamp, dark blue, green glowing slime, a console, brown tiles, a white lamp, a green marble relief with red bands |
| `floors_6` | three parts of a green marble relief of a demon's face with dark red bands |
