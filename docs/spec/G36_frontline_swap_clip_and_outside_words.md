# G36 - What was made outside Air is said in three more places, and the Frontline Swap card shows a match

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05). One commit of its own.
F2 to F4 correct words: three places let a reader believe that all the text of this repository was written in
Air, and some of it came in with the specs. The words are given; put them in letter for letter.
F1 changes what the capture command of Frontline Swap takes for the clip on its menu card. Today the card shows
the start screen, with "PRESS TO START" and other words of that screen over a dark layer, next to a Gold Keeper card
that shows a match (G32). A visitor who chooses a game should see the moment this game is about: a big hit is
coming, the button is pressed, BIG takes it.
Each fix stands alone. No game, rule, `.wasm` file or page script changes. No capture is brought in here; a later
commit does that.
No code is given; names are yours.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same, apart from the two files that F3 and F4 name. A fix below holds
where it differs from one of these lines:

| Earlier line or file | Fix |
|---|---|
| G25 2.5: the text of `AI_SHOWCASE.md` as a whole, by one point more | F2 |
| G0 section 2, the first line of `docs/spec/README.md`, and G25 2.6: "Everything after them stays byte-same" | F3 |
| G25 2.3: the second sentence of `air_line`, and the block that the licenses test reads | F4 |
| `docs/spec/G16_licenses_ko.tsv` as the commit before this one has it: the line `air_line` | F4 |
| The README as the commit before this one has it, row "The licenses pages and the repository check": the parts it names | F4 |
| G18 section 1, "Clip" and "Where the clip starts", for the clip and the poster of Frontline Swap | F1 |
| G18 section 2, the list file: what the step of a frame counts, for Frontline Swap | F1 |
| G18 check 1, from "the number of frames" to "the first one again", for Frontline Swap | F1 |
| G32, first paragraph: "The capture command of Frontline Swap does not change: its clip stays the preview of its start screen"; that held for its own commit | F1 |
| The README as the commit before this one has it, row "The two games": the parts it names | F1 |

These lines of G18 still hold for Frontline Swap: the form of the clip, the poster as the first frame of the clip,
the cover, the size limits, and check 2 (the last and the first frame are two steps apart).

## 2. The fixes

### F1 The capture command of Frontline Swap: the clip shows a match

- What is wrong: every frame of the clip is the start screen, with its words, its start box and its dark layer.
- What shows it: the test `the_clip_starts_at_clock_50_and_covers_two_loops` passes at the commit before this one; it
  holds the clip to the preview of the start screen. The new tests need the new code, so they cannot be run on the old
  one; that pass is the fault shown.

**The part of the match.** The match is the one of the cover: the default seed, the Planner autoplayer. A clock below
is the match clock before the rules take that tick, as for the cover.

| What | Clock |
|---|---|
| The part starts | 1366 |
| The first frame of the clip, and so the poster | 1432 |
| The part ends before | 1506 |

- Every second clock of the part is one frame, so 70 frames, 2.3 s.
- What happens in it: SMALL is in front and BIG heals behind; a big hit is on its way, and SMALL would fall. The
  press is made at clock 1434. The two change places, and at clock 1456 BIG, in front, takes the hit and stands. No
  other hit lands in the part, and nobody falls. The poster is 2 ticks before the press.

**The order of the frames.** As in G32 2.2: the frames start at the clock of the first frame and go around the part
from there, 1432, 1434 and so on to 1504, then 1366, 1368 and so on to 1430. The one cut of each turn is between 1504
and 1366. There the front, the distance and the time go back, because the part starts again. That is meant, not a
fault. No frame is added to hide it: no fade, no black picture, no frame shown twice.

**What the frames show.** The drawing of the running match, as the cover has it: no word of the start screen, no start
box, no dark layer, no ring that shows where to press. The words of the match itself stay as the game draws them.
Nothing is drawn on top for the clip.

**The command.** Its name, its arguments, the option `--cover-step`, the names of the files, the sizes and the opaque
PNGs stay as they are. The cover stays the same picture, byte for byte, with and without the option. In the list file
the step of a frame is its match clock. The comment line on the frames says: the match (default seed, Planner
autoplayer), the part, the clock of the first frame, that a scripted player presses, and where the cut is. The summary
that the command prints says the same, in place of the lines on loops. Comments and messages that speak of the start
screen or of loops for the frames are brought up to date.

**The README.** The row "The two games" names the part of this commit too, as it names the part of G32:

```
parts 3 to 13, 22, 25, 28, 31 to 36, 40, 41, 42 and 44
```

### F2 `AI_SHOWCASE.md`: who wrote this page

- What is wrong: nothing that is there; something is missing (an addition, there are no old words). "What was made
  outside Air" does not say that the text of the page itself came from outside.
- What shows it: section 2.5 of `docs/spec/G25_readme_booth_licenses_words.md` holds the whole page, and part 43 of
  `05.md` says that it was put in letter for letter. That AI agents outside Air wrote it is given by the team.
- The fix: right after the first point of "What was made outside Air" (it begins "The specs were written") comes this
  point, on one line:

```
- The text of this page was also written with AI agents outside Air. It came in with the specs, and the session checked its sentences against the repository where it could.
```

### F3 `docs/spec/README.md`: what was written in Air

- What is wrong: the old words are not true. In its first line, "the code and prose written for this repository are
  written in JetBrains Air sessions" takes in all prose.
- What shows it: the blocks of G25 2.1, 2.2 and 2.5 stand word for word in `BOOTH.md`, `README.md` and
  `AI_SHOWCASE.md`.
- The fix: in the first line, the words between the first and the second semicolon become the words below. The
  semicolons, the space after the first one and everything else in the file stay as they are.

```
the code written for this repository and the session notes are written in JetBrains Air sessions, and some texts of the README and of the booth guide, and the whole of `AI_SHOWCASE.md`, are taken word for word from these specs
```

### F4 The licenses pages: where the words come from

- What is wrong: the old words are incomplete. "The code, tests, pages and session notes were written in JetBrains Air
  sessions" can be read as if the words on the pages were written there too, and the sentence after it does not say
  where they come from.
- What shows it: each text of the word files of the games and the pages, in both languages, stands in a spec under
  `docs/spec/`.
- The fix: `air_line` in the English word file of the licenses pages stays one line with two sentences. The first
  stays as it is; the second is new. The whole line:

```
The code, tests, pages and session notes were written in JetBrains Air sessions. The word lists of the games and the pages come from design specs made outside Air, and some of these words follow our earlier public version of the two games.
```

- `docs/spec/G16_licenses_ko.tsv` is given with this spec. Compare it with the file in the repository first: only the
  line `air_line` differs. Then put it in `docs/spec/` and next to the writer's source byte for byte.
- Write the two pages again with their command. On each page the paragraph of `air_line` changes and nothing else.
- The two tests of the licenses pages that take `air_line` from the block of G25 2.3 (their checks 7 and 10) take it
  from the block above. What they check stays the same: the README has the first sentence once and the second not at
  all, and each page has the whole line of its language once.
- In the README, the row "The licenses pages and the repository check" names the part of this commit too:

```
parts 19 to 21, 24, 26, 27, 43 and 44
```

## 3. For the later commit that brings the captures in

The captures come in with a later commit, not with the next one: a step that changes words and numbers on the screen
of Frontline Swap may come between. That later commit needs no spec of its own. G18 sections 3 and 4 hold, with this:

- The team runs the Frontline Swap command at the commit right before that one, in both languages. New are four
  files: the clip and the poster of each language, with their four copies in the web sets. Nothing of Gold Keeper is
  made again.
- The two Frontline Swap covers are drawn again at match clock 505, the clock of the covers in the repository, and
  compared with the pictures that the command writes at the commit that their rows name. If both are byte-same, the two
  covers and their rows stay. If one differs, both are made new like the four files above, with their copies and rows,
  and the README text on the English cover is compared with the new picture.
- The clips carry the colour description that part 37 gives (primaries BT.709, transfer sRGB, matrix BT.601, limited
  range), so that the card does not change its colours when the poster gives way to the clip.
- In `materials/licenses/provenance.tsv` the rows of the new files get the id of the commit that they were made at.
  Every other row stays. `materials/SHA256SUMS` gets the new values.
- In `games/gold-keeper/tests/captures.rs`: the number of frames of the Frontline Swap clip goes from 111 to 70, and
  the comment that explains it says that it is a part of a match. The commit id of a row goes by file, as before.
- If a clip is over 600 KB at crf 23, or a poster is over 200 KB at JPEG quality setting 3, the team takes the next
  setting that fits, and its row and the test name the setting that was used.
- G18 check 6 looks at one thing more: on both menu pages the card of Frontline Swap goes from its poster to the clip
  without a jump, and over three turns the clip has its one cut a turn.

## 4. Acceptance checks (write the results in the part of `05.md` of this commit)

1. F2, F3: the block of each is in its file once, letter for letter, in the place that is named; the old words of F3
   are gone. `git diff` shows one line more in `AI_SHOWCASE.md` and one changed line in `docs/spec/README.md`.
2. F4: the licenses tests pass, checks 7 and 10 with the block of F4. The check form of the licenses pages command
   passes. In each of the two pages one line differs from the commit before this one. The Korean word file next to
   the writer's source is byte-same to the one in `docs/spec/`.
3. Read `AI_SHOWCASE.md` and `docs/spec/README.md` once more from the first to the last line. No sentence speaks
   against F2 to F4.
4. Every other earlier test passes unchanged, in both languages. No test is left out or ignored. The reference files
   of both games are byte-same.
5. No `.wasm` file changes. The repository check of G17 passes with its limits unchanged; the README keeps its number
   of lines and, by check 16, its number of words.
6. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G36_frontline_swap_clip_and_outside_words.md`. Existing files that may change:
   `AI_SHOWCASE.md`, `docs/spec/README.md`,
   `docs/spec/G16_licenses_ko.tsv`, both word files of the licenses pages and the test that F4 names,
   `web/licenses.html` and `web_en/licenses.html` (by their command), `README.md` (two rows of its table: F4, F1),
   `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes one more than at the commit before this one), and
   `games/frontline-swap/src/bin/frontline_swap_capture.rs` with the tests in it.
   Everything else stays byte-same: the library of both games and their picture programs,
   every Gold Keeper file, `materials/`,
   `shared/`, `page_words/` and every other file of the web sets. Standing checks still hold: both trailers on every
   commit; no home folder path in any committed file; Hangul only where the G17 checks allow it; every row of
   `materials/SHA256SUMS` passes.
7. F1, the plan of the frames, in a test: 70 frames; the first is at clock 1432; every even clock of the part is there
   once and no other; each frame is two clocks after the one before, apart from the one cut; the last frame is two
   clocks before the first.
8. F1, a test goes through the 70 frames in the language of the build: each is the drawing of the running match at its
   clock, the same as the cover would be with `--cover-step` at that clock. It has none of the words `tag_preview`,
   `band_start`, `start_1`, `start_2` and `start_line`, no start box, no dark layer and no press ring, and the match
   has not ended. After the last frame the drawing is that of the first frame again.
9. F1, a test on the rules of the same match. In the part there is one press, at clock 1434. One hit lands, at clock
   1456: 380 in the rules, which the screen shows as 38 (it shows a tenth), on BIG in front with no crossing on. BIG
   stands after it. Nobody is down in any frame, and SMALL is in front in the frame at 1432. If a value differs, stop
   and say which; do not move a clock.
10. F1, the list file, in a test: one row for each frame with its match clock, and the row of the cover as before.
11. F1: before the commit the team runs the command from the staged files, outside the session, twice in each language:
    both runs give the same files byte for byte, the lowest alpha is 255, and the cover is byte-same to the one of the
    command of the commit before this one, without the option and with `--cover-step 505`. The team looks at the frames.
    The session waits for the word to go on; the results come with it.
12. F1: the tests inside the command that held the frames to the preview (where the clip starts, its loops, the steps
    in the list file) change or go; `05.md` names each one and why. `games/gold-keeper/tests/captures.rs` passes
    unchanged: the captures in the repository are still the old ones.
