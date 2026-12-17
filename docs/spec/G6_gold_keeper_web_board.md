# G6 - Gold Keeper: web page, stored scores, name keypad, BEST 3 board

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G5.
This step builds Gold Keeper for the browser (the Korean web set), keeps scores in the
browser's local storage, adds the name keypad and the BEST 3 board box of the result screen,
and the upright-phone screen. No code is given; names are yours.

## 1. The web page

- Folder `web/gold-keeper/` (the Korean web set; the English set comes in G14). It holds:
  `index.html`, the built `.wasm`, the engine's two browser loader files, the two small
  JavaScript files of section 1.2, and `assets/` with the materials the game loads.
- `assets/`: every file the game loads, each byte-same to its file under `materials/`, plus the
  three license texts next to the files they cover. A check compares them by SHA-256.
- Engine loader files: the browser loader files that ship inside the engine crate at the exact
  version in `Cargo.lock`, put in the folder byte-same (a check compares them with the crate's
  files). They are not written in the session: they are third-party files brought in unchanged,
  like the materials. Each gets a row in a new table `docs/third-party.tsv` (columns: path,
  SHA-256, source crate and exact version, path inside the crate, license); `licenses` (G16)
  names them from that table.
- `index.html`: `lang="ko"`, UTF-8, a viewport that does not zoom, a full-window canvas,
  background `#14161c`, no page scroll, no text selection, no touch gestures of the browser on
  the canvas. Script order: the two engine loader files, the two files of 1.2, then the game
  load. The page title is the `title` word of the Korean word file (its title line is
  the only Hangul in the page, see check 9).

### 1.2 Two small JavaScript files

- Sound wake: phones play sound only after a user gesture, and a touch start is not yet one.
  Resume the sound context on touch end, pointer up, click and key down, and keep listening until
  the context is really running; then stop listening.
- Local storage plugin for the engine: the game can get a string by key, and the answer tells
  three cases apart: a value, "no such key", or "could not get" (storage blocked or an error;
  how this is signalled is yours) and set a string by key (does nothing if storage is blocked or
  full). No server, no other storage.
- Both files are plain JavaScript, written in this step, with a one-line header that says what
  the file does. G12 later moves the shared files of both games into one shared set.

### 1.3 Build

- Target `wasm32-unknown-unknown`, release profile, the Korean build option of G5.
- Path prefixes remapped from this first web build on (house rule): the home folder and the
  registry folder map to neutral names. The built `.wasm` contains no `/Users/` and no user
  name.
- Two clean builds in a row give the same `.wasm` bytes. Write its SHA-256 and size in `05.md`.

## 2. Stored scores

- One local storage key for Gold Keeper: `gold-keeper.v1.board`. Its value is the header line
  `name<TAB>score<TAB>seed<TAB>ms` (those four words, single tabs between them) and then one
  line per finished match in the same four columns. Every line, the header too, ends with one
  LF; no CR, no blank lines. A missing key, an empty value, or a value with only the header
  means an empty list. When loading, lines that do not parse (wrong column count, a score, seed
  or ms that is not a whole number, an empty name) are skipped, and they are not written back. `ms` is the browser's time in milliseconds when the match ended. The board page of G13
  uses the same key and format; keep this exact form. (An intended difference from the
  public game, which used one key per setting: this game has one setting.)
- Names: letters A-Z and digits 0-9 only, upper case, 1 to 8 of them. A match without a name yet
  is stored as `---`.
- Two modes, one rule set:
  - Storage mode (the start): before every write, get the stored list again, so rows removed
    or added by another tab or by the board page are kept (removed rows are not brought back).
    After every write, get the key again and compare it with what was written.
  - Memory mode: entered the first time that comparison fails (storage blocked, missing, full,
    or getting works but setting does not). From then on this page keeps its own list in
    memory and does not get the stored list again; adds and renames change only the memory
    list. Once per match end, after the add, it tries to write the whole memory list and
    compares again; if that matches, it is back in storage mode. Nothing is said on screen.
  - "No such key" means an empty list. "Could not get" is never taken as an empty list: if it
    happens at the start, the list starts empty in memory mode; if it happens later, while
    getting the list again before a write, the page keeps its current list and goes to memory
    mode at once (so rows it already had are not lost).
- Known edge (accepted, as in the public game): a row that another tab or the board page
  removes while this page is in memory mode can come back when this page returns to storage
  mode, because it writes its whole memory list.
- At the end of every match, the match is added at once: with the current name, or `---` if no
  name was given yet. When a name is given later on that result screen, only the name of that
  same row is changed (in storage mode it is found again by its full line after getting the list
  again; in memory mode, in the memory list); if the row is gone by then, nothing is added back.
- Rank: rows with the same seed as this match, score high to low; equal scores keep the earlier
  row higher.
- The best line of G5 uses the highest score for the same seed in the current list before this
  match's row was added (the stored list in storage mode, the memory list in memory mode; none
  -> `best_first`).

## 3. Name flow

- The first result screen of a page visit has no name yet: its last line is `res_enter_name`
  instead of `res_again`. A press there (from 1.0 s after the match ended) opens the name keypad.
  OK on the keypad sets the name, renames this match's row, and shows the same result screen
  again, now with `res_again`; the next press goes to the start box (G5 4.2).
- Once a name is set, later matches are stored with it. On the start box, the name line
  (section 5) is a button: a tap on it, or Enter, opens the keypad to change the name; that tap
  does not start the match. OK then goes back to the start box.
- The name stays for this page visit (G11 makes it shared between the two games).

## 4. Name keypad

Full screen, 98% black over the whole window.
- `name_title` 44 px white, centred at y 80; `name_sub` 20 px grey at y 108.
- Name field: a gold line (70%) at x 390..890, y 183..186; the name in 64 px gold centred at
  base line 173, followed by a `_` that blinks every 0.5 s while the name is shorter than 8.
- Keys: cells 112 x 88 px with 8 px gaps, first cell at (44, 213). Rows: `1234567890`,
  `ABCDEFGHIJ`, `KLMNOPQRST`, then `UVWXYZ` and two double-width cells (232 x 88): `key_del` at
  column 6 and `key_ok` at column 8. Letters 38 px, the two words 30 px, white. Cells are dark
  slate with a lighter edge; DEL is dark red; OK is green when the name is not empty and grey
  when it is.
- Under the keys at y 640: with an empty name, `name_empty` in gold, 24 px, pulsing; after a
  refused OK it is 26 px and steady for 1.5 s. With a name, `name_next` 24 px white.
- Input: a tap on a letter or digit adds it (up to 8); DEL removes the last; OK, Space or Enter
  accepts a non-empty name; with an empty name they are refused. Physical letter and digit keys
  add in the order they were pressed (two keys in one frame keep their order and both count);
  Backspace removes. Taps outside the cells do nothing. For the first 0.5 s after the keypad
  opens, no input counts (so the press that opened it does not type).

## 5. Start box name line

- When a name is set, the G5 start box shows a button at x 480..980, y 588..650: dark slate fill
  (90%), a thin gold edge (50%), and `name_line` 24 px white centred at x 730, base line 628.

## 6. BEST 3 board box (result screen)

- Under the G5 result box: box x 444..964, y 424..620, 88% black.
- `board_title` 22 px sky blue, centred at x 704, base line 456.
- Up to 3 rows of the rank of section 2, base lines 492, 524, 556, 26 px: rank number at x 476,
  name at x 516, score right-aligned to x 936. Other rows white.
- This match's row, if it is in the top 3: a gold band behind it (x 456..952, 32 px high,
  opacity 0.10 to 0.28) and gold text (opacity 0.6 to 1.0), both pulsing every 0.5 s. A match
  without a name shows `---` in that row until the name is given.
- If this match ranks below 3: `board_mine` 22 px gold, centred at x 704, base line 602.

## 7. Upright phone

- While the window is taller than it is wide: the match does not run (no ticks build up),
  input is dropped, and the screen is black with two white phone outlines (upright on the left,
  turned on the right), a gold curved arrow between them, and `rotate` in white under them
  (size 8% of the window width, at most 40 px for Korean).
- When the window turns back, the first frame adds no time, so no ticks pile up from the pause.

## 8. Acceptance checks (write the results in this part of `05.md`)

1. Board unit tests on a test store: exact header and LF form, empty and header-only values,
   bad lines skipped; add, rank (ties keep the earlier row higher, other seeds left out),
   rename of this row only; in storage mode a row removed by another writer is not brought
   back. Three store cases, each with "first match, then name, then a second match": (a) normal
   storage, (b) no storage (getting returns none, setting does nothing), (c) getting works and
   returns the old value but setting fails. In all three the board shown after the second match
   holds both rows with the given name; in (a) the stored value holds them too; in (b) and (c)
   the page is in memory mode and the stored value is unchanged; when setting starts working
   again in (c), the next match end writes the memory list and storage mode comes back.
   Case (d): a stored list OLD is loaded, then storage becomes fully blocked (getting answers
   "could not get" and setting does nothing); after the next match and a name, the board shows
   OLD plus the new row, the page is in memory mode, and the stored value is still OLD byte for
   byte.
2. Keypad unit tests: tap to key mapping of every cell, at most 8 letters, empty name refused,
   no input in the first 0.5 s, two physical keys in one frame keep their order.
3. Name flow test (scripted presses, native): first match -> `---` row -> keypad -> name ->
   same row renamed -> result with `res_again` -> start box; a later match is stored with the
   name.
4. Build: two clean builds give the same `.wasm` SHA-256; no `/Users/` in the `.wasm`; SHA-256
   and size in `05.md`.
5. The engine loader files and every file under `web/gold-keeper/assets/` are byte-same to
   their sources (engine crate at the locked version; `materials/`).
6. Browser check (headless Chrome on a machine other than the main server, not committed): the
   page opens to the preview within 10 s with no console errors; a tap starts a match; after the
   match the storage key holds one row; with storage blocked the page still plays and shows the
   board for the visit.
   Old keys: with keys of the earlier builds already in the same site's storage (for example
   `c9test.new1.board.v1.index`, `c9test.new1.board.v1.s1207.big.A` and `c9.bundle.v1.name`,
   filled with rows), the game shows none of their rows, its best line and board use only
   `gold-keeper.v1.board`, and the old keys are left byte-same.
7. Upright check: at a 720 x 1280 window the rotate screen shows and the match clock does not
   move; back at 1280 x 720 it moves on from the same tick.
8. The G3 reference test still passes unchanged.
9. Cumulative file list: `git ls-files` equals the list after G5 plus only the board, keypad,
   web and upright source files and their tests, one test file for check 10, `docs/third-party.tsv`, and `web/gold-keeper/` (page, `.wasm`, loader
   files, the two JavaScript files, `assets/`). Existing files that may change: the G4 and G5
   source (to place the name line and board box, and for section 10), `README.md` (a "Play in the browser" line),
   `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv` (`parts` becomes 7), the Cargo
   manifest and lock, `.gitignore` (so the committed web folder is kept). Standing checks still
   hold: both trailers on every commit; no `/Users/` in any committed file (the `.wasm`
   included); Hangul only under `docs/spec/`, under `materials/`, in the Korean word file, and in the title line of
   `web/gold-keeper/index.html`; `materials/SHA256SUMS` passes and nothing under `materials/`
   changed; the G2 and G3 tests pass unchanged.
10. Corrections of section 10 (unit tests on the pure drawing state, both languages): (a) in every
   tick of a Mash match (a press every 6 ticks) and of a Never match, every pop-up word and
   `lost_wait` has its band, the band holds the whole text box, no two bands overlap by more than
   0.1 px, no band touches the bank button or the map, and all stay inside 1280 x 720; (b) at full
   opacity each word colour has a contrast of at least 3 to 1 against its band over the bright
   lava colour (255, 153, 38); (c) the red flash comes before the bands and the words in the
   drawing order; (d) with 1 to 14 coins, gold 1 to 999 and the time text at 22 px and at 34 px,
   in no tick of Homeward (near-miss hold included) does a coin touch the box of the time text,
   and from f = 0.2 on the "+N" text does not touch it either; at f = 0 the place is the standing
   place, and there is no jump at f = 0.5; (e) in both languages the base line of `res_title` is
   140 and its text box starts at or below the top edge of the result box; (f) the
   page text gives the canvas element the background `#000000` and the page `#14161c`. Pictures,
   with the picture program of G5 in both languages: all its scenes and one more, the 24th tick
   of Homeward; in every PNG the lowest alpha is 255 (the program writes it into the summary).

## 9. Not in this step

The loading cover picture, the GAMES button, the idle return to the menu and the shared name
between the two games (G11, G12); the game menu page and the board page (G13); the English web
set (G14).

## 10. Corrections to the G5 screens

The pictures of G5 showed four things to put right. Where this section and G4 or G5 differ, this
section holds; those spec files stay as they were committed. Nothing in the rules changes. The same
places and numbers hold in both languages.

- 10.1 Dark band behind the words of a match. Behind every pop-up word (`pop_kept`, `pop_lost`,
  `pop_wasted`) and behind `lost_wait` lies a black band of 75% opacity, centred at x 640, as wide as the
  drawn text plus 28 px.
  - Pop-up word: from 27 px above to 7 px below its base line (34 px high). Its opacity is 75% times
    the opacity of the word, so both fade together.
  - `lost_wait`: its text is now centred at y 500 (it was 530), its band is y 485..515.
  - Order: the world, the panels, the red flash of `pop_lost`, then all bands, then the words. So the
    flash no longer lies over the bands and the words.
  - `pop_wasted` is light grey and stays at full opacity until its last 0.3 s, then fades out; it still
    lasts 0.6 s. The other pop-up words keep their colour, time and fading.
- 10.2 Result screen title: the base line of `res_title` is y 140 (it was 150). Size, colour and all
  other lines stay.
- 10.3 The way of the carried gold in Homeward. With f = the part of Homeward that is over (0 to 1),
  the "+N" text and its coins move together in two parts: while f is below 0.5 they go only to the
  right, at an even pace, from the standing place to x 640, at the same height; from f = 0.5 on they
  go only up, at an even pace, to the bottom edge of the kept-gold hexagon (y 102), reached at
  f = 1. They shrink to half and fade over the whole way as before. The near-miss hold does not
  zoom them: their place is worked out for a zoom of 1.0.
- 10.4 True colours on the page and in the pictures. The frame that the engine leaves behind has an
  alpha below 1 in many places, and a browser mixes the page colour into those places. So the
  canvas element has the CSS background `#000000`: with black behind it the colours on the page
  are exactly the drawn ones. The page itself keeps `#14161c`, and the engine loader files stay
  as they are. The picture program sets every alpha to 255 before it writes a PNG and leaves the
  red, green and blue values as they were read.
