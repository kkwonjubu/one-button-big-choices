# G37 - Frontline Swap: the warning and the numbers of a hit are larger

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G36. One commit of its own.
Before each hit the player asks one thing: can the one in front take it? The answer stands in three small things on
the screen: the health numbers of the two units, the numbers of the hits, and `will_fall`. At 18, 22 and 20 px they are
among the smallest words and numbers of the match. This step makes them larger and brighter. No rule, no word, and no
place of a unit, a column or a hit changes. Where a place is not given, you choose it and write the chosen values in
`05.md`. No code is given; names are yours.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where section 2 and one of these lines differ, section 2 holds:

| Earlier line | Section |
|---|---|
| G8 5.2: "The HP as a whole number above the column, centred, 18 px, light grey, base line 6 px above the column's top" | F1 |
| G8 5.3: "The damage as a whole number (6, 16, 38), white, 22 px", with the place that follows | F2 |
| G9 section 5, "Damage number": the plate behind the digits | F2 |
| G10a section 5, the row `will_fall`: its colour, size and place | F3 |
| G34 2.4, the limits: `will_fall` among the things that stay | F3 |
| The README as the commit before this one has it, row "The two games": the parts it names, and the SHA-256 values of the two Frontline Swap `.wasm` files | 2.5 |

These limits of earlier specs still hold, now with the larger words and numbers:

- G19 2.2: the name line box in the start band is at least 6 px from every number above a column;
- G19 2.3: in a match, the sign ends at least 8 px above `will_fall` with BIG in front;
- G19 2.4: `pop_wasted` is at least 6 px from `will_fall` and from every number above a column;
- G19 2.6: the number of a hit lies inside the screen from the step at which its block is fully inside;
- G19 2.8: no picture of a unit covers a number or a word;
- G34 2.1: no ring of the preview touches a number or a word;
- G34 2.4: `unit_down` of SMALL does not overlap the number above the column of BIG.

## 2. The changes

### F1 The health numbers

- What is wrong: at 18 px they are hard to make out from a few steps away, and one of them says whether the unit in front
  can take the hit.
- What shows it: the size test of check 1 fails at the commit before this one, with 18 px.
- The fix, in a match (phase Walking): the number of a unit that stands is 30 px, the same for both units, also
  while the two change places. Its colour and its place stay (G8 5.2: centred, base line 6 px above the column's top),
  and it gets no plate.
- As today, 18 px: the number of a unit that is down (it is 0), and both numbers in the preview and on the start band
  (phase Ready). The band of the preview and the name line box of the start band (G24 2.1) leave no room for more over the
  column of BIG. `unit_down` stays where it is.

### F2 The numbers of the hits

- What is wrong: at 22 px the number that is held against the health number is small too.
- What shows it: the size test of check 1 fails at the commit before this one, with 22 px.
- The fix, in a match: 30 px, the same for every hit in view, so that no number changes its size on its way. The colour
  stays, and so does the plate (black 60%, with the margins of G9 section 5 around the larger digits). The place of G8 5.3
  stays too; only near the right edge of the screen a number stands farther left, so that G19 2.6 holds. In the preview:
  22 px, as today.

### F3 `will_fall`

- What is wrong: the one warning of the match is red, 20 px, and has nothing behind it that sets it off from the dark wall.
- What shows it: the size test of check 1 fails at the commit before this one, with 20 px.
- The fix: 38 px, Korean 40 px, white letters on a red plate (205,28,28) that one cannot see through. The plate is 40 px
  high, with 6 px free to the left and to the right of the letters. It shows at the same steps as today.
- Its place: to the right of the health number of the unit in front, on one line with it. The left edge of the plate is
  40 px right of the left edge of the column of that unit when the unit stands at the front place; the lower edge is 6 px
  above the top of that column (y 214 to 254 with BIG in front, 274 to 314 with SMALL). It stands there from its first
  step on, also while the two change places, and it does not move with the columns.
- It is drawn over the units, the hunters and the blocks of the hits. With SMALL in front it covers a part of a big hunter
  in the last steps before the hit, its head too. `05.md` names this as a known difference and gives, for each language,
  how many steps before the hit it begins.

### What the words and numbers of F1 to F3 may overlap

Two boxes overlap when they share an area; boxes that only share an edge (to within 0.01 px) do not. The box is that of
the letters as drawn, with their plate if they have one. In a match, at every step, also while the two change places:

- Never: a health number, the number of a hit, `will_fall`, `unit_down`, the sign and a name tag overlap each other. This
  holds for two numbers of the same kind too. The sign ends at least 8 px above the plate of `will_fall`.
- Never: `will_fall`, a health number or the number of a hit over a column, with one exception: while the two change
  places, the health number of SMALL passes over the column of BIG, as it does today.
- Allowed: the pop-up words (`pop_both`, `pop_fell`, `pop_back`) over the things of this step and over `unit_down` of BIG, as
  today for a few steps; for `unit_down` of SMALL the limit of G34 2.4 stays. They keep their places and are drawn over
  them. `05.md` gives the number of such steps and how deep the deepest of these overlaps is, in px.
- Allowed: the pictures of the hunters and the units under these things, never over them.
- Each of them lies whole on the screen, apart from the numbers of hits that are still coming in (G19 2.6).

### 2.4 The letters

- The game makes every letter picture once while it loads, and it leaves out, without a sign, a letter that it did not
  make. So the letters and digits at their new sizes are made while loading too, in both languages.
- None of them is drawn from a picture made at a smaller size. Korean letters keep their three sizes, 16, 26 and 40 px: the
  Korean `will_fall` is drawn from the set of 40 px. No new set is made for it.
- No sheet of letters is wider or higher than 2048 px.

### 2.5 The README

- The SHA-256 values of the two Frontline Swap `.wasm` files are brought up to date, and the row "The two games" names
  this part too. Nothing else changes:

```
parts 3 to 13, 22, 25, 28, 31 to 36, 40, 41, 42, 44 and 45
```

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. A test, which opens no window, both languages. It takes the three things as the game draws them: size, colour, place
   and letter set, not a list made for the test. It goes through whole matches on the default seed and on seeds 1 to 60,
   by each of the five autoplayers, one loop of the preview, and the start band after a match. In the last two the health
   numbers and the numbers of the hits have the size, colour and place that they have today, and `will_fall` does not show.
   - At every step at which one of them is drawn, it has the size of section 2 and meets the lines on what it may
     overlap.
   - `05.md` gives the smallest gap of each and between what, the number of steps looked at, how many of them are in a
     change of places and at how many of those the health number of SMALL lies over the column of BIG,
     how many show two hits or more, how many show a unit that is down, how many show `will_fall` with BIG in front and how
     many with SMALL in front (none of these may be 0), and the time the test takes without optimisation.
   - The same check fails when one of the three is moved onto its neighbour, for this test only, once for each.
   - The 8 px between the lower edge of the sign and the upper edge of the plate of `will_fall` are looked at on their own.
     In both languages the check fails by this limit alone when the plate stands 7 px below the sign, for this test only:
     the two do not overlap then.
2. The hardest cases, set up in a test, both languages, whether or not a match reaches them: a health number of three
   digits (120) and of one digit; hits of 38 as close behind each other as the rules allow; `will_fall` with the largest
   health number at which it can show, over BIG with the sign of a blocked hit and over SMALL; `unit_down` of SMALL beside
   a health number of 120; each unit while it is down, BIG with the sign too. The limits are the ones of section 1
   and section 2.
3. A test, both languages: no letter is missing in `will_fall`, in the numbers 0 to 120 and in 6, 16 and 38. The same check
   fails, and names the letter, when one of them is taken out, for this test only.
4. The earlier tests of the limits in section 1 pass unchanged. That of G19 2.2 (the start band after a match, both units
   at full health, the name `WWWWWWWW`) gives the same gaps as before this step.
5. Every other earlier test passes. A test line may change only where it pins a size, a colour or a place that F1 to F3
   change; `05.md` names each with its reason. No test is left out or ignored. Both
   reference files are byte-same.
6. The picture program of Frontline Swap, both languages, compared with the pictures written before this step: only pixels
   in the old and the new boxes of the three things, with their plates, differ. In the pictures of the preview and of the
   start band the numbers have the same boxes and colours as before, so nothing there changes with this step. New letters
   can move the others on their sheet; then pixels of an unchanged word can differ by 1 level of 255. Count these for
   each picture and name them before the commit; the team decides. Any other pixel that differs: say which picture and
   where. Gold Keeper needs no new pictures: no file that they are drawn from changes (check 13).
7. New pictures, not committed, both languages: from the default match played by Planner at match clock 505 and at 1432;
   from the default match in which nobody presses at 880 and at 899 (SMALL in front, a big hunter close); from the match
   of seed 2 in which nobody presses at 885 (BIG in front, `will_fall`); and the case of check 2 with the sign and
   `will_fall`. Before the commit the team looks at them; the session waits for the word to go on.
8. What the letters cost, before and after, both measured on the same machine: letter pictures, the size of each sheet,
   the time the picture program gives for loading them, the size of the two `.wasm` files in bytes. These are written down.
9. Build: the Frontline Swap `.wasm` of both web sets is built again as in check 1 of G31, in two folders with the same
   bytes; no home folder path in it. The Gold Keeper `.wasm` files stay byte-same. The pair check of G14 and the tests of
   the booth server pass.
10. Made by the team outside the session and not on the main server (not committed), headless Chrome, both languages, in
    a window of 1280 x 720 and of 844 x 390: the page opens to its preview within 10 s with no console errors, and one
    match is played to its result screen.
11. The capture commands are not run in this step, and the capture command does not change. A later commit brings the
    captures in (G36 section 3).
12. The repository check of G17 passes with its limits unchanged; `05.md` gives the README's lines and words.
13. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G37_frontline_swap_next_hit_words.md`. Existing files that may change: the Frontline Swap game source, its
    picture program and its tests (only where section 2 asks); the Frontline Swap `.wasm` in both web sets; `README.md`
    (2.5: three lines); `docs/air-sessions/05.md`; `docs/SESSIONS.csv` (`parts` becomes one more than at the commit before
    this one). The word files, the capture command, `shared/`, every Gold Keeper file, every other file of the web sets
    and everything under `materials/` stay byte-same. Standing checks still hold: both trailers on every commit; no home
    folder path in any committed file; Hangul only where the G17 checks allow it; every row of `materials/SHA256SUMS`
    passes.
