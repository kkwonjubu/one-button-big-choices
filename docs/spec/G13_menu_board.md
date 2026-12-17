# G13 - The game menu page, the scoreboard page and the staff page

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G12.
Two plain web pages tie the two games together: a menu where a visitor picks a game, and a scoreboard
for a second monitor. The scoreboard page also holds the staff page. Both only use the local storage of
this browser; nothing is sent anywhere. Plain HTML, CSS and JavaScript, no library. No code is given;
names are yours, except addresses, storage keys and words.

## 1. Files and addresses

| What | Address, from the root of the Korean web set `web/` |
|---|---|
| Menu page | `index.html` |
| Scoreboard page | `board.html` |
| Staff page (a layer of the scoreboard page) | `board.html#admin` |
| Shared script of both pages | in `shared/` (the folder of G12) |

- The scripts are ASCII only and hold no screen words. Each page holds its words as a small data block
  (key to text), and the script fills them in. So the English set (G14) uses the same script bytes.
- Words: two `key<TAB>text` files in the form of G5. The English one is written from the table of section 2. The
  Korean one is `docs/spec/G13_words_ko.tsv` (27 keys), given with this spec and put byte for byte next to the
  English one. A test compares the data block of each page with the file of its language: every key the page
  uses has the same text.
- Both pages: UTF-8, `lang` of the set, an empty icon line (so no icon request), a "noindex" meta line,
  the system's sans-serif fonts, no text selection, no context menu, dark colours (page `#14161c` menu,
  `#101218` scoreboard, text `#eef0f6`, gold `#ffc83c`).

## 2. Words (English)

| Key | English | Used in |
|---|---|---|
| menu_title | Pick a game | menu, tab title |
| menu_top | Pick one and press | menu, heading |
| name_gk | Gold Keeper | both pages |
| when_gk | Press to bank before the hunter reaches you | menu |
| name_fs | Frontline Swap | both pages |
| when_fs | Big hit coming? Press to put BIG in front | menu |
| today | Today's best | both pages |
| best | All-time best | menu |
| none | none yet | menu |
| rotate | Rotate your phone | menu |
| licenses | Licenses | menu, spoken name of the small link |
| board_title | Scoreboard | scoreboard, tab title |
| board_none | No matches today yet | scoreboard |
| board_best | BEST 3 (all days) | scoreboard |
| staff | Admin | staff page, heading |
| save | Download TSV | staff page |
| next_player | End this player | staff page |
| close | Exit | staff page |
| del | Delete | staff page |
| del_sure | Press again to delete | staff page |
| all | Delete all for this game | staff page |
| all_sure | Press again to delete all | staff page |
| rows | rows: {count} | staff page |
| no_rows | No matches | staff page |
| next_done | Name cleared, game window sent to the menu | staff page |
| save_done | Downloaded: {file} | staff page |
| store_fail | Storage is blocked; nothing was changed | staff page |

The two game names are the `title` words of the two games; a test checks that they agree.

## 3. Getting the boards

- Keys and form as the games write them (G6 section 2, G10b section 2): `gold-keeper.v1.board` with the
  columns name, score, seed, ms; `frontline-swap.v1.board` with name, mm, seed, ms. A header line, one LF
  after every line. Lines that do not parse are skipped.
- Shown value: Gold Keeper the whole number; Frontline Swap metres with one decimal and ` m`.
- Rank: value high to low; equal values keep the stored order.
- "Today": rows whose `ms` lies on the same calendar day as now, in the computer's own time. A row with ms 0
  is never today.
- Only rows with the game's default seed are ranked (the web games play only that seed). The pages hold
  the two default seeds as data; a test compares them with the seeds of the two games.
- If storage is blocked, the pages act as if there were no rows.

## 4. Menu page

- Heading `menu_top`, then two cards side by side, Gold Keeper left, Frontline Swap right, filling the
  window without scrolling. Each card, from top to bottom: a 16:9 picture area, the game name (large), the
  `when_` line (light yellow), and two small lines: `today` with name and value of today's first, and `best`
  with the first of all days. A line without a row says ` - ` and `none`.
- Picture area: until G18 brings the preview clips, a dark panel with a simple flat drawing made with CSS
  or SVG: a gold hexagon for Gold Keeper, a wide blue and a narrow orange block for Frontline Swap. If a clip
  cannot be loaded later, the same drawing shows.
- The whole card is the link to the game (`gold-keeper/index.html`, `frontline-swap/index.html`). Tap or
  click opens it. Keys: Left or 1 picks the left card, Right or 2 the right one, Space or Enter opens the
  picked card. No card is picked when the page opens, and then Space and Enter do nothing. The picked card, or
  the one under the mouse, has a gold edge. Two taps in a row open one game
  once.
- The two score lines are brought up to date when the page is shown, when it comes back from the browser's
  history, and when another window changes the storage.
- Bottom line, small and grey, in English and marked `lang="en"` in both language sets: the
  Riot Games notice, letter for letter this one line (G16 uses the same text):

```
This game bundle isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
```

- Top right: a small circle link `i` to `licenses.html` in the same folder (the page comes in G16; until then
  the link leads nowhere, and that is known).
- A phone held upright (portrait and at most 900 px wide) shows a black screen with two phone outlines, an
  arrow and `rotate`.
- Idle: 20 s without a tap, click or key removes the shared name `booth.v1.name`. The page stays where it
  is. The count starts again with each input.
- Staff door: hold the top left 120 x 120 px for 3 s, or press Ctrl + Alt + A (Control + Option + A on a
  Mac), and the page is replaced by `board.html#admin`. Letting go after 3 s opens no game; a shorter press
  there is a normal press.

## 5. Scoreboard page

For a second monitor, no input needed. Two halves, Gold Keeper left, Frontline Swap right, text sized by
the window width. Each half: the game name; `today` with today's first (name and value, large, gold) or
`board_none`; a line; `board_best` with three rows (rank, name, value), an empty one as `---`.
- It follows the games: at once when another window changes the storage, and again every 5 s.
- A row that was not there at the last look blinks in gold for 8 s. On the first look nothing blinks.
- Staff door: hold the top left 90 x 90 px for 3 s, or Ctrl + Alt + A. The staff page opens over this
  page and the address does not change, so `close` comes back here and not to the menu.

## 6. Staff page

A layer over the scoreboard page. The menu's staff door opens it directly (`#admin`).
- Buttons on top: `save`, `next_player`, `close`. Under them one message line. Below, two lists, one for each
  game: heading with the game name, `rows` and the button `all`; then every row, best first: rank, name,
  value, day and time (month/day hour:minute, `-` for ms 0) and the button `del`. An empty list says
  `no_rows`. The lists can scroll.
- Deleting needs two presses: the first changes the button to `del_sure` or `all_sure` (red), the second on
  the same button within 3 s deletes. After 3 s, or after a press on another button, it goes back.
- `del` takes away that one row: the page gets the stored list again, finds the row by its full line, and
  writes the rest in the same form. If two rows are fully equal, one goes. If the row is gone already,
  nothing is written. Lines that do not parse are not written again (as in G6 section 2).
- `all` writes a board with the header line only. The other game's board is not touched.
- `save`: the browser saves a file `scores_YYYYMMDD_HHMM.tsv`, LF line ends, header
  `game<TAB>name<TAB>value<TAB>unit<TAB>utc_time<TAB>ms<TAB>seed`, then all rows of both games, best first,
  `game` = `gold-keeper` or `frontline-swap`, `unit` = `gold` or `mm`, `value` as stored, `utc_time` like
  `2026-12-17T01:05:00Z` (empty for ms 0). Nothing is sent over the network.
- `next_player`: for when somebody leaves in the middle. It removes `booth.v1.name` and writes the time now to
  `booth.v1.reset`; a game page open in another window goes to the menu (G11).
- `close`, or Esc: back to the scoreboard; if the staff page was opened from the menu (`#admin`), back to the
  menu page.
- After any change the page gets the key again and compares; if it differs, the message line says
  `store_fail`.

## 7. Differences from the public game

- The boards have one key per game and a header line (G6, G10b), so these pages use that form.
- The saved file has the time in UTC and says so in its header; the public file had UTC times under the
  header `local_time`.
- Old keys (`c9test.*`, `c9.bundle.*`) are not shown and not changed.

## 8. Acceptance checks (write the results in this part of `05.md`)

1. Script checks, in the browser of check 4, by a test page that loads the shared script and is not committed (the
   repository has no tool that runs JavaScript): rows parsed as section 3; rank with equal values; today's first
   around midnight; ms 0; another seed left out; blocked storage. The list of cases with results goes into
   `05.md`.
2. Form, in the same browser: a board written by each game in a match is shown row by row. With 5 rows of that
   form, `del` leaves the other 4 lines byte-same. With one broken line among them, `del` leaves that one out
   too. Then the game page is opened on that storage: its BEST 3 shows the rows that are left, and after one
   match the key holds those lines byte-same plus the new one, so the game's own code took every line.
3. Delete: one press deletes nothing; two presses with 3.5 s between delete nothing; two presses within 3 s
   delete exactly one row; `all` leaves the header line only and the other game's key byte-same.
4. Browser check (headless Chrome on a machine other than the main server, not committed), through a local
   web server:
   a. menu -> card -> game -> GAMES -> menu, for both games, by tap and by keys;
   b. a match end in one window shows on the scoreboard window within 5 s, and the new row blinks;
   c. staff door from the menu: 2.9 s opens no staff page, 3 s opens it and no game; `close` goes back to the
      menu;
   d. `next_player` sends an open game window to the menu, and the name is gone;
   e. idle 20 s on the menu clears the name and stays on the page;
   f. the saved file has the header, the right number of rows and the same values as the boards;
   g. no console errors. The one address not found is `licenses.html`, and only if it is opened.
5. Sizes: the menu at 1280 x 720, 1920 x 1080, 844 x 390 and 390 x 844 (rotate screen), the scoreboard at
   1920 x 1080: nothing cut off, no scroll bar; with an 8-letter name of `W` in every row nothing runs into
   anything else. Pictures not committed.
6. Part of the normal test run (Rust): both word files have the same keys in the same order and the same
   placeholders, and the Korean one is byte-same to `docs/spec/G13_words_ko.tsv`; the data blocks agree with the
   Korean file; the two game names and the two seeds equal those of the games; the scripts are ASCII; the Riot
   notice is on the menu letter for letter, once, marked `lang="en"`.
7. Nothing leaves the computer: during check 4 the browser asks only for addresses of the local server.
8. Cumulative file list: `git ls-files` equals the list after G12 plus only `web/index.html`,
   `web/board.html`, the shared script of these pages in `web/shared/`, the two word files, their tests, and
   `docs/spec/G13_words_ko.tsv` if not already in `docs/spec/`. Existing files that may change: `README.md`
   (one line with the two page addresses), `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv`
   (`parts` becomes 15). No game source and no `.wasm` changes. Standing checks still hold: both trailers on
   every commit; no `/Users/` in any committed file; Hangul only where the G12 checks allow it, plus
   the Korean word file of this step and the title line and data block of `web/index.html` and `web/board.html`;
   `materials/SHA256SUMS` passes and nothing under `materials/` changed; the G2, G3 and G7 tests pass
   unchanged.

## 9. Not in this step

The English web set (G14), the booth server and guide (G15), the licenses page (G16), the preview clips (G18).
