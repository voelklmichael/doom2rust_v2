# Prompts for the contact sheets

`contact_sheets.py` makes the sheets. For each one, give the image model the sheet as the reference image and the prompt below.

- Ask for the same aspect ratio as the sheet, at the largest size the model has (2K or 4K).
- Save the result as PNG under the same name in `.private/textures/sheets/redrawn/`, e.g. `redrawn/face_1.png`.
- Start with `face_1`. When it is good, attach it as a second image for `face_2` to `face_6`, so that it stays the same man.
- A result is good if every picture is still in its place and has its size, and if the background is one flat color.
  Small shifts do not matter.

## face_1 (16:9)

Redraw this contact sheet in high definition. It shows 8 portraits of the same man, a space marine, for the status bar of a 1993 sci-fi action game, in a grid of 4 columns and 2 rows. Keep the grid exactly: every head stays in its place, with the same size, outline, head angle, gaze direction and expression as in the reference. Style: realistic, gritty hand-painted game art with lifelike skin, short light brown hair, strong jaw, hard light from above, deep shadows, saturated warm skin colors. He looks healthy, without wounds. The same person in all 8 pictures. Only heads, no neck or shoulders beyond what the reference shows. The background is flat pure green (#00FF00) without shadows, gradients or lines. No text, no borders, no pixels, no blur.

## face_2 (16:9), with the finished face_1 as second image

Redraw the first image, a contact sheet of 8 portraits, in high definition. The second image shows the same man in the finished style: use exactly his face, hair, lighting and rendering. Keep the grid of 4 columns and 2 rows of the first image exactly: every head stays in its place, with the same size, outline, head angle, gaze direction and expression. He is lightly hurt: show the scratches and the blood where the first image has them, and not more. The background is flat pure green (#00FF00) without shadows, gradients or lines. No text, no borders, no pixels, no blur.

## face_3 (16:9), with the finished face_1 as second image

Redraw the first image, a contact sheet of 8 portraits, in high definition. The second image shows the same man in the finished style: use exactly his face, hair, lighting and rendering. Keep the grid of 4 columns and 2 rows of the first image exactly: every head stays in its place, with the same size, outline, head angle, gaze direction and expression. He is hurt and has a bleeding nose and cuts: show the scratches and the blood where the first image has them, and not more. The background is flat pure green (#00FF00) without shadows, gradients or lines. No text, no borders, no pixels, no blur.

## face_4 (16:9), with the finished face_1 as second image

Redraw the first image, a contact sheet of 8 portraits, in high definition. The second image shows the same man in the finished style: use exactly his face, hair, lighting and rendering. Keep the grid of 4 columns and 2 rows of the first image exactly: every head stays in its place, with the same size, outline, head angle, gaze direction and expression. He is badly hurt, bruised, with much blood on his face and messy hair: show the scratches and the blood where the first image has them, and not more. The background is flat pure green (#00FF00) without shadows, gradients or lines. No text, no borders, no pixels, no blur.

## face_5 (16:9), with the finished face_1 as second image

Redraw the first image, a contact sheet of 8 portraits, in high definition. The second image shows the same man in the finished style: use exactly his face, hair, lighting and rendering. Keep the grid of 4 columns and 2 rows of the first image exactly: every head stays in its place, with the same size, outline, head angle, gaze direction and expression. He is almost dead: swollen, his face covered with blood, his hair hanging over his forehead: show the scratches and the blood where the first image has them, and not more. The background is flat pure green (#00FF00) without shadows, gradients or lines. No text, no borders, no pixels, no blur.

## face_6 (16:9), with the finished face_1 as second image

Redraw the first image, 2 portraits side by side, in high definition. The second image shows the same man in the finished style: use exactly his face, hair, lighting and rendering. Keep place, size, outline and head angle of both heads. Left: he is invulnerable, calm and unhurt, and his eyes glow golden without pupils. Right: he is dead, his head sunk forward, his eyes closed, his face covered with blood. The background is flat pure green (#00FF00) without shadows, gradients or lines. No text, no borders, no pixels, no blur.

## digits (4:3)

Redraw this contact sheet in high definition. It shows the glyphs of a game's status bar in a grid of 4 columns and 3 rows: 0 1 2 3 / 4 5 6 7 / 8 9 % and a minus sign. Keep the grid exactly: every glyph stays in its place, with the same size, proportions and heavy, slightly rounded shape. Style: thick embossed metal letters painted in deep blood red, with beveled edges, a soft highlight at the upper left, slight wear, and a short dark gray shadow at the lower right as in the reference. All glyphs have the same material and light. The background is flat pure green (#00FF00), also inside of the holes of 0, 4, 6, 8, 9 and %. No other text, no borders, no glow, no pixels, no blur.

## icons (4:3)

Redraw this contact sheet in high definition. It shows 12 icons of a 1993 sci-fi horror game in a grid of 4 columns and 3 rows. Keep the grid exactly: every icon stays in its place, about as large as in the reference, with the same main color. The pictures are very small originals, so invent fitting detail. Row 1: a blue key card, a yellow key card, a red key card (each a plastic access card with three dark contact holes and a notched corner), a blue skull key. Row 2: a yellow-orange skull key, a red skull key (the three skulls have the same shape: a small demonic skull seen from the front), a dark gray pistol magazine with brass rounds at the top, four red shotgun shells with brass caps standing side by side. Row 3: one olive brown rocket standing upright, a dark metal energy cell box with a row of green lights, a green armor vest, a blue armor vest (the two vests have the same shape). Style: realistic, gritty hand-painted game art, crisp silhouettes that are readable at a small size, light from the upper left. The background is flat pure magenta (#FF00FF) without shadows, gradients or lines. No text, no borders, no pixels, no blur.

## bar (1:1)

Redraw this contact sheet in high definition. It shows the status bar of a 1993 sci-fi action game, cut into three pieces that lie below each other on a gray background. Keep every piece exactly in its place, with the same size and straight edges, and keep every panel, groove, frame and letter where it is in the reference: the pieces are joined again later, so their left and right ends have to match in material and brightness. Material: heavy dark gray cast metal plates with a rough, stained, scratched surface, beveled edges with a fine highlight at the top and left, and deep grooves between the plates. The words are embossed light gray metal letters in the same blocky shapes and the same places: AMMO and HEALTH on the first piece, ARMS and ARMOR on the second piece, BULL, SHEL, RCKT and CELL below each other on the third piece, each followed by a thin slash further right. The second piece has six small recessed square buttons without numbers, and a plain, very dark, empty recess in the middle. The third piece has three small recessed square slots at its left end. Leave all plates, buttons and slots empty. Same brightness as the reference, flat front view without perspective. No other text, no icons, no pixels, no blur.

## small_digits (4:3)

Redraw this contact sheet in high definition. It shows the ten digits of a small game font in a grid of 4 columns and 3 rows: 0 1 2 3 / 4 5 6 7 / 8 9 and two empty cells. The pictures are very small originals of 4 by 6 pixels, so some digits are hard to recognize; draw each as a clear, blocky, narrow digit. Keep the grid exactly: every digit stays in its place, with the same height, width and thick strokes. Style: flat bright yellow (#FFFF73) with a slightly beveled edge, and a hard dark red-brown shadow at the lower right as in the reference. The background is flat pure green (#00FF00), also inside of the holes of 0, 4, 6, 8 and 9. No other text, no borders, no glow, no pixels, no blur.

## font (1:1)

Redraw this contact sheet in high definition. It shows the 63 characters of a game font in a grid of 8 columns and 8 rows, in the order of ASCII; the last cell is empty. The rows are: ! " # $ % & ' ( / ) * + , - . / 0 / 1 2 3 4 5 6 7 8 / 9 : ; < = > ? @ / A B C D E F G H / I J K L M N O P / Q R S T U V W X / Y Z [ \ ] ^ _. The asterisk and the plus are drawn as small diamonds; keep them so. Keep the grid exactly: every character stays in its place, with the same size, proportions and heavy, wide, slightly rounded shape. Style: bright red letters with a thin dark red outline and a slight bevel, all with the same material and light, readable at a small size. The background is flat pure green (#00FF00), also inside of the holes of the letters. No other text, no borders, no shadows, no glow, no pixels, no blur.

## things_1 (4:3)

Redraw this contact sheet in high definition. It shows 12 separate objects of a 1993 sci-fi horror action game in a grid of 4 columns and 3 rows. Keep the grid exactly: every object stays in its place, with the same size, outline, proportions, viewing angle and colors as in the reference. First row: a glowing deep blue sphere with a screaming face with bright eyes in it; a dark green sphere with a skull-like face with red eyes in it; a black medical case with a red cross on the lid; an empty light gray protective suit that is open at the neck, with orange cuffs and olive green boots. Second row: gray metal night vision goggles with two glowing red lenses and a small blue light between them; an olive green handheld computer with a round green radar screen and a red button; a worn gray-green metal drum with rust, three ribs and glowing green slime at its open top; a black metal floor lamp with a glowing yellow ring near its top and a flared gray base with rings. Third row: a short black candle with a small flame on a flat black holder; a tall black cylindrical column of machinery with bright gray electronics behind thin bars; a burnt gray dead tree stump with a brown wound; a thick green marble column with carved bands. Style: realistic, detailed hand-painted game art with real materials, light from the upper left, deep shadows. The background is flat pure magenta (#FF00FF) without shadows, reflections, gradients or lines; no object contains magenta. No text, no borders, no pixels, no blur.

## things_2 (4:3)

Redraw this contact sheet in high definition. It shows 12 separate objects of a 1993 sci-fi horror action game in a grid of 4 columns and 3 rows. Keep the grid exactly: every object stays in its place, with the same size, outline, proportions, viewing angle and colors as in the reference. First row: a glass sphere like an eye with rings from the outside to the inside in red, purple, blue and black, and a red glowing center; a golden candelabra with a twisted stem, three black candles and small skulls at its foot; a tall thin black iron torch with a red fire and a copper foot of small skulls; a short wooden torch with a large red and yellow fire. Second row: a tall thin black iron torch with a blue fire and a copper foot; a black burning oil drum with yellow flames; a large twisted brown leafless tree; a brown pointed heap of rock like a stalagmite. Third row: a thick red marble column with carved bands; three burning skulls that float above a fire; a short red marble column with a skull on top; a gray pointed stalagmite. Style: realistic, detailed hand-painted game art with real materials, light from the upper left, deep shadows. The background is flat pure green (#00FF00) without shadows, reflections, gradients or lines; no object contains pure green. No text, no borders, no pixels, no blur.

## walls_test (1:1)

A test of whether walls can be made this way too. The sheets for all walls and floors have [prompts of their own](wall_prompts.md).

Redraw this contact sheet in high definition. It shows 4 square wall textures of a 1993 sci-fi game in a grid of 2 columns and 2 rows on a gray background. Keep every texture exactly in its place, with the same size and straight edges, and keep every panel line, rivet, pipe, stripe and stain where it is in the reference: each new texture has to fit exactly over the old one. Upper left: gray and orange-brown metal panels. Upper right: brown stained metal sheets. Lower left: a heavy gray machine door with hazard stripes. Lower right: a wall of technical equipment. Add real material detail: brushed and rusted metal, seams with depth, scratches, grime. Same colors and brightness as the reference. Flat front view without perspective, even light without highlights or cast shadows from outside. The left edge of each texture has to continue seamlessly at its right edge. No text, no frames, no pixels, no blur.
