# Prompts for the contact sheets

`contact_sheets.py` makes the sheets. For each one, give the image model the sheet as the reference image and the prompt below.

- Ask for the same aspect ratio as the sheet, at the largest size the model has (2K or 4K).
- Save the result as PNG under the same name in `textures/sheets/redrawn/`, e.g. `redrawn/face_1.png`.
- Start with `face_1`. When it is good, attach it as a second image for `face_2` to `face_6`, so that it stays the same man.
- A result is good if every picture is still in its place and has its size, and if the background is one flat color.
  Small shifts do not matter.

## face_1 (16:9)

> Redraw this contact sheet in high definition. It shows 8 portraits of the same man, a space marine, for the status bar of a
> 1993 sci-fi action game, in a grid of 4 columns and 2 rows. Keep the grid exactly: every head stays in its place, with the same
> size, outline, head angle, gaze direction and expression as in the reference. Style: realistic, gritty hand-painted game art
> with lifelike skin, short light brown hair, strong jaw, hard light from above, deep shadows, saturated warm skin colors. He looks
> healthy, without wounds. The same person in all 8 pictures. Only heads, no neck or shoulders beyond what the reference shows. The
> background is flat pure green (#00FF00) without shadows, gradients or lines. No text, no borders, no pixels, no blur.

## face_2 (16:9), with the finished face_1 as second image

> Redraw the first image, a contact sheet of 8 portraits, in high definition. The second image shows the same man in the finished
> style: use exactly his face, hair, lighting and rendering. Keep the grid of 4 columns and 2 rows of the first image exactly:
> every head stays in its place, with the same size, outline, head angle, gaze direction and expression. He is lightly hurt: show
> the scratches and the blood where the first image has them, and not more. The background is flat pure green (#00FF00) without
> shadows, gradients or lines. No text, no borders, no pixels, no blur.

## face_3, face_4, face_5 (16:9), with the finished face_1 as second image

The prompt of `face_2`, with this in place of "He is lightly hurt":

- `face_3`: "He is hurt and has a bleeding nose and cuts"
- `face_4`: "He is badly hurt, bruised, with much blood on his face and messy hair"
- `face_5`: "He is almost dead: swollen, his face covered with blood, his hair hanging over his forehead"

## face_6 (16:9), with the finished face_1 as second image

> Redraw the first image, 2 portraits side by side, in high definition. The second image shows the same man in the finished style:
> use exactly his face, hair, lighting and rendering. Keep place, size, outline and head angle of both heads. Left: he is
> invulnerable, calm and unhurt, and his eyes glow golden without pupils. Right: he is dead, his head sunk forward, his eyes
> closed, his face covered with blood. The background is flat pure green (#00FF00) without shadows, gradients or lines. No text, no
> borders, no pixels, no blur.

## digits (4:3)

> Redraw this contact sheet in high definition. It shows the glyphs of a game's status bar in a grid of 4 columns and 3 rows: 0 1 2 3
> / 4 5 6 7 / 8 9 % and a minus sign. Keep the grid exactly: every glyph stays in its place, with the same size, proportions and
> heavy, slightly rounded shape. Style: thick embossed metal letters painted in deep blood red, with beveled edges, a soft highlight
> at the upper left, slight wear, and a short dark gray shadow at the lower right as in the reference. All glyphs have the same
> material and light. The background is flat pure green (#00FF00), also inside of the holes of 0, 4, 6, 8, 9 and %. No other text, no
> borders, no glow, no pixels, no blur.

## icons (4:3)

> Redraw this contact sheet in high definition. It shows 12 icons of a 1993 sci-fi horror game in a grid of 4 columns and 3 rows.
> Keep the grid exactly: every icon stays in its place, about as large as in the reference, with the same main color. The pictures
> are very small originals, so invent fitting detail. Row 1: a blue key card, a yellow key card, a red key card (each a plastic
> access card with three dark contact holes and a notched corner), a blue skull key. Row 2: a yellow-orange skull key, a red skull
> key (the three skulls have the same shape: a small demonic skull seen from the front), a dark gray pistol magazine with brass
> rounds at the top, four red shotgun shells with brass caps standing side by side. Row 3: one olive brown rocket standing
> upright, a dark metal energy cell box with a row of green lights, a green armor vest, a blue armor vest (the two vests have the
> same shape). Style: realistic, gritty hand-painted game art, crisp silhouettes that are readable at a small size, light from the
> upper left. The background is flat pure magenta (#FF00FF) without shadows, gradients or lines. No text, no borders, no pixels, no
> blur.

## walls_test (1:1)

A test of whether walls can be made this way too. The sheets for all walls and floors have [prompts of their own](wall_prompts.md).

> Redraw this contact sheet in high definition. It shows 4 square wall textures of a 1993 sci-fi game in a grid of 2 columns and 2
> rows on a gray background. Keep every texture exactly in its place, with the same size and straight edges, and keep every panel
> line, rivet, pipe, stripe and stain where it is in the reference: each new texture has to fit exactly over the old one. Upper
> left: gray and orange-brown metal panels. Upper right: brown stained metal sheets. Lower left: a heavy gray machine door with
> hazard stripes. Lower right: a wall of technical equipment. Add real material detail: brushed and rusted metal, seams with depth,
> scratches, grime. Same colors and brightness as the reference. Flat front view without perspective, even light without
> highlights or cast shadows from outside. The left edge of each texture has to continue seamlessly at its right edge. No text, no
> frames, no pixels, no blur.
