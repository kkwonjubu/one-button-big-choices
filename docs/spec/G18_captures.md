# G18 - Captures of the finished games: preview clips, posters, covers

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G17.
The menu cards and the loading covers get real pictures of the two games. All of them are screen captures of
this repository's own build; nothing is drawn or edited. The step is two commits with a stop between: G18a
is the capture command with its tests; then the captures are made and checked outside the session from that
commit; G18b brings them in as materials. So nothing uncommitted is left lying while the session waits.
No code is given; names are yours.

## 1. The captures

| What | For each | Files | Form |
|---|---|---|---|
| preview clip | game and language | 4 | H.264 in mp4, 960 x 540, 30 frames per second, yuv420p, no sound track, ready to play before it is fully loaded |
| poster | game and language | 4 | JPEG, 960 x 540, the first frame of the clip |
| loading cover | game and language | 4 | JPEG, 1280 x 720 |

- Clip: the preview of the start screen (G5 4.1, G8 section 4 with G10a 4.1), with its words, drawn step by
  step, every second step one frame. Whole loops only, so the clip runs on without a jump: one loop if the
  loop has an even number of steps, else two (Frontline Swap: 111 steps, so two loops, 111 frames, 3.7 s).
- Where the clip starts: at a moment when the hunter is fully in view, so that the poster tells the game:
  Gold Keeper 60 ticks before the hunter's arrival, Frontline Swap at clock 50. The frames go around the loop
  from there.
- Cover: one picture of a match, without the preview words, start box or dark layer. Gold Keeper: default
  seed, Ideal autoplayer, 40 ticks before the first arrival. Frontline Swap: default seed, the first big hit
  that BIG will take in front with no crossing on (Planner), 30 steps before it lands. (An intended difference:
  in the public games only Gold Keeper had a cover picture.)
- No GAMES button is in any of them (the native build has none).
- Sizes: a clip at most 600 KB, a poster or cover at most 200 KB. No place, device or user data inside the
  files.

## 2. G18a: the capture command (in the session, one commit)

- A native command for each game, named in the README, that takes a language and an empty folder and writes the
  numbered PNG frames of the clip and the cover picture there. It uses the same drawing as the game. Running it
  twice gives the same pictures byte for byte on the same computer (everything that moves follows the step
  count, not the real time).
- Every PNG is fully opaque (G6 10.4): just before it is written, its alpha values are all set to 255 and its
  colour values stay as they are. Without this the video and JPEG tools could mix in a colour of their own.
- The step of the cover picture can be given as an option; without it the moment of section 1 is taken.
- A list file next to the frames: file name, game, language, step, default seed.
- Nothing it writes is committed. The command, its tests and the README line are committed (`parts` 20). Then
  the session stops and says that the command is ready, with the commit id.

## 3. Between the two commits (outside the session)

The team runs the command at the commit of G18a, turns the frames into the files of section 1 with a standard
video tool, and looks at every one. Each cover is also looked at as G12 section 3 shows it: filling 1280 x 720 and
844 x 390 with the edges cut off, under the layer of (20,22,28) at 70%, with the three lines over it. One must
still see which game it is and what is happening. If not, the cover is taken again at another step with the
option of the command; the list file names the step. Then the 12 files and a list of their SHA-256 go into the
hand-over folder, and only then is the session told to go on.

## 4. G18b: bringing them in (one commit)

- Materials: `materials/captures/ko/` and `materials/captures/en/`, each with `gold-keeper.mp4`,
  `gold-keeper.jpg`, `gold-keeper_cover.jpg`, `frontline-swap.mp4`, `frontline-swap.jpg`,
  `frontline-swap_cover.jpg`. `materials/SHA256SUMS` and `materials/licenses/provenance.tsv` get one row for
  each, by the rules of G1. In `provenance.tsv`: kind `screen capture`, game as for the other files, made_with
  `screen capture of this repository's build at commit <id of G18a>`, license `shows AI tool output; not under
  the MIT License`. The table then has 69 data rows.
- The licenses pages (G16) leave the rows of kind `screen capture` out of their picture table; the words
  `art_caps` speak for all of them.
- Web sets: the clips and posters of `ko` go to `web/demo/`, of `en` to `web_en/demo/`; the covers to
  `assets/cover.jpg` in the folder of each game, in both sets. All byte-same to the files under `materials/`.
- Menu page (G13 section 4): the picture area plays the clip by itself, without sound, again and again, with the
  poster before it starts. If the clip cannot play, the poster stays; if that is missing too, the flat drawing
  of G13. The clip never takes the tap away from the card.
- Loading cover (G12 section 2): the data block of the four game pages gets the path `assets/cover.jpg`, empty until
  now. It is the same path in both languages. The picture then shows as G12 section 3 says. It is not in
  the list of loaded files; check 2 of G12 already leaves out the picture that the data block names.
- README: the English poster of each game near the top, with a line of alternative text; file numbers and sizes
  brought up to date.
- If a later step changes what these screens show, the captures are made again in that step or the next one, and
  the old ones are replaced (new rows in the two lists).

## 5. Acceptance checks (write the results in the part of `05.md` of that commit)

Checks 1, 2, 10 and 11a belong to G18a; checks 3 to 10 and 11b to G18b.

1. Capture command: two runs give the same frames; the number of frames is half of the loop steps (or of two
   loops); the step after the last frame is the first one again. The lowest alpha value over all
   frames and the cover picture is 255.
2. The clip starts again without a jump: the last and the first frame of the frames folder are two steps apart in
   the rules (written in the list file).
3. The 12 files agree with the SHA-256 list given with them, before anything is put in place.
4. Form: a test opens each file and checks the table of section 1: kind, width, height, frames per second, frame
   count, no sound track, size limits, and that the poster has the width and height of its clip.
5. Places: every file in the web sets is byte-same to its material. The pair check of G14 passes with the clips,
   posters and covers added to its list of files that differ between languages.
6. Menu check (headless Chrome on a machine other than the main server, not committed): both clips play on the
   Korean and the English menu, a tap on a playing clip opens the game, with the clips taken away the posters
   show, with both taken away the flat drawings show; no console errors.
7. Loading cover: checks 5a and 7 of G12 section 8 run again with the real pictures, on the four game pages
   (headless Chrome on a machine other than the main server, not committed). With a slow line (1.5 MB per second),
   the picture also shows before the game is ready, and the time from opening the page to the preview is at most
   1 s longer than without it.
8. The tests of the booth server (G15 section 7) run again and pass, now with the clips in both sets: the content
   type of `.mp4`, and a range request on one clip (206, the exact bytes). Browsers ask for clips in ranges.
9. The licenses pages (G16) are written again by their command; the words on covers, posters and clips are on both
   pages once, and the check form of that command passes.
10. The repository check of G17 passes, and every earlier test passes: G2, G3 and G7 unchanged.
11. Cumulative file lists:
    a. G18a: `git ls-files` equals the list after G17 plus only the capture command of each game and its tests.
       Existing files that may change: `README.md` (one line), `docs/air-sessions/05.md`,
       `docs/SESSIONS.csv` (`parts` becomes 20), the Cargo manifests and lock.
    b. G18b: the list after G18a plus only the 12 files under `materials/captures/` and the same 12 in the two
       web sets. Existing files that may change: `materials/SHA256SUMS` and
       `materials/licenses/provenance.tsv` (new rows only), the two menu pages (the picture area), the four
       game pages (the cover path), both `licenses.html`, the tests that list files which differ
       between languages or check `materials/` as G1 did
       (listed files and rows 57 become 69; files under `materials/` 62 become 74; `.jpg` and `.mp4` are allowed
       under `materials/captures/` only, `.webm` still nowhere), the lists in the repository check
       command (G17 check 6: the covers, posters and clips by name) and its tests, `README.md`,
       `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes 21).
    In both: no `.wasm` changes (the capture command is native only; building the web sets again gives the same
    bytes). Standing checks still hold: both trailers on every commit; no `/Users/` in any
    committed file; Hangul only where the G17 checks allow it; all earlier rows of `materials/SHA256SUMS` still
    pass.

## 6. After this step

This is the last building step. What follows are corrections found by looking at the finished games; each one is
its own small instruction, runs the repository check of G17, and adds 1 to `parts`.
