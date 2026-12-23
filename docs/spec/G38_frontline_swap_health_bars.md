# G38 - Frontline Swap: a health bar over each head

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G37. One commit of its own.
Until now the health of a unit is an upright column beside it, and a hit is an upright block on the ground. The columns
stand between the units, and one has to compare three things in three places. This step puts one level bar over the head
of each unit. The coming hit shows as a red part of the bar of the unit in front, and as a tag that points toward that
unit. No rule and no word changes, and no hit comes, lands or moves in another way. Where a place is not given, you
choose it and write the chosen values in `05.md`. No code is given; names are yours.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where section 2 and one of these lines differ, section 2 holds:

| Earlier line | Section |
|---|---|
| G8 5.2: the whole section "HP columns" (scale, columns, numbers, the share of the nearest hit on both units) | F1 |
| G8 5.3: "Each hit in view is a block 26 wide, as high as its damage", its colour as a block, and the damage number | F2 |
| G8 5.5: "columns, the hit" in the first point, for what they now are | F4 |
| G8 5.3 and check 8: the left edge at the first steps after a hit comes into view, for its tag only | F2 |
| G8 check 8: the heights of columns and hits, the marks "on both units", and "0 shows `0`" | F1, F2, F3 |
| G8 check 9: "the mark on the front unit is the "falls" one": red alone does not say it any more, the red part that is the whole fill does | F1 |
| G9 section 1, the rows "hit blocks" and "HP columns, panels, preview marks", for the blocks and the columns; 4.5: "together with its column" | F1, F2 |
| G9 section 5: "hit block, damage number" in the order, and "Damage number" | F2 |
| G10a section 5, the row `unit_down`: its place and its colour | F3 |
| G19 2.2, G22 2.1 and G24 2.1: the 6 px between the name line box and "every column and every number above a column" | F4 |
| G19 2.4: "column number" | F3 |
| G19 2.6: the block and the number of a hit may be cut at x 960 while it comes in, and the checks count the number from the step the block is fully inside; the tag is whole, and is counted, from its first step on | F2 |
| G22 2.2 and G24 2.2: the block and the damage number of a hit, and the numbers above the columns | F2, F4 |
| G19 2.8: "at least 0.7 of the full column height of its unit" | F1 |
| G27: "The seconds over the column of a unit that is down", for their place | F3 |
| G34 2.1 and 2.2: the columns and the numbers above them | F4 |
| G34 2.4: the lines on the columns of BIG and SMALL and on the number above the column of BIG; in its limits, the height and the colour of `unit_down`, and the columns, `unit_down` of BIG and `will_fall` among the things that stay | F3 |
| G36 check 9: the number that the screen shows for the hit of 1456, 38 there; it is the text of its tag now, `-38` | F2 |
| G37 F1 and F2; F3, its place; "What the words and numbers of F1 to F3 may overlap"; and its checks where they pin these sizes and places | F1, F2, F3 |
| The README as the commit before this one has it, row "The two games": the parts it names, and the SHA-256 values of the two Frontline Swap `.wasm` files | 2.6 |

What stays, as the earlier specs have it: the units, their pictures, their scale of 1.3 (G19 2.8) and their places; the
block sizes, which still set the shield line; the left edge of a hit at each step (G8 5.3) and with it the place of its
hunter (G9 section 5); the look and the size of `will_fall` (G37); the sign,
the pop-up words, the name tags, the distance, the time, the button. Of G34 2.4 stay the size, the words and the time of
`unit_down`; that over SMALL its box is, at every step, whole on the screen and clear of every other word, number, name
tag and sign; and that the words move by less than 2 px in a step while the bars stand still.

## 2. The changes

### F1 A bar for each unit

- What is wrong: the columns stand between the units and beside them, and the share of the coming hit is marked on both
  units, though a hit strikes only the one in front, unless it lands while the two change places.
- What shows it: at the commit before this one a test for the bars fails, and in the picture of match clock 505 the
  columns stand there.
- A level bar over the head of each unit, for both units on one scale: 1.2 px for each HP, so 144 px for BIG and 96 px
  for SMALL at full health. Both are 26 px high with the dark edge around them. A bar fills from the left, in the
  colour of the unit. The part that is lost is dark. It has no scale marks.
- At its left end, joined to it, a black field with the HP as a whole number in white (as G8 5.2 counts it), 30 px, the
  same size for both units. The colour of the unit is in the bar, not in the field. The field is as wide as the largest
  number of its own unit needs (120 for BIG, 80 for SMALL) and keeps that width. The letters of the number, as drawn, are
  at least 4 px from the left end of the field and at least 4 px from the start of the fill at its right end, for every
  number of the unit, 120 and 80 too.
- On the unit in front, except in Over: the part that the nearest hit in view would take, at the right end of the fill,
  is red (235,60,60) with one white edge. The part is as long as the damage on the scale of the bar, at most the fill; if
  the hit would make the unit fall, that is the whole fill. It does not blink and has no second red. At a swap it goes
  over to the other unit at once, as the front does in the rules.
- On the unit behind: no mark of a hit at all.
- Its place: it moves with its unit, and its height over the ground is the same at every step, also while the unit is
  down. The bar of BIG is higher than the bar of SMALL, so the two never overlap, at rest or while they change places.
  Each bar is over the head of its own unit and at least 4 px from it. A bar may stand a few px to the side of its unit,
  so that the bar of SMALL does not hide the head of BIG behind it (see "What may overlap").
- The bars are drawn after all units and all hunters.
- In place of the share that G19 2.8 takes from the column: the lowest `*_walk` or `*_stand` picture of BIG, in its part
  that is not see-through, is at least 126 px high, that of SMALL at least 84 px. This is the same measure, as numbers.

### F2 A tag for each hit

- What is wrong: the block on the ground must be held against a column in another place, and its number is one of three.
- What shows it: at the commit before this one a test for the tags fails.
- In place of the block and its number, each hit in view has a tag: a small sign with a point to the left, toward the
  unit in front. The damage stands in it with a minus sign before it, at 30 px: `-6`, `-16`, `-38`. It has nothing that
  looks like a health bar, and its ground is not black like the field of the health number.
- Its colours, not see-through: small yellow (230,210,80) and medium orange (240,140,50), both with a black number;
  big red (205,28,28) with a white number, the two colours of the plate of `will_fall` (G37). A thin dark edge runs around
  it.
- The tag moves with its hit: the end of its point is at the left edge that G8 5.3 gives for that step, from x 940 to the
  shield line, and the rest of the tag is right of it. Only while its right end would pass x 960, the whole tag stands
  further left, with its right end at x 960, and waits there until its hit has come so far; then the two go on together.
  So every tag is whole on the screen from its first step on, also on the start band, where the hits stand still. The hit
  and its hunter keep their places (G19 2.6).
- Its height over the ground is the same at every step; it may be another one for each size of hit. All of it is below
  y 341 and above the SWAP button. The tag of a small hit ends above the picture of its hunter (the outline is not
  counted); the other two leave at least the upper third of the picture of theirs free.
- The tags are drawn after all units and all hunters, and after the bars.

### F3 `will_fall` and `unit_down`

- What is wrong: both have their place by the column, and there is none any more.
- What shows it: the place of each at the commit before this one is reckoned from the column.
- `will_fall` keeps what G37 gives it: size, letters, plate, and the steps at which it shows. Its plate stands at y 213 to
  253 for both units, over both bars. With BIG in front it begins at the left end of the bar of BIG; with SMALL in front
  it begins right of the bar of BIG, at least 6 px from it. A small point in the colour of the plate, 10 px high, goes
  down from its lower edge. From left to right, the end of this point lies between the two ends of the bar of the unit in
  front. The plate and its point stand from their first step on at the place that belongs to the unit in front at rest,
  and they do not move.
- While a unit is down its bar stays in its place and is empty, and its number, which is 0 then, is not drawn.
- `unit_down` keeps its size, its words and its time. For both units it stands in the middle of the empty bar and its
  field taken together, whole in them, with at least 2 px at its left and at its right, in white on the dark ground. It
  moves with the bar, so one sees whose words they are. When the unit stands up, the number comes back in the field.

### F4 The preview, the start band and the result screen

- What is wrong: the screens that teach the game show the columns too.
- What shows it: the pictures of the preview and of the start band at the commit before this one.
- The preview and the start band both have the same bars and the same tags as a match, in the same sizes, and their hits
  have no block any more. In the preview they stay at full light (G8 5.5), and no word of its band lies on them.
- The name line box and the lines of the start band do not move. The box is at least 6 px from every bar.
- On the result screen neither the bars nor the tags show through the dark layer (G22 2.2, G34 2.2). The checks of those
  two sections also show that the parts would be there in a match. For a unit that is down as the match ends, they look at
  its empty bar and field for this: its number and its fill are not drawn in a match either (F3).

### What may overlap

Two boxes overlap when they share an area; boxes that only share an edge (to within 0.01 px) do not. The box of a word is
that of its letters as drawn, with its plate. The plate of `will_fall` and its point are two boxes, looked at one by one.
The box of a bar is all of it, with its edge and its field; the box of a tag is all of it, with its point and its edge.
The box of a picture is that of its part that is not see-through. At every step of a match and of the preview, also while
the two change places:

- Never: the two bars, the tags of the hits, `will_fall`, the sign, the name tags and the SWAP button overlap each other.
  This holds for two tags too. `unit_down` lies in the bar of its own unit and overlaps none of the others. The sign ends
  at least 8 px above the plate of `will_fall`, and it does not touch a bar.
- Never: `will_fall` over the picture of a unit or a hunter. A picture of a unit or a hunter over a bar, a tag or a word.
  For `will_fall` the picture of a hunter is taken without its outline (G9 section 5), which stands about 3 px out from
  it: the plate may cover the top of the outline by at most 1 px. `05.md` gives how far it does.
- Never while both units stand and stand still (each moves by less than 0.1 px in a step): a bar over a part of the
  picture of a unit that is not see-through. This is looked at row by row of the picture, not by its box.
- Allowed: the pop-up words (`pop_both`, `pop_fell`, `pop_back`) over `will_fall`, as today for a few steps. They keep
  their places. `05.md` gives the number of such steps and the deepest overlap, in px. They overlap no bar, so none lies
  over `unit_down` any more.
- Allowed: a bar over a hunter; a bar over the other unit while the two change places; a tag over a hunter or a unit.
- No ring of the preview touches a bar (G34 2.1), and `pop_wasted` is at least 6 px from both bars (G19 2.4).

### 2.5 The letters

- The rules of G37 2.4 hold: every letter and digit at its size is made while loading, none is drawn from a picture made
  at a smaller size, Korean letters keep their three sizes, and no sheet is wider or higher than 2048 px.
- The list of the sizes made while loading changes only as the sizes in this section ask: a size that nothing uses any more
  goes. The minus sign of the tags is made too.

### 2.6 The README

- The SHA-256 values of the two Frontline Swap `.wasm` files are brought up to date, and the row "The two games" names
  this part too. Nothing else changes. The words under the cover picture stay until the captures come in: the picture
  there still shows the columns.

```
parts 3 to 13, 22, 25, 28, 31 to 36, 40, 41, 42 and 44 to 46
```

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. A test, which opens no window, both languages. It takes the bars, the tags and the words as the game draws them, not a
   list made for the test. It goes through whole matches on the default seed and on seeds 1 to 60, by each of the five
   autoplayers, one loop of the preview, and the start band after a match with the name `WWWWWWWW`.
   - At every step it meets the lines of "What may overlap", each bar, tag and word lies whole on the screen, and the end
     of the point of `will_fall` lies between the ends of the bar of the unit in front (at rest).
   - The exception of G19 2.6 for a hit that is still coming in is left in no check, neither in those of the board nor in
     those of the pictures: a tag counts from its first step on.
   - `05.md` gives the smallest gap of each and between what, the number of steps looked at, how many of them are in a
     change of places, how many have a unit down, how many have both down, how many show two hits or more, and how many
     show `will_fall` with BIG in front and with SMALL in front (none of these may be 0), and the time the test takes
     without optimisation.
   - The same check fails when a bar, a tag, `will_fall` or `unit_down` is moved onto its neighbour, for this test only,
     once for each. It fails by one limit alone, in both languages, in each of these cases: the plate of `will_fall`
     7 px below the sign; a bar 5 px from the name line box; `pop_wasted` 5 px from a bar; `unit_down` 1 px from an end of
     its bar and field; the end of the point of `will_fall` 1 px beside the bar of the unit in front; a tag cut by 1 px at
     x 960; the number 120 of BIG 3 px from the start of the fill, and 3 px from the left end of its field. Nothing
     overlaps in these cases.
2. The bar tells the truth. A test, for every HP from 0 to full in tenths and every size of hit:
   - the length of the fill is the HP on the scale of F1, to within 0.01 px, and the number is the one of G8 5.2; a unit
     that is down has no fill and no number;
   - the number of a unit that stands is at least 4 px from both ends of its field (F1); `05.md` gives the smallest gap on
     each side for BIG and for SMALL;
   - on the unit in front the red part is as long as the damage, at most the fill, and it is the whole fill exactly when
     landing that hit in the rules makes the unit fall (G8 check 9); `will_fall` shows at the same steps;
   - on the unit behind there is no mark, and with no hit in view there is none on either.
3. The hardest cases, set up in a test, both languages, whether or not a match reaches them: a health number of three
   digits and of one digit; HP of 1 tenth; two tags as close behind each other as the rules allow (39 steps); `will_fall`
   with BIG in front and the sign of a blocked hit, and with SMALL in front; each unit down, and both down.
4. A test, both languages: no letter is missing in the numbers 0 to 120, in the texts of the tags and in the words of F3.
   The same check fails, and names the letter, when one of them is taken out, for this test only.
5. Every other earlier test passes. A test line may change only where it pins or counts a column, the number above it, the
   block or the number of a hit, the list of the sizes and of their characters (2.5), the measure of G19 2.8 (F1),
   or a place, a size or a colour that section 1 names, or where the test of G36 check 9 takes the number of the hit;
   `05.md` names each with its reason and says which new line looks at the same thing now. No test is taken away without
   one, none is left out or ignored. Both reference files are byte-same.
6. The picture program of Frontline Swap, both languages, compared with the pictures written before this step: only pixels
   where a column, a block, their numbers, `will_fall` or `unit_down` was, or where a bar, a tag or one of these words now
   is, differ. The pixels of an unchanged word that differ by 1 level of 255 because the letters moved on their sheet are
   counted for each picture and named before the commit; the team says whether it takes them. Any other pixel that
   differs: say which picture and where. Gold Keeper needs no new pictures: no file that they are drawn from changes
   (check 13).
7. New pictures, not committed, both languages: from the default match played by Planner at match clock 505 and at 1432,
   and 1, 2 and 3 steps after a swap to each side; from the default match in which nobody presses at 880 and at 899;
   from the match of seed 2 in which nobody presses at 885; BIG in front with the sign and `will_fall`; each unit down;
   the preview at clocks 35, 71 and 100; and the start band. Before the commit the team looks at them, and at a match
   at its real pace; the session waits for the word to go on.
8. What the letters cost, before and after, as G37 check 8 says.
9. Build: the Frontline Swap `.wasm` of both web sets is built again as in check 1 of G31, in two folders with the same
   bytes; no home folder path in it. The Gold Keeper `.wasm` files stay byte-same. The pair check of G14 and the tests of
   the booth server pass.
10. Made by the team outside the session and not on the main server (not committed), headless Chrome, both languages, in
    a window of 1280 x 720 and of 844 x 390: the page opens to its preview within 10 s with no console errors, one match
    is played to its result screen, and the start band shows after it.
11. The capture commands are not run in this step. What the capture command does stays: the match, the clocks of the
    frames and of the cover, the files it writes. In its file only the test of G36 check 9 changes, where it takes the
    number of the hit from the screen (`-38`). A later commit brings the captures in (G36 section 3).
12. The repository check of G17 passes with its limits unchanged; `05.md` gives the README's lines and words.
13. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G38_frontline_swap_health_bars.md`. Existing files that may change: the Frontline Swap game source, its
    picture program and its tests (only where section 2 asks); the file of its capture command (only as check 11 says);
    the Frontline Swap `.wasm` in both web sets; `README.md` (2.6: three lines); `docs/air-sessions/05.md`;
    `docs/SESSIONS.csv` (`parts` becomes one more than at the commit before this one). The word files, `shared/`, every
    Gold Keeper file, every other file of the web sets and everything under `materials/` stay byte-same. Standing checks
    still hold: both trailers on every commit; no home folder path in any committed file; Hangul only where the G17
    checks allow it; every row of `materials/SHA256SUMS` passes.
