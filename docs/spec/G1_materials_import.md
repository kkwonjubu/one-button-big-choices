# G1 - Bring in the materials

Spec for the second JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05).
Materials are pictures, sounds and a font that the games show or play. They are not code.
They come in unchanged, with a checksum list and a provenance table. Do not edit them.

## 1. Goal

All materials the two games need are in the repository, each with its SHA-256 and where it
came from, so the licenses pages (a later step) can be built from the table.

## 2. Input

The instruction names a staging folder. It holds:
- 57 material files, in the folder layout of section 3;
- `SHA256SUMS` - one line per material file, `<sha256>  <path>`;
- `provenance.tsv` - one row per material file, tab-separated, columns
  `path, kind, game, made_with, license`;
- three original license texts: the two sound pack license files and the font license.

## 3. Where the files go

- `materials/gold-keeper/art/` - Gold Keeper pictures and frame sheets
- `materials/frontline-swap/art/` - Frontline Swap pictures and frame sheets
- `materials/sound/` - sounds for both games (Frontline Swap uses all but `wind.wav`)
- `materials/font/` - the Korean font subset
- `materials/licenses/` - the three original license texts, unchanged, and `provenance.tsv`
- `materials/SHA256SUMS`

Counts: 26 pictures (`.png`), 21 frame data files (`.txt`, one beside each frame sheet of the
same name), 9 sounds (7 `.wav`, 2 `.ogg`), 1 font (`.otf`). 57 in all.

Frame data files hold numbers taken from the 3D renders of the frame sheet of the same name
(frame count, grid, cell size, scale, anchor and foot points per frame). They come in unchanged
with their sheet. Their Korean comment lines are column notes and render take names; leave
them as they are.

## 4. Not brought in here

- Loading covers, preview posters and preview clips. They are screen captures of a game, so
  they are captured again from this repository's own build in a later step (G18).
- Background layer layout, on-screen text, glyph lists and any game data other than the frame
  data files. Later steps write these from the specs.

## 5. Rules for this step

- Bring the files in byte for byte. No resizing, re-encoding, renaming or stripping of metadata.
- `materials/SHA256SUMS` lists all 57 material files and nothing else, sorted by path.
- `provenance.tsv` is committed as given. Tool and model names for the materials appear only
  under `materials/licenses/` and, later, on the licenses pages. Do not repeat them in the
  README or other prose; the README says only: "The game art was made with AI image tools and
  image scripts; the loading covers and preview posters are screen captures of the games."
- Add one README line under "Materials" pointing to `materials/` and to the provenance table.

## 6. Acceptance checks (write the results in this part of `05.md`)

1. `shasum -a 256 -c materials/SHA256SUMS` passes for all 57 files (or the same check written
   in Rust; say which).
2. `materials/` holds exactly 62 files: the 57 listed in `SHA256SUMS`, `SHA256SUMS` itself,
   the three license texts and `provenance.tsv` in `materials/licenses/`. Every listed file
   exists.
3. `provenance.tsv` has 57 data rows plus a header, 5 columns in each, and its `path` column
   equals the path list of `SHA256SUMS`.
4. No `.jpg`, `.mp4` or `.webm` file is under `materials/`.
5. The three license texts match the SHA-256 values given in the instruction.
6. Outside `materials/` and `docs/spec/`, no committed file contains a tool or model name from
   the `made_with` column.
7. Cumulative file list: `git ls-files` equals the G0 list plus exactly the 62 files of check 2.
   No other file is added in this step (no code). Exactly three G0 files change: `README.md` (one line under
   "Materials"), `docs/air-sessions/05.md` (this part and its check results) and
   `docs/SESSIONS.csv` (`parts` becomes 2). No other existing file changes. Both commits carry both trailers; no committed file contains
   `/Users/`; the Hangul check of G0 now also skips `materials/`.
8. In `materials/gold-keeper/art/scout_stop.txt`, the two numbers on the `F RUNSTEP` line equal the
   two numbers on the `F STEP` line of `scout_run.txt` (the stop frames start from the run
   stride). Check this with a test, not by eye.

## 7. Not in this step

No game code. G2 starts the Gold Keeper rules.
