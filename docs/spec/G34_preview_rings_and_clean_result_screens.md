# G34 - The preview rings leave the button's words free; result screens show no parts of the match

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05).
Four fixes to what the screen shows, in one commit. In the preview of Frontline Swap, the two rings that say
"press here" run through the word `SWAP` and its arrows, so the word is harder to see. On its result screen, the
two HP columns show faintly through the dark layer, behind the BEST 3 box and the lines under it. On the result
screen of Gold Keeper, the kept gold stands twice, one above the other, and the BANK button and the map of the
ended match are still there. In a match of Frontline Swap, when SMALL falls, the red words over its column run into
the column of BIG. Each fix gives a goal and its limits; where a place or size is not given, you choose
it and write the chosen values in `05.md`. The rules do not change and no word changes. No code is given; names
are yours.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line | Fix |
|---|---|
| G8 5.5: the two rings "around the button's centre (836, 485)", "growing from radius 70 to 90" | 2.1 |
| G19 2.1: "Size, colour, thickness and the half second between the two rings stay", for the size | 2.1 |
| G22 2.2: "Still drawn under the layer", for the columns; G24 2.2, the columns in its limits | 2.2 |
| G5 section 6: "The G4 world stays drawn behind the box; the time-left bar is not shown", for the panels of G4 section 7 | 2.3 |
| G10a, the row `unit_down`: "left edge = the unit's x - half its block width - 26", for SMALL only | 2.4 |
| The README as the commit before this one has it, row "The two games": the parts it names, and the SHA-256 values of the four game `.wasm` files | 2.5 |

## 2. The fixes

### 2.1 Frontline Swap: the rings of the preview

- Goal: the words and arrows of the SWAP button are as clear in the preview as they are in a match, and the rings
  still show where to press.
- Limits:
  - No part of a ring lies in the box of `btn_swap`, of `btn_hint` or of the two arrows, each box grown by 4 px on
    every side.
  - Two rings, light blue, half a second apart, each growing and fading out, stay. Their place, size and form
    are yours. The rings of step k are the same in every loop (G19 2.1).
  - At no step of the loop does a ring touch a unit as drawn, a column, the number above it, a name tag or a word
    outside the button. The rings may run over the yellow frame and past the edge of the screen, as they do today.
  - A hit, its number and its hunter move past the button. They are drawn over the rings as today (G8 5.5) and are
    not among the things of the line before.
  - The button, its words, the finger mark and the ticks at which they show stay as they are.
- Check, both languages, at every step of one whole preview loop. The picture program compares pixels; a test,
  which opens no window, takes the places and sizes that the game draws with:
  - in the picture program, inside those grown boxes the picture is the same as one with the rings left out; in the
    test, no part of a ring lies in them;
  - in the test, no ring, with its full thickness, touches a unit as drawn, a column, the number above it, a name
    tag or a word outside the button; `05.md` gives the smallest gap and its step. The same check fails for a ring
    put through a name tag and for one put through a unit, both made for the test only;
  - in the picture program, the rings can be seen: outside the button's box, count the pixels that differ by 40 or
    more in one colour channel from the picture with the rings left out. At the step where this count is lowest, it
    is at least as high as the lowest count at the commit before this one, measured in the same way. `05.md` gives
    both counts and their steps.

### 2.2 Frontline Swap: the columns on the result screen

- Goal: nothing with a hard edge stands behind the lines of the result screen and the BEST 3 box. One still sees
  faintly where the match ended.
- Not drawn while the result screen shows, beside what G22 2.2 and G24 2.2 name: the two HP columns (back, fill,
  marks and edge). Still drawn under the layer: the background, the units and the hunters.
- Limits: the layer, the lines of the result screen and the BEST 3 box stay as they are. In a match, in the
  preview and on the start band the columns stay as they are.
- Check, in the picture program and in a test, both languages: the check of G22 2.2, at its four result cases and
  at the moment that G24 2.2 asks for, looks at the columns too. The test, which opens no window, looks at what is
  drawn. In the picture program the pixels where the columns would be
  are the same as in a picture of the same moment with them left out. They are not all the same as in a
  picture with them drawn under the layer; this shows that the check can see them.

### 2.3 Gold Keeper: the panels on the result screen

- Goal: once the match is over, the kept gold stands on the screen once, in the result box, and nothing asks for a
  press that does nothing any more.
- Not drawn while the result screen shows, also when the name keypad lies over it: the kept-gold hexagon with its
  label and number, the BANK button with its word, key hint and filling bar, and the map with all that is on it (box,
  label, circle, path, dots and pulse). The time-left bar stays away, as today.
- Limits: the world, the scout and the gold ellipse of the camp stay drawn as they are. The result box,
  its lines, the BEST 3 box and the GAMES button keep their places, sizes and colours. In a match, in the preview
  and on the start box the panels stay as they are. A press or tap on the result screen does what it does today,
  wherever the tap lands.
- Check, both languages:
  - in the picture program, at every result screen it already draws, the pixels where the panels would be are the same
    as in a picture of the same moment with them left out. They are not all the same as in a picture with them
    drawn; this shows that the check can see them. No new picture is asked for;
  - in a test, which opens no window, none of these is among what the result screen draws, with the name keypad over
    it and without; the result box still holds `res_title` and the score once each, and in the last tick before the
    end all the panels are drawn.

### 2.4 Frontline Swap: the words over SMALL while it is down

- Goal: while SMALL is down, `unit_down` over its column is clear at every step, and one sees whose words they are.
- Two boxes overlap when they share an area; boxes that only share an edge (to within 0.01 px) do not. The box of the
  words is that of their letters as drawn. At every step at which `unit_down` of SMALL is drawn, its box:
  - does not overlap the column of BIG, the number above that column, or any other word, number, name tag or sign;
  - lies whole on the screen;
  - overlaps the column of SMALL from left to right, or shares an edge with it in that direction.
  This holds too while the two change places, and while both are down.
- Limits: the size, colour, words and height of `unit_down` stay, and so do the time it shows, the columns, how the
  units move, `unit_down` of BIG and `will_fall`. While both columns stand still (each moves by less than 0.1 px in a
  step), the words move by less than 2 px in a step, also when the number of seconds changes.
- Check, in a test, which opens no window, both languages: whole matches on the default seed and on seeds 1 to 60, by
  each of the five autoplayers. Steps at which SMALL is not down need not be drawn. At every step at which it is, the
  places and sizes that the game draws with meet the three lines and
  the last limit above. `05.md` gives the number of steps looked at, how many of them are in a change of places and
  how many have both units down (neither may be 0), the smallest gap to the column of BIG while both columns stand
  still, the farthest the words move in one step, and the time the test takes without optimisation. The same check
  fails with the words put back at the place of G10a.
- New pictures, not committed, both languages, from the match on the default seed in which nobody presses after the
  start: the step before SMALL first falls in front and the 12 steps after it, one picture for each step. And one
  picture from the match of SlowMash on the default seed, at the middle step of the longest time with both units down.
  They show the team whether the words seem to jump.

### 2.5 The README

- In the table "What was made in JetBrains Air", the row "The two games" names this part too.
- The SHA-256 values of the four game `.wasm` files are brought up to date. Nothing else changes.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Every earlier test passes; where a fix in section 2 gives a check new words, that check passes in its new words,
   and `05.md` names each changed test line. The rules of both games, their tests and their reference files are
   the ones of the commit before this one, unchanged, and pass.
2. Picture programs, both games, both languages, compared with the pictures written at the commit before this one:
   - of Frontline Swap only the pictures of the preview and the pictures with the dark layer of the result screen
     differ, also when the keypad or a name lies over that layer, and the pictures of a match in which SMALL is
     down; in them only the pixels of the rings (2.1), the pixels where a column was (2.2) and the pixels of
     `unit_down` of SMALL, at its old and its new place (2.4);
   - of Gold Keeper only the pictures that show the result screen differ; in them only
     the pixels where a panel was (2.3).
   `05.md` names the pictures that changed. If a pixel differs for any other reason, stop and say which picture and
   where.
3. Before the commit the team looks at the changed pictures of both games, at one whole loop of the preview of
   Frontline Swap, as it moves, and at the new pictures of 2.4; the session waits for the word to go on.
4. Build: the `.wasm` of both games in both web sets is built again; two clean builds give the same bytes; no
   `/Users/` in them; SHA-256 and size in `05.md`. The pair check of G14 and the tests of the booth server (G15
   section 7) pass.
5. In headless Chrome, outside the session and not on the main server (not committed), both languages, in a window
   of 1280 x 720 and of 844 x 390: each game page opens to its preview within 10 s with no console errors, and one
   match of each game is played to its result screen. There a name is typed, and a press after it goes on as today.
6. The capture commands are not run in this step; a later step makes the captures, and with them the clip and the
   poster of Frontline Swap that show the rings.
7. The repository check of G17 passes, with its limits unchanged.
8. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G34_preview_rings_and_clean_result_screens.md`. Existing files that may change: the source of both
   games for their drawing, their picture programs and their tests (only where section 2 asks); the `.wasm` of both
   games in both web sets; `README.md` (2.5); `docs/air-sessions/05.md`; `docs/SESSIONS.csv` (`parts` becomes one
   more than at the commit before this one). The word files of both games, every other file of the web sets and
   everything under `materials/` stay byte-same. Standing checks still hold: both trailers on every commit; no
   `/Users/` in any committed file; Hangul only where the G17 checks allow it; every row of
   `materials/SHA256SUMS` passes.
