# G49 - The page on JetBrains Air anew, with one picture, and lines of the README and the booth guide

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05). One commit of its own.
`AI_SHOWCASE.md` says three things about the steps of this session that are not right, and it does not say what was
written in Air, who decided what, what was learned or what could be better in Air. Three rows of `README.md` leave out
parts of the notes where the work can be seen. `BOOTH.md` says that one button does everything, and its next point names
other keys.
F1 gives the whole page anew and F7 the picture that it shows. The other fixes put places of `README.md` and `BOOTH.md`
right. The words are given; put them in letter for letter.
No game, web page, script, test or `.wasm` file changes, and no picture that is here now. One picture comes in.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. A fix below holds where it differs from one of these lines:

| Earlier line | Fix |
|---|---|
| G25 2.5, the block of `AI_SHOWCASE.md`, as a whole | F1 |
| G36 F2, the line added to that block | F1 |
| G42 F1, F2 and F3, the three sentences of that block | F1 |
| G47, its two places in `AI_SHOWCASE.md` | F1 |
| G48 F2, the last point of that page | F1 |
| G25 2.2, item 14: the list of parts of "The booth server" | F2 |
| G25 2.2, the table "Made for a booth": the parts of its first row | F3 |
| G25 2.2, the same table: the parts of its second row | F4 |
| G25 2.1, the point on the internet: its second line | F5 |
| G23 2.5, the line on the materials: its first words | F8 |
| G25 2.2, item 10, and G42 F4: the row `AI_SHOWCASE.md` | F9 |
| G23 2.2, the table: the order of its first two rows, and the second cell of the row "The two games" | F10 |
| G23 section 1, the fourth row: "the first row of the table in 2.2" is now the second row | F10 |

F6 has no such line: G15 section 6 asks for the guide, and no spec gives these words. The same holds for the row `docs/`
and the line on `LICENSE` in F8. Everything else in those blocks still holds, also the limit of 100 lines for `BOOTH.md`
(G33 2.6).

## 2. The fixes

### F1 `AI_SHOWCASE.md`: the whole page

The file becomes the block below, letter for letter. The lines of four backticks are not part of it.
These facts of the page are given by the team, because this repository does not show them:

- that Air ran as a plugin inside RustRover, that all the work in Air for this repository was done in one session, that
  the agent read each numbered instruction from a file, and what the log of the session holds;
- what a person decided or did ("Who decided what", the first point), also that a person asked for the code of both
  games to be written again in Air and that this repository holds that new code;
- that AI agents outside Air wrote the specs and the page, prepared the instructions, looked at pictures and browser
  runs before many commits, and corrected the check of part 12 in its spec;
- what this session did in the repository of our earlier version (G48 gives it);
- what the instructions told the agent: to use no code or text of another repository from memory and to open no file of
  one, with one exception; to stop when a check cannot be met; for part 7, where the cause was and to write a test;
  nothing on the cause of the jump in part 22;
- the words quoted in part 7 from the instruction and the log, and in part 12 from the report of the agent, and that the
  agent's own commands had already filtered the test output of part 7;
- that the test in part 12 was changed: its first form was never committed;
- that this conversation was shortened to a summary 67 times from the first instruction for this repository to part 53,
  and that every numbered instruction from the fifth on said to read that instruction again after that;
- how many calls the agent made to read a file, to edit or write one and to run a command, by the team's count in the log
  of the session, from the first instruction for this repository to the commit of part 53, and that calls that only wait
  for the next instruction are among them;
- what the outline showed five days after part 7, that on 25 December the time label of that work in it said "1 week", in
  Korean, and that the outline led the team back to the work of that part;
- what the guide of Air says, read by the team on 29 December 2026: on export, on the "Needs Input" state, on the changes
  listed under a session and on details that a summary leaves out; and that export was not used here;
- that Air ran in its terminal surface and without a Git worktree;
- that the session stopped in the middle of a step 133 times, as planned, for a check outside, and the median wait of 1.6
  minutes, which includes the time to read and test the work: the team's count from the times of the files, from the first
  instruction for this repository to part 53; and that the agent looked every 10 seconds for the file with the answer, as
  the instructions asked;
- that on 15 and on 17 December, in our two earlier repositories, a restart of the computer, not Air, ended a command that
  waited for the next instruction, and that the conversation came back by itself the second time;
- which changed files Air listed under the session, and which under "Other changes", in the repository of our first idea;
- that the agent program, not Air, makes the summaries;
- what the picture of F7 shows, that it is a capture of JetBrains Air of 25 December 2026, and its terms;
- that the code of both games was written before, in our earlier version (F10 says it in `README.md`);
- the video: the story of part 7 from 1:56, and from 1:59 to 2:13 the outline of this session as a still picture.

````markdown
# How we used JetBrains Air

The code of the two booth games in this repository, Gold and Gone & Frontline Swap, was written in JetBrains Air. An earlier public version of them came first; then a person asked for their code to be written again in Air, and this repository holds that new code. An AI agent wrote it in one long Air session, following design specs, with Air running as a plugin inside RustRover. Every commit was made in that session: 53 by 25 December 2026.

The notes of the session are in [`docs/air-sessions/05.md`](docs/air-sessions/05.md), one part for each commit. Until 25 December 2026 the name of the first game was Gold Keeper, and the older commits, the session notes and some folder names keep that name. The agent also committed the files that came from outside Air, two JavaScript files of the game engine among them; a section near the end lists them and says what follows the earlier version.

![The outline of the session in JetBrains Air. One line begins: The test fails against today's camera. The last begins: 115 passed each time.](docs/air-outline.png)

A capture of the outline of this session in JetBrains Air, taken on 25 December 2026 and cropped: the work of 17 December on part 7, told below. Each line is a message of the agent, with the numbers of its tool calls and results. The panel title and the time labels are in Korean, and 115 was the number of tests that passed at that step.

Copyright &copy; 2026 JetBrains s.r.o., used with permission. JetBrains Air and the JetBrains Air logo are trademarks of JetBrains s.r.o. ([www.jetbrains.com](https://www.jetbrains.com/)). The MIT License of this repository does not cover this picture. The credit line is the one that the JetBrains brand guidelines ask for with a product screenshot.

## What the agent wrote in Air

| What | What it does | Where | First made in parts | One commit to open |
|---|---|---|---|---|
| Gold and Gone | The rules, drawing and sound code of a 45-second one-button game | `games/gold-keeper/` | 3 to 8 | `29097e4` |
| Frontline Swap | The rules, drawing and sound code of another 45-second one-button game | `games/frontline-swap/` | 9 to 13 | `8c1c1f7` |
| The pages around the games | The loading covers, the help screens and the way from game to game; a game that stops can start again by itself | `web/`, `web_en/` | 7, 13 to 15 and 17 | `4602b5c` |
| The menu and the scoreboard | The page to pick a game, and a page for a second screen that follows the scores, with a staff page | `index.html` and `board.html` in `web/` and `web_en/` | 16; the English set in 17 | `4306e3d` |
| The booth server | Serves every page and file from the booth computer, with a guide for the staff | `tools/booth-serve/`, `BOOTH.md` | 18 | `d35ba9d` |
| The tests | Check the rules with scripted players, the screens, the pages, the server and the tools | the `tests/` folders | 3 and later | `715b6a9` |
| The checking tools | One command with 16 checks on the files and the history, and a program that writes the licenses pages | `tools/repo-check/`, `tools/licenses-page/` | 19 and 20 | `992d138` |

Later parts continued the work on both games.

## The session in numbers

Up to part 53, 25 December 2026, commit `a25de1e`:

| What | Count |
|---|---|
| Commits | 53 |
| Commits that also changed a test file | 45 of the 53 |
| Tests that pass | 551, in the English run and again in the Korean run |
| Rust files | 99, about 45,900 lines with tests, comments and blank lines |
| Stops before a commit, apart from those planned for a review | 7, told in parts 5, 12, 13 (two), 14, 17 and 42 of the notes |

## How we worked in Air

We ran Air inside RustRover, in its terminal surface, without a Git worktree. For this repository, all the work in Air was done in one session. The agent read each numbered instruction from a file; its words, its tool calls and their results are in the log of that session, on our computer and not in this repository. By our count in that log, the agent made 1,877 calls to read a file, 2,724 to edit or write one and 5,022 to run a command, failed calls and waits for the next instruction included, from the first instruction for this repository to the commit of part 53. Days after part 7, the outline of the session, as in the capture above, led us back to that work.

## One step, from spec to commit

1. Most steps start with a spec, in `docs/spec/`. It says what must be there and how to check it, and holds no code. A few steps had only an instruction.
2. The agent in Air makes the change, and writes tests where the step needs code.
3. It runs the whole test suite, in most parts both in English and in Korean, and checks of the spec that need no browser.
4. If a check cannot be met, the instruction says to stop, report the values and leave the files as they are.
5. Many steps wait once more, so that pictures or a browser run can be looked at outside.
6. The agent writes its part of the notes, including the runs that failed, and makes the commit. Part 25 keeps such a run of the booth server test, and says that its cause is not proven.

## Three moments

### The test that had to fail first (part 7)

The agent wrote a test, saw it fail with the old camera, corrected the camera and saw the test pass. A browser check outside the session had shown the Gold and Gone screen upside down. The test pictures had looked right, because the program that saves them turned each one over once more. The instruction to the agent, written by AI agents outside Air, already said where the cause was, and asked for a test. The new test, `games/gold-keeper/tests/camera.rs`, passed at four window sizes (commit `715b6a9`).

Word for word, 17 December 2026, from the instruction and the log of the session. `[...]` marks what was cut; nothing else was changed. The agent's own commands had already filtered the test output.

One sentence of the instruction:

> That test must fail with the camera of today: try it once and write that down.

The test output, with the old camera:

```text
[...]
1280x720: (0, 0) -> (-1.0, -1.0), want (-1.0, 1.0)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[...]
```

The agent then ("207c" is the number of the instruction):

> The test fails against today's camera as 207c says it should: at 1280 x 720, (0, 0) goes to (-1, -1) instead of (-1, 1). Now the fix:

With the corrected camera:

```text
[...]
camera 1280x720: (0,0) -> (-1,1), (1280,720) -> (1,-1), (640,360) -> (0,0); viewport 0,0 1280x720; 187 window points back within 0.000 px
[...]
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[...]
```

### The session that said no (part 12)

The agent found that a check of its spec could not be met, stopped, and reported the numbers. The spec asked that a sign of Frontline Swap also fit on the preview with the longer unit name, SMALL. From the report, cut in the same way:

```text
[...]
- English, longer unit name SMALL: "SMALL TOOK IT!" at 84 px is 644.4 px wide, so the box is 692.4 px and spans x 327.6..1020.0, past 960. [...]
Choices for the team: smaller sign text in the preview, a smaller gap, a clamp at x 960 that lets the box cover the tag, or check 4 limited to the unit that can block in the preview.
[...]
```

AI agents outside Air then corrected only the text of that check in the spec. The corresponding test was changed to use BIG in the preview, and a new test checks that BIG takes the blocked big hit. The step went in as commit `7aa1216`.

### The jump that the agent worked out (parts 22 and 25)

The agent worked out why a clip jumped. A spec said that the preview clip of Frontline Swap would run on without a jump. The capture program that the agent wrote compares the drawing after the last frame with the first frame, and they were not equal. Neither the spec nor the instruction of that step mentioned the cause: two rings on the start screen pulse every 60 steps, and the clip was 222 steps long. From its notes, part 22:

> [...] 222 is not a multiple of 60. So where the clip starts again, the rings jump [...]

A later spec set the goal and named two ways to reach it. The agent chose one, to count the pulse from the start of each loop (commit `72fbe59`).

## Who decided what

- **A person** stopped work on our first idea, a different game, and asked for a fresh start. The goal for the first screen came from the same person: clear in one or two seconds, without an explanation. From options that AI agents had prepared, this person chose the two games, their shared name and a longer stop after a fall in Frontline Swap. This person also played both games of our earlier version on a phone, asked for their code to be written again in JetBrains Air, and approved the new game sounds after listening to them.
- **AI agents outside Air** wrote the design specs and the text of this page, prepared instructions for the agent in Air, and looked at its pictures and browser runs before many commits.
- **The AI agent in Air** wrote the code, the tests, the pages and the notes, ran the checks that need no browser, and made the commits.

## What we learned

- **See a test fail before you trust it.** In part 7 the pictures looked right while the game was wrong. For parts 42 and 49 the specs asked for copies of the new work, each with one fault put in on purpose, and every copy failed the check for its fault.
- **Say which old tests may change.** In parts 13 and 14 the session stopped because a new spec could not be met without breaking an earlier test. Later specs name the kind of test line that may change.
- **Keep the memory of a long session in files.** By our count in the log, the conversation was shortened to a summary 67 times from the first instruction for this repository to part 53. The house rules, the specs and the notes are files in this repository. From the fifth numbered instruction on, each one also told the agent to read that instruction again after a summary.

## What we wish Air could do

Each wish comes from our own work. We ask only for what we did not find in the guide of Air on 29 December 2026.

- **Let a step wait for a check outside.** Up to part 53, the session stopped in the middle of a step 133 times in this repository, as planned, to have its work checked outside. As we had asked, the agent then ran a command that looked every 10 seconds for a file with the answer. The median wait was 1.6 minutes, which includes the time to read and test the work. On 15 and 17 December, in our two earlier repositories, a restart of our computer, not Air, ended the same kind of command while it waited for the next instruction. The second time the conversation came back by itself, which we liked. Air has a "Needs Input" state for sessions that wait for a person. We would like one for an outside check: the agent names it, the session list shows it, or shows that the wait has ended early, and the result lets the agent go on. We could then see at a glance which step is waiting, and for what.
- **List every changed file under its session.** Air can list uncommitted changes under the session that made them. In the repository of our first idea, files the agent changed with its edit tools came up there, but files made by its commands stood under "Other changes". We know this from our records, not the guide. We would like the list to follow the session, whatever tool it uses. A whole step could then be looked over in one place.
- **Link a commit to its place in the conversation.** Our rules ask for two lines at the end of every commit message: `Tool: Air` and the file of the notes. The agent followed them in every commit, but the lines lead to a file, not to the conversation. We would like Air to add a mark of the session by itself, so that a click on a commit opens the place where it was made. The reason for a change would then be one step away.
- **Export one step.** In place of the whole conversation, a reader of this repository has the notes of the session, written by the agent: 4,910 lines up to part 53. The guide says a session can be exported as Markdown; we have not used that here. We would like to export only the talk that led to one commit. That file could stand next to the commit, and the notes could be shorter.
- **Show old results and exact times in the outline.** Five days after part 7, the outline still held the words of the agent, but a tool result showed only its title. On 25 December the time label of that work said "1 week", in Korean. We would like the outline to open the output too and show the exact date and time in the line itself. A reader could then follow a test from failing to passing inside Air.
- **Mark where the conversation was shortened.** The agent program, not Air, made the 67 summaries told above. The guide says to mention details again if a summary left them out. We would like the outline to mark where each summary came, and a project to name the files to read again after one. We would then write that once, not in every instruction.

## What came from outside Air

- **Brought in as files:** the design specs, the pictures, the font, all the sounds (the new ones too), the Korean words, and two JavaScript files of the game engine, `gl.js` and `audio.js`. `README.md` lists them under "Brought in unchanged".
- **Made outside the session:** the browser checks and some long test runs. The session got the results for its notes.

The rules, the screens and most of the words follow our earlier public version of the two games, made with AI agents, mostly outside JetBrains tools, in December 2026 during this hackathon. They came in through the design specs, which hold no code, and the Korean word files.

The same session had first worked in the repository of that version, on 16 and 17 December 2026: it changed some of the code and added a booth server. For this repository, the instructions for building the games told the agent to write from the specs, to use no code or text of another repository from memory, and not to open, list or copy any file of one. The only exception was to read the commit id and the status of the earlier repository at the start and the end of a step.

## See it for yourself

- `git log` shows `Tool: Air` and the file of the notes at the end of every commit message, and each part of the notes names its commit. These are the record of the work; there is no `.air` folder here.
- `cargo test --locked --workspace` runs the tests of both games and the tools.
- [Our video, from 1:56](https://youtu.be/y2qeGlFi76s?t=116), tells the story of part 7. From 1:59 to 2:13 it shows the outline of this session, as a still picture.
````

The page shows the picture of F7 and brings in no other new file.

### F2 `README.md`, "What was made in JetBrains Air", the row "The booth server"

- What is wrong: the row names `BOOTH.md`, and the list leaves out parts that changed it.
- The words that go: `parts 18, 24 and 43`
- The words that come: `parts 18, 19, 24, 38, 39, 43 and 54`

The last number is the part of this commit, which changes `BOOTH.md` (F5 and F6). Part 24 is the 10-minute soak.

### F3 and F4 `README.md`, "Made for a booth", the first two rows

- What is wrong: the page that each row names came in with part 17.
- F3, the row "People wait in line". The words that go: `parts 3, 9 and 16`. The words that come:
  `parts 3, 9, 16 and 17`
- F4, the row "Nobody has time to explain the rules". The words that go: `parts 16 and 23`. The words that come:
  `parts 16, 17 and 23`

The rest of the three rows stays.

### F5 `BOOTH.md`, section 1: the point on the internet, its second line

- What is wrong: the guide does not say which version of Rust this was tested with.
- The line that goes:

```
  rustup.rs, then do the step below.
```

- The line that comes:

```
  rustup.rs (tested with 1.100.0), then do the step below.
```

### F6 `BOOTH.md`, section 5: the first point

- What is wrong: one button does everything only while a match runs. The point after it names other keys.
- The line that goes:

```
- One button for everything: tap, click or Space.
```

- The lines that come:

```
- One button during a match: tap, click or Space. To pick a game or enter a name, use the screen
  or the keyboard.
```

### F7 `docs/air-outline.png`: a new picture

The team gives one file with this spec. It comes in byte for byte (`cp`, then `cmp`), under this name:

| File | Size | Bytes | SHA-256 |
|---|---|---|---|
| `docs/air-outline.png` | 748 x 306 | 71145 | `3acd9b178a564225a53f1220c6ec921d44e6e988aa9b215012670de6e5e1d6a9` |

- Where it came from: the team made a capture of the JetBrains Air window with this session on 25 December 2026 and cut
  this part out of it. Nothing in it was painted over or changed.
- Its terms: the picture shows a product of JetBrains. The MIT License of this repository does not cover it. The page of
  F1 says so right under the picture, with the copyright line and the link that JetBrains asks for.
- It is no material of the games: it is in neither web set and on no licenses page. So it stands in `docs/`, and
  `materials/SHA256SUMS` and `materials/licenses/provenance.tsv` do not change. This section is the record that rule 6 of
  `AGENTS.md` asks for: the file, its SHA-256 and its source.

### F8 `README.md`: three lines that speak of the pictures

- What is wrong once F7 is in: the README says that the terms of the pictures are on the licenses pages and that the
  pictures are in `materials/`. Neither is true of the new picture.
- "How it was built", the row `docs/`. The words that go:

```
The design specs, the session notes and the list of third-party files
```

- The words that come:

```
The design specs, the session notes, the list of third-party files and a picture of JetBrains Air
```

- "Materials", the first line. The words that go: `The pictures, sounds and the font are in`. The words that come:
  `The game pictures, sounds and font are in`
- The line on `LICENSE`, its end. The words that go: `; their terms are on the licenses pages.` The words that come:

```
; terms: the licenses pages; the Air picture: `AI_SHOWCASE.md`.
```

The rest of the three lines stays.

### F9 `README.md`, "How it was built", the row `AI_SHOWCASE.md`

- What is wrong once F1 is in: the page tells three moments.
- The words that go: `one step, four moments`. The words that come: `one step, three moments`

### F10 `README.md`, "What was made in JetBrains Air", its first two rows

- What is incomplete: the row "The two games" does not say that the code was written again in Air after an earlier
  version, and the games stand after the notes.
- The row that goes:

```
| The two games | The rules as a plain Rust library, scripted players that test them, the drawing, the sound code and the browser builds | `games/`, `shared/`; parts 3 to 13, 22, 25, 28, 31 to 36, 40, 41, 42, 44 to 46 and 52 |
```

- The row that comes. It stands before the row "The session notes", as the first row of the table:

```
| The two games | The code of both games, written again in Air after our earlier version: the rules as a plain Rust library, scripted players that test them, the drawing, the sound code and the browser builds | `games/`, `shared/`; parts 3 to 13, 22, 25, 28, 31 to 36, 40, 41, 42, 44 to 46 and 52 |
```

The row "The session notes" does not change; it is now the second row. The list of parts of the games stays as it is.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. `AI_SHOWCASE.md` is byte-same to the block of F1 (`cmp`), and `docs/air-outline.png` to the given file (`cmp`, its
   SHA-256 and its bytes). In `README.md` and `BOOTH.md` each text that comes stands once, letter for letter, and each
   text that goes not at all. `git diff` shows eight changed lines in `README.md`, and in each of them nothing differs
   but the words above.
   The row of the session notes only stands one line lower: `git diff` may show it, or the row of the games, as moved.
   In `BOOTH.md` it shows only the lines of F5 and F6.
2. Before the stop: hold every sentence, every number, every quoted line and every link of the new page against the
   files, the notes and the history. Write a list with three groups: found true, with the place that shows it; found not
   true or wider than its place, with the place; cannot be known here, taken as given by the team. Correct nothing in
   the page yourself. The team answers with the go line or with a corrected spec.
3. Of these, say more, each at commit a25de1e and with the command or the places that give it:
   - the table "What the agent wrote in Air": for each row, that the named parts and the named commit made these files;
   - the 45 commits: the commits that change a `.rs` file in a `tests/` folder;
   - the 99 Rust files and their lines: all tracked `.rs` files, every line counted;
   - the 7 stops: the place in the notes of each;
   - the parts of `05.md` whose step had no spec file or no new one;
   - the number of parts that have a run of the whole suite, both games in it, in each of the two languages;
   - for part 12, the test that measures the sign and the unit name that it uses in the preview.
4. F2 to F4 against the history: list the commits that changed `BOOTH.md`, and the commit that brought in
   `web_en/board.html` and `web_en/index.html`, each with its part.
5. F6 against the code: during a match, in both games, say what Esc, a tap on the place of the GAMES button and the key
   N do, with the test or the line that shows it.
6. Every link of the page that leads into this repository leads to a file of it, the picture too, and where it names a
   heading, to a heading of that file. The links to other places are not opened: they are given by the team.
7. Read `README.md`, `AI_SHOWCASE.md`, `BOOTH.md` and `docs/spec/README.md` once more from the first to the last line.
   No sentence of one speaks against another. What the README says about `AI_SHOWCASE.md` and about the pictures is
   still true.
8. Every earlier test passes unchanged, in both languages. No test is left out or ignored, apart from the writers of the
   two reference files.
9. The repository check of G17 passes with its limits unchanged. By check 16 the README has 150 lines and 217 words to
   the end of "Run it", as at the commit before this one, and 899 words, one more than there. `BOOTH.md` has at most 100
   lines.
10. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G49_words_specs_languages_parts.md` and `docs/air-outline.png`. Existing files that may change:
   `README.md`, `AI_SHOWCASE.md`, `BOOTH.md`, `docs/air-sessions/05.md` and `docs/SESSIONS.csv` (`parts` becomes 54).
   Everything else stays byte-same: `web/`, `web_en/`, `games/`, `shared/`, `tools/`, `materials/`, `page_words/`,
   `Cargo.lock` and `Cargo.toml` have the same git ids as at the commit before this one. Standing checks still hold: both
   trailers on every commit; no home folder path in any committed file; Hangul only where the G17 checks allow it; every
   row of `materials/SHA256SUMS` passes.
