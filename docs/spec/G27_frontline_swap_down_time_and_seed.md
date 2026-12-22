# G27 - Frontline Swap: a fall costs 4 seconds, and a new default match

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G26.
One rule number and the default seed of Frontline Swap change, in one commit. Today a player who does nothing
after the start press still gets most of the way that a player who plans the swaps gets. A longer stop after a
fall makes a fall cost more, and the match that visitors play is chosen anew by a rule that a test runs. No
other rule changes, and Gold Keeper does not change. Three lines of the result screen also get words that a visitor
can use. No code is given; names are yours, except where this spec gives one.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line | Fix |
|---|---|
| G7 section 1: "down for 3 seconds"; section 2, the row "Down after a fall"; section 5: "down time 180" | 2.1 |
| G7 section 4, "What follows from this order", second point: `f + 179`, "those 180 steps", `f + 180` | 2.1 |
| G7 check 6: every `f + 179` and `f + 180` | 2.1 |
| G7 check 11, as a whole: the default seed and how it is chosen | 2.2 |
| G9 4.1, the row `*_fall`: "(180..1)" and "180 - L"; G9 check 2: the down clip at L = 180, 157, 156, 155 (now 240, 217, 216, 215; 31, 30, 29 and 1 stay) | 2.3 |
| G8 check 10 and G9 check 8: the picture with a unit down, from the match of the Planner | 2.3 |
| G24 2.2: "The picture `13_over` shows such a moment" | 2.3 |
| G7 section 8, the line for no fall: "next time the same seed with fewer swaps" (now "the same match") | 2.7 |
| G10a section 2, the rows `next_none`, `res_again` and `board_seed`; `docs/spec/G10a_words_ko.tsv`: the file as a whole | 2.7 |
| The README as the commit before this one has it: the default seed of Frontline Swap, the parts that the row "The two games" names, and the SHA-256 values of the Frontline Swap reference file and of its two `.wasm` files | 2.5 |

G7 checks 8, 9 and 10 hold with their limits as they are.

## 2. The fixes

### 2.1 The down time

- A unit that falls is down for 240 steps (4.0 s). One that falls at clock f is down for the steps f to f + 239,
  with no distance in those 240 steps. In the step at f + 240 it stands up first, so it can heal, walk or be
  struck then.
- The edges of G7 check 6 are tested at these places: no distance in the steps f to f + 239; when both units fall
  at f, a hit landing at f + 239 lands on nobody, and one landing at f + 240 strikes the front unit.
- The HP with which a unit stands up, and every other number of G7 section 2, stay as they are.

### 2.2 The default seed

The default seed is 2287. It is what this rule gives, with the rules of this commit. All comparisons are made in
whole numbers (millimetres and steps).

1. Take the seeds 1 to 10000 on which both of these hold: Idle walks at most half as far as Planner; and
   Planner walks at least as far as its own mean over the seeds 1 to 500.
2. For each of them, the longest stop is the largest number of steps in a row in which the distance does not grow,
   in the match of Planner or in that of EarlyFall, whichever is larger. Keep the seeds with the smallest longest
   stop.
3. Keep the seeds whose first big hit lands later than the first big hit of seed 2026.
4. Take the seed with the lowest distance of Idle divided by distance of Planner. If two are equal, the smaller
   seed.

- The two conditions of point 1 were fixed before the seeds were measured. Points 2 to 4, which decide between the
  seeds that are left, were fixed after the team had seen a table of them. `05.md` says so in these words.
- A test runs the rule and must give the default seed. Its name starts with `seed_rule`. It is a normal test, not
  an ignored one. It prints the number of seeds left after each point, the seed, and the two percentages of 2.5.
- G7's inequality stays, as a test of its own: 10 x Mash < Idle < Planner on the default seed (distances).
- G7 check 1 runs on the new default seed too, beside its four seeds.
- If the rule gives another seed than 2287, stop and report the numbers left after each point. Do not change the
  rule or the seed.

### 2.3 What the screen, the sound and the picture program take from the rules

- The fall clip: with L steps left down (240 to 1) the frame is 240 - L while that is below 24; then 24 (lying) until
  L = 30; then 54 - L (standing up). So falling and standing up look as before, and the unit lies one second longer.
- The seconds over the column of a unit that is down start at 4. The words, their place and their size stay.
- The sounds stay as they are. The click of a unit that stands up comes when it stands up, so one second later.
- The preview has no fall in it: every frame of it stays as it is.
- On the new default seed Planner never falls. The two pictures with a unit down (G8 check 10; G9 check 8, at
  L = 100) come from the match of Planner if a unit falls in it, else from that of EarlyFall on the same seed.
- On the new default seed no hit lands in the last 36 steps, so the end of that match shows no ring. The moment that
  G24 2.2 asks for, a match that has just ended less than 36 ticks after a blocked big hit, comes from another
  seed: the smallest one from 1 on whose match with Planner has it. It is a picture with its own name; the check
  of G24 2.2 on it stays as it is, in the picture program and in the test. `13_over` stays the end of the match on
  the default seed.

### 2.4 The seed on the pages

- The menu page and the board page of both web sets hold the default seed of Frontline Swap as data (G13): the four
  pages get the new one, and nothing else in them changes.
- Rows saved on a device with an earlier seed stay saved and are not ranked, as G13 says.

### 2.5 The README

- The line on the default seeds gets the new number.
- The table under "Check it" gets one row, right after the row "Frontline Swap reference file". `A` and `B` are
  measured by the test of 2.2, with one decimal: `A` is the distance of Idle divided by that of Planner on the default
  seed, `B` the same with the totals over the seeds 1 to 500.

```
| The default seed of Frontline Swap | `cargo test --locked -p frontline_swap --test rules seed_rule -- --nocapture` | The rule gives 2287. This match was picked from 10,000: in it a scripted player that does nothing after the start walks A% as far as one that plans its swaps. Over seeds 1 to 500 it is B% |
```

- The two percentages stand together wherever the README or a page gives one of them, with the words that the match
  was picked.
- In the table "What was made in JetBrains Air", the row "The two games" names this part too.
- The SHA-256 values of the Frontline Swap reference file and of the two Frontline Swap `.wasm` files are brought up to
  date. Nothing else changes in the README. The new text stands in a table, so the word counts of check 16 stay.

### 2.6 The reference file

- `tests/data/frontline_swap_autoplay.txt` is written again by its command, in the form of G7 section 10: 15
  lines, the first five for the new default seed, then seed 4242, then the totals. `05.md` says why it changed and
  gives the old and the new SHA-256 and all 15 new lines.

### 2.7 Words a visitor can use

- The word "seed" and its number leave the result screen, with the BEST 3 box on it. Three keys change:

| Key | English |
|---|---|
| next_none | Next time: same match, fewer swaps. |
| res_again | press to go again - same match |
| board_seed | same match |

- The new `docs/spec/G10a_words_ko.tsv` is given with this spec: 47 lines, SHA-256
  `987aef57223125c8959725d15ed4889f0f876bd477c50ac22a7b691969f63c8d`. Only its lines of these three keys differ from
  the one before. It is put next to the game source byte for byte, as G10a says. It uses only characters the game
  font has; the font does not change.
- Limits: the three lines keep their places, sizes and colours. `res_counts` stays as it is: "presses that did
  nothing" is what the screen says during the match too.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. The tests of 2.1 and 2.2 pass. `05.md` gives the number of seeds left after each point of the rule, the seed, the
   distances of the five autoplayers on it, the two percentages of 2.5 together, and the time the rule's test takes
   without optimisation, with the machine.
2. G7 checks 8, 9 and 10 pass with their limits unchanged; `05.md` gives their values before and after. If one of
   them fails, change no number and no limit: stop and report the values.
3. Every other earlier test passes. A test line may change only where it pins the down time, the default seed, a
   place or a word that section 1 names, or a scene that 2.3 takes from another match. `05.md` names each changed test line with
   its reason. No test is left out or ignored.
4. The reference test passes twice in a row, and fails when one number is changed in a temporary duplicate of the
   file. The Gold Keeper reference file is byte-same.
5. Picture programs, both games, both languages, compared with the pictures written at the commit before this one:
   every Gold Keeper picture and every picture of the Frontline Swap preview is byte-same. `05.md` names the other
   Frontline Swap pictures that changed. All limits measured by the picture program hold in the new scenes. If one
   does not, stop and say which picture and which value.
6. The capture command of Frontline Swap runs in both languages: the frames of the clip are byte-same to those of the
   commit before this one; the cover picture is another moment, by the rule of G18 section 1. `05.md` gives its
   step. Nothing it writes is committed here; the later step that makes the captures again (G26 check 7) brings the
   cover in, and `05.md` says so.
7. Before the commit the team looks at the changed pictures; the session waits for the word to go on.
8. Build: the Frontline Swap `.wasm` of both web sets is built again; two clean builds give the same bytes; no
   `/Users/` in it; SHA-256 and size in `05.md`. The Gold Keeper `.wasm` files stay byte-same. The pair check of
   G14, the seed check of G13 and the tests of the booth server (G15 section 7) pass.
9. In headless Chrome on a machine other than the main server (not committed), both languages: the Frontline Swap
   page opens to the preview within 10 s with no console errors; one match without a press after the start is played
   to its end, a unit that falls shows 4 as its first number, and the result screen shows no seed; the menu page
   and the board page then show this match. A test, not the eye, checks that the data behind the result screen, the
   match and the row saved for it, holds seed 2287.
10. The word checks 1 to 4 of G10a pass with the new words: the same keys, the same placeholder names in both files,
    every character in the font, every centred line within its width, and no part of the BEST 3 box touches another
    (G10b check 9). A test holds that no word of either file contains "seed" or its Korean word.
11. The repository check of G17 passes, with its limits unchanged; `05.md` gives the README's lines and words.
12. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G27_frontline_swap_down_time_and_seed.md`. Existing files that may change: the Frontline Swap game
    source, its picture program, its capture program and its tests (only where section 2 asks); the Frontline Swap
    reference file; both Frontline Swap word files and `docs/spec/G10a_words_ko.tsv` (2.7, three lines each);
    `index.html` and `board.html` in both web sets (the seed only); the Frontline Swap `.wasm` in
    both web sets; `README.md` (2.5); `docs/air-sessions/05.md`; `docs/SESSIONS.csv` (`parts` becomes one more than
    at the commit before this one). The Gold Keeper files, every other file of the web sets, both word files of Gold
    Keeper and everything under `materials/` stay byte-same. Standing checks still hold: both trailers on every
    commit; no `/Users/` in any committed file; Hangul only where the G17 checks allow it; every row of
    `materials/SHA256SUMS` passes.
