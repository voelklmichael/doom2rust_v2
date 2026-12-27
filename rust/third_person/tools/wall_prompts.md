# Prompts for the walls and floors

    python3 $T/wall_sheets.py make DOOM1.WAD $X/sheets
    python3 $T/wall_sheets.py assemble DOOM1.WAD $X/sheets $X

`make` writes `walls_1` to `walls_17` and `floors_1` to `floors_6`, what is seen most first. With DOOM.WAD after that, it adds
`walls_18` to `walls_47` and `floors_7` to `floors_12` for the other episodes. For each sheet, give the image model
the sheet as the reference image, and the prompt below with the line for that sheet at its end.

- The sheets are square. Ask for 1:1 at the largest size the model has (2K or 4K).
- Save the result under the same name in `.private/textures/sheets/redrawn/`, e.g. `redrawn/walls_1.png`.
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
| `walls_18` | green-gray stone blocks with brown stains; the same stone blocks glowing dark red |
| `walls_19` | dark brown metal with rivets, a wide brown wall of machinery and pipes with red slime along its lower edge |
| `walls_20` | black ash, gray crystal rock, a brown UAC crate, green marble, wood, gray concrete with moss, two gray UAC crates, two skull switches, gray lamps, a red and a blue skull |
| `walls_21` | a wall of brown wooden planks, brown machinery overgrown with thick green vines |
| `walls_22` | a blue and red speckled force field, green marble with a carved border at the top, green-gray stone blocks with a red lower edge |
| `walls_23` | pink-red raw flesh with a face in it, pale worn concrete with hazard stripes, brown vines on gray concrete |
| `walls_24` | a wide brown wall of machinery with green slime at its lower edge, mossy gray concrete, a horned demon's head in bronze, wooden panels |
| `walls_25` | a brown circuit board with blue lines, blue squares, a wall of bright red fire, dark red crystal rock, mossy gray concrete, a gray crate |
| `walls_26` | brown machinery with black burn marks, pale worn concrete with a dark display, brushed steel with a large UAC sign |
| `walls_27` | two UAC crates, gray crystal rock, a satyr's head on dark brown metal, green marble with a carved border, pale worn concrete |
| `walls_28` | dark red curtains, mossy gray concrete, a lion's head on dark brown metal, pink-red raw flesh, a wall of screaming stone faces, a brown step |
| `walls_29` | a green metal wall with small panels, three pieces of pale worn concrete with dark machinery and hazard stripes |
| `walls_30` | a demon's head with horns carved in green marble, wooden planks in a dark metal frame |
| `walls_31` | green marble with a red edge, a demon's skull carved in green marble, three panels of orange wood in a frame |
| `walls_32` | mossy gray concrete, two small skull switches, orange guts, a gray metal wall with small panels, a satyr's head on dark metal, a gray door with a cross brace, a yellow skull, a vent |
| `walls_33` | tan skin stretched over dark machinery with pipes and blood, an orange-brown metal wall with small panels, a lion's, a satyr's and a demon's head, a red stop sign |
| `walls_34` | a stone demon's head that spits blood, a demon's skull on a red pentagram, a satyr's head, a green machine door, a spine with ribs on orange flesh |
| `walls_35` | a wooden door with a small lion's head, a wide wall of red bodies melted together |
| `walls_36` | a wooden door with a pile of skulls, wood with green slime, a brown door with two rings, mossy concrete with a hole, three small wall pieces, a satyr's head on stone blocks |
| `walls_37` | a dark grate with bars, red guts, a wall of red lava, a wall of skulls between dark posts |
| `walls_38` | a lion's head on green-gray stone blocks, a wide row of ribs along a spine on orange flesh |
| `walls_39` | mossy gray concrete with holes, a dark grate, wood with red blood, a red lamp, an eye in pink flesh |
| `walls_40` | three panels of tan skin in a dark metal frame, red lava that runs down, a wall of skulls with blood between dark posts |
| `walls_41` | a satyr's head on stone blocks, three panels of tan skin with drawn magic signs in a dark metal frame |
| `walls_42` | a mutilated body hung on stone blocks, a stone demon's head that spits blood, three panels of tan skin in a dark metal frame |
| `walls_43` | a red wound in tan skin, mutilated bodies hung on stone blocks, a mouth in tan skin, wood with green slime |
| `walls_44` | a yellow RADIATION sign on concrete, three panels of tan skin with fresh blood in a dark metal frame |
| `walls_45` | three panels of tan skin with a gray patch in a dark metal frame, dead bodies hung on stone blocks, wood with green slime |
| `walls_46` | wood with red blood three times, red lava that runs down twice, dark red crystal rock |
| `walls_47` | dark red crystal rock, tan skin stretched over dark machinery with pipes and blood |
| `floors_1` | nine floors and ceilings: dark concrete slabs, two of hexagonal steel plates, rough gray concrete, gray tiles, green marble, dark brown and black metal |
| `floors_2` | nine floors and ceilings: blue carpet, brown carpet, brown hexagonal tiles, four red lamps, worn plaster, dark slabs, four yellow lamps, brown tiles |
| `floors_3` | nine floors and ceilings: a white diamond lamp, brown grilles, brown tiles, black gravel, gray slabs, brushed steel, a blue round plate |
| `floors_4` | nine floors and ceilings: gray slabs, a blue emblem, two consoles, brown gravel, brown tiles, red gravel, a yellow diamond lamp, dark blue |
| `floors_5` | nine floors: a console, brown stone, a red lamp, dark blue, green glowing slime, a console, brown tiles, a white lamp, a green marble relief with red bands |
| `floors_6` | three parts of a green marble relief of a demon's face with dark red bands |
| `floors_7` | nine floors: dark red carpet, green marble slabs, gray tiles, gray slabs, brown tiles, a white lamp in brown, wooden planks, dark red cloth, brown rusty metal |
| `floors_8` | nine floors: gray stone, brown paving stones, dark wavy sand, wooden boards, paving stones, wooden boards, a wooden crate top, a dark grid, white gravel |
| `floors_9` | nine floors: a gray crate top, red pentagrams on dark stone, green marble slabs, two gray oval plates, red guts, dark lumpy rock |
| `floors_10` | nine floors: wooden parquet, orange guts, gray slabs, a pentagram on steel, a dark lamp, brown cloth, white lamps behind bars in dark metal |
| `floors_11` | nine floors: pink guts, dark blue, rough gray concrete, a floor of skulls, gray plates, a white lamp, dark blood, guts, dark blue water |
| `floors_12` | one floor of glowing orange and black lava |
