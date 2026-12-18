# G19 - Frontline Swap: polish after looking at the finished game

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G18.
Looking at the finished Frontline Swap showed places where one thing hides another or is hard to make
out, and a seam in the preview clip. This step fixes them in one commit. Each fix below gives a goal and
its limits; where a place or size is not given, you choose it and write the chosen values in `05.md`. The
rules (G7) do not change, and no word changes: both word files of this game stay byte-same. Gold Keeper
does not change. No code is given; names are yours.

## 1. What this takes the place of

G8, G9, G10a and G10b stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ,
the fix holds; the lines it takes the place of are these:

| Earlier line | Fix |
|---|---|
| G8 5.5: the two light blue rings, growing and fading "again and again" | 2.1 |
| G10a 4.2: the band y 70..290, the base lines 120, 160 and 200, the space y 222..262 | 2.2 |
| G10b section 3: the name line box x 180..780, y 222..262, and `name_line` 30 px, base line 250 | 2.2 |
| G10a section 5: the sign in a match, "top at y 118" (its place in the preview stays) | 2.3 |
| G10a section 5: the row `pop_wasted` (size, left edge, base line 484) | 2.4 |
| G10a section 6: the layer over the whole screen, for the match HUD under it | 2.5 |
| G8 5.3 (a line added); G8 check 10, G9 check 8, G10a check 9: "inside 960 x 540" for a hit number | 2.6 |
| G9 section 3: the wall layer `bg8_wall.png` (a line added) | 2.7 |
| G9 2 "Units use s = 1"; G9 4.1, the walk row; G9 4.3, T of the halo; G9 checks 3 and 6 | 2.8 |

Gap, as used below: for two boxes, the space between them across and the space between them down; the
gap is the larger of the two, and a gap below 0 is an overlap. The box of a word or number is the one the
text measurement of the game gives; the box of a plate, column, band or picture is its drawn rectangle.

## 2. The fixes

### 2.1 Rings of the preview

- Goal: the pulse of the two rings follows the step within the preview loop, so that every loop shows the
  same rings at the same step, and a clip of whole loops runs on without a jump of the rings too.
- You choose how: the pulse counted from the start of each loop, or a pulse whose length divides the
  loop of 111 steps. Size, colour, thickness and the half second between the two rings stay.
- Check: a unit test gives the same rings at step k of the first and of the fifth loop, for every k. The
  capture command of G18 now says for Frontline Swap too that the drawing at the step after the last
  frame equals the first frame.

### 2.2 Start band and name line

- Goal: in the start band, the name line does not cover the number above any column, nor any column, in
  both languages.
- Limits: the gap between the name line box and every column and every number above a column is at least
  6 px. The lines of the band and the name line box do not touch each other, and the band words stay
  clear of the distance line, the time bar and the time. The word sizes of the band and of the name
  line go down by at most 4 px each. The tap area of the name line is its box, wherever the box goes.
- The band itself may still lie over the board.
- Check, in the picture program: the start band as it is in Ready after a match (both units at full
  health, so the BIG column is at its tallest), in both languages, with the name `WWWWWWWW`; below a
  limit the program ends with a failure. `05.md` gives the smallest gap.

### 2.3 The sign and `will_fall`

- Goal: in a match, the sign box ends at least 8 px above the top of `will_fall` when BIG is in front, in
  both languages.
- Limits: the sign keeps its size, look and time; it stays clear of the distance line, the time bar and
  the time. Its place in the preview does not change.
- Check, in the picture program: a blocked big hit with BIG in front and `will_fall` shown at the same
  time (a state set up for it is fine), in both languages; `05.md` gives the gap.

### 2.4 `pop_wasted`

- Goal: `pop_wasted` covers no other thing on the screen.
- Limits: its gap to every name tag, HUD word or number, column number, `will_fall`, `unit_down`, pop-up
  word and the sign box is at least 6 px, in both languages, also with the longest pop-up word that can
  show at the same time (`pop_both`, and `pop_fell` and `pop_back` with the longer unit name). Its size
  is at least 28 px. Colour and time stay.
- Check, in the picture program: `pop_wasted` together with the longest pop-up word, in both languages;
  below 6 px the program ends with a failure. `05.md` gives the smallest gap.

### 2.5 Result screen

- Goal: on the result screen, no part of the match HUD (distance, time bar, time, the count of wasted
  presses) shows through the dark layer.
- You choose how: the HUD not drawn while the result screen shows, or the layer darker where the HUD is.
  The lines of the result screen and the BEST 3 box stay as they are.
- Check, in the picture program: for each of the four result cases, in both languages, the pixels where
  the HUD would be are the same as in a picture of the same moment with the HUD left out.

### 2.6 A hit coming in at the right edge

- A hit comes into view from the right edge: until its block is fully inside x 0..960, its block and its
  damage number may be cut at x 960. The place where a hit comes into view, its pace and all numbers of
  G8 and G9 stay as they are.
- The checks that every number sits inside 960 x 540 (G8 check 10, G9 check 8, G10a check 9) count the
  damage number of a hit from the step its block is fully inside.

### 2.7 Wall

- Goal: the wall is seen as a wall at a glance; it stands out from the plain colour above it.
- Limits: in the Walking picture at clock 1500 (as G9 check 8 makes it), the mean grey over y 205..395 (the
  mean of R, G and B, 0..255) is at least 50, and at least 20 above the grey of the plain colour above the
  wall. Only the wall layer changes; you choose how (a factor on its colour is enough). The other three
  layers, the units, the hunters and the cases of a missing layer (G9 section 1) stay.
- Check: the picture program gives the mean grey in its summary and ends with a failure below a limit.

### 2.8 Units against their columns

- Goal: the units are seen as the players, not as small marks beside the columns.
- Limits: all unit clips are drawn at one scale s_u (the same for both units), feet on the ground line.
  At that scale, the height of the non-transparent part of every `*_walk` and `*_stand` frame is at least
  0.7 of the full column height of its unit (G8 5.2). The big hunter (G9 section 5) stays taller than BIG
  as drawn. The block sizes (BIG 66 x 104, SMALL 40 x 64) do not change, so the columns, the ground
  shades, the shield line and the hit places stay where they are. No unit picture covers a number or a
  word.
- Walk frame (G9 4.1): the whole part of (ground px walked) / (`STEP` x s_u), so the planted foot still
  moves with the ground.
- Halo (G9 4.3): T = the block height x s_u + 6 (down: 0.6 x block width x s_u). The ground shade keeps
  the block width.
- Checks: G9 check 3 becomes: over 200 walking steps (480 px of ground) the walk frame goes up by the whole
  part of 480 / (`STEP` x s_u), give or take one, and by at most 1 from one step to the next. G9 check 6
  becomes: the hunter heights are 185, 96 and 58, and the big one is taller than the BIG cell height x
  s_u. G9 check 4 passes with the same values and limits. A unit test gives the height share of each unit;
  the picture program gives it in its summary.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Every earlier test passes; where a fix in section 2 gives a check new words, that check passes in its
   new words. The G2, G3 and G7 tests and the G7 reference file pass unchanged.
2. Picture program, both languages: the pictures of G8 check 10, G9 check 8, G10a check 9 and G10b check 9,
   and the cases of section 2. Each picture is non-empty and fully opaque, every text sits inside
   960 x 540 (with 2.6), no two lines of the result screen touch, and the checks of section 2 hold.
   `05.md` gives the values you chose and the gaps the program found.
3. Before the commit the pictures are looked at by the team; the session waits for the word to go on.
4. Build: the Frontline Swap `.wasm` of both web sets is built again; two clean builds give the same
   bytes; no `/Users/` in it; SHA-256 and size in `05.md`. The Gold Keeper `.wasm` files stay byte-same.
   The pair check of G14 and the tests of the booth server (G15 section 7) pass.
5. Browser check (headless Chrome on a machine other than the main server, not committed), both languages:
   each Frontline Swap page opens to the preview within 10 s with no console errors; a tap starts a match;
   after it the start band shows the name line.
6. The captures are not made in this step: by G18 section 4, last line, the next step makes them again.
7. The repository check of G17 passes.
8. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G19_frontline_swap_polish.md`. Existing files that may change: the Frontline Swap game
   source and its tests (only where section 2 asks), its `.wasm` in both web sets, `README.md` (sizes,
   if it gives them), `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes 25), the Cargo
   lock. Both word files of this game, everything of Gold Keeper and everything under `materials/` stay
   byte-same.
   Standing checks still hold: both trailers on every commit; no `/Users/` in any committed file; Hangul
   only where the G17 checks allow it; all rows of `materials/SHA256SUMS` pass.
