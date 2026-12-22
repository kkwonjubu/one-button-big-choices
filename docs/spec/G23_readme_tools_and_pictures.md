# G23 - README: what was made in JetBrains Air, the earlier version, two pictures

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G22 and part 29.
The README does not yet say which JetBrains tool was used and for what, and its two pictures show start
screens far down the page. This step fills two of the held places of G17 and puts one picture of each game in
play in the first section, in one commit. Only the README changes, with the notes. No code, page, picture,
tool or limit changes.

## 1. What this takes the place of

G16, G17 and G18 stay in `docs/spec/` byte-same. Where this spec and one of their lines differ, this spec
holds:

| Earlier line | Now |
|---|---|
| G17 section 2, "Held places": the sentence on JetBrains Air sessions | 2.2 and 2.3 |
| G17 section 2, "Held places": the sentence on the earlier public version | 2.4 |
| G17 section 2, "Held places": one picture of each game (the address of the demo stays held) | 2.1 |
| G17 section 2, item 5: the line that every commit has one part in the notes | the first row of the table in 2.2 |
| G17 section 7, check 5: no word on the three held places | check 4 below |
| G18: the English poster of each game in the README, and the sizes of the captures there | 2.1 and 2.5 |

The limits of G17 section 1 and check 16 stay as they are: 150 lines, 250 words to the end of "Run it", 900
words in all, tables and command blocks not counted. The 8 headings and their order stay too.

## 2. The README

The blocks below are the words, letter for letter; each sentence, list line and table row is one line in the
README. Before writing, compare every row of the table in 2.2 with the files and the parts it names. If one
of these sentences or rows is not true of the repository, stop and say which; do not put your own words in.

### 2.1 Two pictures, in the first section

Right after the first paragraph, before the table of the games. They are the loading covers, which show a
match being played. The two picture lines under "Materials" go.

```
| Gold Keeper | Frontline Swap |
|---|---|
| ![A scout with a sack of gold, +58 above; a hunter with a lantern walks up from the right](materials/captures/en/gold-keeper_cover.jpg) | ![SMALL in front, BIG behind, a health bar beside each; a hunter is close, its hit marked 16](materials/captures/en/frontline-swap_cover.jpg) |
```

### 2.2 What was made in JetBrains Air, in the first section

After the line on names and scores, as the last thing before "Run it":

```
### What was made in JetBrains Air

Every commit in this repository was made in a JetBrains Air session.

| What was made | What was done in JetBrains Air | Evidence (parts are those of the session notes) |
|---|---|---|
| The session notes | One part for each commit: what came in, what changed, the checks that ran and their results | [`docs/air-sessions/05.md`](docs/air-sessions/05.md); one row for each session in `docs/SESSIONS.csv`; the `Tool: Air` line of every commit message |
| The two games | The rules as a plain Rust library, scripted players that test them, the drawing, the sound code and the browser builds | `games/`, `shared/`; parts 3 to 13, 22, 25 and 28 |
| The booth pages | The way from game to game, the loading and help screens, the menu, the scoreboard and the English set | `web/`, `web_en/`, `page_words/`; parts 14 to 17 |
| The booth server | A server for the booth computer with no outside crate, its 10-minute soak and the staff guide | `tools/booth-serve/`, `BOOTH.md`; parts 18 and 24 |
| The licenses pages and the repository check | A program that writes the licenses pages, and one command with 16 checks on the files and the history | `tools/licenses-page/`, `tools/repo-check/`; parts 19 to 21, 24, 26 and 27 |
```

### 2.3 "How it was built", before "Brought in unchanged:"

```
The code, tests, pages and session notes were written in JetBrains Air sessions.
```

The list "Brought in unchanged" and the sentence on the English words after it stay word for word.

### 2.4 "How it was built", after the sentence on the English words

In the place of the line that starts with "Every commit has one part", which goes (the table of 2.2 says it):

```
The rules, the screens and most of the words on them follow an earlier public version of the two games by the same team; the game pictures, sounds and font are the same files.
```

### 2.5 Three lines made shorter, to make room

The line on the capture commands under "Run it" (the numbers of frames and seconds go; part 22 of the notes
has them):

```
- The preview clip frames and the cover picture of each game, written into an empty folder: `cargo run --release --locked -p gold_keeper --bin gold_keeper_capture -- en FOLDER` and `cargo run --release --locked -p frontline_swap --bin frontline_swap_capture -- en FOLDER` (`ko` with `--features korean`).
```

The first line under "Materials" (the sizes go):

```
The pictures, sounds and the font are in `materials/`, with their SHA-256 list in `materials/SHA256SUMS`; where each file came from is in `materials/licenses/provenance.tsv`. The 12 captures (clip, poster, cover per game and language) are in `materials/captures/`.
```

The line on `materials/licenses/` under "Licenses" (what the README says elsewhere goes):

```
`materials/licenses/` holds the license texts of the sound packs and the font; `docs/third-party.tsv` lists the files of the web sets that come unchanged from elsewhere, with their SHA-256 and source.
```

Every other line of the README stays byte-same: the art line, the Riot Games notice, what the MIT License does
not cover, all commands and all SHA-256 values among them.

### 2.6 Still held

List these two in this part of `05.md` as "held, words to come". The README has no word on them and no marker:

- the address of the public demo;
- a sentence on the source code of the earlier version. The team is comparing the two; the words come after
  that.

## 3. Acceptance checks (write the results in this part of `05.md`)

1. The repository check, with the list the instruction names: 16 `ok`, no `FAIL`, on the staged files and
   again on the commit. A draft with these words, counted the way check 16 counts, has 147 lines, 233 words to
   the end of "Run it" and 874 in all. Write the measured numbers; if a limit is passed, stop and say so.
   Never change the limit.
2. Each block of section 2 is in the README letter for letter, once. `git diff` of the README shows no other
   change.
3. Every row of the table in 2.2 holds: each path is in the repository, and each part it names did that work
   (compare with the table at the top of `05.md` and the files of its commit).
4. The README has no word on the two places of 2.6, and names no tool or model other than JetBrains Air as
   what the work was made with. The G1 line on the game art stays as it is.
5. Both picture files are the English covers under `materials/captures/en/`, and each alternative text says
   only what is seen in its picture.
6. All tests of the workspace pass unchanged in both languages, the README test of the licenses pages (the art
   line, once) among them.
7. Stop before the commit; the team looks at the README as a page.
8. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G23_readme_tools_and_pictures.md`. Existing files that may change: `README.md`,
   `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes 30). Every other file stays byte-same,
   every `.wasm` file, all source, both web sets and everything under `materials/` among them. Standing checks
   still hold: both trailers on every commit; no `/Users/` in any committed file; Hangul only where the G17
   checks allow it; every row of `materials/SHA256SUMS` passes.
