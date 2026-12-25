# How we used JetBrains Air

The code of the two booth games in this repository, Gold and Gone & Frontline Swap, was written by an AI agent in one long JetBrains Air session. Until 25 December 2026 the name of the first game was Gold Keeper, and the older commits, the session notes and some folder names keep that name. This page tells how that went: one step from start to end, four moments that shaped the work, and what was made outside Air. The full notes are in [`docs/air-sessions/05.md`](docs/air-sessions/05.md), one part for each commit.

## One step, from spec to commit

1. A spec comes in. It says what must be there and how to check it, and holds no code. All of them are in `docs/spec/`.
2. The agent in Air makes the change. Where the step needs code, it writes the code and its tests.
3. It runs the checks of the spec and the whole test suite. Since part 12 the suite runs in English and in Korean.
4. If a check cannot be met, it stops and reports the numbers. It does not bend the check.
5. Many steps stop once more before the commit, so that the pictures or a browser run can be looked at outside the session.
6. The session makes the commit and writes its part of the notes, with the runs that failed.

## Four moments

### The test that had to fail first (part 7)

In a browser, the whole Gold and Gone screen stood upside down. The test pictures had looked right, because the picture program turned each one over once more and hid the fault. The instruction to the agent already said where the cause was, in the game's camera and in the picture program, and asked for a test: "That test must fail with the camera of today: try it once and write that down." The new test, `games/gold-keeper/tests/camera.rs`, failed with the old camera. Then the camera was corrected, and the test passed at four window sizes.

### The session that said no (part 12)

A spec asked that a sign with the longer unit name fit in its place on the preview. The session worked it out: the box is 692.4 px wide, starts at x 327.6 and would end at 1020, on a screen 960 wide. It stopped before going on and gave these numbers. The spec was corrected, not the test, and the code written so far was kept.

### The check that could not see everything (parts 28 and 31)

Part 28 took the words and numbers of the match off the result screen, and its check found 0 different pixels in four cases and two languages. A yellow ring could still show there faintly, just after a match ended, because none of the four cases was taken at such a moment. Part 31 took the ring away and added that moment. Its check must also find a difference when the ring is put back, so it proves that it can see one.

### The run that did not pass (part 25)

A 10-minute test of the booth server did not pass: 3 of 8370 requests had no answer. A second run passed with 8370 of 8370. Both runs are in the notes, and so is the sentence that the cause is not proven.

## What was made outside Air

- The specs were written as requirements with AI agents outside Air. They were brought in as files, and so were the pictures, the sounds, the font and the Korean words.
- The text of this page was also written with AI agents outside Air. It came in with the specs, and the session checked its sentences against the repository where it could.
- The browser checks and some long test runs were made outside the session. Their results were given to the session for its notes.
- The rules, the screens and most of the words follow our earlier public version of the two games, made with AI agents, mostly outside JetBrains tools, in December 2026 during this hackathon. Session 05 first worked in the repository of that version, on 16 and 17 December 2026: it changed some of the code and added a booth server.

## See it for yourself

- `git log` shows the lines `Tool: Air` and `Session: docs/air-sessions/05.md` at the end of every commit message.
- The table "What was made in JetBrains Air" in `README.md` leads from each part of the project to its files and its parts of the notes.
- `cargo test --locked --workspace` runs the tests of both games and the tools, the camera test of part 7 among them. The 10-minute run of part 25 has its own command: `cargo test --release --locked -p booth-serve --test soak`.
