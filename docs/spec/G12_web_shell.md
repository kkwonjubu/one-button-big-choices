# G12 - Web shell: loading cover, help screen, shared browser files

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G11.
This step gives both game pages a loading cover with progress and a help screen when something goes
wrong, fits the game to the part of the screen that can be seen, and moves the browser files of both
games into one shared folder. No match rule and no game screen changes. No code is given; names are
yours, except the folder, the files and the words below.

## 1. The shared folder

- New folder `web/shared/`. It holds every JavaScript file of the Korean web set's game pages, once:
  1. the shell file, new in this step (sections 2 to 6);
  2. the two engine loader files;
  3. the sound-wake file and the local storage plugin (G6 1.2);
  4. the page-change file (G11 section 5).
- The files of 2 to 4 are moved from the game folders with their bytes unchanged. After this step
  `web/gold-keeper/` and `web/frontline-swap/` hold no `.js` file; both pages use `../shared/`.
- `docs/third-party.tsv`: the four engine loader rows of the two game folders become two rows with the new
  paths. Source, version and SHA-256 stay the same.
- The shared files are the same for both games and for both languages (house rule; G14 puts the same
  bytes into the English set). So they hold no on-screen words, no game names and no file lists, and they
  are ASCII. What differs sits in each `index.html` (section 2). One exception: the reasons in the detail line of
  the help screen (section 5) are short English texts in the shell file, the same in both languages, because
  they are for finding the cause and not for the visitor.

## 2. What each `index.html` holds

- As G6 section 1 and, for the canvas, G6 10.4 (the canvas element has the CSS background `#000000`; the
  page and the cover keep `#14161c`), plus:
  - an empty icon (`data:,`), so that the browser does not ask the server for one;
  - the cover element, above the canvas, shown from the first paint with the background `#14161c`;
  - one data block (JSON in a script element that the browser does not run) with: the name of the
    `.wasm` file; the list of the files that the game loads; the path of the cover picture, empty until
    G18; and the words of section 7.
- Script order: the shell file first, so that it sees a failure of the others; then the two engine loader
  files, sound wake, storage plugin, page change. The shell starts the game when all scripts are in and
  the `.wasm` file has arrived.
- If the shell file itself does not load, a short handler in the page shows `cover_noopen`,
  `cover_help` and the `cover_reload` button on the cover. This and the data block are the only script
  text in the page.
- The file list is every file under `assets/` that the game asks for; license texts and the cover picture
  are not in it. A test compares the list with the folder and with what the game's source loads.

## 3. The cover while loading

From top to bottom, centred in the visible part of the window, system sans-serif font, nothing below 14 px:

| Line | Text | Look |
|---|---|---|
| Name | the page title | 34 px, bold, white |
| Status | `cover_load`, then `cover_ready` when all files are in | 20 px, light grey |
| Amount | `cover_mb`, or `cover_slow` (section 4) | 14 px, grey |

- `{total}` is the number of listed files plus one for the `.wasm` file. `{n}` counts finished files and
  never goes down. `{mb}` is the amount received so far, one decimal, 1 MB = 1048576 bytes; it grows while a
  big file is still coming in.
- Without a cover picture (from this step until G18): the plain background with the three lines. Nothing
  is requested and nothing looks missing.
- With a cover picture (from G18 on): the picture fills the visible part, centred, its edges cut off
  where the shape differs, under an even layer of (20,22,28) at 70%, with the same three lines over it.
  The picture is not in `{total}`, holds nothing up, and if it does not load the cover looks exactly as
  without one: no help screen, no retry.
  It is requested before anything else; until it has arrived or failed, only 4 listed files at one time are
  under way (section 4), because many browsers open at most 6 connections to one site and the picture would
  wait behind the others.
- The cover goes away at the ready signal: each game tells the page once, right after it has drawn its
  first full frame of the preview with all materials. (The word `loading` inside the games stays; it is
  under the cover.) The native builds have no such signal. The idle time of G11 starts from 0 at that
  moment.
- While the cover is up, a tap or a key is no game press. When it goes, the canvas has the keyboard, so Space
  works without a click first. A tap on the cover may already wake the sound.

## 4. Getting the files

- The `.wasm` file starts first, then the listed files in their order, at most 5 listed files at one time
  (4 while a cover picture is still on its way, section 3).
- A try fails when the answer is not 200, when the connection breaks, or when no new byte of that file has
  come for 10 s since the try began or since its last byte; the request is then ended. The next try
  starts 1.5 s later. Three tries for each file.
- A finished file is kept in memory and handed to the game when it asks for it, so each file is requested
  once when all goes well.
- `cover_slow` takes the place of the amount when no byte of any file has come for 5 s and files are still
  missing. The amount comes back with the next byte.
- How the files reach the game:
  - Listed files: the shell puts its own function in place of the engine's file loading function while the
    page runs, through the engine's plugin hook. A file that is not in the list still goes the engine's
    own way. The engine loader file on disk is not changed. (So the `loader_swap` line of G16 is true and
    is shown.)
  - The `.wasm` file: the engine is started with an in-memory address of the bytes received (type
    `application/wasm`). No function of the browser itself, such as `fetch`, is replaced.

## 5. The help screen

It takes the place of the three lines, on the same cover, without the picture:

| Line | Text | Look |
|---|---|---|
| Heading | `cover_noopen` before the ready signal, `cover_stopped` after it | 20 px, bold, white |
| Help | `cover_help`; in the KakaoTalk in-app browser `cover_help_app`; during the count of 5.2 `cover_again` | 16 px, at most 30 letters M wide |
| Button | `cover_reload` | at least 48 px high, 17 px |
| Detail | the first line of the error, at most 160 letters | 12 px, monospace, grey |

When it shows, and whether it can go away again:

| What happened | Help screen | If the game then gives the ready signal |
|---|---|---|
| A listed file or the `.wasm` file failed three times | at once | stays: the game may run without that file, but the visitor should reload |
| All files are in, but no ready signal 20 s after the last file came in or was handed over | at 20 s | goes away |
| Before the ready signal: an error that nothing handled, an error written to the console, or a script that did not load | at once | goes away |
| After the ready signal: the game's own program stopped with an error | at once | - |

- After the ready signal, any other error leaves the game on the screen.
- If a file fails three times while an error of the third row is shown, the detail line changes to the file.
- The detail names what failed (for a file: its path and the reason, such as `HTTP 404` or `no data for
  10 s`), so that a photo of the screen tells what went wrong. It is put in as plain text, never as HTML.
- The button loads the page again. It has the keyboard when the help screen comes up, so Enter and Space
  press it. Taps and keys do not reach a game under the help screen. The page-change file still works
  there: the "next player" signal of G11 goes to the menu page.

### 5.1 Nobody there

A help screen must not stay up all day at a booth, so after 60 s without input the page goes back to the
menu page by itself:

- The 60 s start when the help screen comes up. Input as in G11 section 3 (a key, a mouse button or a finger
  going down or held down) starts them again from 0.
- At 60 s the shell first requests the menu page (`../index.html`), past the browser's cache. Only an answer
  200 within 10 s counts. Then it removes the shared name (`booth.v1.name`, as the idle return of G11 does)
  and goes to the menu page with a replace (G11 section 5). The shell
  does both itself, so it also works when the page-change file is the script that did not load. If storage is
  blocked it goes all the same.
- With any other answer, or none, the page stays as it is and keeps the name: leaving would end on an error
  page of the browser. It asks again after each further 60 s without input. Input that comes while the
  request is under way ends the request and starts the 60 s again.
- If the help screen goes away, the count ends.
- Under a help screen that stays, a game may be running that gets no input. Its own 20 s of G11 must not run
  then, or it would leave earlier and without the look at the menu page: the answer to the ready signal
  tells the game whether a help screen stays up, and if so the game does not count.
- The short handler of section 2 (the shell file did not load) has no such count.

### 5.2 A stopped game starts again by itself

At a booth a stopped game must come back without anybody's help. This holds only for the last row of the
table above: the game's own program stopped with an error after the ready signal, and no help screen was up
before. Every other help screen stays as described above and never starts the page again by itself.

- When that help screen comes up, a count of 5 s starts. While it runs, the line `cover_again` stands in the place
  of the help line, `{n}` going 5, 4, 3, 2, 1; heading, button and detail are there as always. Other input does
  not end or lengthen the count.
- At 0 the page loads itself again, as the button does. The button still works during the count: it loads the
  page at once, only once, and does not add to the number below.
- At most 3 times in 2 minutes. The times of these reloads (milliseconds since 1970) are kept in the browser's
  session storage under `booth.v1.restarts`, one list for this tab and both games. Times older than 120 s or
  later than now are dropped, and a value that cannot be read as such a list counts as empty. If the list
  still holds 3 times after that, there is no count. The new time is written just before the page loads itself.
- Session storage that cannot be read and written (tried when the help screen comes up, and the new time read
  back before the reload) means no count and no reload: without the number the page could go round for ever.
- When the count starts, the shell requests this page's own address, past the browser's cache. Only if an
  answer 200 has come when the count is at 0 does the page load itself; leaving without it could end on an
  error page of the browser (as in 5.1).
- No count, or a count that ends without a reload: the help line is `cover_help` (or `cover_help_app`), and the help screen
  stays up with the 60 s of 5.1, which start when the help screen comes up, not at the end of the count.
- If the page is told to go elsewhere during the count ("next player", G11 section 5), the count ends and the page goes
  there.
- Nothing in local storage is touched: the stored scores and the shared name stay. The match that was running is
  lost and not stored. After the reload the game stands on its preview, and the idle return of G11 counts from 0.

## 6. Fit to the visible part of the screen

- The canvas and the cover take exactly the part of the page that can be seen (phones can lay toolbars over
  a page that is 100% high, which hides the bottom of the game).
- Fit again when the window size, the visible part or the direction of the phone changes, and once more
  0.3 s later, because some phones give the final size late. The game gets each new size, so its
  upright-phone screen follows it.

## 7. Words

`key<TAB>text` files in the form of G5. The English file is written from this table. The Korean file is
`docs/spec/G12_words_ko.tsv`, given with this spec and put byte for byte next to the English one. The
words in the data block of a page are those of its language's file; a test compares them.

| Key | English |
|---|---|
| cover_load | Loading {n}/{total} |
| cover_ready | Getting ready |
| cover_mb | {mb} MB |
| cover_slow | The network is slow. Still trying. |
| cover_noopen | The game did not open |
| cover_stopped | The game stopped |
| cover_again | Starting again in {n} s |
| cover_help | Press Reload. If this comes back, open the page in Chrome or another browser. |
| cover_help_app | KakaoTalk opened this page in its own browser. Tap the three-dot button, choose to open it in another browser, and use Chrome. |
| cover_reload | Reload |

## 8. Acceptance checks (write the results in this part of `05.md`)

Checks 1 to 4 are part of the normal test run.
1. Both word files have the same keys in the same order and the same placeholders; the Korean file is
   byte-same to the one in `docs/spec/`; the words in both pages equal the Korean file.
2. The file list of each page equals the files its game loads and the files under `assets/` without the
   license texts and without the cover picture, if the data block names one (it does from G18 on).
3. `web/shared/` holds the six files of section 1, and every file there is ASCII (the test names the six and
   lets later steps add more); the engine loader files equal the
   engine crate's files at the locked version and their two rows in `docs/third-party.tsv`; there is no
   `.js` file in the game folders.
4. The ready signal: in each game, a test of the pure part that gives it shows that it comes once, not
   before all materials are in and the first preview frame has been drawn.

Checks 5 to 8 are browser checks (headless Chrome on a machine other than the main server), with a small
stand-in server in Rust that can refuse, hold back or delay a chosen file. Neither is committed.

5. Loading, for both games unless a row names one:

| Case | Expected |
|---|---|
| a. Nothing wrong | the count reaches the total, the cover goes; every file requested once; no request for an icon; no console errors |
| b. `.wasm` answers 404 | 3 requests; help screen with `cover_noopen` within 5 s; the detail names the file and 404 |
| c. One sound answers 404 (Gold Keeper) | 3 requests; help screen, and it stays after the ready signal |
| d. One picture answers 404 twice, then 200 | no help screen; the game opens with that picture |
| e. One picture gets no answer at the first try | `cover_slow` shows, the second request comes 11.5 s after the first, the game opens |
| f. No listed file and no `.wasm` gets any answer | `cover_slow` from 5 s; help screen at 33 s (2 s either way) |
| g. 1 Mbit/s line, 300 ms delay | no help screen, the amount grows steadily, every file requested once, the game opens |

   If case g cannot be met with the 10 s, 5 files and 5 s of section 4, do not change the numbers: write the
   measured values in this part of `05.md`, stop before the commit, and report them.

   Time to the first picture, for each game page: from the start of loading the page to the first frame with the
   preview on the canvas: the nine points at 1/4, 2/4 and 3/4 of its width and height show at least five different
   colours (red, green and blue compared exactly; a frame with only the word `loading` shows two). The cover above
   the canvas does not count. Three times on a fast line (no limit, server on the same computer) and three times
   on a made-up 4G line (8.1 Mbit/s down, 165 ms delay), one run after the other, the browser's cache emptied before each.
   Write in this part of `05.md` the three values and the middle one for each line, the number and the total size
   of the files requested, and the name of the graphics driver (drawing in software makes the fast line slower).
   The public Gold Keeper page took 8.4 s on that 4G line (measured once, 37 files, 7.78 MB). The value of the public
   Frontline Swap page, measured the same way, is given in the instruction of this step; if it is not, the values of
   that game are only written down. If the middle 4G value of a game is above the value of its public page, the check
   has not failed: stop before the commit and report the values.

6. Help screen: each script file missing in turn, the shell file too -> `cover_noopen`; WebAssembly taken
   away before the page starts -> `cover_noopen`; the ready signal taken away -> help screen at 20 s; one
   console error before the ready signal -> help screen, gone at the ready signal; the game program made to
   stop during a match -> `cover_stopped`; a console error during a match -> the game goes on; a browser
   name that holds `KAKAOTALK` -> `cover_help_app`; the button, Enter and Space each load the page again; a
   change of `booth.v1.reset` with the help screen up -> the menu address.
   Nobody there (stand-in menu page, as in G11 check 6): a stopped game with no count of 5.2 (3 times already in
   its list) -> the menu page 60 s later, and the
   name key is gone; the menu page answers 404 -> the help screen stays, the name key stays, a second request
   comes 60 s later, and when that one gets 200 the page goes; server switched off -> the help screen stays;
   the page-change file missing -> the menu page 60 s later all the same;
   a tap or a key at 59 s -> no leaving at 60 s, leaving 60 s after that input; a help screen that stays over
   a running game (check 5c) -> no leaving at 20 s, leaving at 60 s.
   Starts again by itself (section 5.2), for both games:
   - a game stopped during a match -> `cover_stopped`, `cover_again` with 5 to 1, the button; the page loads
     itself 5 s after the help screen came up (0.5 s either way), the preview opens, one time is in
     `booth.v1.restarts`;
   - the board key of each game and `booth.v1.name`, filled before -> byte-same after the reload; a match that
     ended before the stop is on the board, the match that was running is not;
   - a game that stops right after each ready signal -> exactly 3 reloads; at the fourth stop no count,
     `cover_help`, and the menu page 60 s later;
   - 3 times in the list, the oldest 119 s old -> no count; the oldest 121 s old -> a count;
     a value that is no list -> a count;
   - the button during the count -> the page loads at once and once, no time is added;
   - session storage blocked for reading, and for writing only -> no count, no reload, the menu page 60 s later;
   - this page answers 404, and server switched off -> no reload, `cover_help` after the count, the help screen stays;
   - a change of `booth.v1.reset` during the count -> the menu page, no reload;
   - a file that fails three times, no ready signal for 20 s, a console error or a missing script before the
     ready signal, and a file failure whose game then runs and stops -> no count, `booth.v1.restarts` is not
     written.
7. Cover picture, with a test picture that is not committed: shown darkened behind the lines, `{total}` the
   same as without it; a path to a missing picture -> same look as without one and no help screen;
   on a 1 Mbit/s line the picture shows before the last file is in, and no file needs a second request.
8. Fit and input: at 844 x 390, 390 x 844 and back, and with a visible part 60 px lower than the window,
   the canvas equals the visible part within 1 px; taps and Space during the cover start no match; after it
   Space starts one without a click before. In both games the background that the browser works out
   for the canvas element is rgb(0, 0, 0) while the cover is up, after it, and after each change of size. PNGs
   of the cover and the help screen, with and without the count of 5.2, at 844 x 390, 390 x 844
   and 1280 x 720, in both languages (the English words put into a temporary page): no line is cut off or
   overlaps.
9. Two clean builds of each game give the same `.wasm`; no `/Users/` in them; new SHA-256 and sizes in
   `05.md`. All earlier browser checks of G6, G10b and G11 pass again with the shared folder.
10. Cumulative file list: `git ls-files` equals the list after G11, without the JavaScript files of the two
    game folders, plus only the six files of `web/shared/`, the two word files, the tests of this part and
    `docs/spec/G12_words_ko.tsv` if not already in `docs/spec/`. Existing files that may change: the source
    of both games (the ready signal) with the two `.wasm` files, the two `index.html` files, earlier tests
    only where they name a moved file, `docs/third-party.tsv`, `README.md` (one line),
    `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv` (`parts` becomes 14), the Cargo manifests
    and lock. Standing checks still hold: both trailers on every commit; no `/Users/` in any committed
    file; Hangul only where the G11 checks allow it, plus the Korean word file of this step and the data
    block of the two `index.html` files; `materials/SHA256SUMS` passes and nothing under `materials/`
    changed; the G2, G3 and G7 tests pass unchanged.

## 9. Differences from the public game pages

Same on purpose: the count and the amount, three tries with 1.5 s between, the 20 s limit, the help screen
that goes away when the game opens after all, the detail line, the fit to the visible part, the engine's
file loading function replaced while the page runs. Different on purpose:

- A request that gets no answer is ended after 10 s and tried again. The public pages waited for it, and in
  a long load test of the public booth server 52 of 420,417 requests got no answer.
- At most 5 listed files at one time (it was all at once), so that the 10 s of a file do not run out while it only
  waits for its turn in the browser.
- `cover_slow` and the game's name on the cover are new.
- The browser's `fetch` is no longer replaced.
- A game that stopped with an error starts again by itself after 5 s, at most 3 times in 2 minutes; the public
  page waited for the button.
- The help screen goes back to the menu page after 60 s without input; the public one stayed until somebody
  pressed the button.
- One shared folder; each public game folder had its own set of the same files.
- The words are in the pages, not in the JavaScript files, so those files need no Hangul.

## 10. Not in this step

The menu page, the board page and the staff page (G13, which may use the same shared folder and the same form
of data block); the English web set (G14); the cover pictures themselves (G18, which adds each picture as a
material and fills in its path; checks 5a and 7 then run again with the real pictures).
