# G33 - What everyone here did today, on the scoreboard

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G28. One commit with
three things on the scoreboard page of G13. First, each half shows what all matches of today add up to, and
for 8 s what the match that just ended added. Now that page shows today's first and the best three of all
days, so a visitor whose match is neither leaves no mark there. Second, each half gets one question to keep in
mind while watching a real match. Third, in a window flatter than 16:9 the whole page becomes smaller
together, so that all of it shows in a usual browser window too. No game, rule, `.wasm` file, menu page, clip,
cover or poster changes, and nothing new is stored. No code is given; names are yours, except the keys and
words below.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line | Fix |
|---|---|
| G13 section 2, the word table: the row `board_none`, and the number of its keys as G28 left it (29) | 2.1 |
| `docs/spec/G13_words_ko.tsv`: the file as a whole | 2.1 |
| G13 section 5, first paragraph: what each half shows, and "text sized by the window width" for windows flatter than 16:9 | 2.2 to 2.6 |
| G28 2.2: the size of the line `board_title`, in windows flatter than 16:9 | 2.6 |
| `BOOTH.md`, section 4: the point on the scoreboard, which gets new words and one more point after it | 2.6 |
| G15 section 9, check 6: "One page: at most 80 lines." This step takes the guide past 80 lines; the limit is now 100 lines | 2.6 |
| The README as the commit before this one has it, row "The booth pages": the part numbers it names | 2.6 |

## 2. The fixes

### 2.1 The words

| Key | English | Used in |
|---|---|---|
| board_none | No scores to show today | scoreboard |
| total_gk | TOTAL GOLD TODAY | scoreboard |
| total_fs | TOTAL DISTANCE WALKED TODAY | scoreboard |
| total_note | Times played: {count} | scoreboard |
| total_add | +{value} | scoreboard |
| watch_head | WATCH FOR THIS IN A REAL MATCH | scoreboard |
| watch_gk | Stay for more, or go back safe? | scoreboard |
| watch_fs | Who goes in front? | scoreboard |

- `board_none` keeps its place and gets a new text. It also shows when the staff has deleted the rows of today
  or when the storage cannot be used, and in both cases the new text is true.
- The other seven keys are new and stand in this order right after `board_best` in both word files. Every
  other key keeps its text and its place, `no_rows` of the staff page among them. With them the files have 36
  keys.
- The new `docs/spec/G13_words_ko.tsv` is given with this spec: 37 lines, 36 keys, SHA-256
  `ce5e18f88bdd19c47b95fa47d568afda88306a21e3091e16fbe21e0726d8148c`. It is put next to the English file byte
  for byte.
- The test that holds the English file to the tables of the specs takes these eight rows from this spec and
  the others from where it takes them at the commit before this one.
- The test that holds the data block of the scoreboard page to the column "Used in" takes these seven keys and
  their place in the same way.

### 2.2 What is added up

- For each game: the rows that G13 ranks (the default seed) whose time is today, as G13 section 3 says what
  today is. A row with ms 0 is not of today. The count is the number of these rows, also of those with the
  value 0. It is a number of matches; no text says that it is a number of people.
- Gold Keeper: the sum of the values. Frontline Swap: each value is first brought to a tenth of a metre, as
  the page shows it, and these are added. So the total before, plus the value shown for the new match, is
  the new total, also to the eye.
- The total is worked out from the stored rows at every look, never kept as a number of its own. So a reload
  gives the same total, and a row that the staff takes away is gone from the total and from the count at the
  next look.
- Shown form: a comma between groups of three digits, the same in both languages and on every computer;
  Frontline Swap with one decimal and ` m` (`5,104.3 m`).
- A sum that a whole number of JavaScript cannot hold exactly (above 9007199254740991) is not shown; the
  block is then hidden as in 2.4.

### 2.3 The match that just ended

- For 8 s after a new match is seen, its value stands beside the total as `total_add`, with its name after it,
  in gold: `+280  FAN1`. A match without a name (`---`) shows the value alone.
- A match is the same match when value, seed and ms are the same; the name does not count. The first match of
  a visitor is stored as `---` and gets its name a little later: then only the name comes in beside the value.
  The 8 s do not start again, and nothing is added a second time. If two stored rows have the same value,
  seed and ms, they are two matches: a new one is seen when there are more of them than at the last look.
- A new match with the value 0 shows no `+0`. The count goes up, and the line `total_note` is gold for the
  8 s.
- Two new matches of one game at one look: both are in the total and in the count, and the later one (by ms;
  if equal, the later row) is shown. A new match within the 8 s of another takes its place, with 8 s of its
  own. The two games do this each for itself.
- On the first look nothing is new. A row that goes away is never a new match, and if it is the one shown,
  it stops being shown at that look. "Delete all" of a game empties its block at once.
- A look at which the storage gives an error shows no rows, as today, and keeps what was seen before it. So
  when the storage answers again, the old rows are not taken for new ones here.
- The added value and the gold of the note go away when their 8 s end. They do not wait for the next look,
  which can come up to 5 s later.
- The blinking of rows in G13 section 5 stays as it is, and so do the ranks: of equal values the earlier one
  stands higher, as on the result screens of the games.

### 2.4 No matches, blocked storage, midnight

- While the total is 0, the label, the number and the added value are hidden. `total_note` shows from the
  first match of today on. With no match today both are hidden, and `board_none` says so, as now.
- With blocked storage the page looks as with no rows: no total, no note, no error in the console. The lines
  of 2.5 show.
- When the day changes, the total and the count start again within the 5 s in which the page looks by itself,
  together with today's first. A match that ended before midnight is not shown as new after it. A match that
  starts before midnight and ends after it belongs to the new day (its ms is that of its end).

### 2.5 The line on what to look for

- Under the three rows of `board_best`: `watch_head`, small and grey, and under it `watch_gk` or `watch_fs`,
  on one line. They stand there all the time and do not depend on any row.
- The question has the white of the names in the three rows. Gold and yellow would pull the eye away from
  today's first.
- They ask a question and claim nothing else. No name of a game, a team or a player is added to them.

### 2.6 Place, size, the guide and the README

- Order in each half, from top to bottom: the name of the game; `today` with today's first; the block of 2.2
  to 2.4; the line; `board_best` with its three rows; the two lines of 2.5.
- Today's first stays the largest number of its half. The digits of the total are at most 0.8 times as high
  as those of today's first, and the total is not gold. Gold is for today's first and for what is new.
- Every new text is at least 20 px high in font size at 1280 x 720. `watch_gk` and `watch_fs` are not larger
  than the number of the total.
- To make room, two spaces of the page may become smaller: the one under the name of a game, and those above
  and below the line in each half. If that is not enough, so may the space around `board_title`. In a window
  of 16:9 or taller, no text that the page has at the commit before this one becomes smaller. 1366 x 768
  counts as 16:9.
- The block keeps its height whether the added value, the note or the number shows or not: nothing else in
  the half moves when a match comes in, when the 8 s end, or at midnight.
- The added value stands on the same line as the total, at the right edge of the half. It never covers or
  pushes away the total. If a name is too long for the line, the added value becomes smaller; it is not cut
  off.
- In a window flatter than 16:9 the whole page becomes smaller together, the line `board_title` with it, so
  that all of it shows and nothing is cut off at the edge of the window. The sizes keep their proportions to
  each other.
- Only when the smallest text would come under 20 px because of that, the two lines of 2.5 go; if that is not
  enough, the block of the total goes too. What stays then takes the room that is free, so that in a window at
  least 600 px high its smallest text is 20 px or more again. In a lower window it may be smaller. Today's
  first and the three rows are always whole. In a window so narrow that its width already brings a text under
  20 px, nothing goes for that reason.
- The style sheet alone does this, without the script.
- `BOOTH.md`, section 4: the point on the scoreboard gives way to these two points, letter for letter:

```
- Scoreboard, in a second window of the same browser, full screen on the second monitor: http://127.0.0.1:8080/board.html
  Not in a new tab: a game can pause while its tab is behind another tab.
- Under today's best, the scoreboard adds up all matches of today and shows what the last one added.
  A row deleted on the staff page leaves the total too.
```

- README, table "What was made in JetBrains Air", row "The booth pages": the number of the part of this commit
  goes to the end of the list of parts, after "and"; the numbers that are there stay. With this commit as
  part 39, and if no step after G28 changed this row, the list is `parts 14 to 17, 38 and 39`. The names
  of the files in this row stay, and nothing else in the README changes.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Words, in the normal test run: 36 keys, the same order and the same placeholder names in both files; the
   English file is the tables of 2.1, G28 and G13; the Korean file is byte-same to the one in `docs/spec/`;
   the data blocks of the scoreboard page in both web sets agree with them; the pair check of G14 passes.
2. The shared script stays ASCII, holds no text of either word file and is byte-same in both web sets.
3. In headless Chrome on a machine other than the main server (not committed), both languages, by a test page
   that loads the shared script or with rows put into the storage; the list of cases with the expected and
   the measured text goes into `05.md`:
   a. 1, 5 and 48 rows of today in each game, mixed with rows of another seed, of the day before and with
      ms 0: total and count are those worked out by hand;
   b. Frontline Swap, values that end in 49, 50 and 51 mm: total before, plus the value shown, is the total
      after;
   c. a new row `---`, and 3 s later the same row with a name: one addition to total and count; the value
      shows alone and then with the name; it goes away 8 s after it first came, not later;
   d. the same with a name that is there from the start;
   e. a new row with the value 0: no `+0`; the count goes up and the note is gold for 8 s;
   f. two new rows of one game at one look; a second one 3 s after the first; one new row in each game at
      one look; two rows with the same value, seed and ms;
   g. a row deleted on the staff page, once while it is the one shown and once later; "Delete all" of one
      game: total and count follow at once, nothing shows as new, the other half does not change;
   h. the clock of the page moved over midnight while the page is open: both blocks start again within 5 s;
      a row of the day before is not shown as new;
   i. no rows; storage that gives only errors; storage that fails at one look and works at the next: the
      texts of 2.4, nothing new after the failure, no console errors;
   j. a sum above the limit of 2.2: the block is hidden, the rest of the page is as before.
4. The same browser, two windows, through the booth server: one match of each game from its start press to
   its result screen, by a script. The value on the result screen, the value beside the total and the rise of
   the total are the same number. All browser checks of G13 check 4 pass again.
5. Sizes, both languages, at 1280 x 720 and 1920 x 1080, with `WWWWWWWW` in today's first, in all three rows
   and beside the total at the same time, totals of `99,999` and `99,999.9 m`, a value of `+999` and
   `+162.0 m`, and the count 999: nothing is cut off, nothing scrolls, nothing touches anything else, and
   every limit of 2.6 holds. The place of every element is the same before, during and after the 8 s.
   `05.md` gives the font sizes, the digit heights and the free space at the bottom, which is at least 8 px at
   1280 x 720. Then, in both languages and with the same long texts:
   a. 1920 x 940 and 1440 x 780: everything shows, and the smallest text is at least 20 px;
   b. 1366 x 650: today's first, the block of the total and the three rows show; the two lines of 2.5 may be
      gone. 1280 x 600: today's first and the three rows show; the rest may be gone;
   c. in all of these nothing is cut off, nothing scrolls and nothing touches anything else, and what is gone
      went in the order of 2.6;
   d. 1280 x 720, 1366 x 768, 1920 x 1080 and 1280 x 1024: every text that the page had at the commit before
      this one has the font size that it had there.
6. The page asks only for addresses of the local server during checks 3 and 4.
7. Every other earlier test passes; `05.md` names each changed test line and why. The menu page of both web
   sets, the four `.wasm` files, the reference files, both word files of each game and everything under
   `materials/` are byte-same.
8. Before the commit the team looks at pictures of the scoreboard page in both languages at 1280 x 720: no
   match today, 10 matches, 48 matches, and within the 8 s of a match that is not among the best three; and
   one at 1920 x 940 with 48 matches. The session waits for the word to go on. The pictures are not
   committed.
9. The repository check of G17 passes, with its limits unchanged; `05.md` gives the README's lines and words.
   `BOOTH.md` has at most 100 lines (section 1); `05.md` gives its number of lines.
10. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G33_board_day_totals.md`. Existing files that may change: `board.html` and the shared script
    of these pages in both web sets, the two word files in `page_words/`, their tests,
    `docs/spec/G13_words_ko.tsv`, `BOOTH.md` and `README.md` (2.6), `docs/air-sessions/05.md`,
    `docs/SESSIONS.csv` (`parts` becomes the number of the part of this commit). Standing checks still hold:
    both trailers on every commit; no `/Users/` in any committed file; Hangul only where the G17 checks allow
    it; every row of `materials/SHA256SUMS` passes.
