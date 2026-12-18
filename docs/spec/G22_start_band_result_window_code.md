# G22 - Frontline Swap: start band lines, result screen, one place for the window code

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G21.
The pictures of G19 showed two more things on the Frontline Swap screens: two lines of the English start band
stand very close, and on the result screen the words and numbers of the match show faintly through the
dark layer. This step fixes both, and puts the window place and size code of the two picture programs and
the two capture commands in one place, all in one commit. Each fix gives a goal and its limits; where a
place or size is not given, you choose it and write the chosen values in `05.md`. The rules (G7) do not
change, no word changes, and Gold Keeper shows nothing new. No code is given; names are yours.

## 1. What this takes the place of

G10a and G19 stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix holds:

| Earlier line | Fix |
|---|---|
| G19 2.2: "The lines of the band and the name line box do not touch each other", for the band lines | 2.1 |
| G10a section 6: what shows under the layer (15,18,23) at 92% | 2.2 |

The window code of 2.3 takes the place of no spec line: G8 to G10b and G18 say what the pictures and
frames hold, not where the code that opens the window sits.

## 2. The fixes

### 2.1 Lines of the start band

- Goal: in the start band, the lines of the band keep a gap of at least 4 px from each other, in both
  languages (gap as G19 section 1 says).
- Limits: the limits of G19 2.2 still hold: the name line box at least 6 px from every column and every
  number above a column; the band lines and the name line box do not touch; the band words clear of the
  distance line, the time bar and the time; each word size of the band and of the name line within 4 px
  of its size in G10a 4.2 and G10b section 3.
- Check, in the picture program: every picture that shows the start band, in both languages, with the name
  `WWWWWWWW`; below 4 px between two band lines the program ends with a failure. `05.md` gives the smallest
  gap of each language.

### 2.2 Result screen

- Goal: on the result screen, no word or number of the match and no SWAP button shows through the dark
  layer; the picture of the board itself may still show faintly, so one still sees where the match ended.
- Not drawn while the result screen shows: the numbers above the columns, the name tags, `will_fall`,
  `unit_down`, the pop-up words, `pop_wasted`, the sign, the damage numbers of the hits, and the SWAP button
  (its box, arrows and words). Still drawn under the layer: the background, the units, the hunters, the
  columns and the hit blocks.
- Limits: the layer stays (15,18,23) at 92%. The lines of the result screen and the BEST 3 box stay as
  they are. G19 2.5 still holds.
- Check, in the picture program: for each of the four result cases, in both languages, the pixels where
  those words, numbers and the button would be are the same as in a picture of the same moment with them
  left out.

### 2.3 One place for the window code

- Goal: the window place and size code of the two picture programs and the two capture commands sits in
  one place that all four use; none of the four keeps its own duplicate.
- Limits: the code is for the desktop build only and adds nothing to any `.wasm` file (`05.md` says how
  this is kept). The pictures and frames that the four write stay byte-same, apart from the pictures that 2.1
  and 2.2 change. At most one new source file, inside a crate that is there now; no new crate.
- Check: the four programs use that one place, and no block of that code is found twice in the
  repository; the Gold Keeper `.wasm` files stay byte-same.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Every earlier test passes; where a fix in section 2 gives a check new words, that check passes in its
   new words. The G2, G3 and G7 tests and reference files pass unchanged.
2. Picture programs, both games, both languages: every picture of the Frontline Swap program that 2.1 and
   2.2 do not change is byte-same to the one written at the commit of G19; every picture of the Gold Keeper
   program is byte-same to the one written there. `05.md` names the pictures that changed and why.
3. Before the commit the team looks at the changed pictures; the session waits for the word to go on.
4. Capture commands: run again, outside the session, at this commit; their frames are compared with the
   frames of the commit of G19. If all are byte-same, nothing is brought in again. If one differs, the next
   step brings the captures in again (G18 section 4, last line).
5. Build: the Frontline Swap `.wasm` of both web sets is built again (it changes by 2.1 and 2.2); two
   clean builds give the same bytes; no `/Users/` in it; SHA-256 and size in `05.md`. The pair check of G14
   and the tests of the booth server (G15 section 7) pass. In headless Chrome on a machine other than the
   main server (not committed), each Frontline Swap page, both languages, opens to the preview within 10 s
   with no console errors, and a match played to its end shows the result screen.
6. The repository check of G17 passes.
7. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G22_start_band_result_window_code.md` and, if 2.3 needs it, its one new source file. Existing
   files that may change: the Frontline Swap game source and its tests (only where 2.1 and 2.2 ask), the
   two picture programs and the two capture commands (2.3), the root source file of the crate that holds the
   window code, only to name the new file and to gate it to the desktop build, the Cargo manifest of that
   crate if it must name a new file, the Frontline Swap `.wasm` in both web sets, `README.md` (the
   SHA-256 values and sizes of these two `.wasm` files), `docs/air-sessions/05.md`, `docs/SESSIONS.csv`
   (`parts` becomes 28). The Gold Keeper `.wasm` files, every other file of the web sets, both word files
   of each game and everything under `materials/` stay byte-same. Standing checks still hold: both
   trailers on every commit; no `/Users/` in any committed file; Hangul only where the G17 checks allow it;
   every row of `materials/SHA256SUMS` passes.
