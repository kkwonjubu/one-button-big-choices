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
