# G43 - The Riot Games line of the menu can be read

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G42. One commit of its own.
The menu page of both web sets has the Riot Games notice as its bottom line. It is there so that players see it, but it
is dark grey on a dark ground and at most 13 px high. This step changes two values of its rule in the style sheet: the
colour and the font size. The words, the place and the order of the lines stay. No other page, script, game source,
picture or `.wasm` file changes. No code is given; names are yours.

In this spec "the notice" is the element `.notice` of the menu page. G41 has a layer that it calls a notice too; that
layer does not change.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where section 2 and one of these lines differ, section 2 holds:

| Earlier line | Section |
|---|---|
| G13 section 4, "Bottom line, small and grey": how small and which grey. The rest of that point stays | F1, F2 |
| The README as the commit before this one has it, row "The booth pages": the parts it names | 2.3 |

What stays, as G13 and G16 have it: the notice is the last line under the cards, in English in both sets, marked
`lang="en"`, letter for letter, once. The cards fill the window without scrolling.

## 2. The changes

### F1 The colour

- What is wrong: the notice is `#6c7180` on the ground `#14161c`, a contrast of 3.71 to 1 (as WCAG 2 counts it).
- What shows it: a test that works the contrast out from the style sheet, with 4.5 to 1 as its limit, fails on both menu
  pages at the commit before this one.
- The notice is `#b8bdc9`, the colour that the same notice has on the licenses pages: 9.61 to 1.
- The edge of the license link keeps its `#6c7180`; it is no text.

### F2 The size

- What is wrong: the font size is `clamp(8px, min(1.7vh, 0.95vw), 13px)`, so it is never above 13 px.
- What shows it: a test with the least sizes of the table fails on both menu pages at the commit before this one, in
  each of the six windows.
- The font size is `clamp(8px, min(2.22vh, 1.24vw), 17px)`.

| Window | Now, px | At least, px |
|---|---|---|
| 1280 x 720 | 12.16 | 15.8 |
| 1920 x 1080 | 13 | 17 |
| 1280 x 600 | 10.2 | 13.3 |
| 844 x 390 | 8 | 8.6 |
| 667 x 375 | 8 | 8.2 |
| 2560 x 1080 | 13 | 17 |

- The other four values of the rule stay: `flex`, `margin`, `text-align` and `line-height`.
- The notice may take one line more than now. At 1920 x 1080 it has two lines instead of one.
- A higher notice takes its room from the cards, as the styles have it now. In a flat window their pictures become a
  little smaller. Nothing above the cards moves.

### 2.3 The README

- Table "What was made in JetBrains Air", row "The booth pages": the number of the part of this commit goes to the end of
  the list of parts. With this commit as part 51, and if no step before it changed this row, the list is as below.
  Nothing else in the README changes.

```
parts 14 to 17, 38, 39, 41, 48, 49 and 51
```

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. A test in `games/gold-keeper/tests/menu_board.rs` reads the style sheets of both menu pages. It has four limits:

   | Limit | A copy changed for this check only, which breaks this limit and no other |
   |---|---|
   | a: the contrast of the notice with the ground of the page is at least 4.5 to 1 | both pages with the old colour |
   | b: in each of the six windows the font size is at least that of F2 | both pages with the old font size |
   | c: the rule of the notice is the same in both sets | one page with the colour `#c8ccd8` |
   | d: the other four values of the rule are those of the commit before this one | both pages with `line-height: 1.4` |

   The test shows that each copy breaks its own limit only. `05.md` gives the contrast and the six sizes, and shows that
   limits a and b fail on the pages of the commit before this one, and c and d do not.
2. All other tests pass unchanged, in both languages; `check6_riot_notice_on_the_menu_once_and_marked_english` is among
   them. No test is taken away, left out or ignored.

Checks 3 and 4 are made by the team before the commit, outside the session and not on the main server (not committed):
headless Chrome, both web sets, in the six windows of F2, with no name and no scores, and with the name `WWWWWWWW` and
a row of this name in both boards (`9999` and `999.9 m`).

3. In every one of these runs:
   - a: the notice and each of its lines lie inside the window, and nothing on the page is larger than its room, so
     nothing is cut off and nothing would scroll;
   - b: the notice and the cards have no area in common, and at least 3 px are between them;
   - c: every text of a card is whole and inside its card, and the picture of a card, the element `.panel`, is at least
     97% as high as at the commit before this one. The empty space around it (`.pic`) may become less;
   - d: every element above the cards has the place and size that it had at the commit before this one, within 0.1 px;
   - e: the page has no console errors and asks only for addresses of the local server.

   Each of a to d fails, in one window or more, on a page changed for this check only, and the other three then pass in
   all windows: a with the notice moved 40 px down (`position: relative; top: 40px`), b with the notice moved up onto
   the cards in the same way, c with a font size so large that only the picture is under its limit, d with the
   heading moved 1 px down in the same way as in a. `05.md` gives for each window the lines of the notice, and the
   height of the picture before and after.
4. The team looks at pictures of the menu page in both languages, in the six windows. The session waits for the results
   of checks 3 and 4 and the word to go on.
5. The repository check of G17 passes with its limits unchanged. The README keeps its three counts, 150 lines, 217 words
   to the end of "Run it" and 895 in all: the row of 2.3 is in a table, and tables are not counted.
6. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G43_menu_riot_line.md`. Existing files that may change: `web/index.html` and `web_en/index.html` (two
   values each), `games/gold-keeper/tests/menu_board.rs` (new lines only), `README.md` (2.3: one line),
   `docs/air-sessions/05.md` and `docs/SESSIONS.csv` (`parts` becomes 51). Everything else stays byte-same: the clips and
   posters of the cards, every script, every `.wasm` file, all game source and everything under `materials/` among it.
   Standing checks still hold: both trailers on every commit; no home folder path in any committed file; Hangul only
   where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
