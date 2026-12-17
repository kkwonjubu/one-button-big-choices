# G4 - Gold Keeper: the play view

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G3.
This step draws one match from the state of the G2 rules: the world picture, the scout, the
hunter, the warning signs and the panels around them. The drawing only looks at the rules state;
it never changes it. No code is given; names are yours. Words on screen come in G5 - here,
every label is a placeholder of the same size and place.

## 1. Screen and world

- Virtual screen 1280 x 720. The window shows it scaled by min(width/1280, height/720) and
  centred (bars on the long side). Every number below is in virtual screen px unless it says
  "world".
- World px: the background picture `materials/gold-keeper/art/bg.png` covers the world
  rectangle x -297.1, y 6.667, width 2514.3, height 2514.3 x 1344 / 3168.
- View: fixed. The world point (419, 133) sits at the top-left of the screen, and world px map
  to screen px by K = 0.766 exactly (close to 1.15 x 1280 / 1920 = 0.7667; use 0.766 - the
  sheets were made for it). An optional zoom factor z (1.0 = none)
  scales around the screen centre (640, 360); section 6 uses it.
- The scout's camp spot S is world (1050, 700).

1.1 Time and presses in the window (as in the public game)
- The rules move in ticks of 1/60 s. Real time is gathered; each full 1/60 s becomes one tick and
  what is left over waits for the next frame. One frame adds at most 0.1 s; time above that is
  dropped, so a stall never makes the match jump ahead.
- A press is the Space key going down, the left mouse button going down, or a finger touching
  down, anywhere in the window. A held key does not repeat; one touch is one press.
- A press is kept until the next tick takes it, so a press in a frame without a tick is not lost.
  A tick takes at most one press: two presses before the same tick count as one.

## 2. Frame sheets (from G1 materials)

Each character clip is a frame sheet (`.png`) with a data file (`.txt`) of the same name.
- Data lines: `N` frame count; `COLS` frames per row; `CELL w h` cell size in sheet px;
  `CROP x y` the top-left of the cell in render px; `BAKE` render px -> sheet px; `BOARD` render
  px -> world px; `F STEP dx dy` body shift per frame (render px); `F ORIGIN x y` ground origin
  (render px); `F PUSH a->b dx dy` per-frame shift for stop clips; frame lines `F <frame> ...` hold per-frame points: in the 5 scout data
  files 11 numbers (frame, both ankles, both ground points with their lift in m) - the foot
  points used by section 8; in the 4 hunter data files 5 numbers (frame and two points), which
  this view does not use. Lines starting with
  other words (for example `SRC`) are notes; ignore them. Any line may end with a `#` note.
- Frame k sits in row k / COLS, column k % COLS.
- To draw frame k with its ground origin at world point A: the cell's top-left goes at
  view(A) + (CROP - ORIGIN) x BAKE x z, size CELL x z. Flipped frames turn around A (left-right), and when a clip is drawn flipped its `F STEP` and
  `F PUSH` shifts are summed with x negated, so a flipped run moves right with its feet planted.
- Defaults when a data file has no `F STEP` / `F ORIGIN`:
  - scout clips: origin (384, 584.03), step of the run clip (-5.741, 0.989);
  - hunter clips: origin (512, 825.8), step (-9.708, 1.666).
- Board scale: scout 0.8, hunter 0.6624 (also in the data files).
- Hunter marks: for each hunter frame, find in the cell (a) the eye slit = centre of the red
  pixels in the top 30% of the cell, and (b) the lantern glass = centre of the bright orange
  pixels, if any. Find them once at load.
- Test: a load test opens all 9 Gold Keeper clips and checks N, COLS and that N frames fit in
  the sheet.

## 3. The scout

The scout faces right: all scout frames are drawn flipped left-right.
| Phase | Clip and frame | Place |
|---|---|---|
| Ready, Over | idle, frame = clock % N | camp spot (section 3.1) |
| Outbound (60 ticks) | run clip at 3 frames per tick for ticks 0..47, then the 12 stop frames | runs in from the left edge of the screen and stops at S (3.2 says how much of the scout shows at tick 0); the feet stay on the ground: body shift = sum of the clip's steps x board scale |
| Camp, before the warning | pick clip then idle clip, looping by the camp timer | camp spot |
| Camp, after the warning | look clip (12 frames) from the warning tick, holding the last frame | camp spot |
| Recall | last stop frame | camp spot |
| Homeward | last stop frame, fading out over the first 18 ticks | camp spot |
| Lost | last stop frame, red glow fading over 24 ticks, scout fading out from tick 6 to 30 | camp spot |

3.1 Camp spot: the ground origin of the standing clips is shifted so that the middle of the two
feet of the last stop frame and of the first idle frame meet (no jump between them).
3.2 During Outbound the view starts shifted right by 127 world px and eases back to 0 by the end
(shift = 127 x (1 - u)^2, u = tick / 59), so the scout comes in at the left edge. At tick 0 the ground
origin of the scout is off the screen, left of x 0, and at most 20 screen px of the cell reach into the screen
(a part of the head may show). 127 is the most the background allows:
with 128 the right side of the screen would pass the right side of the picture. So at every tick of the
shift the whole screen lies inside the background rectangle of section 1; a test checks this and the two
limits of tick 0.
3.3 A soft dark ellipse lies under each character (150 x 48 x board scale x K, 30% black).

## 4. The hunter

- Comes from one fixed direction: along the hunter step (-9.708, 1.666), that is from the right.
  The direction angle in the sortie plan (G2 section 4) is not used by this view.
- Pace: the length of that step x hunter board scale, world px per tick.
- Stop point: S minus the direction x 383 world px (the hand reaches the scout's head).
- t = ticks since the warning, T = approach ticks of the sortie:
  - t < T - 10: run clip, frame (t - T + 2) mod 64 (always 0..63), place = stop point -
    direction x pace x (T - t);
  - T - 10 <= t < T: the 10 stop frames, same place rule;
  - T <= t < T + 6: reach clip, frame 0, at the stop point;
  - after that: the "lost" clip (arm down), frame t - T - 6, up to its last frame.
- Shown from the warning tick in Camp and Recall; during Homeward it keeps coming to the empty
  spot (drawing only); during Lost it stays at the stop point and fades out in the last 24 ticks.
- It fades in over its first 9 ticks on screen.
- Lantern and eyes (additive glow): a lantern pool on the ground 40 px below the lantern glass,
  200 x 70 (x board scale x K), with a soft dark ring 1.15 times its size around it; the lantern
  glass glows 70 x 70; the eye slit glows red 60 x 26 with a small bright core 20 x 9. As the
  hunter gets within 700 world px of its stop point, the pool and glass turn from orange to red
  and grow up to 1.3 times, the eyes up to 1.5 times. These change only with distance: no flash,
  no blink, no one-off sound.

## 5. Warning signs (always on)

From the warning tick until the scout leaves the camp:
- Red edge: a band on all four screen edges (256 px wide at left and right, 144 px at top and
  bottom), strongest at the edge and clear inside. Its strength = danger x (0.6 + 0.4 x pulse) x
  0.55, where danger = smoothstep(0.15, 1, hunter progress) x warning strength, and the pulse is
  a cos^2 wave whose period shrinks from 0.8 s to 0.4 s as danger rises. The pulse phase moves
  with the match clock, not the frame clock.
- Ground arc: a red arc on the ground around the scout, facing the hunter, 64 degrees wide,
  radius (46 + 230 x (1 - progress)) x 1.5 world px (flattened to 0.42 in height), 9 px thick,
  85% x warning strength.
- The scout turns its head (look clip, section 3).
- The map (section 7) shows a red dot closing in.

## 6. Moments

- Recall (30 ticks): a cyan column of light rises behind the scout, growing with the Recall
  progress; a cyan bar under the bank button fills in the same time.
- Homeward, first 18 ticks: a cyan flash and a ring that spreads out from the scout's feet.
- Lost: the picture holds still for 6 ticks with a zoom of 1.06 that eases back to 1.0, the hunter
  in its reach pose and the scout lit red.
- Near miss: if, during Homeward, the hunter reaches the empty spot and it would have arrived 12
  ticks or less after the Recall ended, hold the picture for 6 ticks the same way.
- Holds are drawing only. They happen only in phases where a press has no effect on play
  (Lost, Homeward): a press there still goes to the rules and still counts as a wasted press
  (G2 section 3); only the picture holds while the rules keep running.

## 7. Panels

| Panel | Place and look |
|---|---|
| Kept gold | a flat hexagon centred (640, 59), 296 x 86, dark teal fill, thin cyan edge; a label above (22 px) and the score below it (56 px gold). When the score rises, the number grows by 24% and settles in 0.5 s |
| Time left | a 300 x 6 bar under the hexagon at y 110, light blue fill on a faint white track, shrinking over the 45 s; the time as m:ss right-aligned 12 px left of the bar (22 px); in the last 10 s the time is 34 px and blinks white / orange every 0.25 s (never red - red is the warning). Not shown on the result screen |
| Carried gold | "+N" (60 px) above the scout's head with a stack of coins at its left (one coin per 10 gold, 1 to 14 coins); during Homeward both fly to the bottom edge of the kept-gold hexagon, shrinking to half and fading, and vanish when the gold is kept |
| Bank button | x 24, y 552, 399 x 144, dark teal with a cyan edge, lit cyan during Recall and the first 24 ticks of Homeward; a big label (54 px) and a small key hint (16 px) under it. A click or tap anywhere counts as the press |
| Map | a framed box x 1018..1258, y 430..698 with a small label at the top; inside, a circular map with centre (1138, 578) and radius 110 (its edge 32 px from the screen's right and bottom edges, 10 px inside the box): the base as a small cyan hexagon (radius 13) at centre + (-57, 47), the camp as a dark red circle (radius 35) at centre + (37, -30), a wavy dotted path between them, the scout as a white dot moving along the path by phase, and after the warning a red dot coming from the hunter's side toward the scout (52 px away at the warning, 0 at arrival) with a pulsing red ring |
| Camp spot | a gold ellipse on the ground at S (260 x 86 world px x K), 4 px edge, faint gold fill - "where gold piles up" (red is kept for the hunter's side only) |

## 8. Acceptance checks (write the results in this part of `05.md`)

1. A pure function gives, for any rules state, the drawing state of that tick (clips, frames,
   places, fades, glows, warning numbers). Same state -> same result. Unit tests cover each
   phase row of sections 3 and 4. The hunter run frame is (t - T + 2) mod 64 (G5 times the
   footstep sound by it).
2. Foot test, inside one clip: over the 60 Outbound ticks and over Camp loops, a scout foot that
   is planted (lift 0) in two following frames of the same clip moves by at most 1 world px
   between them (use the foot points of the scout data files).
3. Joint test, between clips: the camp spot of section 3.1 puts the centre of the two feet of
   the last stop frame and of the first idle frame within 1 world px. Each single foot may still
   differ at that switch; write each foot's left-over distance (world px) in this part of
   `05.md` - no limit is set for it here.
4. Hunter test: at t = T the hunter is exactly at its stop point; before that its distance to the
   stop point falls by the same amount every tick.
5. A headless check draws ticks 0, 70, warning + 30, arrival - 1, and the first tick of each
   phase for the default seed with the Ideal and LateThenIdeal autoplayers, writes PNGs to a
   temporary folder (not committed) and states in `05.md` that each image is non-empty and that
   the panels sit inside 1280 x 720.
   "Headless", here and for every native picture, texture or capture check in later specs, means: it runs to its
   end without a hand on it. The engine cannot draw without a window, so one window without sound may open for a
   short time on the build machine, and it closes by itself. If no window can be opened there, the session stops
   before the commit and says so; the check is not skipped. "Headless Chrome" in the browser checks keeps its
   plain meaning: no window at all.
6. The drawing never changes the rules state: the G3 reference test still passes with the
   drawing running beside the autoplayers.
6a. Pacing (unit tests of the part that turns real time into ticks, without a window): frames of
   1/60, 1/30 and 1/144 s give 2700 ticks within one frame of 45 s; one frame of 2 s gives 6 ticks
   and nothing is saved up; a press in a frame without a tick reaches the next tick; two presses
   before one tick are one press.
7. Cumulative file list: `git ls-files` equals the list after G3 plus only the drawing source
   files, their tests and any Cargo changes they need (the engine crate). Existing files that
   may change: `README.md` (one line under "Run it"), `docs/air-sessions/05.md` (this part),
   `docs/SESSIONS.csv` (`parts` becomes 5), the Cargo manifest and lock. Standing checks still
   hold: both trailers on every commit; no `/Users/` in any committed file; Hangul only under
   `materials/` and `docs/spec/`; `materials/SHA256SUMS` passes and nothing under `materials/`
   changed; the G2 and G3 tests pass unchanged.

## 9. Not in this step

Words, fonts, start screen, preview match, result screen, sound, scoreboard, web build. Those
come in G5 and later.
