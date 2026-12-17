# G8 - Frontline Swap: the running match, input and the plain board

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G7.
This step makes the second game playable in a window: the match clock, the one button, the order
of presses, the preview before the first match, and a plain board drawn with simple shapes and
digits. Pictures come in G9, words and sound in G10a. The rules of G7 do not change. No code is
given; names are yours.

## 1. Screen

- Virtual screen 960 x 540, scaled by min(width/960, height/540) and centred; black bars fill
  what is left. All numbers below are virtual px. The native window opens at 960 x 540.
- The ground line is y 440. The front place is x 420, the back place x 300.

## 2. From real time to steps

- The rules move in steps of 1/60 s. Real time is gathered, and each full 1/60 s becomes one
  step; what is left over waits for the next frame.
- One frame adds at most 0.1 s (6 steps). Time above that is dropped. (An intended difference: the
  public game kept all of it and ran up to 5 steps in every frame until none was left, so after
  a stall the match ran up to 5 times too quickly and the player could not answer the hits.)
- Outside the Walking phase no time is gathered, and what was left over is set to 0.
- When the match ends, the steps left in that frame are dropped.
- The same presses at the same clocks give the same match at any frame length: the rules see only
  steps and presses.

## 3. The one button

- A press is: the Space key going down, or the left mouse button going down, or a finger touching
  down, anywhere in the window (the bars too). A key held down does not repeat; letting go does
  nothing. One touch is one press, not a touch press plus a mouse press.
- In one frame Space gives at most one press, and mouse and touch together give at most one. If
  both come in one frame, they are two presses.
- The presses of a frame are handled before its steps, one by one. Each is handled by the phase it
  finds:
  | Phase | What the press does |
  |---|---|
  | Ready | starts the match (G7 section 3: it is also the first swap) |
  | Walking | a G7 press: a swap, or a wasted press while a unit is down |
  | Over, less than 1.5 s after the end | nothing |
  | Over, 1.5 s or later | goes to Ready with a new match of the same seed; it starts nothing and is not counted |
- The 1.5 s are real time, counted from the frame in which the match ended.
- Keys and taps of later steps (name keypad, GAMES button) take their press away before this table
  sees it.

## 4. The preview (before the first match only)

Until the first start press after the game is opened, the Ready screen shows a short preview
instead of the still board. After that, Ready shows the real match standing still.
- The preview is its own rules instance. It never touches the real match, its seed or its
  counts, and it makes no sound. The rules part offers a way to set up such a match by hand.
- Set-up: clock 30, phase Walking, both at full HP, SMALL in front, no crossing, and one single
  hit in the whole list: a big one landing at clock 96. So the hit is in view from the first frame.
- It is pressed once by itself, before the step at clock 71 (25 steps before the hit lands). BIG
  comes to the front, the crossing ends in time, BIG takes the hit and stands (HP 1200 -> 820).
- When its clock reaches 141 it starts again from the set-up: one loop is 111 steps (1.85 s).
- It uses the pacing of section 2. The start press of the real match ends it.

## 5. The plain board

Drawn from the rules state; the drawing never changes the rules.

5.0 Background
- Plain dark (22,24,32); the ground, y 440..540, (38,42,54). On the ground at y 458 a row of dashes
  34 x 4, (60,66,82), one every 80 px, moving left by 40 px per metre walked, so standing still and
  walking look different.

5.1 Units
- BIG is a block 66 wide and 104 high, blue (70,140,230). SMALL is a block 40 wide and 64 high,
  orange (240,160,60), with a circle of radius 13 as its head, its centre 12 above the block. They
  differ in shape, not only in colour. Both stand on the ground line, centred on their x.
- The front unit's place is x 420, the other's x 300. Each step a unit moves toward its place by
  45% of what is left, or 25% while a crossing is on. These drawn places belong to the view and
  move once per rules step, so they look the same at any frame length. (An intended difference: the
  public game moved them once per screen frame, so on a 120 Hz screen the two changed places in half
  the time.) In Over there are no steps, so the places stay as they were at the last one. A new match starts with both
  units exactly at their places.
- A unit that is down lies flat: a grey block as wide as its height and half as high as its width.

5.2 HP columns (the heart of the game: compare lengths, not numbers)
- Scale: 0.15 px per tenth of HP, so 1.5 px per HP. The same scale is used for hits (5.3).
- Beside each unit on its left: a column 30 wide, its right edge 10 px left of the block's left
  edge, standing on the ground line. Full height is the unit's full HP: BIG 180 px, SMALL 120 px.
  Dark back (50,50,60), filled from the ground up to the HP now in the unit's colour, white edge
  2 px. The column stays with the unit when it moves and when it is down.
- The HP as a whole number above the column, centred, 18 px, light grey, base line 6 px above the
  column's top. HP in tenths is shown as the next whole number up (1195 -> 120).
- The share of the nearest hit: the top part of the fill, as high as that hit's damage (at most
  the fill), is marked on each standing unit, except in Over:
  - on the front unit: white at 59%; or, if the hit would make it fall, red and dark red
    (120,0,0) in turn, 0.4 s each;
  - on the unit behind: white at 28%; or, if the hit would make it fall, red at 40%.
  So the player sees before the hit which of the two should stand in front.

5.3 Hits in view
- Each hit in view is a block 26 wide, as high as its damage on the scale of 5.2 (small 9 px,
  medium 24 px, big 57 px), standing on the ground line. Small is yellow (230,210,80), medium
  orange (240,140,50), big red (235,60,60).
- Its left edge runs evenly from x 940 (96 steps before landing) to the shield line (0 steps). The
  shield line is 14 px right of the front unit's block when that unit stands at its place: x 467
  for BIG, 454 for SMALL. It changes at the swap, at once.
- The damage as a whole number (6, 16, 38), white, 22 px, left edge 1 px right of the block's left
  edge, base line 6 px above the block.

5.4 Panels
- Distance so far, in metres with one decimal (to the nearest tenth), 30 px white, left edge 24, base
  line 36.
- Time left: a 300 x 6 bar at (24, 46), light blue (110,200,255) on a faint white track, shrinking
  over the 45 s. The time as m:ss, part seconds counted as a whole one, left edge x 336,
  22 px, base line 55. In the last 10 s of Walking it is 34 px, base line 60, and changes between
  white and orange every 0.25 s.
- The swap button: box x 736..936, y 442..528, light blue at 16% with a 3 px light blue edge. Right
  half: two white arrows, one above the other, the upper to the right, the lower to the left
  (x 852..920, y 466 and y 490). The left half and the lowest 20 px are kept free for the words of
  G10a. The button only shows where to tap; a tap anywhere is the same press.
- All digits use the font and the text rules of G5 section 3 (one imported font; all sizes baked
  once while loading, with the steps of the ladder this game needs added there).

5.5 During the preview
- A layer of 40% black over the background and the ground only; units, columns, the hit and the
  button stay at full light. Distance and time are not drawn.
- A finger mark on the top edge of the button, centre (836, 444): a white dot with a thin dark
  ring. It is 28 px wide until 6 steps before the preview press, 20 px from there until 10 steps
  after it, then 26 px. It is drawn until clock 101 and not after that.
- Around the button's centre (836, 485): two light blue rings, 5 px thick, half a second apart,
  each growing from radius 70 to 90 and fading out in 1 s, again and again. The hit is drawn over
  the rings and the button, the finger mark over everything.

## 6. Acceptance checks (write the results in this part of `05.md`)

The match control of sections 2 to 4 is a pure part: it takes the real time of a frame and the
presses of that frame, and it needs no window. Checks 1 to 7 are unit tests on it.
1. Pacing: a match fed with frames of 1/60, 1/30 and 1/144 s ends after 2700 steps, within one
   frame of 45 s. One frame of 2 s gives exactly 6 steps, and the next frame of 1/60 s gives at
   most 2 (nothing was saved up).
2. Same presses, same match, three tests:
   a. The Planner presses of the default seed, given to the rules directly step by step (not through
      the window input), and the same presses through the match control with frames of one step each:
      same distance, falls, counts and HP.
   b. A press list that uses even clocks only (at least 12 presses, some in a crossing and some while
      a unit is down), through the match control with frames of one step and with frames of two steps:
      the same result both times, and the same as the rules alone with that list.
   c. Frames of 1/144 s, where a press need not fall on a step: each press enters at the next step,
      none is lost or doubled, and the rules alone with presses at the clocks where they entered give
      the same result.
3. Press order: two presses in one frame in Walking with both standing -> swaps + 2 and the same
   front unit; Space and a tap in one frame in Ready -> the match starts and swaps is 2, front
   SMALL, crossing 18, clock 0 before that frame's steps. A press is handled before the steps of
   its frame: one test where the hit lands in the first step of the frame.
4. Over: a press at 1.4 s does nothing; a press at 1.5 s gives Ready with the same seed, full HP,
   SMALL in front, counts 0; it is in no count. A second press in that same frame starts the match.
5. Held Space and a held finger give one press. One touch gives one press.
6. Preview: over 5 loops BIG takes the hit in front with no crossing on and stands with 820 every
   time, no unit falls, one loop is 111 steps, and the real match state is byte-same before and
   after. After the first start press no preview runs any more, also after later matches.
7. The preview set-up cannot come from the normal start of a match: the G7 tests and the G7
   reference file pass unchanged.
8. Board numbers (unit tests of a pure function from rules state to shapes): column heights 180
   and 120 at full HP; hit heights 9, 24, 57; the left edge of a hit at 96, 48 and 0 steps before
   landing for each front unit; the share marks for "stands" and "falls" on both units; HP 1 tenth
   shows "1", 0 shows "0", 1195 shows "120".
9. Hit and column agree: for every hit size and every HP from 1 to full, the mark on the front
   unit is the "falls" one exactly when landing that hit in the rules makes the unit fall.
10. A headless check writes PNGs to a temporary folder (not committed): Ready after one match, the
    preview at clocks 35, 71 and 100, Walking at clocks 60 and 1500 of the default seed with the
    Planner, one step with a unit down, and Over. `05.md` states that each image is non-empty and
    that every panel, column and number sits inside 960 x 540.
    Every PNG is fully opaque, as G6 10.4 says: just before a picture is written, its alpha values are
    all set to 255 and its colour values stay as they are. This holds for every later picture of this
    game too (G9, G10a, G10b, G11).
11. Cumulative file list: `git ls-files` equals the list after G7 plus only the window, match
    control and board source files of Frontline Swap and their tests. Existing files that may
    change: the G7 rules source only to add the hand set-up of section 4 (no rule changes),
    `README.md` (one line under "Run it"), `docs/air-sessions/05.md` (this part),
    `docs/SESSIONS.csv` (`parts` becomes 9), the Cargo manifests and lock. Nothing of Gold Keeper
    changes. Standing checks still hold: both trailers on every commit; no `/Users/` in any
    committed file; Hangul only where the G6 checks allow it; `materials/SHA256SUMS` passes and
    nothing under `materials/` changed; the G2, G3 and G7 tests pass unchanged.

## 7. Not in this step

Pictures, background layers, name tags, rings and flashes (G9); words, sound and the result screen
(G10a); name keypad, stored scores, BEST 3, upright phone and the web page of this game (G10b); the
GAMES button and the idle return to the menu (G11).
