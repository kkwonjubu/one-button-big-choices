# G28 - The name of the set, and a NEXT PLAYER button on the menu page

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after the commit that
makes the captures again. One commit with two things on the plain web pages of G13. First, the two games get
one name together, `One Button, Big Choices`: it stands on the menu page, on the scoreboard page and in the
titles of these two pages. Second, when the name of the last player is still there, the menu page shows it
with a button that clears it at once. Today the name goes away after 20 s without input, so in a line of
visitors the next one can play under the name of the one before. No game, rule, `.wasm` file, clip, cover or
poster changes. No code is given; names are yours, except the keys and words below.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line | Fix |
|---|---|
| G13 section 2: the rows `menu_title`, `menu_top` and `board_title`; "27 keys" in section 1 (now 29) | 2.1 |
| `docs/spec/G13_words_ko.tsv`: the file as a whole | 2.1 |
| G13 section 4, first point: "Heading `menu_top`, then two cards side by side" | 2.2 and 2.3 |
| G13 section 4, the point on idle: what the page shows after the 20 s | 2.3 |
| G13 section 5, first paragraph: what stands above the two halves | 2.2 |
| `BOOTH.md`, section 5: the point on the GAMES button, which gets one more point after it | 2.4 |
| The README as the commit before this one has it, row "The booth pages": the parts it names | 2.4 |

## 2. The fixes

### 2.1 The words

| Key | English | Used in |
|---|---|---|
| menu_title | One Button, Big Choices | menu, tab title and heading |
| menu_top | Pick one and press | menu, the line under the heading |
| menu_name | Name: {name} | menu, the line under the heading |
| menu_next | NEXT PLAYER | menu, the button in that line |
| board_title | One Button, Big Choices: Scoreboard | scoreboard, tab title and top line |

- The two new keys stand right after `menu_top` in both word files. Every other key keeps its text and its
  place in the order.
- The new `docs/spec/G13_words_ko.tsv` is given with this spec: 30 lines, 29 keys, SHA-256
  `3875ebf0ff77ac678a6a9ad0ea17b589a22105cb7a65bfcf51bc426ef12e4790`. It is put next to the English file
  byte for byte.
- The test that holds the English file to the table of G13 section 2 now takes these five rows from this
  spec and the other 24 from G13.
- The titles of the two game pages stay `Gold Keeper` and `Frontline Swap` (in Korean their own words): the
  loading cover shows that title.

### 2.2 Where the name of the set stands

- Menu page: `menu_title` is the heading. It keeps the free space at both sides that G20 2.2 needs for the
  license link. It is one line at the sizes of check 4.
- The names of the two games stay as large as they are, and larger than the heading.
- Scoreboard page: `board_title` is one line above the two halves, smaller than the names of the games. The
  two halves keep everything they show.
- Nothing of this is drawn inside a game, on a loading cover, in a clip or in a poster.

### 2.3 The line under the heading

- The line shows one of two things:
  - no name in `booth.v1.name`: `menu_top`, as today;
  - a name there: `menu_name` with it, and the button `menu_next` beside it.
- What counts as a name, and how it is cleaned, is as in G11 section 1. The page never writes a name.
- The line has the same height in both cases, so nothing else on the page moves when it changes. A second
  tap at the place of the button, after it is gone, does nothing.
- The line always shows what the storage holds: when the page opens, when it comes back from the browser's
  history, when another window changes the storage, after the 20 s of G13, and after the button.
- The button does what `next_player` of the staff page does (G13 section 6): it removes `booth.v1.name` and
  writes the time to `booth.v1.reset`. The scores stay.
- When storage fails: if the page cannot get the name, the line shows `menu_top`, as with no name; if it gets
  the name but cannot remove it, the line goes on showing it. In both cases the cards open their games.
- It works with a tap or a click, and with the key N, held keys and keys with Ctrl, Alt or Cmd left out. N
  does nothing when there is no name. Space and Enter never press the button, also not right after it was
  tapped: they open the picked card, as G13 says. The keys that pick a card stay.
- Pressing it opens no game, picks no card and starts the 20 s again.
- It is easy to hit with a finger: at least 120 px wide, at least 44 px high at 1280 x 720 and at least 36
  px high at 844 x 390. It has at least 6 px of space to every card, to the license link and to the heading.
  It lies outside the 120 x 120 px of the staff door and does not lie over the place where the GAMES button
  of either game is drawn at the same window size, so a second tap on GAMES does not hit it.

### 2.4 The guide and the README

- `BOOTH.md`, section 5: right after the point on the GAMES button, one new point, letter for letter:

```
- When somebody is waiting, the next player presses NEXT PLAYER on the menu page (or the key N):
  it clears the name at once. The scores stay.
```

- README, table "What was made in JetBrains Air", row "The booth pages": the list of parts gets the part of
  this commit. Nothing else in the README changes; its title changes in a later step.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Words, in the normal test run: 29 keys, the same order and the same placeholder names in both files; the
   English file is the table of 2.1 and G13; the Korean file is byte-same to the one in `docs/spec/`; the
   data blocks and the tab titles of the two pages in both web sets agree with them; the pair check of G14
   passes.
2. The shared script stays ASCII, holds no text of either word file and is byte-same in both web sets.
3. In headless Chrome on a machine other than the main server (not committed), both languages, through the
   booth server:
   a. a name typed in Gold Keeper, GAMES: the menu shows this name and the button. A press on the button:
      the name is gone from the page and from the storage, the page stays, no card is picked, no game opens;
   b. then a match of each game: the first one asks for a name, and no new row has the old name. The rows
      that were stored before stay byte-same;
   c. the same with the key N; N without a name changes nothing in the storage; Ctrl + N, Alt + N and Cmd +
      N do not clear the name;
   d. after a tap on the button, Space and Enter do nothing while no card is picked, and with a picked card
      they open it once;
   e. two taps on the button 100 ms apart: no game opens;
   f. without a press, 20 s without input clears the name, and the line then shows `menu_top`;
   g. End this player on the staff page in a second window: the line of an open menu page changes at once;
   h. with storage that gives the page nothing but errors, and again with storage that holds no name:
      `menu_top` shows, both cards open their games, no console errors;
   i. with a name that the page can get, while every removal and every write fails: after a press on the
      button, and again after the key N, the line still shows this name, the stored rows are byte-same, both
      cards open their games, no console errors;
   j. all browser checks of G13 check 4 pass again.
4. Sizes, in the same browser, both languages, with no name, with `A` and with `WWWWWWWW`: the menu page at
   1280 x 720, 1920 x 1080, 844 x 390 and 667 x 375, the scoreboard at 1280 x 720 and 1920 x 1080 with three
   rows of `WWWWWWWW` in each half. Nothing is cut off, nothing scrolls, nothing touches anything else, and
   every limit of 2.2 and 2.3 holds. `05.md` gives the size of the button, its smallest space to its
   neighbours, and the size of the heading and of the names of the games.
5. The picture area of a card at 844 x 390 is at least 75% as high as at the commit before this one. If it
   is less, stop and say how high it is.
6. The page asks only for addresses of the local server during check 3.
7. Every other earlier test passes; `05.md` names each changed test line and why. The four `.wasm` files,
   the reference files, both word files of each game and everything under `materials/` are byte-same.
8. Before the commit the team looks at pictures of the menu page (no name, and with a name) and of the
   scoreboard page, in both languages, at 1280 x 720 and 844 x 390; the session waits for the word to go on.
   The pictures are not committed.
9. The repository check of G17 passes, with its limits unchanged; `05.md` gives the README's lines and
   words.
10. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G28_set_name_next_player.md`. Existing files that may change: `index.html` and `board.html`
    in both web sets, the shared script of these pages in both web sets, the two word files in
    `page_words/`, their tests, `docs/spec/G13_words_ko.tsv`, `BOOTH.md` and `README.md` (2.4),
    `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes the number of the part of this commit).
    Standing checks still hold: both trailers on every commit; no `/Users/` in any committed file; Hangul
    only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
