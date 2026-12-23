# G30 - A sound that a browser cannot use never keeps a game closed

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G28. Two of the
nine sounds, `click` and `latch`, are Ogg files. Browsers on iOS before 18.4 and on macOS before 15.4 may
not decode such a file. Today both games then stay closed: the engine waits without end for a sound that
never gets ready, and the visitor sees the help screen. This step does four things in one commit. The two
sounds come in as WAV files, so that they can be heard on those devices too. The shell of the pages sees to
it that no sound, whatever is wrong with it, keeps a game from opening. And two other sounds, `whoosh` and
`wind`, come in louder, since next to the footsteps they can hardly be heard. Last, a browser no longer offers
to translate the pages of the games, since that offer covers words on the scoreboard. No rule, number,
picture, screen word or moment of a sound changes. No code is given; names are yours, except the file names
and words below.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line or file | Fix |
|---|---|
| G1 section 3: "9 sounds (7 `.wav`, 2 `.ogg`)"; now 9 `.wav` | 2.1 |
| G1 section 5, first point: "No resizing, re-encoding, renaming ..."; it held for the first import, and the files of 2.1 and 2.5 are a new import (house rule on materials) | 2.1, 2.5 |
| G10a section 7, last point: "If a sound file cannot be loaded, the game runs without sound."; G5 section 7 has no such line | 2.2, for both games |
| G12 section 4, "How the files reach the game": two kinds of files; now the sounds have a point too | 2.2 |
| G12 section 5, the third row of the table: "an error that nothing handled, an error written to the console" | 2.2: a sound that fails is no such error |
| G16 section 3, the rows `sound_1` and `loader_swap`; `docs/spec/G16_licenses_ko.tsv`: the file as a whole | 2.3 |
| G13 section 1, last point: what both pages hold in their head | 2.6: one line more |
| The README as the commit before this one has it: the parts that two rows name, and the SHA-256 values of the four `.wasm` files | 2.4 |

## 2. The fixes

### 2.1 Two sounds as WAV files

- The team gives two files with this spec. They are the two Ogg files saved as WAV: 48 kHz, two channels, 16
  bit. The sound in them is the same, sample for sample, as what `ffmpeg` decodes from the Ogg files.

| File | Bytes | SHA-256 |
|---|---|---|
| `materials/sound/click.wav` | 85678 | `329f96d578eb21653124053fc17e641d05bd00dd92eae8b76d69c1cb66fa5cb9` |
| `materials/sound/latch.wav` | 50254 | `026bccc84161c8b9671cdbbb9051c95bd0f7b316287da6a60503cff1f347d0af` |

- They come in byte for byte. `click.ogg` and `latch.ogg` leave `materials/sound/` and `assets/sound/` of
  both games in both web sets; the new files stand in all these places.
- `materials/SHA256SUMS` and `materials/licenses/provenance.tsv`: the rows of the two old files give way to
  rows of the new ones. The number of rows stays, and so does the order rule of each file. `made_with` is
  one line:
  - `Kenney RPG Audio, metalClick.ogg, saved as WAV with ffmpeg, the sound unchanged`
  - `Kenney RPG Audio, metalLatch.ogg, saved as WAV with ffmpeg, the sound unchanged`
- In the source of both games and in the file lists of the four game pages only the two names change, each
  at its place.

### 2.2 The shell and the sounds

- Goal: in both games, no trouble with a sound keeps the game from opening, stops a match or brings the help
  screen. A sound that cannot be used is silent; every other sound plays as before.
- This holds in each of these cases; a to c for one sound and for all of them:
  - a. the browser says that it cannot decode the sound, in whatever way it says so (the engine's file does
    not handle all of them: a promise that is rejected and that nothing handles counts as an error in G12
    section 5);
  - b. decoding throws an error at once;
  - c. the browser gives no answer. Over all sounds together the game waits at most 5 s for answers. After
    that a sound without an answer is silent, and may be heard from the moment its answer comes. The engine
    takes the sounds one after the other, so one sound can use up the 5 s before the turn of the next ones.
    A sound whose turn comes after the 5 s does not hold the game up at all, and it is heard from the moment
    its answer comes;
  - d. the browser has no sound context, or making one throws an error;
  - e. the sound context is there, but starting it at a press fails: `resume()` throws, or its promise is
    rejected. This holds while the cover is still up too (the engine's file does not handle that promise, and
    before the ready signal the shell would show the help screen for it). A later press tries again, as G6
    1.2 says.
- The fix is in the shared shell file, by the way that G12 section 4 uses for the file loading function: the
  shell puts its own functions in place of the engine's while the page runs. The engine's browser files stay
  byte-same, and no function of the browser itself is replaced.
- The help screen does not show because of a sound that arrived, not even for a moment. If you cannot keep
  it away, stop before the commit and say in which case it shows and for how long.
- For each sound that cannot be used, one line in the browser's console says so, once. In c, a sound that the
  game waited for until the 5 s were over gets its line then. A sound whose turn comes after them gets a line
  only if it still has no answer some time after its turn (you choose the time, 1 to 5 s), or if its answer
  is that it cannot be decoded. In d and e there is one line for the whole page, however many presses fail.
  None of these lines is an error in the sense of G12 section 5.
- A sound file that does not arrive (three tries, G12 section 5) stays as it is: the help screen comes and
  stays.
- The shell file still holds no screen words, no game names and no file names, and is ASCII.

### 2.3 The licenses pages

- Two rows of the English word file, letter for letter:

| Key | English |
|---|---|
| sound_1 | The sounds come from two Kenney packs, Impact Sounds (1.0) and RPG Audio, both CC0 1.0. Two files were only saved as WAV, their sound unchanged; the others were processed. All of this was done with ffmpeg. |
| loader_swap | While a page runs, the loading script puts its own functions in place of the file loading function and the sound functions of the engine's browser files; the files themselves are unchanged. |

- The new `docs/spec/G16_licenses_ko.tsv` is given with this spec: 39 lines, SHA-256
  `400c10b62d492791649c0b5f75fc0162286f059bdf1556b25a9a0cb2e9383a00`. Only its lines of these two keys
  differ from the one before; if another line differs, stop and say which. It is put next to the writer's
  source byte for byte.
- The test that holds the English file to the table of G16 section 3 takes these two rows from this spec and
  the others from G16.
- Both pages are written again by their command. On each, these two texts and four rows of the sound table (the
  ones of 2.1 and 2.5) change, and nothing else. `sound_wind` stays as it is.

### 2.4 The README

- In the table "What was made in JetBrains Air", the rows "The two games" and "The booth pages" name this
  part too.
- The SHA-256 values of the four `.wasm` files are brought up to date. Nothing else changes, and no line is
  added.

### 2.5 Two sounds made louder

- Goal: the one action of the player, a press, can be heard as well as a footstep. The team measured both files
  at the volume the games use: they were 12 to 16 dB below the softest footstep.
- The team gives two more files with this spec. Each is the file it takes the place of, made louder by one
  factor and nothing else: the same length, 48 kHz, two channels, 16 bit; no sample is cut off.

| File | Louder by | Bytes | SHA-256 |
|---|---|---|---|
| `materials/sound/whoosh.wav` | 16 dB | 17196 | `31087474d5010731651c260016d38c0c02a6eb6ce94a197cc49a09ee1a5a3600` |
| `materials/sound/wind.wav` | 14 dB | 134444 | `a972ddb13b41dc8c0307fcac9cc4690cf29d3566d12686afd91e0bd09529a083` |

- They come in byte for byte, under the names there are now, in `materials/sound/` and in all six places in the
  web sets (`whoosh` in both games, `wind` in Gold Keeper).
- The volumes in the sound tables of G5 section 7 and G10a section 7 stay, and so does all game source on them.
- `materials/SHA256SUMS`: the values of these two rows. `provenance.tsv`: `made_with` of these two rows, the
  other columns stay:
  - `Kenney RPG Audio, cloth1.ogg, first 90 ms with a 20 ms fade-out, cut and made 16 dB louder with ffmpeg`
  - `generated in software (ffmpeg pink noise), made 14 dB louder with ffmpeg, saved as a file`

### 2.6 No offer to translate

- Goal: a browser that is set to another language than the page does not lay its offer to translate over the
  menu, the scoreboard or a game. The team saw it in Chrome, set to another language than the page, on all
  four of these pages: on the scoreboard it covered the title and the name of a game, and it stayed for the
  20 s that each run lasted. A page that is opened in full screen loses it by itself within 2 s, but it stays
  in an ordinary window. It also shows, and stays, when the browser is in full screen already and comes to one
  of the four pages from a page in the browser's own language. On the way from the English menu page to a game
  in full screen it did not show.
- This line stands once in the head of the menu page, the scoreboard page and the pages of both games, in both
  web sets, right after the line of the character set, letter for letter:

```
<meta name="google" content="notranslate">
```

- Nothing else on the menu page and the scoreboard page changes.
- The licenses pages do not get the line: a translation does no harm there.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. A normal test: every sound file that a game loads is a WAV file by its content (its first bytes; PCM, 16
   bit), and its name ends in `.wav`. No tracked file has a name that ends in `.ogg`.
   In the two files of 2.5 no sample has the largest or the smallest 16 bit value.
2. The tests on the file lists, on `assets/` against `materials/` and on the pair of web sets pass; the
   engine's browser files are byte-same to the crates' files; `shasum -a 256 -c materials/SHA256SUMS` passes
   for every row.
3. Build: the four `.wasm` files are built in two folders as in check 1 of G31, with the same bytes; no
   `/Users/` in any; SHA-256 and size in `05.md`. Each has the size it had at the commit before this one, and
   differs from it (`cmp -l`) in the letters of the two file names only: 6 bytes. If another byte differs,
   stop and say how many and where.
4. The picture programs of both games, in both languages, write the same bytes as at the commit before this
   one; both reference files are byte-same.
5. The sound cases, made by the team outside the session, on a machine other than the main server (not
   committed): headless Chrome, both games, in one run of a program that goes through this table. Row 1 runs
   in both languages, the other rows in English (the shell file has the same bytes in both sets). A stand-in
   server or a script put before the shell makes the fault. That is 26 matches; two or three pages at most run
   at one time.

| Row | Fault | On which sounds | Expected besides the list below | Console lines on sound |
|---|---|---|---|---|
| 1 | none | - | every file requested once; all 9 sounds (8 in Frontline Swap) are decoded and longer than 0 | 0 |
| 2 | cannot be decoded (other bytes) | `click` | every other sound starts as many times as in row 1 | 1 |
| 3 | cannot be decoded (other bytes) | all | - | one for each sound |
| 4 | decoding throws at once | `click` | as row 2 | 1 |
| 5 | decoding throws at once | all | - | one for each sound |
| 6 | no answer, ever | `click` | as row 2, the sounds whose turn comes after `click` among them; ready signal at most 6 s after the last file | 1, on `click` |
| 7 | no answer, ever | all | ready signal at most 6 s after the last file | one for each sound |
| 8 | the answer comes 8 s late | `click` | ready signal as in row 6; after the answer `click` starts with its real length | 1, on `click` |
| 9 | no sound context in the browser | - | - | 1 |
| 10 | making the sound context throws | - | - | 1 |
| 11 | `resume()` gives a rejected promise, at every press | - | a press while the cover is up, and presses after it | 1 |
| 12 | `resume()` throws, at every press | - | as row 11 | 1 |

   In every row: the ready signal comes; one match goes from the start press to the result screen, the name
   is typed, and the row is stored; the match has, in Gold Keeper, a sortie that is lost, in Frontline Swap,
   a unit that falls, so that `click` and `latch` are asked for; the help screen is never in the page,
   watched by a script from the first paint to the end; no uncaught error, no unhandled rejection, no console
   errors. The presses of the match are the same in every row, so the counts of sounds can be compared.
6. Rows 2 and 11 with the shell file of the commit before this one are written down too: in row 2 the game
   stays closed; in row 11 the help screen shows for a moment and goes away (0.8 s when the team tried it).
   This shows that the check can fail.
7. The team opens both games in a WebKit browser, once with sound, and gives the result with the browser's
   name and version; `05.md` names it as made by the team. If no browser without Ogg was at hand, `05.md`
   says so in plain words.
8. G12 checks 5 a to d and 6 pass again, the case of a sound that answers 404 among them.
9. G16 checks 1, 6, 9 and 10 pass with the new rows; `HOLD` stays where it was before this step.
10. Every other earlier test passes; `05.md` names each changed test line and why. The repository check of
    G17 passes with its limits unchanged; `05.md` gives the README's lines and words.
11. The line of 2.6:
    a. a normal test: it stands exactly once in each of the eight pages, inside the head;
    b. made by the team outside the session, in a real window of Chrome, not headless, with a new profile and
       no answer given to any offer: Chrome set to Korean with the four English pages, and set to English with
       the four Korean pages. Then Chrome set to Korean, in full screen all the time, with the English pages:
       from the menu page to each of the two games, and from a page in Korean to each of the four pages. Each
       page stays open for at least 20 s after it is there, or 40 s if an offer in c took more than 10 s to
       show, and no offer to translate shows;
    c. the same with the pages of the commit before this one. On each page where the offer shows here, b
       proves something; on a page where it does not show here either, `05.md` says that b proves nothing
       there. It has to show on the English scoreboard; if it does not, the run does not count. `05.md` gives
       the version of Chrome and names b and c as made by the team.
12. Cumulative file list: `git ls-files` equals the list of the commit before this one, with the 10 names
    that end in `click.ogg` or `latch.ogg` now ending in `click.wav` or `latch.wav`, plus only
    `docs/spec/G30_sound_never_blocks.md`. Existing files that may change: `materials/SHA256SUMS`,
    `materials/licenses/provenance.tsv`, `whoosh.wav` and `wind.wav` in the places of 2.5, the source file with
    the list of sounds in each game, `index.html`
    of both games in both web sets (the two names and the line of 2.6), `index.html` and `board.html` of both
    web sets (the line of 2.6 only), the four `.wasm` files, the shell file in both web sets,
    the tests of the files, the pages, the shell and the licenses pages (the new tests of checks 1 and 11 a go
    into these files too), both word files next to the
    licenses writer,
    `docs/spec/G16_licenses_ko.tsv`, both `licenses.html`, `README.md` (2.4), `docs/air-sessions/05.md`,
    `docs/SESSIONS.csv` (`parts` becomes the number of the part of this commit). Every other file stays
    byte-same. Standing checks still hold: both trailers on every commit; no `/Users/` in any committed
    file; Hangul only where the G17 checks allow it.
