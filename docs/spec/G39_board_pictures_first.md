# G39 - The scoreboard: today's first twice as large, and a picture of the game behind each half

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after the captures of G36 section 3
came in. One commit of its own. The scoreboard page of G13 is for a second monitor, where people see it from farther away
than a game. Now it has words and numbers only, and today's first, the one score to beat, is 41 px high in a window of
1280 x 720. This step makes that line up to twice as large, puts the background of each game, dark, behind its half, and
its figures beside its name. No word, value, order or rule changes, nothing new moves, and no file comes in. No game
source, `.wasm` file, menu page or staff page changes. No code is given; names are yours. Where a place or a darkness is
not given, you choose it and write the chosen values in `05.md`.

A unit in this spec is the one of the style sheet of the page, `--u`: 1% of the width of a window of 16:9 or taller.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where section 2 and one of these lines differ, section 2 holds:

| Earlier line | Section |
|---|---|
| G13 section 1: the plain dark colour `#101218` as all that stands behind the words of the scoreboard; it stays under the pictures | F2 |
| G33 2.3: "The blinking of rows in G13 section 5 stays as it is", for the ground of a row that blinks and the colour of its rank | F3 |
| G33 check 5 d: "every text that the page had at the commit before this one has the font size that it had there", for today's first; the other texts keep theirs | F1 |
| The README as the commit before this one has it, row "The booth pages": the parts it names | 2.4 |

What stays, as the earlier specs have it:

- What each half shows and in which order; today's first in gold with name and value; a new row blinks for 8 s; the
  staff door (G13 section 5, G33 2.6).
- Today's first is the largest number of its half; the digits of the total are at most 0.8 times as high, and the total
  is not gold; the question has the white of the names (G33 2.5 and 2.6).
- Nothing else in a half moves when a match comes in, when the 8 s end or at midnight (G33 2.6).
- In a window flatter than 16:9 the page becomes smaller together; first the two lines of G33 2.5 go, then the block of
  the total; the smallest text is at least 20 px in a window at least 1250 px wide and at least 600 px high.
- The two pages differ only in the language, the title and the words (G14).

## 2. The changes

### F1 Today's first, up to twice as large

- What is wrong: the score to beat is little larger than the three rows under it, 3.2 units against 2.4.
- What shows it: a test for the new size fails at the commit before this one, where `.first .top` has 3.2 units.
- Name and value of today's first are 6.4 units high in font size, both the same. They stand on one line, the name at the
  left edge of the half and the value at the right edge, as now.
- If the two do not fit on one line with the space of 2 units between them, both become smaller together, just as far as
  they need to. No letter is cut off and the name never goes on to a second line. This is what the page does for the
  added value beside the total (G33 2.3): the script measures and sets the size. It never becomes smaller than the 3.2
  units of now: the longest name, `WWWWWWWW`, with `9999` or with `999.9 m` still fits at more than that.
- The size is right at once after each of these: a new first, a first that gets its name, a row that goes away, and a
  window that changes its size. The page must not wait for its next look for this. A short name after a long one is large
  again.
- The box of the line is 7.62 units high (now 5.6) with a line height of 1.19 (now 1.3), whatever stands in it: a short
  name, a long one, or `board_none`. So nothing under it moves.
- `board_none` keeps its size.
- To make room in a flat window, the numbers of the style sheet change: the height of the window is divided by 51 where
  only the two lines of G33 2.5 are gone (now 49), and by 43.5 where the block of the total is gone too (now 41.5). The
  block goes in windows up to 599 px high (now 576). The reason for 51 and 599: at 600 px the smallest text, 1.7 units,
  is exactly 20 px, and at 599 px it would be less. The other limit, 702 px, stays. The comments of the style sheet that
  explain these numbers change with them.

### F2 A picture behind each half

- What is wrong: the page shows nothing of the two games but their names.
- What shows it: the style sheet of the page at the commit before this one names no picture.
- Behind the words of each half stands, dark, the background of its game, and in front of it the figures of the game.
  Only these files, which both web sets already have:

| Half | Background | Figures |
|---|---|---|
| Gold Keeper | `gold-keeper/assets/gold-keeper/art/bg.png` | the scout, one cell of `gold-keeper/assets/gold-keeper/art/scout_look.png` |
| Frontline Swap | `frontline-swap/assets/frontline-swap/art/bg8_wall.png` | SMALL at the left and BIG at the right, one cell each of `small_stand.png` and `big_stand.png` in the same folder |

- The loading covers, the clips and the posters are not used: the numbers in them would look like scores here.
- The sheet `scout_look.png` is the smallest of the scout, 3.7 MB when unpacked. The page stays open all day, and the
  large sheets take up to 30.9 MB. The cells and their sizes are in the `.txt` file beside each sheet.
- The style sheet alone puts them there. The elements of the page stay as they are, no picture element is added, and the
  pictures are not in the way of a press or of the staff door.
- The pictures stand still: no cell changes and nothing fades or slides.
- The figures stand in the free space at the right of the name of the game: between the right end of this name and the
  right edge of the half, below the line `board_title` and above today's first. No figure stands among the three rows,
  where it would come between a name and its value. Each is whole and in its own proportions.
- The cell of the scout is 8.4 units high, that of BIG 8.4 too. SMALL is drawn at the scale of BIG, as in the game, so its
  cell is 6.05 units high; the feet of the two are on one line. The figures stand at the right end of the half, with
  their feet just above the box of today's first. They have 0.85 times the brightness of their sheets, so they are easy
  to see but do not draw the eye before today's first.
- A figure overlaps nothing else of the board, in any state of the page. What this looks at: `board_title`, the name of
  the game, `today`, the box of today's first with the ground of its blink, the block of the total with the added value,
  the line, `board_best`, each of the three rows as a whole band from its rank to its value, the two lines of G33 2.5, and
  the line between the halves. The box of a text is the one that the browser gives for its letters.
- The figures have room in every window of check 4, so no rule hides them. No text moves or becomes smaller for them.
- Behind the three rows and the two lines of G33 2.5 the background is darker than elsewhere, so that the eye goes from a
  name to its value without a pattern between them: the lightest grey there is 40. Elsewhere the table below holds.
- The background must not become so dark that nobody sees it. Where no text stands, at the right of the block of the total
  and above the line, its lightest grey is at least 45 for Gold Keeper and at least 35 for Frontline Swap, at 1280 x 720.
- The words win over the pictures. Every text of the board has a contrast of at least 4.5 to 1 (as WCAG 2 counts it)
  with the lightest pixel behind it, in every state of the page. For the colours of the page this is the lightest grey
  that may stand behind a text:

| Text | Colour | Lightest grey behind it, 0 to 255 |
|---|---|---|
| small labels, ranks, `board_title`, `board_none` | `#96a0b4` | 55 |
| today's first, the added value, the note while it is gold | `#ffc83c` | 89 |
| names of the games, rows, total, question | `#eef0f6` | 109 |

- If a picture does not come, the page looks as it does without this fix, with every text in its place: the ground
  `#101218` stays under the pictures.

### F3 Three colours

- What is wrong: `board_none` (`#6c7180`) has a contrast of 3.84 to 1 with the ground of the page, and the rank in a row
  that blinks 3.56 to 1 with the gold ground of that moment. That ground lets 72% of what is under it through; over grey
  55, the lightest that F2 allows under a label, the gold text of the row has only 4.0 to 1.
- What shows it: a test that works these contrasts out from the colours of the style sheet fails at the commit before this
  one. The lines are the colour in `.first .none`, the colour in `.rank`, and the background in the keyframes `blink`.
- `board_none` is `#96a0b4`, the grey of the small labels (7.12 to 1 on the ground of the page).
- The ground of a row that blinks is `#534522`, not see-through. It is the colour that the old one gives on the plain
  ground of the page. The rank is gold while the rest of its row is gold (6.06 to 1), and grey again when the row goes
  back.
- When it blinks, for how long, and what blinks stay as they are.
- The colours of the staff page stay, `#6c7180` of its empty list too.

### 2.4 The README

- Table "What was made in JetBrains Air", row "The booth pages": the number of the part of this commit goes to the end of
  the list of parts. With this commit as part 48, and if no step before it changed this row, the list is as below.
  Nothing else in the README changes.

```
parts 14 to 17, 38, 39, 41 and 48
```

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. A test on the styles of both pages: today's first has 6.4 units, its box 7.62 and its line height 1.19; every other
   text has the size it had at the commit before this one. All limits of G33 2.6 hold in the eight windows of the test
   of G33 check 5, and in 1280 x 599, 1280 x 577 and 1280 x 560 too: nothing is higher than the window, at least 8 px
   are free at 1280 x 720, the smallest text is at least 20 px in each. `05.md` gives for each window the unit, what is
   gone, the smallest text and the free space.
2. A test on the colours of both pages: the contrasts of F3, worked out from the style sheet, are at least 4.5 to 1; the
   ground of the blink is not see-through; the colours of the staff page are those of the commit before this one.
3. A test on the pictures of both pages: the style sheet names the five files of F2 and no other picture; each is in the
   web set of the page; the ground `#101218` stays; each figure has 0.85 times the brightness of its sheet; no element was
   added to a half and no rule moves or changes a picture in time.
4. Before the commit, by the team, outside the session and not on the main server (not committed): headless Chrome, both
   web sets, at 1280 x 720, 1366 x 768 and 1920 x 1080, and the English set at 1280 x 600, 1366 x 600, 1280 x 560 and
   1024 x 768 too. For every text of the board, the contrast of its colour with the lightest pixel behind its box, taken
   from a picture of the page with its texts hidden, is at least 4.5 to 1. The states:
   - short names (`FAN3` with `402`, `FAN1` with `149.0 m`);
   - `WWWWWWWW` in today's first, in the three rows and beside the total, with `9999` and `999.9 m`;
   - no match;
   - a row and today's first in the gold moment of the blink;
   - within the 8 s of a new match.
   The same measurement fails on a page changed for this check only, whose pictures are made lighter until one text has a
   contrast between 4.3 and 4.5 to 1, and it names that text.
   In the same pictures, outside the gold moment of the blink, no pixel behind the bands of the three rows and the two
   lines of G33 2.5 is lighter than the grey 40, by the lightness that WCAG 2 uses. This fails on a page changed for this
   check only, where the lightest pixel of that part is the grey 41, 42 or 43 and every text still has 4.5 to 1.
   At 1280 x 720 with short names and no added value, both web sets, the lightest pixel of each background is measured in
   the part of the half below the box of today's first, above the line, and from the right end of the widest text of the
   block of the total to the right edge of the values: at least the grey 45 for Gold Keeper and 35 for Frontline Swap,
   by the same lightness. On a page changed for this check only, which has the figures but no backgrounds, this line
   fails for both games and no other line of this check fails.
5. By the team, in the same way: the size and the place of the line of today's first.
   - Short names are at 6.4 units. The longest name is on one line, whole, at 3.2 units or more, with `9999` and with
     `999.9 m`. `05.md` gives the sizes.
   - From a short first to the longest and back, from `---` to the longest name, and from no match to a match: every other
     text of the half keeps its place to within 0.1 px.
   - With the longest name, the window goes from 1280 x 600 to 1280 x 720, and from 1920 x 1080 to 1280 x 720: in a
     picture less than 1 s after each change, and before the next look of the page, name and value are whole and on one
     line.
   - With a script changed for this check only, which does not fit the line, this check fails with the longest name.
6. By the team, in the same way: a page changed for this check only, in which the address of every picture is wrong,
   shows all texts in the same places and sizes, each with a contrast of at least 4.5 to 1. The only errors in its
   console are those pictures. The page itself has no console errors, and asks only for addresses of the local server.
7. By the team, in the same way, both languages, in all windows and states of check 4: the figures are whole and
   have the heights of F2, and the area that a figure has in common with each thing named in F2 is 0. `05.md` gives the
   smallest gap and to what. The same measurement fails on three pages changed for this check only, where a figure keeps
   its height and only its place changes, each time for what is named here and for nothing else:
   - a figure moved left until it is 1 px deep in the box of the name of the game: that name;
   - a figure moved down until it is 1 px deep in the box of today's first: that box;
   - with short names in the rows, a figure moved down among the three rows, between the names and the values: the bands of
     one or more rows, and no letter. The three bands are 11.88 units high together, so a figure of 8.4 fits in them.

   Nothing moves while the page is at rest. At rest means: the blink, the added value and the gold note of the last match
   are over before the first picture, and no match, name, deletion, change of the window or midnight comes until after
   the second. In two pictures of such a page, with short names and taken 10 s apart, no pixel differs by 2 or more of 255
   in any of its three colours. `05.md` gives how many differ by 1. This fails on a page changed for this check only, at
   rest in the same way, where the scout goes to the next cell of its sheet between the two pictures.
8. By the team, two windows through the booth server: one match of each game from its start press to its result screen, by
   a script. Its row and its value come to the scoreboard as before. The staff page opens by the hold in the corner and by
   the keys, looks as before, and a row can be deleted.
9. Every other earlier test passes. A test line may change only where it pins the size of today's first or the colours of
   F3; `05.md` names each with its reason. No test is taken away, left out or ignored.
10. Before the commit the team looks at pictures of the page: short names, the longest names, no match and a row that
    blinks, in both languages at 1280 x 720, and one at 1920 x 1080 and at 1280 x 600. The session waits for the word to go
    on. The pictures are not committed.
11. The shared script stays ASCII, holds no text of either word file and is byte-same in both web sets. It stores nothing
    new. The pair check of G14 and the tests of the booth server pass.
12. The repository check of G17 passes with its limits unchanged; `05.md` gives the README's lines and words, and the
    number of addresses that its check 8 now counts.
13. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G39_board_pictures_first.md`. Existing files that may change: `board.html` and
    `shared/menu_board.js` in both web sets; `games/gold-keeper/tests/menu_board.rs`; `README.md` (2.4: one line);
    `docs/air-sessions/05.md`; `docs/SESSIONS.csv` (`parts` becomes one more than at the commit before this one). The
    menu pages, all word files, every `.wasm` file, all game source, every other file of the web sets and everything under
    `materials/` stay byte-same. Standing checks still hold: both trailers on every commit; no home folder path in any
    committed file; Hangul only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
