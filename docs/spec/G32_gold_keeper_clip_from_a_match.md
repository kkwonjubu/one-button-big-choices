# G32 - Gold Keeper: the menu clip shows a match

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G29 and right before
the commit that makes the captures again. One commit of its own with one thing: the capture command of Gold
Keeper takes the frames of the preview clip from a match, no longer from the start screen. Today the card of
Gold Keeper on the menu page shows the start screen, with "NOT STARTED YET" and "PRESS TO START" over a dark
layer. A visitor who chooses a game should see the moment the game is about: the hunter is near, the button
is pressed, the gold is home. No game, rule, word, `.wasm` file or web page changes. The capture command of
Frontline Swap does not change: its clip stays the preview of its start screen. No capture is brought in
here; the next commit does that. No code is given; names are yours.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. A fix below holds where it differs from one of these lines.
The lines of G18 change for the clip and the poster of Gold Keeper only:

| Earlier line | Fix |
|---|---|
| G18 section 1, "Clip": the preview of the start screen, with its words; whole loops only | 2.1, 2.3 |
| G18 section 1, "Where the clip starts": 60 ticks before the hunter's arrival in the preview | 2.1, 2.2 |
| G18 section 2, the list file: what the step of a frame counts | 2.4 |
| G18 check 1, from "the number of frames" to "the first one again" | 2.1, 2.2 |
| The row "The two games" of the README, as the commit before this one has it: the parts it names | 2.5 |

These lines of G18 still hold: the form of the clip, the poster as the first frame of the clip, the cover,
the size limits, and check 2 (the last and the first frame are two steps apart).

## 2. The fix

### 2.1 The part of the match

The match is the one of the cover: the default seed, the Ideal autoplayer. A clock below is the match clock
that the picture shows.

| What | Clock |
|---|---|
| The part starts | 288 |
| The first frame of the clip, and so the poster | 346 |
| The part ends before | 504 |

- Every second clock of the part is one frame, so 108 frames, 3.6 s.
- What happens in it, by the rules of G2: the warning came at clock 249; the press is made at clock 366 with
  59 gold; the way home starts at 396; the hunter comes to the empty spot at 402; at 444 the 59 gold is added
  to the kept gold. The poster is 20 ticks before the press.

### 2.2 The order of the frames

- The frames start at the clock of the first frame and go around the part from there, as the frames of G18 go
  around the loop: 346, 348 and so on to 502, then 288, 290 and so on to 344.
- So the clip starts with the picture of its poster, and when a browser plays it again, its last frame (344)
  and its first (346) follow each other without a jump. The one cut of each turn is inside the clip, between
  502 and 288, where the next sortie has started and nothing is at stake.
- At the cut the kept gold goes from 59 back to 0 and the time left goes up, because the part starts again.
  That is meant, not a fault.
- No frame is added to hide the cut: no fade, no black picture, no frame shown twice.

### 2.3 What the frames show

- The drawing of the running match, as the cover has it: no preview words, no start box, no dark layer, no
  dot or ring that shows where to press. Nothing is drawn on top for the clip.
- The bank button lights up by itself after the press (G4 section 7). That is the sign of the press.

### 2.4 The command

- Its name, its arguments, the option `--cover-step`, the names of the files, the sizes and the opaque PNGs
  stay as they are. The cover stays the same picture, byte for byte.
- In the list file the step of a frame is its match clock. The comment line on the frames says: the match
  (default seed, Ideal autoplayer), the part, the clock of the first frame, that a scripted player presses,
  and where the cut is. The summary that the command prints says the same, in place of the lines on loops.
- Comments and messages of the command that speak of the start screen or of loops for the frames are brought
  up to date.

### 2.5 The README

- In the table "What was made in JetBrains Air", the row "The two games" names the part of this commit too, as
  it names the part that made the capture commands. Nothing else in the README changes.

## 3. For the next commit, which makes the captures again

- The team runs both capture commands at the commit of this step. New are ten files: the clip and the poster
  of Gold Keeper and the clip, the poster and the cover of Frontline Swap, in both languages.
- The two Gold Keeper covers are drawn again too, and the team compares the pictures that the command writes
  with those of the commit named in their rows. If both are byte-same, the two covers and their rows in both
  lists stay as they are. If one differs, both covers come in new as well, twelve files in all, and their
  rows change like the others.
- In `materials/licenses/provenance.tsv` the row of every new file gets the commit id of this step. The test
  that checks the rows holds the id file by file, because with ten new files the clip and the cover of Gold
  Keeper come from two commits.
- In `games/gold-keeper/tests/captures.rs` the numbers of frames stay, 108 and 111. The comment that explains
  the 108 changes: a part of a match, no longer one loop of the preview.
- The clip has no dark layer now, so it may need more bytes. If a clip is over 600 KB at crf 23, or a poster
  is over 200 KB at JPEG quality setting 3, the team takes the next setting that fits. Its row and the test
  name the setting that was used.
- G18 check 6 looks at one thing more: on both menu pages, the card of Gold Keeper goes from its poster to
  the clip without a jump, and over three turns the clip has its one cut a turn. The picture also changes at
  once at clock 444, where the hunter is gone and the next sortie starts; that is the game itself.

## 4. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Tests of the plan of the frames: 108 frames; the first is at the clock of 2.1; every clock of the part
   that is an even number is there once and no other; each frame is two clocks after the one before, apart
   from the one cut; the last frame is two clocks before the first.
2. A test goes through the 108 frames in the language of the build: each is the drawing of the running match
   at its clock, the same as the cover would be with `--cover-step` at that clock; it has none of the preview
   words, no start box, no dark layer and no press dot; the match has not ended.
3. A test on the rules of the same match: in the part there is one press, at clock 366; the carried gold at
   the press is 59; the kept gold is 0 in every frame before clock 444 and 59 from the frame at 444 on; no
   sortie of the part is lost. If a value differs, stop and say which; do not move a clock.
4. The list file, in a test: one row for each frame with its match clock, and the row of the cover as before.
5. Before the commit the team runs the Gold Keeper command from the staged files, outside the session, twice
   in each language: both runs give the same files byte for byte, the lowest alpha is 255, and the cover is
   byte-same to the one that the command of the commit before this one writes. The team looks at the frames.
   The session waits for the word to go on; the results come with it.
6. The tests that held the frames to the preview (where the clip starts, whole loops, the preview words, the
   steps in the list file) change or go. `05.md` names each one and why. Every other earlier test passes
   unchanged, `games/gold-keeper/tests/captures.rs` too: the captures in the repository are still the old
   ones.
7. Build: two clean builds of the web files give the committed bytes; no `.wasm` file changes.
8. The repository check of G17 passes, with its limits unchanged. The README changes only as 2.5 says.
9. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G32_gold_keeper_clip_from_a_match.md`. Existing files that may change: the capture command of
   Gold Keeper with the tests inside it, `README.md` (2.5), `docs/air-sessions/05.md`, `docs/SESSIONS.csv`
   (`parts` becomes the number of the part of this commit). Everything else stays byte-same: the source of
   both games outside that command, every Frontline Swap file, `materials/`, both web sets and `tools/`.
   Standing checks still hold: both trailers on every commit; no `/Users/` in any committed file; Hangul
   only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
