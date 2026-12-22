# G29 - Gold Keeper: the late-press line points at the hunter

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05).
One commit of its own with three things. First, one line of the Gold Keeper result screen changes: when the
worst loss of a match came from a press that was too late, the line now says how near the hunter was and how
much time leaving needs. Today it says how long after the warning the press came, and that number is no help
in the next sortie, because the hunter needs 1.4 to 2.6 s after the warning (G2 section 4). Second, the lines of
that screen lose the words of the makers (seed, wasted presses, sortie) and speak to a visitor. Third,
a test adds a scripted player that goes by the hunter on the screen. The rules (G2) do not change, the
reference file (G3) stays byte-same, and Frontline Swap does not change. No code is given; names are yours.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line | Fix |
|---|---|
| G2 section 8, item 1: "with seconds from warning to press, one decimal", for a loss after a late recall | 2.1 |
| G5 section 2, the rows `fix_late`, `fix_never`, `fix_best`, `best_first`, `res_counts` and `res_again` | 2.2 |
| G5 4.3, the end of its last point: "and the seed is on the result counts line" | 2.2 |
| `docs/spec/G5_words_ko.tsv`: the file as a whole | 2.2 |
| The row "The two games" of the README, as the commit before this one has it: the parts it names, and the SHA-256 values of the two Gold Keeper `.wasm` files | 2.4 |

## 2. The fixes

### 2.1 The number in the line

- It is the time from the press to the hunter's arrival, for the recall of the same sortie as the worst loss.
- By G2 sections 2.1 and 3, such a press always came 1 to 30 ticks before the arrival. With 31 or more ticks
  left the hunter does not reach the scout; the gold is then kept, unless the 45 s end before the scout is
  home (that loss has its own line, `fix_expired`).
- It is shown in seconds with one decimal: the ticks divided by 60, to the nearest tenth, a half going
  up, worked out in whole numbers. So 30 ticks show 0.5, 24 show 0.4, 3 show 0.1 and 1 shows 0.0.
- The 0.5 in the words is the 30 ticks of Recall. "Over 0.5s" is true for every such press, the one with 30
  ticks left too.
- The kind and the two numbers the reference file writes for this line stay as they are; they still give the
  ticks after the warning.

### 2.2 The words

| Key | English |
|---|---|
| fix_late | Biggest loss: trip {sortie}, {gold} gold. Hunter {secs}s away; leaving needs over 0.5s. |
| fix_never | Biggest loss: trip {sortie}, {gold} gold. You never banked; the hunter came {secs}s after the warning. |
| fix_best | No loss. Best trip: {sortie}, {gold} gold kept. |
| best_first | First score on this board. |
| res_counts | trips {sorties}  kept {kept}  lost {lost}  presses outside the camp {wasted} |
| res_again | SPACE or tap: same match again |

- The new `docs/spec/G5_words_ko.tsv` is given with this spec: 41 lines, SHA-256
  `972f64411fbfaae8dee25282f73a1c8c661c8ed2ef328d65203d113f4d69ccf7`. Only the lines of these six keys differ
  from the one before. It is put next to the game source byte for byte, as G5 section 1 says.
- On the result screen a sortie is called a trip. In `fix_never` and `fix_best` only that word changes; the names
  `{sortie}` and `{sorties}` between the braces stay, and so do the names in the code and in the reference file.
- The Korean `fix_late` says how long before the hunter's arrival the press came, and that more than 0.5 s
  must be left. The Korean lines use only characters the game font has; the font does not change.
- `res_counts` and `res_again` no longer take the seed. The last number in `res_counts` is the one it had, the
  wasted presses of G2; `fix_wasted` already names them as presses outside the camp.
- The seed itself does not change: each new match has the same one, the stored rows keep it, and so does the
  file that the staff page saves.
- Every other key stays as it is in both languages, `fix_expired`, `fix_wasted`, `fix_zero` and the word
  `pop_wasted` of the match among them.

### 2.3 Size on the screen

- The six lines keep their places, colours and sizes and the shrink to fit of G5 section 3.
- With the values of the fit check (G5 check 4) `fix_late` is not shrunk in either language: 772 px wide in
  English and 812 px in Korean, of 840. The English `fix_never` is shrunk today and stays so, by less: 941 px
  before the shrink, where it was 964. The team worked these widths out from the font file. Measure them
  again with the metrics of the game. If one differs by more than 1 px, write both numbers in `05.md`; if one
  of the six lines other than the English `fix_never` shrinks in either language, stop and say so.

### 2.4 The README

- In the row "The two games" the list of parts gets the part of this commit.
- The SHA-256 values of the two Gold Keeper `.wasm` files are brought up to date. Nothing else changes.

### 2.5 A scripted player that watches the hunter

- Goal: to know, with a number, whether going by the hunter on the screen brings more gold than leaving
  shortly after the warning.
- The player starts the match like the autoplayers of G2 section 9. In Camp it presses 18 ticks (0.3 s) after
  the first tick on which the hunter is drawn at or past one fixed place. It presses at no other time.
- The place is the same in every sortie of every match: where G4 section 4 draws the hunter 72 ticks before it
  arrives. It is worked out once from the pace and the stop point of G4.
- Limit: the function that says "press now" gets only the phase and the place where the hunter is drawn on
  this tick, and keeps its own count of the ticks since the place was reached. The plan of the sortie, the
  warning tick and the arrival tick are not given to it in any form, so it has no way to use them. `05.md`
  lists the inputs of that function.
- It is part of the tests only: not one of the autoplayers of G2 section 9, and not in the reference file.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. The number, in a test that plays the rules, for seed 1207, first sortie, with one press at each of 1 to
   31 ticks before the arrival, and no loss in the later sorties: with 31 the gold is kept; with 1 to 30 it is
   lost, the fix line is `fix_late`, and the shown number is as 2.1 says, 0.0 to 0.5. A second test plays a
   match in which three or more sorties are lost after a late recall, each with another number of ticks left,
   and the worst loss is neither the first nor the last of them: the line shows the sortie, the gold and the
   seconds of that worst one.
2. A test holds the 0.5 in the words of both languages to the 30 ticks of Recall. Another one holds that no
   line of the result screen, in either language and with every fix line and best line, has the word seed, wasted
   or sortie (in Korean, the words that the old lines had for them).
3. The whole line, in a test, for seed 1207 and the LateThenIdeal autoplayer (24 ticks before the arrival), in
   the English build:

   ```
   Biggest loss: trip 1, 63 gold. Hunter 0.4s away; leaving needs over 0.5s.
   ```

   The Korean build shows the same numbers in its own words. `05.md` gives both lines, and `best_first`,
   `res_counts` and `res_again` as this match shows them.
4. `fix_expired`, `fix_wasted` and `fix_zero` are letter for letter as before, in both languages. `fix_never` and
   `fix_best` differ from before in the word of 2.2 only.
5. The player of 2.5, in a test: the average gold over seeds 1 to 200, and the gold of the match of seed 1207,
   next to the same two values of the React autoplayer. `05.md` gives all four numbers, the average with two
   decimals, the average over seeds 201 to 1200 as well, and how often the hunter reached the player. Both
   values of the new player are higher than those of React. If one is not, stop and say so; do not move the
   place or the 18 ticks.
6. Checks 1 to 4 of G5 pass with the new words: the same keys, the same placeholder names in both files,
   every character in the font, no growth of the glyph texture, every result line within 840 px.
7. The G2 and G3 tests and the reference file pass unchanged. Every other earlier test passes; `05.md` names
   each changed test line and why.
8. Picture programs, both games, both languages, compared with the pictures written at the commit before this
   one: only Gold Keeper pictures that show the result screen differ, and only in the lines of 2.2. Every
   Frontline Swap picture is byte-same. `05.md` names the changed ones. If any other picture differs, stop
   and say which.
9. In headless Chrome on a machine other than the main server (not committed), both languages, in a window of
   844 x 390 and of 1280 x 720: a match that ends with `fix_late`. Every line is whole, inside the result box,
   and touches no other line; the console shows no errors. `05.md` gives the drawn size of `fix_late` in CSS
   px before and after. The team worked out 11.9 at 844 x 390, before and after, in both languages.
10. Before the commit the team looks at the changed pictures of check 8 and at the 844 x 390 pictures of check
    9; the session waits for the word to go on.
11. The capture commands are not run in this step; a later step makes the captures.
12. Build: the Gold Keeper `.wasm` of both web sets is built again; two clean builds give the same bytes; no
    `/Users/` in it; SHA-256 and size in `05.md`. The Frontline Swap `.wasm` files stay byte-same. The pair
    check of G14 and the tests of the booth server (G15 section 7) pass.
13. The repository check of G17 passes, with its limits unchanged.
14. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G29_gold_keeper_late_line.md` and, if you want one, one new test file of Gold Keeper for 2.5.
    Existing files that may change: the Gold Keeper source for its lines, words and screens, its two word
    files, its picture program and its tests (only where section 2 asks), `docs/spec/G5_words_ko.tsv`, the
    Gold Keeper `.wasm` in both web sets, `README.md` (2.4), `docs/air-sessions/05.md`,
    `docs/SESSIONS.csv` (`parts` becomes the number of the part of this commit). The rules source, the
    reference file, every Frontline Swap file, every other file of the web sets and everything under
    `materials/` stay byte-same. Standing checks still hold: both trailers on every commit; no `/Users/` in
    any committed file; Hangul only where the G17 checks allow it; every row of `materials/SHA256SUMS`
    passes.
