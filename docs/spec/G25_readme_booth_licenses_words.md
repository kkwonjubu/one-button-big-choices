# G25 - Words only: README, booth guide, licenses pages, and the IDE's project files

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G24, G26, G27, G29,
G34, G32, the commit that makes the captures again, G28, G33, G31, G30 and G35. Some places in the texts leave
people stuck or leave a question open. This step fixes them in one commit:

- the booth guide starts the server with `--offline`, but does not say that a new computer needs one start
  with internet first;
- the README gives the result of the repository check only for people who have the private word list;
- the README says "phone", but its address opens on the same computer only;
- the README does not say which booth the games are for, what they do about the problems of a booth, nor
  when the earlier public version was made;
- the README says that all pictures and sounds are the same files as in that version, which is no longer so;
- the README and `docs/spec/README.md` do not say that the specs and that earlier version were made with AI
  agents outside JetBrains tools;
- the README's title does not have the name of the set, `One Button, Big Choices` (G28);
- "Run it" holds a command that only people who make the pictures need, and two places say the same thing
  twice;
- the booth guide does not say that a page covered by another window can stop drawing;
- the booth guide says that closing the window of the server stops the games, but it stops the server; a match
  that is already open runs on in the browser;
- the booth guide says that a stopped game always starts again by itself, but the page only tries to, while the
  screen counts down and at most 3 times in 2 minutes (G12 section 5.2);
- the held line on JetBrains Air on the licenses pages, which also has to say that some of the words on the
  pages follow an earlier version.

It also brings in one page that tells how JetBrains Air was used, `AI_SHOWCASE.md`, and three small files that
the IDE made for this folder. No game, page script or picture changes, and every `.wasm` file stays byte-same.
No limit changes: `BOOTH.md` stays within the 100 lines of G33 2.6. In the tools, only the title that check 16
expects changes.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where this spec and one of their lines or files differ,
this spec holds:

| Earlier line or file | Now |
|---|---|
| G0 section 2, the first line of `docs/spec/README.md`, and G17 section 2, "Brought in unchanged": who wrote the specs | 2.2, 2.6 |
| G0 section 2, item 3: the title `Gold Keeper and Frontline Swap` | 2.2 |
| G15 section 6, item 1: "No internet. Rust is needed once, to build the server." | 2.1 |
| G15 section 6, item 5: "it starts again by itself after a few seconds (G12 section 5.2); nobody has to do anything" | 2.1 |
| The first paragraph of the README, and its lines on the address and on the first start (G17 section 2) | 2.2 |
| G17 section 2, item 3: the default seeds as a point of their own | 2.2 |
| G17 section 2, items 2, 4 and 7: how to play, the line on the same bytes, how the pages are written and `materials/licenses/`, where each stands as a paragraph of its own | 2.2 |
| G23 2.2, the rows "The two games", "The booth server" and "The licenses pages and the repository check": the parts they name | 2.2 |
| G23 2.4: the sentence on the earlier public version | 2.2 |
| G23 2.5, G31 2.2, G24 2.3, G26 2.4, G27 2.5, G28 2.4, G29 2.4, G30 2.4, G33 2.6, G34 2.5 and G35 2.4, where they say that nothing else in the README changes: that held for their own commits | 2.2 |
| G16 section 2, item 3, and the row `air_line` of its section 3: the held place | 2.3 |
| `docs/spec/G16_licenses_ko.tsv` (as the commit before this one has it): the file as a whole | 2.3 |

The limits of check 16 stay as they are: 150 lines, 250 words to the end of "Run it", 900 words in all.

## 2. The fixes

The blocks below are the words, letter for letter. Before writing, compare each sentence with the files it
speaks of. If one is not true of the repository, stop and say which; do not put your own words in.

### 2.1 `BOOTH.md`, sections 1, 2, 4 and 5

In section 1, the last point of the list ("No internet. ...") gives way to this point and the text after it:

```
- No internet on the day. Before the day, the computer needs internet once: install Rust from
  rustup.rs, then do the step below.

Once, with internet, open a terminal at the top of this repository and run:

    cargo run --release --locked -p booth-serve

It gets what the build needs and builds the server. When a line that starts with `Serving` shows,
close the window. From then on the commands of section 2 work without internet. On another
computer, do this step again.
```

In section 2, one word changes in the line on the open window (`games` becomes `server`); the line is now:

```
Keep this window open all day; closing it stops the server. It prints one line for each request:
```

In section 4, right after the point "Switch off the computer's sleep and screen saver.", one new point:

```
- Keep other windows off both pages: a covered page can stop drawing until it shows again.
```

In section 5, under "If a game stops:", the first point ("When the screen says `The game stopped`, ...", two
lines) gives way to this point, also two lines:

```
- When the screen says `The game stopped` and counts down, it tries to start again by itself. When
  it says `Press Reload`, press that button.
```

Every other line of the guide stays byte-same, the two commands with `--offline` in section 2 among them.

### 2.2 `README.md`

1. The title:

```
# One Button, Big Choices: Gold Keeper & Frontline Swap
```

   Check 16 holds the title letter for letter: the first of the 8 headings in `tools/repo-check/src/lib.rs`
   and the README made in `tools/repo-check/tests/checks.rs` get this title too. Nothing else in the two
   files changes. The titles of the web pages stay.

2. The first paragraph:

```
Two short one-button games for the computer at a Cloud9 booth. A match lasts 45 seconds, and a second screen shows the scores. Each press is a choice: stay for more gold or leave, and who stands in front. They are a hackathon entry, not affiliated with Cloud9 or JetBrains.
```

3. Right before "## Run it", after the table "What was made in JetBrains Air", a new sub-heading with one
   table. An empty line stands before and after it:

```
### Made for a booth

| At a booth | What is here for it | Where to see it (parts are those of the session notes) |
|---|---|---|
| People wait in line | A match takes 45 seconds, and a second monitor shows today's best score, the one to beat. | `web_en/board.html`; parts 3, 9 and 16 |
| Nobody has time to explain the rules | Each card on the menu plays a short clip of its game, with one line that says when to press. | `web_en/index.html`; parts 16 and 23 |
| There may be no internet | Once the server is built, the booth computer serves every page and file itself. | `tools/booth-serve/`, `BOOTH.md`; part 18 |
| One player leaves, the next one comes | After 20 seconds without input between matches, the game forgets the name and goes back to the menu; the scores stay. | `games/gold-keeper/tests/booth.rs`, `games/frontline-swap/tests/booth.rs`; part 14 |
| A game crashes | The page tries to start it again after 5 seconds, at most 3 times in 2 minutes; scores already on the board stay. | `web/shared/shell.js`; part 15 |
```

   Its part numbers are those of parts that `05.md` has already; they do not change with this commit.

4. Under "Run it", the line that starts with "Then open" takes in the paragraph "To play, press Space, click
   or tap.", which no longer stands on its own:

```
Then open http://127.0.0.1:8080/ in a browser on the same computer; phones cannot reach it. To play, press Space, click or tap. The web files are committed; only the server is compiled, here in 1.5 s.
```

   If the README has another number of seconds in its line at the commit before this one (G31 2.2), that
   number stands here instead of 1.5; every other letter is as above.

5. Under "Run it", the point that starts with "The preview clip frames and the cover picture of each game"
   goes. Its text, without the dash, goes to the end of the first paragraph of "Materials", on the same
   line, after one space.

6. In the table under "Check it", right after the row "The whole repository":

```
| The same, without the private word list | `cargo run --release --locked -p repo-check` | `0 FAIL, 1 SKIPPED`; `0 FAIL, 2 SKIPPED` (the second is the line for `docs/third-party.tsv`) where the crate sources or the toolchain files are not on the machine |
```

7. Under "Check it", the paragraph on the repository check loses its last sentence and is then:

```
The repository check looks at every tracked and staged file and at the whole history. `FILE` is the private word list, outside the repository; without `--words` its private words line says SKIPPED.
```

8. Two texts go to the end of the paragraph on the reference file tests, on the same line, each after one
   space: first the sentence on the default seeds, with its words and its numbers as they are, then the
   paragraph of point 7. The three are then one paragraph.

9. Under "Build the web files", the line "On a Mac with Apple silicon, ..." (G31 2.2) keeps its words. It goes
   from its place under the table to the end of the paragraph that starts with "The two path remaps", on the
   same line, after one space.

10. Under "How it was built", two rows in the table: the first right after the row `.gitignore`, the second right
    after the row `AGENTS.md`:

```
| `.idea/` | The project files the IDE made for this folder |
| `AI_SHOWCASE.md` | How we used JetBrains Air: one step, four moments |
```

11. Under "How it was built", the point on the design specs and the sentence on the earlier public version:

```
- the design specs in `docs/spec/`, written as requirements with AI agents outside JetBrains Air;
```

```
The rules, the screens and most of the words on them follow our earlier public version of the two games, made with AI agents outside JetBrains tools in December 2026 during this hackathon; the font, 25 of 26 game pictures and 5 of 9 sounds are the same files.
```

    Its two counts compare the files under `materials/` with those of the earlier version by their SHA-256. For
    the pictures only the `.png` files of the two `art` folders count, not the `.txt` files next to them; for the
    sounds, the files of `materials/sound/`. The team counted them with G26 and G30 in. If G30 is not in, stop
    and say so.

12. Under "Licenses", the paragraph on how the pages are written:

```
The pages are written by `tools/licenses-page` (standard library only): `cargo run --locked -p licenses-page -- write` writes both; the command that checks them is under "Check it".
```

    This paragraph and then the one that starts with "`materials/licenses/` holds", its words as they are, go
    to the end of the paragraph that starts with "The licenses pages:", on the same line, each after one
    space.

13. As the last line of the README, after the Riot Games notice and an empty line:

```
[JetBrains](https://www.jetbrains.com/) and JetBrains Air are trademarks of JetBrains s.r.o.
```

14. In the table "What was made in JetBrains Air", only the list of parts changes, in three rows. In "The two
    games", `31, 32, 33, 34, 35, 36` becomes `31 to 36`, and what stands after it stays. In "The booth server"
    and "The licenses pages and the repository check", the number of the part of this commit goes to the end of
    each list, after "and"; the numbers that are there stay. With this commit as part 43, and if no other step
    changed the rows, the lists are:

- "The two games": `parts 3 to 13, 22, 25, 28, 31 to 36, 40, 41 and 42`;
- "The booth server": `parts 18, 24 and 43`;
- "The licenses pages and the repository check": `parts 19 to 21, 24, 26, 27 and 43`.

Every other line of the README stays byte-same.

### 2.3 The line on JetBrains Air on the licenses pages

- The text of `air_line` in the English word file is one line with two sentences. The first is the same as
  in the README under "How it was built"; the second is for these pages only:

```
The code, tests, pages and session notes were written in JetBrains Air sessions. Some of the words on the pages follow our earlier public version of the two games.
```

- The new `docs/spec/G16_licenses_ko.tsv` is given with this spec; its line `air_line` says the same two
  sentences in Korean. Compare it with the file in the repository first: it differs in the line `air_line`
  only; keys, order and every other line are byte-same. If another line differs, stop and say which; do not
  put the older words back. Then put it in `docs/spec/` and next to the writer's source byte for byte.
- Write the two pages again with their command. On each page one paragraph is new, right after the Riot
  Games notice (on the Korean page after its Korean reference line), and nothing else changes.
- The two lines of the licenses test that expect `HOLD` as the text of `air_line` now expect: the English
  text is the line above, both sentences; the README has the first sentence once and the second sentence not
  at all; each page has the whole `air_line` text of its language once. The rest of that test stays: the
  word `HOLD` is on neither page.
- The test that holds the whole English word file to the table of G16 section 3 (its check 10) takes the text
  of `air_line` from the block above, and every other row from where it takes it at the commit before this
  one: `sound_1` and `loader_swap` from G30 (if that step is in), the others from G16.

### 2.4 The project files of the IDE

- Three files that are already in this folder come into the repository as they are. Do not open them for
  writing, and do not add a line end where one is missing:

| File | SHA-256 |
|---|---|
| `.idea/gold-keeper-frontline-swap.iml` | `cee52f9eee96ce0f5cc5fe41cd272af07b36850f82d2281ceb8c3124cc7ef3a9` |
| `.idea/modules.xml` | `9ae0d078015b7a7f22b3349de7b4325f0dc1ba614f4367c2583418679dcf647c` |
| `.idea/vcs.xml` | `55768f1f84fb117f1d0fc383e180b5d0aa5e5e6584c8c4a2995c15b4237f0972` |

- If one has another hash, stop and show its content. If a fourth file is in `.idea/` that git would now
  take in, stop and name it.
- In `.gitignore` the line `.idea/` gives way to these two lines; every other line stays:

```
.idea/.gitignore
.idea/workspace.xml
```

- `05.md` says about them, letter for letter, and no more:

```
The three files under `.idea/` were made by the IDE on 17 December 2026, when this folder was opened and its git repository was found; they come in now, unchanged.
```

### 2.5 `AI_SHOWCASE.md`

A new file at the top of the repository. It holds this text and ends with one line end:

```
# How we used JetBrains Air

The code of the two booth games in this repository, Gold Keeper and Frontline Swap, was written in one long JetBrains Air session. This page tells how that went: one step from start to end, four moments that shaped the work, and what was made outside Air. The full notes are in [`docs/air-sessions/05.md`](docs/air-sessions/05.md), one part for each commit.

## One step, from spec to commit

1. A spec comes in. It says what must be there and how to check it, and holds no code. All of them are in `docs/spec/`.
2. The session in Air makes the change. Where the step needs code, it writes the code and its tests.
3. It runs the checks of the spec and the whole test suite. Since part 12 the suite runs in English and in Korean.
4. If a check cannot be met, it stops and reports the numbers. It does not bend the check.
5. Many steps stop once more before the commit, so that the pictures or a browser run can be looked at outside the session.
6. The session makes the commit and writes its part of the notes, with the runs that failed.

## Four moments

### The test that had to fail first (part 7)

In a browser, the whole Gold Keeper screen stood upside down. The test pictures had looked right, because the picture program turned each one over once more and hid the fault. The instruction to the session was: "That test must fail with the camera of today: try it once and write that down." The new test, `games/gold-keeper/tests/camera.rs`, failed with the old camera. Then the camera was corrected, and the test passed at four window sizes.

### The session that said no (part 12)

A spec asked that a sign with the longer unit name fit in its place on the preview. The session worked it out: the box is 692.4 px wide, starts at x 327.6 and would end at 1020, on a screen 960 wide. It stopped before going on and gave these numbers. The spec was corrected, not the test, and the code written so far was kept.

### The check that could not see everything (parts 28 and 31)

Part 28 took the words and numbers of the match off the result screen, and its check found 0 different pixels in four cases and two languages. A yellow ring could still show there faintly, just after a match ended, because none of the four cases was taken at such a moment. Part 31 took the ring away and added that moment. Its check must also find a difference when the ring is put back, so it proves that it can see one.

### The run that did not pass (part 25)

A 10-minute test of the booth server did not pass: 3 of 8370 requests had no answer. A second run passed with 8370 of 8370. Both runs are in the notes, and so is the sentence that the cause is not proven.

## What was made outside Air

- The specs were written as requirements with AI agents outside Air. They were brought in as files, and so were the pictures, the sounds, the font and the Korean words.
- The browser checks and some long test runs were made outside the session. Their results were given to the session for its notes.
- The rules, the screens and most of the words follow our earlier public version of the two games, made with AI agents outside JetBrains tools in December 2026 during this hackathon.

## See it for yourself

- `git log` shows the lines `Tool: Air` and `Session: docs/air-sessions/05.md` at the end of every commit message.
- The table "What was made in JetBrains Air" in `README.md` leads from each part of the project to its files and its parts of the notes.
- `cargo test --locked --workspace` runs the tests of both games and the tools, the camera test of part 7 among them. The 10-minute run of part 25 has its own command: `cargo test --release --locked -p booth-serve --test soak`.
```

### 2.6 `docs/spec/README.md`

In its first line, the words before the first semicolon become:

```
These specs were written as requirements with AI agents outside JetBrains Air
```

Everything after them stays byte-same.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Each block of section 2 is in its file letter for letter, once. `git diff` of `README.md`, `BOOTH.md`,
   `docs/spec/README.md` and `.gitignore` shows no other change than those of section 2. `BOOTH.md` has at most
   100 lines, holds the blocks for its sections 2 and 5 once each, and no longer says "closing it stops the
   games" or "Nobody has to do anything".
2. The booth step, outside the session, on a computer other than the main server, with a new empty cargo
   home and a new build folder: the command of 2.1 with internet, then, with the network of the cargo
   command shut off, both commands of `BOOTH.md` section 2. Each of the three shows its `Serving` line, and
   the menu page answers with 200. The team gives the result with the instruction; `05.md` names it as
   measured by the team. Without that result, stop.
3. The repository check with the word list: 16 `ok`, no `FAIL`, on the staged files and again on the commit.
   Without the word list, the new row of 2.2 holds in both of its cases:
   - on the same machine: 0 `FAIL` and 1 `SKIPPED`, the private words line;
   - outside the session, on the computer of check 2 with its new cargo home, where the crate sources are
     not there: 0 `FAIL` and 2 `SKIPPED`, the private words line and the `docs/third-party.tsv` line. The
     team gives this result with the instruction; `05.md` names it as measured by the team. If it differs,
     stop.
4. A draft of the README with these words and those of G31 and G30, counted the way check 16 counts, has 150
   lines, 217 words to the end of "Run it" and 895 in all: no line and five words are left. Write the
   measured numbers; if they differ from the draft, say why; if a limit is passed, stop and say so. Never
   change the limits of check 16.
5. The test of check 16 passes with the new title, and the check fails on a README with the old one (tried
   once, not committed).
6. G16 checks 1, 6, 7 and 10 pass: check mode on the committed pages; the notice and the art line on both
   pages letter for letter; no `HOLD`; the Korean word file next to the source byte-same to the one in
   `docs/spec/`.
7. All tests of the workspace pass in both languages; the only changed test lines are those of 2.2 and 2.3
   (the table test of the licenses words among them), and `05.md` names them.
8. The three files of 2.4 have the hashes given there in the commit, and hold no `/Users/`, no mail address
   and no Hangul. `git status` shows no file that is left over.
9. Stop before the commit; the team looks at the README, the guide and both licenses pages.
10. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G25_readme_booth_licenses_words.md`, `AI_SHOWCASE.md` and the three files of 2.4. Existing files
    that may change: `README.md`, `BOOTH.md`, `docs/spec/README.md` (2.6), `.gitignore`,
    `tools/repo-check/src/lib.rs` and `tools/repo-check/tests/checks.rs` (the title only), both word files
    next to the licenses writer,
    `docs/spec/G16_licenses_ko.tsv`, `web/licenses.html`, `web_en/licenses.html`, the licenses test (2.3),
    `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes the number of the part of this commit).
    Every other file stays byte-same, every `.wasm` file and everything under `materials/` among them.
    Standing checks still hold: both trailers on every commit; no `/Users/` in any committed file; Hangul
    only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
