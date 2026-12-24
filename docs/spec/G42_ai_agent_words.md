# G42 - Words only: an AI agent in JetBrains Air wrote the code

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05). One commit of its own.
`README.md`, `AI_SHOWCASE.md` and `docs/spec/README.md` say "AI agents" only for what was made outside JetBrains Air.
For the code they name Air sessions and do not say who wrote it there. So a reader can take it the wrong way round: AI
outside Air, and people inside. Also, `AI_SHOWCASE.md` tells how the upside-down screen of part 7 was corrected, but
not that the instruction already named the cause.
F1 to F4 and F7 change one place each. F5 and F6 add one line each. The words are given; put them in letter for letter.
Each fix stands alone. No game, page, script, test, picture or `.wasm` file changes.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same; only the `README.md` of that folder changes (F7). A fix below holds
where it differs from one of these lines:

| Earlier line | Fix |
|---|---|
| G25 2.5, the block of `AI_SHOWCASE.md`: the first sentence under its title | F1 |
| G25 2.5, the same block: the first sentence of step 2 | F2 |
| G25 2.5, the same block: the third sentence under "The test that had to fail first (part 7)" | F3 |
| G25 2.2, the README row of `AI_SHOWCASE.md` in the table of the files | F4 |
| G36 F3, the block for the first line of `docs/spec/README.md`: its words up to the first comma | F7 |
| G25 2.6: "Everything after them stays byte-same"; G36 F3 already took its place for a part of that line | F7 |

Everything else in the blocks of G25 2.5 and G36 F3 still holds, and so does the line that G36 F2 added.

## 2. The fixes

In F1 to F4 and F7 the old words are true but incomplete. That is what is wrong with them; it is no finding.
That an AI agent did the work of session 05 is given by the team.

### F1 `AI_SHOWCASE.md`, the first sentence under the title: who wrote the code

- What is wrong: incomplete. It names the session, not who wrote the code in it.
- What shows it: the page has the words "AI agents" in three lines, all under "What was made outside Air".
- The words that go:

```
was written in one long JetBrains Air session.
```

- The words that come:

```
was written by an AI agent in one long JetBrains Air session.
```

The rest of the line stays.

### F2 `AI_SHOWCASE.md`, step 2 of "One step, from spec to commit": who makes the change

- What is wrong: incomplete, as in F1.
- What shows it: the same three lines.
- The words that go:

```
The session in Air makes the change.
```

- The words that come:

```
The agent in Air makes the change.
```

The rest of the line stays. In the other lines of the page "the session" stays: after F1 a reader knows who works in it.

### F3 `AI_SHOWCASE.md`, "The test that had to fail first (part 7)": the instruction named the cause

- What is wrong: incomplete. It can be read as if the session had found the cause by itself.
- What shows it: the instruction that asked for this correction. The message of this step gives its place. It says "The
  cause is in two places that hid each other." and then names the two: the camera of the game in `render.rs`, and the
  picture program, which turned the rows over twice. The words quoted in the sentence stand in the same instruction.
- The words that go:

```
The instruction to the session was: "That test must fail with the camera of today: try it once and write that down."
```

- The words that come:

```
The instruction to the agent already said where the cause was, in the game's camera and in the picture program, and asked for a test: "That test must fail with the camera of today: try it once and write that down."
```

The rest of the line stays.

### F4 `README.md`, the row of `AI_SHOWCASE.md` in the table of the files

- What is wrong: incomplete. The two places of the README that say "AI agents" speak of what was made outside Air: the
  specs and the earlier public version.
- What shows it: those two lines.
- The row that goes:

```
| `AI_SHOWCASE.md` | How we used JetBrains Air: one step, four moments |
```

- The row that comes:

```
| `AI_SHOWCASE.md` | How an AI agent in JetBrains Air wrote the code: one step, four moments |
```

These two sentences of the README stay as they are, and so does the table under the first one:
"Every commit in this repository was made in a JetBrains Air session." and "The code, tests, pages and session notes
were written in JetBrains Air sessions."

### F5 `docs/air-sessions/05.md`, its head: whose session this is

- What is wrong: incomplete (an addition, there are no old words). The notes do not say that an AI agent did the work
  of the session.
- What shows it: the words "AI agent" stand in the notes in one line only, in part 44, about the text of
  `AI_SHOWCASE.md`, which was written outside Air.
- The fix: right after the line that begins "Added in part 30:" comes this line:

```
Added in part 50: the work of this session was done by an AI agent in JetBrains Air.
```

### F6 `docs/air-sessions/05.md`, the end of part 7: where the cause came from

- What is wrong: incomplete (an addition, there are no old words). Part 7 says that the browser check outside the
  session found the fault. It does not say that the instruction named the cause.
- What shows it: the instruction of F3, and the point of part 7 that begins "Found by the browser check and fixed".
- The fix: this line becomes the last line of part 7, right after its check 10 and before the empty line above
  "## Part 8". No line of part 7 changes.

```
- Added in part 50, 24 December 2026: the instruction for the upside-down correction already named the cause in both places, the camera and the picture program.
```

The date is the day of the commit in Korea. If the commit is made on another day, a go line of the team gives the day.

### F7 `docs/spec/README.md`, its first line: who wrote the code and the notes

- What is wrong: incomplete. One sentence says that the specs were written with AI agents outside Air and that the code
  is written in Air sessions; it does not say who writes it there.
- What shows it: that line. It has the words "AI agents" once, for the specs.
- The words that go:

```
the code written for this repository and the session notes are written in JetBrains Air sessions
```

- The words that come:

```
the code written for this repository and the session notes are written by an AI agent in JetBrains Air sessions
```

The rest of the line and of the file stays. The words after it, that "the whole of `AI_SHOWCASE.md`" is taken word for
word from these specs, stay true: its new words are those of F1 to F3.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. F1 to F4 and F7: in its file each text that comes stands once, letter for letter, and each text that goes not at all.
   `git diff` shows three changed lines in `AI_SHOWCASE.md`, one in `README.md` and one in `docs/spec/README.md`. In
   each of them nothing differs but the words given above.
2. F5 and F6: each line stands once, letter for letter, in the place that is named. No line that stood in the head or in
   part 7 before changes.
3. The two sentences of the README that F4 names stand once each, and the table "What was made in JetBrains Air" is
   byte-same to the one at the commit before this one.
4. Read `AI_SHOWCASE.md`, `README.md` and `docs/spec/README.md` once more from the first to the last line. No sentence
   speaks against F1 to F7, and none says that the agent found the cause of part 7 by itself.
5. Every earlier test passes unchanged, in both languages. No test is left out or ignored, apart from the writers of the
   two reference files.
6. The repository check of G17 passes with its limits unchanged. By check 16 the README keeps its three counts: 150
   lines, 217 words to the end of "Run it" and 895 in all. The row of F4 is in a table, and tables are not counted.
7. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G42_ai_agent_words.md`. Existing files that may change: `AI_SHOWCASE.md`, `README.md`,
   `docs/spec/README.md`, `docs/air-sessions/05.md` and `docs/SESSIONS.csv` (`parts` becomes 50). Everything else
   stays byte-same. Standing checks still hold: both trailers on every commit; no home folder path in any committed
   file; Hangul only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
