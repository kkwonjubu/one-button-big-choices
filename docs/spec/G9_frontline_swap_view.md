# G9 - Frontline Swap: pictures, background, name tags

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G8.
This step puts the imported pictures on the plain board of G8: the two units, the hunters that
carry the hits, the moving background, name tags and the short marks of a blocked hit. The
columns, hit blocks, panels and numbers of G8 stay as they are; only what section 1 lists is
replaced. The drawing only looks at the rules state and never changes it. No code is given; names
are yours.

## 1. What replaces what

| G8 shape | Now |
|---|---|
| plain background and ground | the four background layers of section 3 |
| unit blocks | frame sheets of section 4; the block sizes (BIG 66 x 104, SMALL 40 x 64) still set where columns, ground shades and the shield line are |
| hit blocks | stay, but 70% opaque, with a hunter behind each (section 5) |
| HP columns, panels, preview marks | stay |

When a file cannot be loaded, the game goes on (as in the public game):
- a sheet or data file of one of the 12 unit and hunter clips: the whole board is drawn as in G8 (shapes
  only, plain background), never a mix;
- a background layer: only that layer is left out, and the plain colour (22,24,32) shows there;
- all four layers: the background and ground of G8 5.0 are drawn, and the warm colour, halo, ground shade,
  outline and number plate, which belong to the lit background, are left out.

## 2. Frame sheets

Files: `materials/frontline-swap/art/` (G1). A sheet (`.png`) has a data file (`.txt`) of the same
name. Data lines used here: `N` frame count; `COLS` frames per row; `CELL w h` cell size, in px of
the sheet and of the virtual screen; `ANCHOR x y` the ground point inside the cell; `STEP` how far
the planted foot goes back per frame (px; 0 for clips that stand). All other lines are notes.
- Frame k (always taken mod N) sits in row k / COLS, column k % COLS.
- To draw frame k at ground point (x, y) with scale s: the cell's top-left goes at
  (x, y) - ANCHOR x s, size CELL x s. Units use s = 1.
- Nothing is flipped: units look right, hunters look left.
- Colour: units and hunters are multiplied by (1.0, 0.93, 0.86), a faint warm light.

## 3. Background

Four layers, drawn in this order, each repeated side by side so that it covers x 0..960:
| Picture | Top y | Height | Moves with the distance |
|---|---|---|---|
| `bg8_wall.png` | 200 | 240 | x 0.45 |
| `bg8_glow.png` | 404 | 32 | does not move |
| `bg8_ground_m.png` | 440 | 100 | x 1 |
| `bg8_crease.png` | 433 | 14 | does not move |
- A picture is scaled to the given height with its own shape kept (tile widths 960, 970, 560, 970).
- 1 m walked is 40 px, so one walking step (60 mm) is 2.4 px. The ground moves left by the distance
  in px, the wall by 0.45 of it. When nobody walks, nothing moves.
- Above y 200 the plain colour (22,24,32) stays.
- The dark layer of the preview (G8 5.5) lies over these four and under everything else.

## 4. The units

The view keeps a view clock: real time in 1/60 s, running in every phase. "For n ticks" below means
view clock ticks since the event.

4.1 Which frame (the first line that fits)
| State of the unit | Clip | Frame |
|---|---|---|
| down, with L steps left (180..1) | `*_fall` | 180 - L while that is below 24; then 24 (lying) until L = 30; then 54 - L (standing up) |
| struck within the last 10 ticks | `*_hit` | ticks since |
| took a blocked big hit within the last 24 ticks | `*_brace` | ticks since, at most the last frame |
| both stand, Walking, no crossing | `*_walk` | distance / 60 mm (one frame per walking step, so the planted foot moves with the ground) |
| else | `*_stand` | view clock |
`*` is `big` or `small`. So a blocked hit shows the hit clip first and then the end of the brace
clip.

4.2 For 15 ticks after a unit was struck it is multiplied by (255,140,140) instead of the warm
colour.

4.3 Under each unit: a soft warm halo and a ground shade, drawn before the unit.
- Ground shade: three flat ellipses on top of each other, centre (x, 444), half width w, 0.72 w and
  0.45 w, half height 7, 5 and 3 px, very dark brown (6,3,3), at 39%, 45% and 51%. w = 0.55 x block
  width for a unit that stands, 0.6 x block height for one that is down.
- Halo: orange (255,128,48), faint (about 13% in the middle, falling to 0 at the edge), an ellipse
  centred 0.45 T above the ground line, half width 0.42 T + 4, half height 0.55 T + 4, with T =
  block height + 6 (down: 0.6 x block width).

4.4 Name tag under the feet of each unit that stands: a plate in the unit's colour, y 464..488, as
wide as the name + 10 px, centred on the unit; the name in black, 22 px, base line 483. In this step
the names are `BIG` and `SMALL`; G10a takes them from the word files.

4.5 The unit further left is drawn first, together with its column. There is no extra mark for "in
front": the place shows it.

## 5. The hunters

Behind every hit in view runs one hunter. Its size tells the damage: T = 185 px tall for big, 96
for medium, 58 for small (so a big one is clearly taller than BIG). Scale s = T / the cell height of
`hunter_run`, used for both hunter clips.
- Place: ground point x = left edge of the hit block + 26 + 0.30 x cell width of `hunter_run` x s.
- Clip: more than 6 steps before landing: `hunter_run`; with e = steps since it came into view
  (0..89), the frame is the whole part of e x 2.5 / (STEP x s). In the last 6 steps: `hunter_reach`,
  frame 0.
- Order for each hunter: halo and ground shade (4.3, with w = 0.22 T), outline, hunter, hit block,
  damage number. Hits are drawn nearest first.
- Outline: the same frame as a one-colour shape (255,196,130) at 90%, drawn 8 times, moved by
  (-3,0), (3,0), (0,-3), (0,3) and (-2,-2), (2,-2), (-2,2), (2,2), before the hunter itself. It
  keeps the dark hunter apart from the dark wall.
- Damage number: as in G8 5.3, with a plate behind the digits (black 60%, 3 px wider at each side
  and 2 px at top and bottom), so the digits stay clear where the outline passes.
- If one-colour drawing is not available on a device, leave out the outline and the plate; the rest
  stays.
- In Ready after the first match the hits in view stand still, so their hunters stand still too.

## 6. A blocked big hit

A yellow ring (255,217,0) around the unit that took it: centre (unit x, 380), 10 px thick, radius
from 20 to 176 px in 36 ticks, fading from full to nothing in the same time. The words come in G10a.

## 7. Acceptance checks (write the results in this part of `05.md`)

1. Load test: all 12 clips and 4 layers open; N frames fit in each sheet; every `CELL` x `COLS` is
   the sheet width.
2. A pure function gives, for a rules state, the view clock, the marks of section 4 and the two drawn unit
   places that the G8 view keeps, what to draw (clip, frame, place, scale, colour, order). Same input, same
   result. It takes the two places as they are and never puts a unit straight on its target: a test with both
   units half way through a crossing gets them drawn at the given places. Unit tests cover every row
   of 4.1, with the down clip at L = 180, 157, 156, 155, 31, 30, 29 and 1.
3. Feet, units: over 200 walking steps the walk frame goes up by exactly 1 per step and the ground
   by 2.4 px, which is the `STEP` of both walk clips.
4. Hunter pace, as numbers (a pure calculation, not a look at pixels): while both units walk, a hit moves
   (940 - shield line) / 96 px per step over the screen and the ground 2.4 px per step the same
   way, so over the ground the hunter moves 4.927 - 2.4 = 2.527 px per step with BIG in front and
   5.0625 - 2.4 = 2.6625 with SMALL. The run clip is played for 2.5 px per step. The two differ by at most
   0.2 px per step (0.027 and 0.1625). This is the even pace; the frame number is a whole number, so a
   single planted foot may be off by up to one more frame (`STEP` x s) from step to step. During a crossing the
   ground stands still and the hunter slides a little. Both are accepted, as in the public game.
5. Background: for every distance from 0 to 161 m in steps of 60 mm, each layer covers x 0..960 with
   no gap, and the two still layers do not move.
6. Sizes: the hunter heights are 185, 96 and 58; the big one is taller than the BIG cell (111).
7. Missing files, each in a temporary duplicate of the folder: one unit sheet gone -> the whole
   board is the G8 one; one layer gone -> the other three and all clips are there; all
   layers gone -> the G8 background with the clips, without outline and plate. The game starts each time.
8. A headless check writes PNGs to a temporary folder (not committed): Ready after one match; the
   preview at clocks 35, 71 and 100; Walking at clocks 60 and 1500 with the Planner; a crossing; a
   blocked hit 12 ticks after it; a unit down at L = 100; all three hit sizes in view or one picture
   for each; Over. `05.md` states that each image is non-empty, and that columns, numbers, name tags
   and panels sit inside 960 x 540.
9. The drawing never changes the rules state: the G7 reference test passes with the drawing running
   beside the autoplayers. All G8 checks pass unchanged.
10. Cumulative file list: `git ls-files` equals the list after G8 plus only the picture drawing
    source files of Frontline Swap and their tests. Existing files that may change: the G8 board
    source (to place the pictures), `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv`
    (`parts` becomes 10), the Cargo manifests and lock. Nothing of Gold Keeper changes. Standing
    checks still hold: both trailers on every commit; no `/Users/` in any committed file; Hangul
    only where the G6 checks allow it; `materials/SHA256SUMS` passes and nothing under `materials/`
    changed; the G2, G3 and G7 tests pass unchanged.

## 8. Not in this step

Words, sound (the hunter footstep too) and the result screen (G10a); the web page, stored scores, name
keypad, BEST 3 and the upright phone (G10b); the GAMES button (G11).
