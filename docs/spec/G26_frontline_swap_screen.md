# G26 - Frontline Swap: a far background, a quieter match screen, name tags that never cover each other

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G24.
Four fixes to what the screen shows, in one commit: the background reaches the top of the screen without a
visible join, the count of presses that did nothing stays away while it is zero, the two name tags do not
cover each other while the two change places, and the preview no longer says `NOT STARTED YET`, which stood
beside `BIG TOOK IT!`. Each fix gives a goal and its limits; where a place or size is not given, you choose it
and write the chosen values in `05.md`. The rules do not change, no word file changes, and Gold Keeper does
not change. No code is given; names are yours.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where a fix below and one of their lines differ, the fix
holds:

| Earlier line | Fix |
|---|---|
| G9 section 3, the row of `bg8_wall.png`: its top and height | 2.1 |
| G9 section 3: "Above y 200 the plain colour (22,24,32) stays." | 2.1 |
| G19 2.7, as a whole: the factor on the wall layer, the mean grey of the wall, and its distance of at least 20 from the plain colour above it, in the picture program and in the tests. The checks of 2.1 take their place | 2.1 |
| G10a, the two rows of `hud_wasted`: "shown all through Walking" | 2.2 |
| G9 4.4, a name tag under each unit that stands: the ticks at which the two plates would overlap | 2.3 |
| G10a 4.1: the point on the tag, as a whole, and `sign_took` "drawn as in a match"; G10a section 5, the end of the point on the sign: its place in the preview, 16 px from the tag; the checks that look for the tag, or for the sign beside it | 2.5 |
| G24 2.3, the row "The two games": the parts it names, and the SHA-256 values it leaves as they are | 2.4 |
| G18 section 4, last line: the captures are made again "in that step or the next one" | 3, check 7 |

## 2. The fixes

### 2.1 The background

- Goal: the background fills the screen from its top edge to the ground, and no join shows between the far part
  and the near part.
- A new picture is given with this spec: 1200 x 550 px, 246784 bytes, SHA-256
  `3753688d131b4609d70cd5a464723bf8841ae8887612c3a51c4ca3757e2e6295`.
  In the repository its name is `bg8_wall.png`. It takes the place of the file of that name under `materials/`
  and in both web sets, byte for byte.
- It is drawn from y 0, 440 px high, and moves with the distance as the wall layer did. Its colours are drawn as
  they are in the file; no layer gets a factor any more.
- Limits:
  - The other three layers, the plain colour behind everything, the order of drawing and what is drawn when a
    file is missing (G9) stay as they are.
  - From y 272 down, the background shows the same picture as before this commit: no colour channel of a pixel
    differs by more than 1.
- Check, in the picture program and in a test, on the background alone (the plain colour and the layers, without
  units, words or HUD), at five distances spread over one tile:
  - the mean grey of a row and of the row below it differ by at most 2, for every row from y 0 to y 395;
  - the mean grey over y 205 to 395 is at least 50;
  - no row from y 0 to y 395 has the plain colour from edge to edge.
- Check, in the picture program: for each word and number drawn above y 200 in a match, in the preview and on
  the start band, at least 95% of the background pixels inside its box have a contrast of 3 to 1 or more with
  its colour at full strength. The background is the picture of the same moment without words; the box is the one
  that the text measurement of the game gives. The summary names the lowest share, its word and where it is.
  The team measured the given picture outside the game, at every offset of the tile: the lowest share is 99.5%,
  for `BIG IS DOWN` at base line 156.

### 2.2 The count of presses that did nothing

- Goal: `hud_wasted` shows only when there is something to count. It is not drawn while the count is 0; from the
  first press that did nothing it shows until the match ends.
- Limits: its place, size, colour and words stay as they are; the pop-up `pop_wasted` and the result screen
  do not change.
- Check, in a test, both languages: at a count of 0 it is not there, at 1 and at 2 it is there with that number,
  and the check that the result screen shows no HUD (G19 2.5) still sees all parts of the HUD, this one too.

### 2.3 The name tags

- Goal: the plates of the two name tags never overlap. At a tick when they would, neither tag is drawn.
- Limits:
  - At every other tick each unit that stands has its tag as before, in the preview as in a match. A unit that is
    down has no tag, as before (G9 4.4); this fix never brings one back.
  - Only the tags, each plate with its word, are left out. The rings of a match and the rings of the preview
    are drawn at the same ticks and in the same places as before, whether the tags are there or not.
- Check, in a test, both languages, at every tick: one press from rest; a second press at each tick of the
  change of places; a match in which a unit falls and stands up again; and the whole preview loop. No two plates
  overlap; with both units standing at rest both tags are there; a unit that is down has none; and the rings are
  the same as with the tags always drawn. `05.md` gives, for each language, the longest run of ticks without
  tags after one press and after two presses.

### 2.4 The lists, the licenses pages and the README

- `materials/SHA256SUMS` and `materials/licenses/provenance.tsv`: the row of `bg8_wall.png` is brought up to date
  by the rules of G1; the number of rows stays. Its `made_with` is: `made from gold-keeper/art/bg.png: three
  crops, put together, darkened and blurred with ImageMagick commands` (one line in the file).
- Both `licenses.html` are written again by their command; only the row of this picture changes. Both word files of
  the licenses pages stay byte-same.
- README: in the table "What was made in JetBrains Air", the row "The two games" names this part too. Apart from
  that list of parts, only the SHA-256 values of the two Frontline Swap `.wasm` files change in the README.

### 2.5 The words of the preview

- Goal: `tag_preview`, box and word, is not drawn at any tick. That no match is running yet is said by
  `band_start` and the yellow frame, which show at every tick of the preview, as before.
- In the preview the sign `sign_took` is a little smaller: its word at 56 to 64 px (it was 84), its box, edge
  and inner spaces smaller by the same factor. It is centred on x 480, its top is not above y 34, its lower
  edge is at least 16 px above the band of `band_start`, and it does not touch the GAMES button.
- Limits:
  - The sign of a match keeps its size, place and look. The ticks at which the sign shows, its fade, its word
    and its colours stay, in the preview too.
  - The key `tag_preview` stays in both word files, which stay byte-same, and in the glyph check.
  - Letters for the new size are baked while loading, as G5 section 3 says. Korean letters of the sign come
    from their step of 84 and are scaled; no other Korean step is added.
  - The Gold Keeper preview keeps its tag.
- Check, in a test, both languages, at every tick of the whole preview loop: `tag_preview` is drawn 0 times,
  `band_start` and the frame are there every time, and the sign box keeps the limits above. A second test
  holds the sign of a match to the values it had. `05.md` gives the chosen size and place, and for each
  language the number of ticks with the sign in one loop.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Before anything is put in place, the given picture agrees with the SHA-256 value in 2.1.
2. Every earlier test passes; where a fix in section 2 gives a check new words, that check passes in its new words,
   and `05.md` names each changed test line. The rules of both games, their tests and their reference files are
   the ones of the commit before this one, unchanged, and pass.
3. Picture programs, both games, both languages, compared with the pictures written at the commit before this one:
   - every Gold Keeper picture is byte-same;
   - a Frontline Swap picture is byte-same when it showed no background layer, no `hud_wasted` with a count of 0 and
     no two name tags that overlap, and is not one of the preview;
   - in every other one, all pixels that differ belong to one of four: the background, seen directly or through
     something see-through over it (2.1); the box of `hud_wasted` (2.2); the two name tags (2.3); in the
     preview, the box of the tag and the old and new box of the sign (2.5). If a pixel differs for any other
     reason, stop and say which picture and where.
   `05.md` gives the number of pictures that changed and names those that did not.
4. Before the commit the team looks at the changed pictures and at one whole loop of the preview, as it moves;
   the session waits for the word to go on.
5. Build: the Frontline Swap `.wasm` of both web sets is built again; two clean builds give the same bytes; no
   `/Users/` in it; SHA-256 and size in `05.md`. The Gold Keeper `.wasm` files stay byte-same. The pair check of
   G14 and the tests of the booth server (G15 section 7) pass.
6. In headless Chrome on a machine other than the main server (not committed), both languages: each Frontline Swap
   page opens to the preview within 10 s with no console errors; one match is played to its end.
7. The captures: the clips, posters and covers of Frontline Swap show the screen as it was before this commit. A
   later step, after the last commit that changes what the games show, makes them again and brings them in.
   `05.md` says so.
8. The repository check of G17 passes, with its limits unchanged.
9. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G26_frontline_swap_screen.md`. Existing files that may change: the Frontline Swap game source, its
   picture program and its tests (only where section 2 asks); `bg8_wall.png` under `materials/` and in both
   web sets; the Frontline Swap `.wasm` in both web sets; `materials/SHA256SUMS` and
   `materials/licenses/provenance.tsv` (one row each); both `licenses.html`; `README.md` (2.4);
   `docs/air-sessions/05.md`; `docs/SESSIONS.csv` (`parts` becomes one more than at the commit before this one).
   The Gold Keeper files, every other file of the web sets, both word files of each game and every other file under
   `materials/` stay byte-same. Standing checks still hold: both trailers on every commit; no `/Users/` in any
   committed file; Hangul only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
