# G31 - The web files come out the same in every folder

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G29. The README
says: "The same toolchain version gives the same bytes." The team built commit `ce3263a`
in two other folders. For the two Gold Keeper files that line held. For the two Frontline Swap files it held
only when the sources stood in the same folder: they came out as two other files. The steps since then
changed both games, and none of their checks asks for a second folder. Someone who builds the files again may
not get the SHA-256 values of the README. One build setting and one change in the build commands put this
right. No rule, number, picture, word of the games or sound changes.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line | Fix |
|---|---|
| G6 1.3 and check 4, and every later build check with "two clean builds": none of them asks for a second folder of the sources | check 1, here and in every later step |
| G17 section 4, point 4: the commands and the line on the same bytes | 2.2 |
| G23 2.5, last line: "all commands and all SHA-256 values" of the README stay, for the four build commands and the values of the four `.wasm` files | 2.2 |
| G23 2.2, the row "The two games": the parts it names | 2.2 |
| G17 section 2, the line on the first start: the time that compiling the server took | 2.2 |

## 2. The fixes

### 2.1 The build setting

- The top `Cargo.toml` gets a release profile with one setting: `codegen-units = 1`. No other setting changes.

### 2.2 The README

- In the four build commands, `$HOME/.cargo/registry/src` becomes `${CARGO_HOME:-$HOME/.cargo}/registry/src`.
  Today the commands miss the crate sources of someone who keeps them in another place; then the bytes differ,
  and that person's folder names stay in the files. The rest of the commands stays letter for letter.
- The four `.wasm` files are built again by these commands, and their SHA-256 values are brought up to date.
- The line under the table of these values becomes, letter for letter:

```
On a Mac with Apple silicon, the same toolchain version gives the same bytes in any folder.
```

- The setting is in force for the booth server too, so compiling it takes another time. "Run it" says that the
  first start took 1.5 s here. Measure it again, with a new, empty build folder; if it is not 1.5 s with one
  decimal, only this number changes.
- In the table "What was made in JetBrains Air" the row "The two games" names this part too.
- Nothing else changes, and no line is added.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. The staged files are put into two new folders outside the repository, both inside the home folder, with
   paths of different lengths, one of them with a space in its name. In each, the four `.wasm` files are built
   by the commands of the README, with a new, empty build folder. All four are byte-same between the two
   folders and to the files in `web/` and `web_en/`. No `/Users/` in any. SHA-256 and size in `05.md`, next to
   the sizes at the commit before this one. If two files differ, stop before the commit and say which, and in
   how many bytes. The session leaves the folders where they are and names them; the team removes them after
   the commit.
2. The same as check 1 for the commit before this one, for the English Frontline Swap file only, is written
   down too. At `ce3263a` the files differed. If they differ here too, this shows that the check can fail. If
   they are the same, write that down with both SHA-256 values; it is no reason to stop.
3. The team, outside the session, builds the four files from the staged files three times more: in a folder
   outside the home folder, with `CARGO_HOME` set to a folder outside the home folder, and on a second Mac.
   Each time the same bytes as the staged files, no `/Users/` in any.
4. The setting is in force for the programs of the computer too, so their results are held to those of the
   commit before this one. The picture programs of both games, in both languages, write the same bytes; both
   reference files are byte-same. The four runs of the capture commands (both games, both languages) give the
   same files, byte for byte. Runs that need a game window and do not work in the session are made by the
   team outside it, before the commit. All tests of the workspace pass, with no changed test line. If one
   file differs, stop before the commit and say which.
5. The team opens the four game pages in headless Chrome (not committed): one match on each from the start
   press to the result screen, no console errors; the time for one picture is given next to that of the
   commit before this one.
6. The soak of G15 section 8, by its command in the README, passes once with this setting (G17 section 6,
   step 2: the server and the web sets changed). The team runs it outside the session, on another computer,
   with the staged files. `05.md` gives its summary lines, the exit code, the largest time of one request and
   the memory at minute 5 and at the end, and names it as made by the team.
7. The repository check of G17 passes with its limits unchanged; `05.md` gives the README's lines and words.
8. The results of checks 3 to 6 that the team makes come with the word to go on; without them, no commit.
9. Cumulative file list: `git ls-files` equals the list of the commit before this one, plus only
   `docs/spec/G31_same_bytes_in_every_folder.md`. Existing files that may change: `Cargo.toml`, the four
   `.wasm` files, `README.md`, `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes the number of
   the part of this commit). Every other file stays byte-same, `Cargo.lock` and both `licenses.html` among
   them. Standing checks still hold: both trailers on every commit; no `/Users/` in any committed file;
   Hangul only where the G17 checks allow it.
