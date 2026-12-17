# G10a - Frontline Swap: words, start and result screens, sound

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G9.
This step puts words on the G8 board and the G9 pictures (English and Korean), adds the two start
screens, the words of a match, the result screen and the sound. Stored scores, the name keypad and
the web page are G10b. No code is given; names are yours.

## 1. Two word sets

The same way as G5 section 1: one word file per language next to the game source (`key<TAB>text`
after the header line), English by default, Korean with a build option. The English file is written
from section 2. The Korean file is `docs/spec/G10a_words_ko.tsv` (46 keys), given with this spec and
put next to the game source byte for byte. It is the only place where Korean words come from.
- `{secs}` in the three `fall_` lines has one decimal; `{m}` is metres with one decimal (to the
  nearest tenth); all other numbers are whole. HP and damage are shown as the next whole number up.
- `{unit}` and `{other}` are filled with `unit_big` or `unit_small`.

## 2. Words (English)

| Key | English | Used in |
|---|---|---|
| title | Frontline Swap | window title |
| loading | loading... | before the materials are ready, centred, 28 px, grey |
| tag_preview | NOT STARTED YET | preview (4.1) |
| band_start | PRESS TO START | preview (4.1) |
| unit_big | BIG | name tag, lines |
| unit_small | SMALL | name tag, lines |
| start_1 | ONE PRESS SWAPS FRONT AND BACK | start band (4.2) |
| start_2 | enemies hit only the one in front - put BIG in front of big ones | start band |
| start_line | press SPACE or tap: swap and start | start band |
| hud_distance | DISTANCE {m} m | top left |
| hud_wasted | presses that did nothing: {count} | bottom left, Walking only |
| btn_swap | SWAP | swap button |
| btn_hint | SPACE / TAP | swap button |
| will_fall | WILL FALL | over the front column |
| unit_down | DOWN {secs}s | over the column of a unit that is down |
| pop_both | BOTH HIT WHILE SWAPPING | pop-up word |
| pop_fell | {unit} IS DOWN | pop-up word |
| pop_back | {unit} IS BACK | pop-up word |
| pop_wasted | PRESS DID NOTHING | bottom left, short |
| sign_took | {unit} TOOK IT! | big sign |
| res_title | DISTANCE WALKED WITH BOTH STANDING | result |
| res_distance | {m} m | result |
| fall_crossing | Fall to fix, at {secs} s: a {dmg} hit landed mid-swap and hit both. | result, fall line |
| fall_other | Fall to fix, at {secs} s: {unit} took {dmg} with {hp} HP. {other} had {other_hp} HP behind. | result, fall line |
| fall_nobody | Fall to fix, at {secs} s: {unit} took {dmg} with {hp} HP; nobody could take it. | result, fall line |
| fall_none | No fall. Both walked the whole way. | result, fall line |
| next_crossing | Next time: finish the swap before the hit arrives. | result, next line |
| next_other | Next time: put {other} in front before that {dmg}. | result, next line |
| next_nobody | Next time: swap earlier so the hurt one can heal behind. | result, next line |
| next_none | Next time: same seed, fewer swaps. | result, next line |
| res_counts | swaps {swaps}   presses that did nothing {wasted}   big hits blocked {blocked} | result, counts line |
| res_again | press to go again - same seed {seed} | result, last line |
| res_enter_name | press to enter your name | result, last line before a name is set (G10b) |
| name_title | YOUR NAME | name keypad (G10b) |
| name_sub | for the BEST 3 board | name keypad (G10b) |
| name_sub_run | for the BEST 3 board   {m} m | name keypad after a match (G10b) |
| name_empty | TYPE YOUR NAME (up to 8 letters), then OK | name keypad (G10b) |
| name_next | OK / SPACE: next    DEL / Backspace: fix | name keypad (G10b) |
| key_del | DEL | name keypad (G10b) |
| key_ok | OK | name keypad (G10b) |
| name_line | NAME: {name}   (tap to change) | start band (G10b) |
| board_title | BEST 3 | result, board box (G10b) |
| board_seed | seed {seed} | result, board box (G10b) |
| board_mine | YOUR RUN: #{rank}   {name}   {m} m | result, board box (G10b) |
| rotate | Rotate your phone | upright phone (G10b) |
| btn_games | GAMES | back to the game menu (G11) |

- Keys marked G10b or G11 are in the word files from this step, so the font check covers every word
  once; this step does not draw them.
- The G7 cases map to: crossing -> `fall_crossing` + `next_crossing`; other -> `fall_other` +
  `next_other`; nobody -> `fall_nobody` + `next_nobody`; no fall -> `fall_none` + `next_none`. `{secs}`
  is the clock of the fall / 60.
- The "to the best" result of G7 section 8 gets no words and is not drawn: as in the public game, the
  BEST 3 box of G10b shows it.
- Left out on purpose (the public game had it): the small line with the seed and the two rule names
  under the time bar. This game has one rule set, and the seed is on the last result line.

## 3. Font and text drawing

As G5 section 3: the one imported font for both languages, the fixed ladder of sizes, everything
baked once while loading, and the glyph check for both word files. In addition:
- Korean letters use 16, 26, 40 and, only for the letters of `sign_took` with both unit names, 84.
  A Korean word at another size is drawn from the nearest of 16, 26, 40 and scaled.
- Shrink to fit: a centred line wider than 900 px is drawn smaller so that it fits.
- "Base line y" below is the line the letters stand on.

## 4. Start screens (phase Ready)

### 4.1 The preview (before the first match only)
Over the G8 preview:
- A yellow frame (255,217,51) at 75%, 4 px, 6 px inside the edge of the virtual screen.
- Tag: box at (18, 18), 48 high, text width + 32 wide, 65% black; `tag_preview` 30 px, yellow, left
  edge 34, base line 54.
- Band: x 0..960, y 172..238, 60% black; `band_start` 44 px, yellow, centred, base line 222.
- The words of the swap button (section 5), `will_fall` and `sign_took` are drawn as in a match, with
  the sign moved as section 5 says. No pop-up words, no `hud_` words.

### 4.2 The start band (from the second match on)
Over the still board of the real match: a band x 0..960, y 70..290, 60% black, with, all centred:
`start_1` 34 px (Korean 38) white, base line 120; `start_2` 28 px light grey, base line 160; `start_line` 26 px
yellow, base line 200. The space y 222..262 is kept for the name line of G10b.
(An intended difference: the public game drew the English `start_1` at 38 px, where it is 677 px wide and its
first letter lay under the GAMES button, x 18..162. At 34 px it is about 606 px wide and starts near x 177.)

## 5. Words during a match

| Key | Look and place |
|---|---|
| hud_distance | 30 px white, left edge 24, base line 36 (it takes the place of the bare number of G8) |
| hud_wasted | 28 px orange (240,170,90), left edge 24, base line 522; shown all through Walking |
| btn_swap | white, 30 px (Korean 38), centred at x 798, base line 492 |
| btn_hint | pale blue (200,230,255), 16 px, centred at x 836, base line 518 |
| will_fall | red, 20 px, left edge 10 px left of the front unit's column, base line 26 px above the column's top; shown while G8 marks that the next hit would make the front unit fall |
| unit_down | red, 22 px, left edge = the unit's x - half its block width - 26, base line 28 px above its column's top; `{secs}` = steps left / 60, the next whole number up (3, 2, 1) |
| pop_wasted | orange (255,153,51), 34 px, left edge 24, base line 484; 0.7 s, fading over the last 0.3 s; a new wasted press starts it again |

Pop-up words, made from the G7 events, centred, 34 px, the oldest at base line 120, each next one
36 px lower, each fading over its last second:
| Event | Key | Colour | Lasts |
|---|---|---|---|
| a hit that lands in a crossing | pop_both | red | 1.2 s |
| fell | pop_fell | red | 1.5 s |
| stood up | pop_back | the unit's colour | 1.0 s |
- One hit in a crossing strikes two units but makes one `pop_both`. (An intended difference: the public
  game put the same words on the screen twice.)

The sign, for a blocked big hit: `sign_took` with the unit that took it, 84 px, yellow (255,217,0), in
a box of 75% black with a 6 px yellow edge, text width + 48 wide, 104 high, centred, top at y 118,
base line 80 px below the top. It lasts 1.0 s and fades over the last 0.3 s. It lies over the pop-up
words. In the preview its top is y 34, and it moves right if needed so that 16 px stay free between it
and the tag.

Times here run on the view clock of G9. Pop-up words, the sign and rings are cleared when a new match
is made ready, not when a match ends.

## 6. Result screen (phase Over)

A layer (15,18,23) at 92% over the whole virtual screen, then, all centred at x 480:
| Line | Size | Colour | Base line y (English) | Base line y (Korean) |
|---|---|---|---|---|
| res_title | 30 | light grey | 52 | 52 |
| res_distance | 135 | white | 165 | 165 |
| fall line | 24 | yellow | 336 | 350 |
| next line | 24 | white | 364 | 378 |
| res_counts | 20 | grey | 394 | 406 |
| res_again | 28 | yellow | 462 | 462 |
- `res_again` is not shown in the first 1.5 s, when a press does nothing (G8 section 3). So the line
  shows when a press counts.
- The space y 180..322 is kept free for the BEST 3 box of G10b.

## 7. Sound

Sounds come from `materials/sound/` (G1). They follow the real match only; the preview is silent.
| When | Sound | Volume |
|---|---|---|
| a swap (the start press too) | whoosh | 0.8 |
| a small or medium hit lands on a unit | click | 0.4 |
| a blocked big hit | latch | 0.6 |
| a unit falls | latch, then click 21 ticks later | 0.6 and 0.6 |
| a unit stands up | click | 0.4 |
| a hunter footstep (below) | the next of step_0 .. step_4 in turn | 0.45 + 0.55 x p |
- Hunter footstep: for the nearest hit in view only, in Walking: one when it becomes the nearest, and
  one each time its run position e x 2.5 / (STEP x s) passes a multiple of 32 (STEP and s as in G9
  section 5). Here e = 96 - steps before landing and goes on from 0 to 95, not only over the
  0..89 that G9 uses to pick a run frame: the run position is still counted in the last 6 steps, when the
  `hunter_reach` clip shows, so a footstep can sound there too (as in the public game).
  p = 1 - steps before landing / 96. On the plain board of G8 (no hunters) there are none.
- A hit in a crossing makes one click, not two (the public game played two at the same moment).
- A big hit in a crossing that makes nobody fall has no sound of its own (it is not a blocked hit and not a
  small or medium one); `pop_both` tells it. As in the public game.
- When a small or medium hit makes a unit fall, both rows play: the click of the hit (0.4) and the two
  sounds of the fall. As in the public game.
- A wasted press has no sound.
- Sounds are chosen by a pure function of the G7 events and the state before and after a step or press;
  the sound player only plays what it returns. If a sound file cannot be loaded, the game runs without
  sound.

## 8. Acceptance checks (write the results in this part of `05.md`)

1. Word files: both have exactly the 46 keys of section 2 in the same order, each once; each key has
   the same placeholder names in both; the English file is ASCII only; the Korean file has the same
   SHA-256 as `docs/spec/G10a_words_ko.tsv`.
2. Glyph check of G5 section 3 for both files.
3. Texture check (headless): after loading, every key of both files at every size the game uses for it
   is drawn and the glyph texture is not grown or rebuilt.
4. Fit check: with secs 44.9, dmg 38, hp 120, other_hp 120, swaps 999, wasted 999, blocked 99, m 160.9,
   seed 99999 and the longer unit name, every centred line of both languages fits in 900 px after
   shrink to fit, and `sign_took` and its box fit in 960 px with both unit names in a match, and in the
   preview place with the unit that takes the blocked big hit of the preview (BIG). A test checks that
   the blocked big hit of the preview is taken by BIG, so this case stays the only one there.
5. Result lines: one test for each of the four cases gives the right pair of lines with the right
   numbers (a fall at clock 900 -> `15.0`; HP 1 tenth -> `1`).
6. Pop-up words and sign: `pop_both` once for one hit in a crossing; both units falling to one hit
   gives `pop_both`, `pop_fell`, `pop_fell` in that order, BIG first; a Mash match never has a pop-up
   word outside the virtual screen.
7. Sound: a unit test of the pure function for each row of section 7; the footsteps of a hit
   that is the nearest all the way sound at e = 0, 31, 61, 91 (big), 0, 16, 32, 48, 63, 79, 95 (medium) and
   0, 10, 20, 29, 39, 48, 58, 67, 77, 86 (small); no sound from the preview, from a wasted press,
   or from a big hit in a crossing without a fall; a medium hit that makes a unit fall gives click 0.4,
   latch 0.6 and, 21 ticks later, click 0.6.
8. `res_again` is drawn exactly from the moment a press counts (1.4 s: not shown; 1.5 s: shown).
9. A headless check writes PNGs to a temporary folder (not committed), in both languages: the preview
   at clocks 35, 71 and 100; the start band; Walking with each pop-up word, with `pop_wasted` and with
   the sign; and the result screen for each of the four cases. `05.md` states that each image is
   non-empty, that every text sits inside 960 x 540, and that no two lines of the result screen touch.
10. All G8 and G9 checks and the G7 reference test pass unchanged.
11. Cumulative file list: `git ls-files` equals the list after G9 plus only the two word files,
    `docs/spec/G10a_words_ko.tsv` if not already in `docs/spec/`, and the text, screen and sound source
    files of Frontline Swap and their tests. Existing files that may change: the G8 and G9 source (to
    place words), `README.md` (one line under "Run it" on the Korean build option of this game),
    `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv` (`parts` becomes 11), the Cargo manifests
    and lock. Nothing of Gold Keeper changes. Standing checks still hold: both trailers on every
    commit; no `/Users/` in any committed file; Hangul only where the G6 checks allow it, plus
    `docs/spec/G10a_words_ko.tsv` and the Korean word file of this game (byte-same to it);
    `materials/SHA256SUMS` passes and nothing under `materials/` changed; the G2, G3 and G7 tests pass
    unchanged.

## 9. Not in this step

Stored scores, name keypad, BEST 3 box, upright phone, web page (G10b); the GAMES button and the idle
return to the menu (G11).
