# G10b - Frontline Swap: web page, stored scores, name keypad, BEST 3 board

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G10a.
This step does for Frontline Swap what G6 did for Gold Keeper: the browser page (Korean web set),
scores kept in the browser's local storage, the name keypad, the BEST 3 box and the upright-phone
screen. Where this text says "as G6", the G6 spec (`docs/spec/`) holds word for word, with the values
given here. No code is given; names are yours.

## 1. The web page

- Folder `web/frontline-swap/` (Korean web set), built up as G6 section 1: `index.html`, the built
  `.wasm`, the two engine loader files, the two small JavaScript files, and `assets/` with the
  materials this game loads and the license texts next to the files they cover.
- The engine loader files are byte-same to the engine crate's files at the version in the lock file;
  each gets a row in `docs/third-party.tsv`.
- The sound-wake file and the local storage plugin are byte-same to the ones in `web/gold-keeper/`
  (G12 moves them into one shared place). If this game needs a change in them, change both folders in
  this step, keep them the same, and check Gold Keeper again (check 10).
- `index.html` as G6 section 1, and G6 10.4 holds here too: the canvas element has the CSS background
  `#000000`, the page `#14161c`. The page title is the `title` word of this game's Korean word file.
- Build as G6 1.3: release, Korean build option, path prefixes remapped, no `/Users/` and no user name
  in the `.wasm`, two clean builds give the same bytes; SHA-256 and size in `05.md`.

## 2. Stored scores

As G6 section 2 (storage mode and memory mode, when to get the list again, the three answers of the
plugin, the known edge, `---` for a match without a name, the rename of this match's row only), with:
- Local storage key `frontline-swap.v1.board`.
- Header line `name<TAB>mm<TAB>seed<TAB>ms`; `mm` is the distance in millimetres, a whole number. Every
  line ends with one LF; no CR, no blank lines.
- Rank: rows with the same seed, distance high to low; equal distances keep the earlier row higher.
- The two games never touch each other's key.
- An intended difference from the public game: it used one key per seed and rule set and a list of
  those keys; this game has one rule set, so one key is enough, and the board page of G13 uses it.

## 3. Name flow

- The first result screen of a page visit has no name yet: from 1.5 s after the end its last line is
  `res_enter_name` instead of `res_again`, and a press then opens the name keypad.
- OK sets the name, renames this match's row, and shows the same result screen again with the row now
  carrying the name. The 1.5 s start again from that moment; after them `res_again` shows and a press
  goes to the start band (G10a 4.2).
- Later matches are stored with that name. On the start band the name line is a button: a tap on it, or
  Enter, opens the keypad with the name filled in; that tap does not start the match. OK goes back to
  the start band and does not start the match either.
- A press that opens, uses or closes the keypad is never a match press.
- The name stays for this page visit (G11 makes it shared between the two games).

Name line: box x 180..780, y 222..262 with a 1 px white edge at 25%; `name_line` 30 px white, centred at
x 480, base line 250.

## 4. Name keypad

Full screen: (10,13,18) at 94% over the whole virtual screen.
- `name_title` 44 px white, centred, base line 50. Under it, 20 px grey, base line 76: `name_sub_run`
  with the distance after a match, `name_sub` from the start band.
- The name: 64 px gold (255,200,60), base line 136, left-aligned in a field as wide as 8 underscores of
  that size, centred at x 480. Each empty place shows a 4 px line under it; the next one to fill is gold
  and blinks every 0.5 s, the others are white at 35%.
- Keys: cells 84 x 66 px with 6 px gaps, first cell at (33, 160). Rows `1234567890`, `ABCDEFGHIJ`,
  `KLMNOPQRST`, then `UVWXYZ`, `key_del` (174 x 66, from column 6) and `key_ok` (174 x 66, from column
  8). 34 px. Cells white at 7%, 22% while pressed, with a 2 px edge. Letters white, DEL orange
  (255,160,50), OK gold, or grey while the name is empty.
- Base line 488, 24 px, centred: with an empty name `name_empty` in gold, blinking, steady for 1.5 s
  after a refused OK; with a name `name_next` in white.
- Input as G6 section 4: letters and digits up to 8, DEL and Backspace, OK / Space / Enter (refused when
  empty), physical keys in the order they were pressed (two in one frame both count), taps outside the
  cells do nothing, no input in the first 0.5 s after the keypad opens. Letter and digit keys are taken
  by their place on the keyboard, so a Korean input method does not get in the way. Keys pressed
  together with Ctrl, Alt or Cmd type nothing.

## 5. BEST 3 box (result screen)

In the space y 172..314 of the result screen (no box edge):
- `board_title` 22 px sky blue, left edge 290, base line 194; `board_seed` 16 px grey, left edge 380,
  same base line.
- Three rows, 26 px, base lines 224, 252, 280: rank number at x 290, name at x 334, distance (metres,
  one decimal, ` m`) right-aligned to x 670. White; a row without a match yet shows its number and `---`
  in grey.
- This match's row: a gold band behind it (x 278..682, 28 px high, its top 22 px above the base line,
  14%), gold text that changes between 100% and 45% every 0.5 s. Without a name it shows `---` until the
  name is given.
- If this match ranks below 3: `board_mine` 22 px gold, centred at x 480, base line 310.

## 6. Upright phone

As G6 section 7, with this game's `rotate` word: while the window is taller than wide the match, the
preview and the view clock stand still, input is dropped, and the rotate screen is shown; the first
frame after turning back adds no time.

## 7. Acceptance checks (write the results in this part of `05.md`)

1. Board unit tests as G6 check 1 with all store cases (a) to (d), for this key and header.
2. Both games on one store: 3 matches of each, with renames in between, leave each key with its own 3
   rows; taking away one key does not change the other.
3. Keypad unit tests: every cell maps to its key; at most 8 letters; an empty name is refused; no input in
   the first 0.5 s; two physical keys in one frame keep their order; a key pressed with Ctrl, Alt or Cmd
   adds nothing.
4. Name flow test (scripted presses, no window): first match -> `---` row -> press at 1.4 s does nothing,
   at 1.5 s opens the keypad -> name -> OK -> same row renamed, result again -> press 1.4 s after the OK
   does nothing, 1.5 s after it goes to the start band with no match started; a later match is stored
   with the name; a tap on the name line opens the keypad and starts no match.
5. Build: two clean builds give the same `.wasm` SHA-256; no `/Users/` in it; SHA-256 and size in
   `05.md`.
6. Byte checks: loader files = engine crate files; the two small JavaScript files = the ones of
   `web/gold-keeper/`; every file under `assets/` = its file under `materials/`.
7. Browser check (headless Chrome on a machine other than the main server, not committed), as G6 check 6:
   the page opens to the preview within 10 s with no console errors; a tap starts a match; after the
   match the key holds one row; with storage blocked the page still plays and shows the board for the
   visit. Old keys (for example `c9test.new8.board.v1.index`, `c9test.new8.board.v1.s2026.cost.revive`
   and `c9.bundle.v1.name`, filled with values) are not shown and stay byte-same.
   The background that the browser works out for the canvas element is rgb(0, 0, 0).
8. Upright check: at 540 x 960 the rotate screen shows and neither the match clock nor the preview moves;
   back at 960 x 540 the match goes on from the same step.
9. Headless PNGs (not committed), both languages: the keypad empty, with 8 letters `W`, and after a
   refused OK; the start band with the name line; the result screen with 0, 1 and 3 other rows, with this
   match in rank 1 and in rank 4. `05.md` states that nothing overlaps and all sits inside 960 x 540.
10. All G8, G9 and G10a checks and the G7 reference test pass unchanged. `05.md` says whether the two small
    JavaScript files of `web/gold-keeper/` changed. If they did not, their SHA-256 values, the same as before
    this step, are enough. If one did, the browser checks of G6 (check 6 with normal storage, with storage blocked
    and with old keys, and check 7) run again on `web/gold-keeper/` with its `.wasm` as committed before this
    step, and one match there goes all the way: sound wakes at the first tap, result, name, row renamed, next
    match stored with the name. All must pass; a bare comparison of the source and `.wasm` is not enough then.
11. Cumulative file list: `git ls-files` equals the list after G10a plus only the board, keypad and
    upright source files of Frontline Swap and their tests, and `web/frontline-swap/`. Existing files
    that may change: the G8 to G10a source (to place the name line, keypad and box),
    `docs/third-party.tsv` (two rows), `README.md` (the "Play in the browser" line), the two small
    JavaScript files of `web/gold-keeper/` (only under section 1's rule), `docs/air-sessions/05.md` (this
    part), `docs/SESSIONS.csv` (`parts` becomes 12), the Cargo manifests and lock, `.gitignore`. The Gold
    Keeper source and `.wasm` stay byte-same. Standing checks still hold: both trailers on every commit;
    no `/Users/` in any committed file (the `.wasm` files included); Hangul only where the G10a checks
    allow it, plus the title line of `web/frontline-swap/index.html`; `materials/SHA256SUMS` passes and
    nothing under `materials/` changed; the G2, G3 and G7 tests pass unchanged.

## 8. Not in this step

The GAMES button, the idle return to the menu and the shared name (G11); the loading cover and the shared
JavaScript folder (G12); the game menu page and the board page (G13); the English web set (G14).
