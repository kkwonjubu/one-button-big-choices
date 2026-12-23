# G41 - A page whose script did not come gets back by itself

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G39. One commit of its own.
When one request for a script gets no answer while a page opens, the pages of the booth stay unusable until a person
loads them again: the menu shows two cards without words and takes no key, the scoreboard shows no names and no scores,
and a game that opened without its page-change file stops on its preview. After this step they get back by themselves.
When all goes well, nothing is different: the same pictures, the same requests, nothing stored. No rule, `.wasm` file,
server file or clip changes. No code is given; names are yours, except the storage keys and the words below.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where section 2 and one of these lines differ, section 2 holds:

| Earlier line | Section |
|---|---|
| G12 section 2: the short handler for the shell file, and "This and the data block are the only script text in the page." | F1 |
| G12 section 5: "The button loads the page again", for the button of the short handler only | F1 |
| G12 5.1, last point: "The short handler of section 2 (the shell file did not load) has no such count." | F1 |
| G12 section 5, the third row of the table: "or a script that did not load", for three of the files | F2 |
| G12 check 6, "each script file missing in turn" | F1, F2 |
| G13 section 2, the word table, and the number of its keys as G33 left it (36); `docs/spec/G13_words_ko.tsv` as a whole | 2.1 |
| The README as the commit before this one has it, row "The booth pages": the parts it names | 2.2 |

What stays: G12 5.2 with its key `booth.v1.restarts`, for a game that stopped; the Reload button of the shell file's own
help screen, which loads the page at once; every other row of the table in G12 section 5; G30.

## 2. The changes

### F1 Four pages look after their own main script

The main script is `shared/menu_board.js` on the menu page and on the scoreboard page, and `../shared/shell.js` on the
two game pages.

- What is wrong: without its main script a page stays as it is for ever. The two game pages show a help text if the
  browser says that the file did not load, but nothing leaves that text by itself; the menu and the scoreboard show no
  text at all.
- What shows it: a test for each of the four pages, which looks for the script text of this fix before the line of the
  main script, fails at the commit before this one.
- A short script text stands in each page itself, before the line of the main script. It is no file of its own, because
  that file could be missing too. It sees three things: the main script has come; the browser says that it did not load;
  30 s have gone by since the short script text ran, and neither was seen.
- In the second and the third case the notice comes, at once:
  - on the menu and the scoreboard: the words `page_late` and the button `page_reload`, in the middle of the visible part
    of the page. The notice covers the whole page with the plain ground colour of that page, and nothing under it can be
    pressed. The words are at least 20 px high in font size, the button is at least 48 px high;
  - on the game pages: the words and the button that the short handler shows now, on the cover, with their look of now;
  - on all four the button has the keyboard, so Space and Enter press it.
- An ask is a request for the main script itself, past the browser's cache. It is good only if the answer is 200 and the
  whole file has come within 10 s. An answer 200 alone is not enough: on a slow line the first request may still be
  bringing the file, and loading the page again would cut it off. On such a line an ask is as slow, so
  it does not bring the whole file within 10 s and nothing is cut off. If an ask does bring it while the first request is
  still open, the page loads itself: that is the sooner way to a complete page.
- While the notice is up the page asks: the first time at once if its number (below) is 0, and 10 s after the notice came
  if the number is 1 or 2; then 10 s after the end of each ask that was not good. So a page whose own request is broken
  off again and again does not use up its three loads within a few seconds.
- After a good ask the page loads itself again, at its own address with the part after `#`. Without a good ask it never
  does: with the server switched off that would end on an error page of the browser (as in G12 5.1).
- If the page has loaded itself 3 times one after the other and the main script has still not come, it stops both, the
  asking and the loading, and the notice stays with its button. The number does not depend on the time. An ask alone
  does not count, so a server that was off for long uses up nothing.
- Each page has its own number, in the session storage of the browser: `booth.v1.reopens.menu`, `booth.v1.reopens.board`,
  `booth.v1.reopens.gold-keeper` and `booth.v1.reopens.frontline-swap`. It is written just before the page loads itself,
  and then compared with what the storage holds. A value that is not a whole number from 0 to 3 counts as 0. When the
  main script has come, the key of this page is removed if it is there.
- When the notice comes, before any ask, the page tries the session storage once, unless its number is 3: it writes 3
  under its key and compares it with what the storage then holds; then it puts back at once what was there before (no
  key, if there was none) and compares again. 3 always differs from what was there: the same value again would prove
  nothing in a storage that drops what is written. And if the page is closed in between, 3 only means no more loads.
  If any of this fails, or later the comparison just before a load, the page from then on neither asks nor loads by
  itself, and the notice stays with its button. Without the number it could go on for ever (as in G12 5.2).
- A press on the button asks too, also after the third time and without session storage. After a good ask the page loads
  again at once. This is not counted and does not change the number. Otherwise the notice stays as it is. While an ask of
  the button is under way, another press does nothing.
- If the main script comes after all, the notice goes, the asking ends, the button has the keyboard no more, and the page
  works as if the script had come in time. It is not loaded again.
- Nothing in the local storage is used or changed by this: the scores, the shared name and the "next player" key stay.
- When the main script comes in time, the page has the elements that it had before, apart from the script text: the
  notice is made only when it is needed. `shared/menu_board.js` does not change.
- The short script text is ASCII and holds no screen words; it takes them from the data block of its page.

### F2 A game page without one of its other scripts

- What is wrong: the help screen for a script that did not load goes away at the ready signal. Without the page-change
  file the game then cannot leave: after 20 s without input it waits for a page change that never comes and takes no key.
  Without the storage file it plays but stores no score, and nothing says so.
- What shows it: a test on the shell file, which looks for these scripts among the reasons that stay, fails at the commit
  before this one.
- In the table of G12 section 5 the third row splits:

| What happened | Help screen | If the game then gives the ready signal |
|---|---|---|
| `gl.js`, `local_store.js` or `booth.js` did not load | at once | stays |
| `audio.js` or `sound_wake.js` did not load; before the ready signal: an error that nothing handled, or an error written to the console | at once | goes away |

- If another help screen that can go away is up when the browser says that one of the three did not load, it becomes one
  that stays, and its detail line changes to the script.
- The rest is there already: the answer to the ready signal says that a help screen stays up, the game does not count,
  and after 60 s without input the page goes to the menu page (G12 5.1).
- The two sound scripts keep a game closed no more than a sound does (G30), if a game plays without them. The team looks
  at this in check 3. If a game does not open or stops without one of them, that file goes to the first row; the word to
  go on says so.

### 2.1 The words

| Key | English | Used in |
|---|---|---|
| page_late | This page is not complete yet. Press Reload. | both pages |
| page_reload | Reload | both pages |

- The two keys are new and stand in this order right after `licenses` in both word files. Every other key keeps its text
  and its place. With them the files have 38 keys.
- The new `docs/spec/G13_words_ko.tsv` is given with this spec: 39 lines, 38 keys, SHA-256
  `a9a970310604065bcc8062ed9e31414743d3349c487bc0579133f410ea2fcea1`. It is put next to the English file byte for byte.
- The tests that hold the word files and the data blocks to the tables of the specs take these two rows from this spec.
- The game pages get no new words: `cover_noopen`, `cover_help` and `cover_reload` are in their data blocks.

### 2.2 The README

- Table "What was made in JetBrains Air", row "The booth pages": the number of the part of this commit goes to the end of
  the list of parts. With this commit as part 49, and if no step before it changed this row, the list is as below.
  Nothing else in the README changes.

```
parts 14 to 17, 38, 39, 41, 48 and 49
```

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. The tests of F1 and F2 are part of the normal test run. `05.md` shows that each fails on the pages and the shell file of
   the commit before this one. The repository has no tool that runs JavaScript, so these tests look at the text of the
   files only. `05.md` says so, and that the team saw in a browser that the pages get back.
2. All other earlier tests pass, the pair check of G14 among them. A test line may change only where it pins one of these:
   the number of script elements (2 becomes 3 on the menu and the scoreboard, 7 becomes 8 on a game page); the handler in
   the line of the shell file, if the new script text does its work; the number of keys and the tables of the words.
   `05.md` names each with its reason. No test is taken away, left out or ignored.

Checks 3 to 9 are made by the team before the commit, outside the session and not on the main server (not committed):
headless Chrome with a stand-in server that can refuse, hold back or slow down a chosen file. The boards, the name and the
"next player" key are filled before each run.

3. Each script file missing once, its first request broken off: 1 on the menu page, 1 on the scoreboard page, 6 on each
   game page, 14 in all, in both languages. No key is pressed, but for the match of the last point.
   - A main script: the notice, and the complete page within 10 s after it, loaded again once. The boards, the name and the
     "next player" key are byte-same then, and the number of the page is gone. `board.html#admin` comes back with the
     staff page open.
   - `gl.js`, `local_store.js`, `booth.js`: the help screen stays, and the menu page comes 60 s after it (2 s either way).
     The boards and the "next player" key are byte-same.
   - `audio.js`, `sound_wake.js`: the help screen goes at the ready signal; one match goes from the start press to the
     result screen and its row is stored; 20 s later the menu page comes.

   The same 14 cases in English at the commit before this one are written down too. There the menu, the scoreboard, both
   games without `booth.js` and both without the shell file must not get back within 90 s; where one does, this check
   proves nothing for it.
4. The main script gets no answer and no error at its first request, on all four pages in English: the notice 30 s after
   the short script text ran (1 s either way), and then as in check 3.
5. The server is switched off right after the page itself has come, and switched on 2 minutes later; for the menu, the
   scoreboard and one game page. The notice within 30 s; the button, pressed while the server is off, leaves the notice;
   never an error page of the browser; no number stored; the complete page within 25 s after the server is on again; the
   boards, the name and the "next player" key byte-same.
6. The end of the number, on the menu, the scoreboard and one game page:
   - asks get the whole file, but the page's own request for it is always broken off: exactly 3 loads by itself, at
     least 10 s from each to the next, then the notice with no further ask for 60 s. The button then loads the page
     once, and the number is still 3. When the file comes again, the button brings the complete page, and the key is
     gone. A full number of the game page does not keep the menu page from loading itself;
   - the main script always answers 404: no load at all, 10 s between the asks, the notice stays;
   - session storage that gives an error at every use, and one that drops every new value without an error, this one with
     no key before and with the number 1 there before: no ask and no load by itself; the button works.
7. Slow lines. 1 Mbit/s with 300 ms delay: no notice and no help screen on the four pages, and every file is requested as
   often as without the delay. Then, on all four pages, every request for the main script, also an ask, gets its answer
   200 at once and its bytes so slowly that the whole file takes 40 s: the notice at 30 s, gone when the script is in, no
   second load of the page, and the page works. Last, on the menu page, only the first request is that slow and an ask
   gets the whole file at once: the page loads itself once and is complete, and the boards and the name are byte-same.
8. Nothing is different when all goes well. The four pages in both languages, against the commit before this one: the same
   list of requests; the same elements but for the script text; nothing new in either storage; pictures, with the clips
   stopped at their first picture, in which no pixel differs by more than 1 level in any channel, and the number of
   pixels that differ is written down. Each page is opened 10 times, the two commits in turn. The middle
   time is given for both, and the new one is not above the slowest of the old ones.
9. The checks can fail. Each of these changes, made for this check only, fails for the one thing named here:
   - the page loads itself without a good ask: check 5, an error page of the browser;
   - the number stays 0 after each load: check 6, more than 3 loads;
   - the first ask comes at once whatever the number is: check 6, less than 10 s from one load to the next;
   - the try of the storage writes the number that is there already: check 6, an ask in the storage that drops new values,
     with the number 1 there before;
   - the notice comes only when the browser says so: check 4, no notice;
   - an answer 200 counts before the whole file is there: check 7, a second load of the page;
   - `booth.js` is in the second row of the table of F2: check 3, that file.
10. G12 checks 5 a to d and 6, with the changes of F1 and F2, and G13 check 4 pass again. Before the commit the team looks
    at pictures of the notice, menu and scoreboard in both languages, at 1280 x 720, 1920 x 1080, 844 x 390 and
    390 x 844: nothing is cut off. The session waits for the results and the word to go on.
11. The repository check of G17 passes with its limits unchanged; `05.md` gives the README's lines and words.
12. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G41_missing_script.md`. Existing files that may change: `index.html`, `board.html` and the `index.html` of
    both games in both web sets; `shared/shell.js` in both web sets; `page_words/menu_board_words_en.tsv` and
    `page_words/menu_board_words_ko.tsv`; `docs/spec/G13_words_ko.tsv`; two test files,
    `games/gold-keeper/tests/menu_board.rs` and `games/gold-keeper/tests/shell.rs`; `README.md` (2.2: one line);
    `docs/air-sessions/05.md`; `docs/SESSIONS.csv` (`parts` becomes one more than at the commit before this one).
    `shared/menu_board.js`, every other script, every `.wasm` file, all game source, the
    server, `BOOTH.md` and everything under `materials/` stay byte-same. Standing checks still hold: both trailers on
    every commit; no home folder path in any committed file; Hangul only where the G17 checks allow it; every row of
    `materials/SHA256SUMS` passes.

## 4. Not in this step

A page that itself does not come, so that the browser shows its own error page; the `.wasm` file and the listed files,
which have three tries (G12 section 4); the server.
