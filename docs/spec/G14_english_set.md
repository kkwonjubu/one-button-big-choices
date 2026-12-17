# G14 - The English web set

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G13.
Until now the browser pages exist in Korean (`web/`). This step makes the same set in English
(`web_en/`), from the same sources, so that a judge or an English-speaking booth can open it. No rule, no
screen place and no script changes. No code is given; names are yours.

## 1. What is in the set

`web_en/` has the same files at the same places as `web/`:
| Part | In `web_en/` |
|---|---|
| menu page `index.html`, scoreboard page `board.html` | same page, `lang="en"`, English words |
| `gold-keeper/`, `frontline-swap/` | `index.html` with `lang="en"` and English words; the `.wasm` built without the Korean option; `assets/` as in section 3 |
| `shared/` | every file byte-same to `web/shared/` |
| `licenses.html` | comes in G16 for both sets |
- The set stands on its own: it can be put on a server without `web/`, and it never points to `web/`.
- There is no language switch on the pages. Which set a booth uses is chosen when the server is started
  (G15).

## 2. Words

- The two `.wasm` files use the English word files of G5 and G10a, which are already in the repository.
- The game pages: the tab title is the `title` word (`Gold Keeper`, `Frontline Swap`); the words of the
  loading cover come from the English table of G12.
- The menu and scoreboard pages: the English word file of G13.
- No Korean letter is in any file of `web_en/`, except in the license texts and in files that are byte-same to
  a file under `materials/` (some frame data files have Korean note lines; the game does not show them).
- English lines are longer than Korean ones. If a line does not fit in the check of section 5, make that
  line smaller by the shrink rule of its spec; do not change the words.

## 3. Materials

- `assets/` of each English game folder holds the files that game loads in the English build, each
  byte-same to its file under `materials/`, with the license texts next to the files they cover.
- The one imported font is used in English too (it has all ASCII letters), so both sets look alike. (The
  public English pages did the same.)
- Both sets load the same files, so the file lists in the data blocks are the same too.

## 4. Build and addresses

- Built as G6 1.3 says, without the Korean option: release, path prefixes remapped, two clean builds give
  the same bytes. Building the Korean set again gives its committed `.wasm` files byte for byte: this step
  changes no Korean file.
- The README "Build the web files" section gives the commands for both sets: which option, where the
  `.wasm` goes.
- Storage keys are the same in both sets. If both sets are served from one address (same host and port), they
  share the boards and the shared name; that is wanted (one booth, one board).

## 5. Acceptance checks (write the results in this part of `05.md`)

1. Pairs: a test lists both sets and checks that they have the same relative paths, and that every
   file under `shared/`, every engine loader file and every material is byte-same in both.
2. Differences: the four pages of this step (menu, board, two game pages; the test names them, because the
   licenses pages of G16 differ in more) differ only in `lang`, the title line and the word data. The test
   takes these parts out of both and compares the rest byte for byte.
3. No Korean: a search for Korean letters in `web_en/` (text files, and the English `.wasm` files for the
   Korean words of G5 and G10a as UTF-8 bytes) finds nothing outside the license
   texts and the files that are byte-same to a file under `materials/` (the test compares them by SHA-256 and
   names each file it lets pass).
4. Own feet: with only `web_en/` put into an empty temporary folder and served from there, all pages of
   check 5 work, and no address outside the folder is asked for.
5. Browser check (headless Chrome on a machine other than the main server, not committed), as G11 check 6 and
   G13 check 4 a, b and d, on the English set: menu -> game -> name -> GAMES -> other game -> result ->
   idle return -> menu; the scoreboard shows both rows. No console errors.
6. Sizes: menu, cover, both start screens, keypad, one match picture and the result screen of both games at
   1280 x 720, 844 x 390 and 1920 x 1080: no English word is cut off, covered by the GAMES button or run into
   another one. The longest lines are tried with the values of the G5 and G10a fit checks.
7. Both sets on one server address: a name typed in the Korean set is known in the English one, and the board
   holds the rows of both.
8. Two clean builds of the four `.wasm` files give the same bytes; no `/Users/` in any; the SHA-256 and size of
   all four in `05.md`; the two Korean ones are the same as before this step.
9. Cumulative file list: `git ls-files` equals the list after G13 plus only `web_en/` and the tests of this
   part. Existing files that may change: `README.md` (build and open lines for the English set),
   `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv` (`parts` becomes 16), `.gitignore`. `web/` stays
   byte-same. No game source changes, except a smaller size for a line that check 6 finds too wide (then both
   English `.wasm` files are built again, and the Korean ones must stay the same). Standing checks still hold:
   both trailers on every commit; no `/Users/` in any committed file; Hangul only where the G13 checks allow
   it; `materials/SHA256SUMS` passes and nothing under `materials/` changed; the G2, G3 and G7 tests pass
   unchanged.

## 6. Not in this step

The booth server and guide (G15), the licenses pages (G16), the last pass over the README (G17), the preview
clips and covers (G18).
