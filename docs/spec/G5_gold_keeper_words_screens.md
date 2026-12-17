# G5 - Gold Keeper: words, font, start screen, result screen, sound

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G4.
This step puts words on the G4 view (English and Korean), sets how text is drawn with the
imported font, and adds the start screen with its preview match, the pop-up words of a match,
the result screen and the sound. No code is given; names are yours.

## 1. Two word sets

- One word file per language, next to the game source: `key<TAB>text` lines after a header line
  `key<TAB>text`, UTF-8, no blank lines. The language is chosen at build time: English by
  default, Korean with a build option (the Korean web set of later steps uses it).
- The English file is written from the table in section 2.
- The Korean file is `docs/spec/G5_words_ko.tsv` (40 keys), given with this spec, put next to the game
  source byte for byte (same SHA-256). It is the only place where Korean words come from.
- Placeholders are written `{name}`. A key has the same placeholder names in both languages; the
  order inside the text may differ. Numbers: `{secs}` with one decimal; all others whole.
- Each key is drawn at the size and place given in the section that uses it.

## 2. Words (English)

| Key | English | Used in |
|---|---|---|
| title | Gold Keeper | window title (the web tab title is G6) |
| loading | loading... | before the materials are ready, centred, 28 px, grey |
| tag_preview | NOT STARTED YET | preview start screen (section 4.1) |
| band_start | PRESS TO START | preview start screen (section 4.1) |
| start_1 | Stay in the camp to pile up gold. | start box (section 4.2) |
| start_2 | Press to bank before the hunter reaches you. | start box (section 4.2) |
| hud_kept | KEPT GOLD | G4 kept-gold panel label |
| btn_bank | BANK | G4 bank button, big label |
| btn_hint | SPACE / TAP | G4 bank button, small key hint |
| map_label | MAP | G4 map box label |
| pop_kept | +{gold} KEPT | pop-up word (section 5) |
| pop_lost | LOST  -{gold} | pop-up word |
| pop_wasted | wasted press | pop-up word |
| lost_wait | back in {secs}s | during Lost (section 5) |
| res_title | KEPT GOLD | result screen (section 6) |
| fix_expired | Biggest loss: {gold} gold still held when time ran out. | result, fix line |
| fix_late | Biggest loss: sortie {sortie}, {gold} gold. You pressed BANK {secs}s after the warning. | result, fix line |
| fix_never | Biggest loss: sortie {sortie}, {gold} gold. You never banked; the hunter came {secs}s after the warning. | result, fix line |
| fix_wasted | {count} presses outside the camp. One press banks. | result, fix line |
| fix_zero | No gold kept. Gold piles up while you stay in the camp. | result, fix line |
| fix_best | No loss. Best sortie: {sortie}, {gold} gold kept. | result, fix line |
| best_first | First try with this seed. | result, best line |
| best_new | New best! {diff} above the old best ({best}). | result, best line |
| best_same | Same as the best ({best}). | result, best line |
| best_below | {diff} to the best ({best}). | result, best line |
| res_counts | sorties {sorties}  kept {kept}  lost {lost}  wasted presses {wasted}   seed {seed} | result, counts line |
| res_again | SPACE or tap: same seed ({seed}) again | result, last line |
| name_title | YOUR NAME | name keypad (G6) |
| name_sub | for the BEST 3 board | name keypad (G6) |
| name_empty | TYPE YOUR NAME (up to 8 letters), then OK | name keypad (G6) |
| name_next | OK / SPACE: next    DEL / Backspace: fix | name keypad (G6) |
| key_del | DEL | name keypad (G6) |
| key_ok | OK | name keypad (G6) |
| name_line | NAME: {name}   (tap to change) | start screen name line (G6) |
| start_line | press SPACE or tap: start | start box (section 4.2) |
| res_enter_name | tap: enter your name | result, last line before a name is set (G6) |
| board_title | BEST 3 | result, board box (G6) |
| board_mine | YOUR RUN: #{rank}   {name}   {score} | result, board box (G6) |
| rotate | Rotate your phone | upright phone screen (G6) |
| btn_games | GAMES | back to the game menu (G11) |

- Keys marked G6 or G11 are in the word files from this step, so the font check of section 3
  covers every word once; this step does not draw them.
- `res_counts`: `lost` is the reached count of G2 section 7 only. An expired end has no pop-up
  word; `fix_expired` is shown when the expired gold is the worst loss chosen by G2 section 8.
- Mapping of the G2 section 8 fix line: expired -> `fix_expired`; reached after a late recall ->
  `fix_late`; reached with no recall -> `fix_never`; many wasted presses -> `fix_wasted`;
  score 0 -> `fix_zero`; else -> `fix_best`. The best line uses the best earlier score for the
  same seed in this run (kept in memory here; G6 keeps it across visits).

## 3. Font and text drawing

- All text uses the imported font `materials/font/c9_ko_subset.otf` (G1), in both languages.
- Glyph check: every character of the visible text of both word files (the text column, with
  each placeholder filled with digits; not the keys, tabs or line ends), and the digits, `+ - . , : ; ( ) # !` and
  space, are in the font. If one is missing, the fix is a new font import by the G1 import rules
  (new file, new SHA-256 and provenance line), never an edit in place.
- Sizes snap to a fixed ladder; a size between steps is drawn from the nearest step and scaled:
  10, 12, 15, 19, 24, 30, 38, 48, 60, 75, 94, 118, 148, 185 px. Text with Korean letters uses
  only 16, 26 and 40.
- All steps are baked into the glyph texture once, while loading, in a fixed order (largest
  first), before any other text is drawn. After that, drawing any word at any listed size must
  not grow or rebuild the glyph texture (a rebuild in the middle of a frame shows blank or black
  boxes on the web).
- Shrink to fit: a result-screen line wider than 840 px is drawn at a smaller size so it fits
  (same place, same colour).

## 4. Start screens

There are two start screens (phase Ready). Before the first match after the game is opened, it is
the preview match of 4.1. From the second match on, it is the start box of 4.2
(the public game did the same: its preview ran only before the first match).

### 4.1 The preview match (before the first match only)

The screen shows a short preview match instead of a still picture. It is a second, separate rules instance with its own seed; it never touches the real
match and makes no sound.
- Preview seed: the first seed from 1 to 1000 whose first sortie has approach ticks between 122
  and 140 (so at the start of the preview the hunter is still off screen and the scout's look
  clip has ended). If no seed in 1..=1000 fits, the test fails. The value found is written in
  `05.md` and in the source, and a test keeps it fixed from then on.
- The preview starts in Camp of its first sortie, 110 ticks before the hunter's arrival. It
  presses at arrival - 30 - 8 ticks, so the gold is always kept. After the press the preview
  rules and picture both pause for 0.6 s (36 ticks; the preview rules take no step), then run
  on; when the preview rules have run 30 ticks into the next sortie (0.5 s), it starts again
  from the beginning. Press and restart are counted on the preview rules clock, which does not
  run during the pause.
- Drawing: the G4 view of the preview, without the time-left bar; then 25% black over the whole
  window.
- Press dot (a finger mark, over the dark layer): it appears 24 ticks before the preview press
  at 70 px right and 60 px above the middle of the bank button's top edge and slides down to
  6 px above that middle (radius 14, white, opacity rising from 0 to 1). At the press it becomes
  a white dot of radius 10 and a cyan ring that grows from 20 to 80 px and fades over 0.6 s.
- Tag: top-left box at (24, 24), 64 px high, as wide as the text plus 40, 65% black; text
  `tag_preview` 40 px, yellow, left edge 44, base line 70.
- Band: box x 440..840, y 560..644, 60% black; text `band_start` 44 px gold, centred at y 616.
### 4.2 The start box (from the second match on)

- The G4 view of the real match in Ready (the scout idle at the camp spot), with its panels.
- Box x 444..1016, y 520..696, 78% black. Inside, centred at x 730: `start_1` 24 px white at
  base line 548; `start_2` 24 px white at 576; `start_line` 18 px grey at 676. The space
  y 588..650 is kept for the name line of G6.

### 4.3 Both start screens

- Any press (key or tap anywhere) on the start screen starts the real match; that press is the
  G2 start press.
- The small settings line at the top right of the old game (seed, warning and waste rule) is
  left out on purpose (an intended difference from the public game): this game has one setting, so its values never change, and the seed is on the
  result counts line.
## 5. Words during a match

- Pop-up words, made by the G2 events of each tick:
  | Event | Key | Colour | Lasts |
  |---|---|---|---|
  | kept | pop_kept | green | 1.2 s |
  | reached | pop_lost | red, and the whole screen flashes red (35% fading out over 0.5 s) | 1.6 s |
  | wasted press | pop_wasted | grey | 0.6 s |
- They stack from y 590 down by 34 px each, centred, 30 px, rise 30 px per second, and fade out
  over their last second. All are cleared when the match is over.
- At most the 4 newest pop-up words are shown; when a fifth comes, the oldest is dropped (the
  public game had no limit, so many presses in a row pushed words below the screen).
- An expired end makes no pop-up word: it falls on the tick the match ends, when pop-ups are
  cleared (the public game showed none either). The result screen shows `fix_expired` when that
  expired gold is the worst loss chosen by G2 section 8.
- During Lost: `lost_wait` with the seconds left in Lost, 24 px, light red, centred at y 530.

## 6. Result screen (phase Over)

- Box x 200..1080, y 112..412, 88% black. Lines, all centred at x 640:
  | Line | Size | Colour | Base line y |
  |---|---|---|---|
  | res_title | 26 | light grey | 150 |
  | the score (digits) | 144 | gold | 262 |
  | fix line (section 2 mapping) | 22, shrink to fit | white | 304 |
  | best line | 22 | sky blue | 334 |
  | res_counts | 18 | grey | 362 |
  | res_again | 20 | light grey | 394 |
- The G4 world stays drawn behind the box; the time-left bar is not shown.
- A press counts only from 1.0 s after the match ended; it starts the start screen (section 4)
  with the same seed.
- The space under the box (y 424 and below) is kept free for the board box of G6.

## 7. Sound

Sounds come from `materials/` (G1). They follow the real match only.
| When | Sound | Volume |
|---|---|---|
| a Recall starts | whoosh | 0.8 |
| a Homeward starts | wind | 0.7 |
| a Lost starts | latch, then click 21 ticks later | 0.6 and 0.6 |
| an Outbound starts right after a Homeward | click | 0.4 |
| a hunter footstep (below) | the next of step_0 .. step_4 in turn | 0.45 + 0.55 x hunter progress |

- Hunter footstep: on a tick where the hunter is drawn with its run clip (G4 section 4) and the
  run frame number is a multiple of 32.
- Sounds are chosen by a pure function of (state before the tick, state after the tick); the
  sound player only plays what it returns.
- Web pages may start muted until the first press; that is G6.

## 8. Acceptance checks (write the results in this part of `05.md`)

1. Word files: both have exactly the keys of section 2, each key once; each key has the same set
   of placeholder names in both; the English file is ASCII only; the Korean file has the same
   SHA-256 as `docs/spec/G5_words_ko.tsv`.
2. Glyph check of section 3 passes for both files.
3. Texture check (headless): after loading, draw every key of both files at every size the
   game uses for it; the glyph texture is not grown or rebuilt.
4. Fit check: with sortie 99, gold 9999, secs 9.9, count 99, diff 9999, best 9999, seed 99999,
   every result line of both languages fits in 840 px after shrink to fit.
5. Preview: the preview seed rule of section 4 holds; over 5 loops the preview keeps gold every
   loop and the real match state is unchanged. Write the loop length (s) in `05.md`.
   Also: during the 0.6 s pause the preview rules clock does not move.
   And: after one finished match the start screen is the start box and no preview runs.
6. Sound: unit tests of the pure sound function for each row of section 7, the footstep
   cadence over one approach, and no sound from the preview.
6a. Pop-up limit: a Mash match (a press every 6 ticks) never has more than 4 pop-up words at
   once, and every pop-up word stays inside 1280 x 720.
7. A headless check writes PNGs to a temporary folder (not committed), in both languages: the
   start screen at 3 points of a preview loop, the start box after one match, a match tick with each pop-up word, and the result
   screen for each of the six fix lines. `05.md` states each image is non-empty and each text box
   sits inside 1280 x 720.
8. The G3 reference test still passes unchanged.
9. Cumulative file list: `git ls-files` equals the list after G4 plus only the two word files,
   `docs/spec/G5_words_ko.tsv` if not already in `docs/spec/`, the new text, screen and sound
   source files and their tests. Existing files that may change: the G4 drawing source (to
   place words), `README.md` (one line under "Run it" on the Korean build option),
   `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv` (`parts` becomes 6), the Cargo
   manifest and lock. Standing checks still hold: both trailers on every commit; no `/Users/` in
   any committed file; Hangul only in the Korean word file, under `materials/` and under
   `docs/spec/`; `materials/SHA256SUMS` passes and nothing under `materials/` changed; the G2
   and G3 tests pass unchanged.
10. Hangul check (G0 check 4, widened here): the only committed files that contain Hangul are
    the files under `docs/spec/` (the specs, brought in unchanged, with `G5_words_ko.tsv` as the
    only non-ASCII spec file), the files under `materials/`, and the Korean word file next to
    the game source (byte-same to `G5_words_ko.tsv`). Write the list of files with Hangul in
    `05.md`.
11. Corrections of section 10 (unit tests): the drawing state gives G within 0.5 world px of the value
    above, and the ellipse, the arc, the column, the ring and the standing shadow have their centre
    there; at the end of Outbound the shadow comes to G without a jump; for 1 to 14 coins in Camp no pile has more
    than 5 coins, no coin reaches above y 130, and no coin touches the box of the time text at 22 px and at
    34 px. Pictures, with check 7: Recall at one third and at two thirds, the 12th tick of Homeward, the first tick of
    Lost, and the Camp tick with the most carried gold of the Never autoplayer. The old pictures
    of G4 are not needed again.

## 9. Not in this step

The name keypad, the BEST 3 board box and the stored best scores, the upright-phone screen, the
web build and its page title, and mute until the first press (G6); the GAMES button and the idle
return to the menu (G11).

## 10. Corrections to the G4 view

The pictures of G4 showed four things to put right. Where this section and G4 differ, this
section holds; the G4 spec file itself stays as it was committed. Nothing in the rules changes.

- Foot point G: the middle of the two ground points of the scout's last stop frame, drawn as in G4
  (it is also the middle of the first idle frame at the camp spot of G4 3.1): world (1120.1, 712.1)
  within 0.5. It is worked out from the foot data, not typed in.
- 10.1 Ground marks at the feet. These have their centre at G and no longer at S: the gold camp-spot
  ellipse (G4 section 7), the red ground arc (G4 section 5), the cyan column and the Homeward ring
  (G4 section 6), and the scout's soft shadow while the scout stands at the camp spot or at S. In Outbound
  the shadow lies at the ground origin of the clip plus (G - S). The scout, the hunter, its stop
  point, the view and the red dot on the map do not move.
- 10.2 The cyan column: 180 px wide, 360 px high x Recall progress, its foot at G, drawn behind the scout.
  It is brightest (45%) at its foot in the middle and fades to nothing at the top, at the left and at
  the right. No lines and no corners show: it is one smooth shape, or parts that do not overlap.
- 10.3 The Homeward ring lies on the ground: an ellipse around G, its height 0.42 of its width (the same
  flattening as the ground arc).
- 10.4 Coins of the carried gold: still one coin per 10 gold, 1 to 14, but in piles of at most 5. The first
  pile is where it was; each further pile stands 2 px to the left of the one before. While the
  scout is in Camp or Recall no coin reaches above y 130, so the time text (22 px, and 34 px in the last
  10 s) is never covered.
