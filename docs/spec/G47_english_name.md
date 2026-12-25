# G47 - Another English name for Gold Keeper

Spec for a JetBrains Air instruction in session 05, after G43. One commit of its own. The team gives the game with the
English name "Gold Keeper" another English name: **Gold and Gone**. Two changes, C1 and C2:

- C1: the name in the words that people read (2.1 to 2.6);
- C2: the name in the address of the game's web page (2.7).

With them, one line of the README changes: how to stop the server (2.4).

The rules, the screens, the Korean name, the crate, the folders under `games/` and `materials/` and the stored scores do
not change. No code is given; names are yours.

In this spec "the old name" is "Gold Keeper" and "the new name" is "Gold and Gone", letter for letter, three words. The
new name has an "and" in it. So the two names are never joined by "and" alone: 2.3 has a comma before it, and 2.5 has
"&" in its place, as the first heading of the README has already.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where section 2 and one of these lines differ, section 2 holds:

| Earlier line | Section |
|---|---|
| G5 section 2, the row `title` | 2.1 |
| G14 section 2, the name `Gold Keeper` given for the tab title | 2.1 |
| G28 2.1, the name `Gold Keeper` given for the title of the game page and its loading cover | 2.1 |
| G13 section 2, the row `name_gk` | 2.2 |
| G16 section 3, the rows `intro` and `sound_wind` | 2.3 |
| G23 2.1, the head of the table with the two pictures | 2.4 |
| G25 2.2, the first heading of the README, and the words of the README as the commit before this one has them | 2.4 |
| G25 2.5 and G42, the old name in two sentences of `AI_SHOWCASE.md` | 2.5 |
| Every earlier line on the folder `gold-keeper/` of a web set, or on the file `gold_keeper.wasm` in it | 2.7 |

What stays with the old name, on purpose:

- what tells of earlier work: every earlier spec, the parts of `docs/air-sessions/05.md` that are there, and the
  messages of the commits;
- what no player sees: the comments of the code, the names of tests and what they print, the descriptions in
  `Cargo.toml`, the window titles of the two picture programs, `.idea/`, and the column `repository` of
  `docs/SESSIONS.csv`, which has the name of the folder in which the session worked;
- names in code and stored data: `games/gold-keeper/`, `materials/gold-keeper/`, the crate `gold_keeper` and the file
  that cargo builds from it, the files of this game in `materials/captures/` and in `demo/` of both web sets, the folder
  `assets/gold-keeper/art/` inside the web folder of the game, and the id `gold-keeper` in the pages and scripts;
- the three names under which a browser stores something: `gold-keeper.v1.board`, `booth.v1.reopens.gold-keeper` and
  `gold_keeper_store`. So scores that are stored already stay there.

## 2. The changes

### 2.1 The words of the game

`games/gold-keeper/src/words_en.tsv`, one row, and the `<title>` of the English page of the game.

| Key | English | Used in |
|---|---|---|
| title | Gold and Gone | the window title; the tab title and the loading cover of the English page |

The loading cover shows the title of the page, so it follows by itself. The game draws no title, but the letters of all
words go into its letter sheet. The new name has only letters that the sheet has already, so the sheet does not change
(check 3).

### 2.2 The words of the menu and the scoreboard

`page_words/menu_board_words_en.tsv`, one row, and the same word in the data block of `web_en/index.html` and of
`web_en/board.html`.

| Key | English | Used in |
|---|---|---|
| name_gk | Gold and Gone | both pages |

### 2.3 The words of the licenses pages

`tools/licenses-page/src/words_en.tsv`, two rows. The program writes `web_en/licenses.html` again.

| Key | English |
|---|---|
| intro | Both games are unofficial: Gold and Gone, and Frontline Swap. This page lists what is in the two web builds. |
| sound_wind | The wind sound of Gold and Gone is not from Kenney. It was generated in software (ffmpeg pink noise). |

### 2.4 The README and the check of its headings

- The new name takes the place of the old one in all six lines that have it: the first heading, the head of the table
  with the two pictures, the first cell of the game in the table with the column "Source", the first cell of the row on
  its reference file, the sentence on the two default seeds, and the line of its Korean word file. Nothing else in these
  lines changes, apart from the next point.
- In the table with the column "Source", the cell of this game in that column becomes:

```
`games/gold-keeper/` (its old name)
```

- Table "What was made in JetBrains Air": the number of the part of this commit goes to the end of the lists of parts of
  the rows "The two games", "The booth pages" and "The licenses pages and the repository check".
- The two SHA-256 values of the `.wasm` files that change.
- In the paragraph after the first command of "Run it", the end of the last sentence, "only the server is compiled, here
  in 1.5 s.", becomes:

```
only the server is compiled. Ctrl+C stops it.
```
- `tools/repo-check/src/lib.rs`: the first of the headings that check 16 asks for, and the same heading in the made-up
  README of `tools/repo-check/tests/checks.rs`. No limit and no other check changes.

### 2.5 AI_SHOWCASE.md

The new name takes the place of the old one in the two sentences that have it. In the first of them "&" takes the place
of the "and" between the two names: "Gold and Gone & Frontline Swap". Right after the first sentence of the page comes
this one. The date is the day of the commit:

```
Until 25 December 2026 the name of the first game was Gold Keeper, and the older commits, the session notes and some folder names keep that name.
```

Nothing else on that page changes.

### 2.6 The web files

The two `.wasm` files of this game hold the English word file, in both languages. They are built again. The two files
of Frontline Swap stay byte-same.

### 2.7 The address of the game (C2)

In both web sets, `web/` and `web_en/`:

| Before | After |
|---|---|
| the folder `gold-keeper/` | `gold-and-gone/` |
| the file `gold_keeper.wasm` in it | `gold_and_gone.wasm` |

Every other file in the folder keeps its name, its place in the folder and its bytes, apart from the page `index.html`
(its `.wasm` name, and the title of 2.1). What names the folder or the file follows:

- the pages, line by line as in the table below;
- the README: the two copy commands and the two rows of the table of hashes;
- the file lists of `tools/repo-check/src/lib.rs`;
- one comment in `games/gold-keeper/src/web.rs` that names the folder, its line count unchanged;
- the tests that name them. Some tests make the folder name out of the id of the game, and use the same word for a
  storage key or for a file in `demo/`: there the folder gets its own name, and the id stays.

The lines of the pages, the same in `web/` and `web_en/`. In a line of two paths or of a path in a path, only the first
part of the address changes:

| Page | Before | After |
|---|---|---|
| menu | `href="gold-keeper/index.html"` | `href="gold-and-gone/index.html"` |
| scoreboard | `url(gold-keeper/assets/gold-keeper/art/bg.png)` | `url(gold-and-gone/assets/gold-keeper/art/bg.png)` |
| scoreboard | `url(gold-keeper/assets/gold-keeper/art/scout_look.png)` | `url(gold-and-gone/assets/gold-keeper/art/scout_look.png)` |
| game | `"wasm": "gold_keeper.wasm",` | `"wasm": "gold_and_gone.wasm",` |

These lines of the same pages stay as they are. The shared script finds the places of the scores and the seed by the id
`gold-keeper`; with another id in the page, the scores of this game would not show:

| Page | Stays |
|---|---|
| menu | `demo/gold-keeper.mp4`, `demo/gold-keeper.jpg`, `data-game="gold-keeper"` (2 lines), `"gold-keeper": 1207,` |
| scoreboard | `[data-game="gold-keeper"]` in the style sheet (2 lines), `data-game="gold-keeper"` in the page (2 lines), `"gold-keeper": 1207,` |
| game | `assets/gold-keeper/art/...` in the file list, `booth.v1.reopens.gold-keeper` |

No script changes, neither the files in `shared/` nor the script text inside a page: the menu page gives its script the
address of a card. No page is left at the old address, and nothing sends a visitor on from there.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. The English word files are the tables of the specs, with the rows of 2.1, 2.2 and 2.3 in the place of the earlier
   ones. The test of the menu and scoreboard words, check 10 of the licenses pages and a test of the words of the game
   read these rows from this spec. Each of the three fails while the old name stands in its word file: show it once each.
2. The four English pages that people open (menu, scoreboard, game, licenses) have the new name in every place of 2.1 to
   2.3, and the old name only in comments. Of the Korean set, only the lines that 2.7 names change. The Korean word files
   and every script are byte-same to the commit before this one.
3. The letter sheet: for each step of its ladder, the characters that the game bakes are the same before and after. So no
   picture of the game changes, no picture run is needed, and the clips, posters and covers stay as they are.
4. No tracked file is under `web/gold-keeper/` or `web_en/gold-keeper/`, and outside `docs/` nothing names these folders
   or a `gold_keeper.wasm` in a web set. All files of the old folders but the two pages and the two `.wasm` files are
   byte-same at their new places. Every test that looked into an old folder looks into the new one: also a test that says
   that something is *not* in the folder, because such a test passes by itself when the folder is gone.
   A test holds for the menu and the scoreboard of both sets that every id of this game in the page (each `data-game` and
   the seed) is the id that `shared/menu_board.js` has for it. It fails on a copy with the new folder name in one of them.
   The five scripts written here have the SHA-256 values of the commit before this one, in both sets; `05.md` gives the
   values, and the three stored names with the file and line of each.
5. The places that keep the old name: a list of all files outside `docs/` that have "Gold Keeper", "gold-keeper" or
   "gold_keeper", with the number of lines and the point of section 1 that each belongs to. None is left over.
6. All other tests pass unchanged, in both languages. The rules, the reference files and `Cargo.lock` do not change.
7. The two web files of this game are built byte-same in two folders with other paths; those of Frontline Swap are
   byte-same to the committed ones.
8. The repository check passes with its limits unchanged. `05.md` gives the three counts of the README before and after.

Check 9 is made by the team before the commit, outside the session (not committed): headless Chrome, both web sets, the
menu page, the scoreboard, the page of the game and the licenses page, in the windows 1920x1080, 1280x720, 1280x600,
844x390 and 667x375.

9. In `web_en/` the new name stands whole on one line in its card, in its half of the scoreboard and on the loading cover
   of the game; everything outside the line of the name has the place and size that it had at the commit before this one,
   within 0.1 px. `web/` has every element where it was. In both sets the card opens the game at its new address, a match
   runs to its result, the way back leads to the menu, and the score comes to the menu and the scoreboard: today and
   best, for both games. A score that was stored with the pages of the commit before this one
   is still there. No console errors, no answer 404, and no address outside the local server.
10. Cumulative file list: `git ls-files` equals the list of the commit before this one with the 70 files of the two old
    folders at their new places, plus only `docs/spec/G47_english_name.md`. Everything under `materials/`, every script
    and `BOOTH.md` stay byte-same. Standing checks still hold: both trailers on every commit; no home folder path in any
    committed file; Hangul only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
