# G24 - Frontline Swap: room above the name line, no ring on the result screen

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G23.
The two open findings of G22 are fixed here, in one commit: in the English start band the yellow line stands
very close to the name line box, and the ring of a blocked big hit can show faintly on the result screen just
after a match ends. Each fix gives a goal and its limits; where a place or size is not given, you choose it
and write the chosen values in `05.md`. The rules (G7) do not change, no word changes, and Gold Keeper does not
change. No code is given; names are yours.

## 1. What this takes the place of

G9, G19, G22 and G23 stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line | Fix |
|---|---|
| G19 2.2: "The lines of the band and the name line box do not touch each other", for a band line and the box; the same limit in G22 2.1 | 2.1 |
| G9 section 6: the ring runs its 36 ticks, for the ticks that fall on the result screen | 2.2 |
| G22 2.2, its two lists (the ring is in neither) and its check on the four result cases | 2.2 |
| G23 2.2, the row "The two games": the parts it names | 2.3 |
| G23 2.5, last line: "all SHA-256 values" of the README stay, for those of the two Frontline Swap `.wasm` files | 2.3 |

## 2. The fixes

### 2.1 The name line box

- Goal: in the start band, every line of the band keeps a gap of at least 4 px from the name line box, in both
  languages (gap as G19 section 1 says).
- What may move: only the name line and its box. The three lines of the band keep their words, sizes and
  base lines.
- Limits:
  - The box stays at least 6 px from every column and every number above a column (G19 2.2).
  - The box keeps its left and right edges and is at least 34 px high. Its tap area is the box, wherever it goes.
  - `name_line` is drawn at 26 to 30 px. With the name `WWWWWWWW` its words lie inside the box and do not touch
    its 1 px edge.
  - All other limits of G19 2.2 and G22 2.1 still hold, and the GAMES button covers no word (G11 check 7).
- Check, in the picture program and in a test: the start band with the name `WWWWWWWW`, both languages. Below 4 px
  between a band line and the box, below 6 px between the box and a column or its number, or with the words on
  the edge of the box, the program ends with a failure.
- The picture program writes these gaps in its summary for each language, measured on the drawn boxes and not
  worked out by hand, and `05.md` gives them:
  - the smallest gap between a band line and the box;
  - the smallest gap between the box and a column or its number;
  - the space between the words of the name line and the inner side of the 1 px edge, for each of the four sides.

### 2.2 The ring on the result screen

- Goal: the ring of a blocked big hit is not drawn while the result screen shows.
- Limits: in a match and in the preview the ring stays as G9 section 6 says. The background, the units, the
  hunters, the columns and the hit blocks still show faintly under the layer. The layer, the lines of the result
  screen and the BEST 3 box stay as they are.
- Check, in the picture program and in a test: the check of G22 2.2 gets one more moment, a match that has
  just ended less than 36 ticks after a blocked big hit. The picture `13_over` shows such a moment. The four
  result cases are taken 1.5 s after the end, when the ring is long gone, so they alone cannot show this fix.
  At the new moment, in both languages:
  - the pixels where the ring would be are the same as in a picture of the same moment with the ring left out;
  - they are not all the same as in a picture with the ring drawn under the layer. This shows that the check
    can see a ring. If no pixel differs there, the check fails.
- The picture program writes in its summary, for each language, the ticks since the blocked hit at that moment
  (below 36), the number of pixels compared, and how many of them differ in each of the two comparisons. `05.md`
  gives them.

### 2.3 The README

- Goal: the row "The two games" of the table "What was made in JetBrains Air" names this part too.
- Limits: in that row only the list of parts changes. Apart from it, only the SHA-256 values of the two Frontline
  Swap `.wasm` files change in the README.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Every earlier test passes; where a fix in section 2 gives a check new words, that check passes in its
   new words, and `05.md` names each changed test line. The G2, G3 and G7 tests and reference files pass
   unchanged.
2. Picture programs, both games, both languages, compared with the pictures written at the commit before
   this one: in Frontline Swap only the pictures that show the name line (2.1) or the ring on the result
   screen (2.2) differ; every other one is byte-same. Every Gold Keeper picture is byte-same. `05.md` names the
   pictures that changed and why. If any other picture differs, stop and say which.
3. Before the commit the team looks at the changed pictures; the session waits for the word to go on.
4. Capture commands: run again, outside the session, at this commit, for both games in both languages (four
   sets). Every file they write is compared with the same file written at the commit before this one. If all
   are byte-same, nothing is brought in again. If one differs, the next step brings the captures in again (G18
   section 4, last line).
5. Build: the Frontline Swap `.wasm` of both web sets is built again; two clean builds give the same bytes; no
   `/Users/` in it; SHA-256 and size in `05.md`. The Gold Keeper `.wasm` files stay byte-same. The pair check of
   G14 and the tests of the booth server (G15 section 7) pass.
6. In headless Chrome on a machine other than the main server (not committed), both languages: each Frontline
   Swap page opens to the preview within 10 s with no console errors; a match played to its end shows the
   result screen; after it the start band shows the name line, and a tap on the name line opens the name
   keypad and starts no match.
7. The repository check of G17 passes, with its limits unchanged.
8. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G24_frontline_swap_name_line_ring.md`. Existing files that may change: the Frontline Swap game
   source, its picture program and its tests (only where 2.1 and 2.2 ask), the Frontline Swap `.wasm` in both
   web sets, `README.md` (2.3), `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes 31). The Gold
   Keeper files, every other file of the web sets, both word files of each game and everything under
   `materials/` stay byte-same. Standing checks still hold: both trailers on every commit; no `/Users/` in any
   committed file; Hangul only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
