# G11 - Both games: GAMES button, idle return, shared name

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G10b.
The two games become one booth set: from each game page a visitor can go back to the game menu, the
page goes back by itself when nobody is there, and a name typed in one game is known in the other. The
menu page itself comes in G13; this step makes the two game pages ready for it. No match rule changes.
No code is given; names are yours, except the storage keys and addresses below.

## 1. Values used by every later step

| What | Value |
|---|---|
| Menu page, from a game page | `../index.html` |
| Game pages, from the menu page | `gold-keeper/index.html`, `frontline-swap/index.html` |
| Idle time | 20 s |
| Local storage key of the shared name | `booth.v1.name` |
| Local storage key of the "next player" signal | `booth.v1.reset` |
| Button word | `btn_games` of each game's word file (`GAMES`) |

- `booth.v1.name` holds the name only: 1 to 8 of A-Z and 0-9. A missing key or an empty value means no
  name. When a game gets the value, other characters are dropped, small letters become capitals, and
  only the first 8 stay; if nothing is left, there is no name.
- `booth.v1.reset` holds a time in milliseconds as text. Only its change matters.
- All of this is in the web builds only. The native builds show no GAMES button and do not go away when
  idle.

## 2. The GAMES button

- Shown when no match is running and the name keypad is closed: on the preview, the start box or start
  band, and the result screen. Never during a match.
- Gold Keeper (1280 x 720): box x 24..216, y 104..168, black 62%, 2 px white edge at 55%; a white triangle
  pointing left (tip at (42, 136), base x 62, 26 high); `btn_games` 30 px white, centred at x 136, base line
  148.
- Frontline Swap (960 x 540): box x 18..162, y 82..130, black 60% (85% while pressed), 2 px white edge at
  70%; a white triangle pointing left (tip at (33, 106), base x 51, 22 high); `btn_games` 26 px white,
  centred at x 108, base line 115.
- A tap on the box, or the Esc key while the button is shown, goes to the menu page. That tap or key is
  not a game press: it starts no match, opens no keypad and is in no count. The shared name stays, so the
  same visitor can play the other game under the same name.
- A tap anywhere else keeps its meaning of G5, G6, G8 and G10b.

## 3. Idle return

- Time without input is counted whenever no match is running: on the preview, the start box or band, the
  result screen and the name keypad. Input is a key going down, a mouse button or a finger going down, and
  a button or finger held down. Moving the mouse is not input.
- At 20 s without input the game clears the shared name (removes the key) and goes to the menu page.
- While a match runs nothing is counted. The count starts from 0 when the match ends. So a visitor who
  walks away in the middle of a match gives: match end, result screen, 20 s, menu.
- On the upright-phone screen nothing is counted, and the count starts from 0 when the phone is turned
  back. (An intended difference: in the public games the time went on, so a phone turned back after 20 s
  could jump to the menu at once.)

## 4. Shared name

- When a game page opens, it gets `booth.v1.name`. If there is a name, it is the name of this page visit
  from the first match on: the match is stored with it, and the first result screen does not ask for a name: it
  is like every later one, with `res_again` in place of `res_enter_name`, and the keypad does not come up by
  itself. The waits of each game stay as they are: in Gold Keeper the line is there from the start and a press
  counts from 1.0 s after the end (G5); in Frontline Swap the line shows and a press counts from 1.5 s (G10a).
  The preview before the first match still runs.
- Each time the keypad is closed with OK, the game writes the name to the key.
- If storage is blocked, the name stays in the page only, and nothing is said on screen.

## 5. Going away

- The page is changed with a replace, not a new entry, so the old game does not stay in the browser's
  history of that tab.
- Only addresses on the same site, given as a relative path, are accepted. An address is refused if it has a
  scheme, starts with `/` or with a blank, or holds a backslash or a control character anywhere (browsers take
  a backslash for a slash and skip blanks in front, so these could lead to another site).
- From the moment the page is told to change, the game takes no input, stores nothing and starts nothing.
- "Next player" signal: when another window of the same site changes `booth.v1.reset`, a game page that is
  open goes to the menu page at once, also in the middle of a match; that match is not stored. (The staff
  page of G13 clears the name and writes this key.) Only a change that comes after the page has opened is a
  signal; a value that is already there when the page opens is not.
- The browser side of this is one small JavaScript file, the same bytes in both game folders (G12 moves it
  to the shared place with the others).

## 6. Acceptance checks (write the results in this part of `05.md`)

The flow of sections 2 to 5 is a pure part in each game: time, inputs and the stored name go in; "go to the
menu", "clear the name" and "write the name" come out. Checks 1 to 4 are unit tests on it, for both games.
1. GAMES: a tap on the box at its four inner corners leaves and one px outside does not; Esc does the same;
   neither starts a match or opens the keypad; during a match the same tap is a normal game press, and Esc
   does nothing. The name is not cleared.
2. Idle: on each of the four screens, 19.9 s without input stays, 20.0 s clears the name and leaves; a key
   or tap at 19 s starts the count again; a held finger never leaves; a match of 45 s without any press
   does not leave, and 20 s after its end the game leaves.
3. Upright for 60 s, then back: no leaving at once; 20 s later it leaves.
4. Name: values `ab-1 c!` -> `AB1C`, `abcdefghij` -> `ABCDEFGH`, empty -> no name, only other characters ->
   no name. With a name, the first match is stored with it and the first result screen never shows
   `res_enter_name`: in Gold Keeper `res_again` is there at 0 s, a press at 0.9 s does nothing and at 1.0 s opens
   the start box; in Frontline Swap `res_again` is not there at 1.4 s and a press does nothing, at 1.5 s it is
   there and a press opens the start band. OK on the keypad writes the key once.
5. Addresses: `../index.html` is accepted; `https://example.com/`, `//example.com/`, `/\example.com/`,
   `\\example.com/`, `..\index.html`, the same `//example.com/` with a space or a tab in front, and
   `javascript:0` are refused, and the page stays.
6. Browser check (headless Chrome on a machine other than the main server, not committed), with a small
   stand-in page at the menu address: name typed in Gold Keeper -> GAMES -> open Frontline Swap -> its first
   match is stored with that name; 20 s without input on its result screen -> the stand-in page, and the
   name key is gone; a change of `booth.v1.reset` from a second window in the middle of a match -> the
   stand-in page and no new row. A game page opened while `booth.v1.reset` already has a
   value stays open; the next change of the value sends it to the stand-in page. With storage blocked, GAMES
   and the idle return still work. No console errors.
7. The button covers no word on any screen where it is shown: for both games and both languages, measure
   every text drawn there (tag, bars, distance line, start box or band, name line, result lines, BEST 3
   rows, with the longest values of the G5 and G10a fit checks) and compare its box with the button box.
   One known touch of boxes, kept as in the public game: the edge of the Gold Keeper result box
   (x from 200) lies 16 px under the button (x to 216); its widest line starts at x 220, so no word is
   covered. Also headless PNGs of the preview, the start box or band and the result screen in both languages (not committed).
8. Old keys of earlier builds (`c9.bundle.v1.name`, `c9.bundle.v1.reset`) are not used and stay byte-same.
9. Two clean builds of each game give the same `.wasm`; no `/Users/` in them; new SHA-256 and sizes in
   `05.md`. This step changes the source and the pages of both games, so with the new builds these run again and
   pass, for both games: the board, keypad and name flow tests and the browser and upright checks of G6 (checks 1
   to 3, 6, 7) and G10b (checks 1 to 4, 7, 8), with normal storage, with storage blocked and with old keys.
10. Cumulative file list: `git ls-files` equals the list after G10b plus only the source files of this part
    with their tests and the page-change JavaScript file in both game folders of `web/`. Existing files that
    may change: the screen source of both games, the two `.wasm` files and the two `index.html` files
    (script line), `README.md` (one line), `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv`
    (`parts` becomes 13), the Cargo manifests and lock. Standing checks still hold: both trailers on every
    commit; no `/Users/` in any committed file; Hangul only where the G10b checks allow it;
    `materials/SHA256SUMS` passes and nothing under `materials/` changed; the G2, G3 and G7 tests pass
    unchanged.

## 7. Not in this step

The loading cover and the shared JavaScript folder (G12); the menu page, the board page and the staff page
(G13); the English web set (G14). There is no staff screen inside the games: it was left out of the booth
set of the public game too; the one staff page is in G13.
