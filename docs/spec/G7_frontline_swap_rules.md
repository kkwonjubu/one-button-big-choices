# G7 - Frontline Swap: the rules of one match and its reference file

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G6.
This step writes the rules of the second game as a pure Rust library part (no drawing, no
sound, no window), plus unit tests, autoplayers and a small reference file. It says what must
happen and how to check it. It gives no code. Names of types, functions and files are yours,
except the file name in section 10.

## 1. The game in one paragraph

Two units walk forward in a line, one in front and one behind: BIG (more HP) and SMALL (less
HP). Hits come at them, and each hit lands on the unit in front. The unit behind heals. The
player has one button: it swaps the two. A swap takes a short moment in which nobody walks and
a landing hit strikes both. A unit with no HP left falls and is down for 3 seconds, and the
line does not move while either unit is down. A match lasts 45 seconds. The score is the
distance walked with both units standing.

## 2. Numbers

All numbers are whole numbers, so every target gives the same result. HP is counted in tenths
and distance in millimetres.

| What | Value |
|---|---|
| Step | 1/60 s; a match is 2700 steps (45 s) |
| Full HP | BIG 1200, SMALL 800 (120 and 80 HP) |
| Healing of the unit behind | 2 per step (12 HP/s), never above full HP |
| Walking | 60 mm per step (3.6 m/s) |
| Swap (crossing) | 18 steps (0.3 s) |
| Down after a fall | 180 steps (3.0 s) |
| HP when a unit stands up again | BIG 480, SMALL 320 |
| Hit sizes | small 60, medium 160, big 380 (6, 16 and 38 HP) |
| A hit is in view before it lands | 96 steps (1.6 s) |

## 3. Start, presses and swaps

- Phases: Ready, Walking, Over. In Ready the clock is 0, both units have full HP, SMALL is in
  front and BIG behind, and nothing moves.
- The first press starts the match and is also the first swap: BIG is in front, a crossing of
  18 steps begins, the swap count is 1, and the clock is still 0. A press is not a step.
- Any number of presses (usually none or one) can come before a step. They are handled one by
  one, in order, before that step.
- A press in Walking with both units standing swaps front and behind at once, adds 1 to the
  swap count and sets the crossing to 18 steps. This is also true during a crossing: it swaps
  back and the 18 steps start again.
- A press in Walking while a unit is down does nothing to the line. It is counted as a wasted
  press. It costs nothing else.
- Presses in Over change nothing and are not counted.

## 4. Order inside one step

"The step at clock c" means the clock is c when the step begins.
1. Note whether a crossing is on (steps left > 0); then take 1 off the steps left.
2. Each unit that is down has 1 taken off its down time. At 0 it stands up with the HP of
   section 2.
3. If the unit in front is down and the one behind stands, the one behind becomes the front
   unit. This is not a swap and starts no crossing.
4. If the unit behind stands and no crossing was noted in 1, it heals.
5. The hit that lands at clock c, if there is one, is handled (section 5).
6. If both units stand and no crossing was noted in 1, the distance grows by 60 mm.
7. The clock becomes c + 1. If it is 2700, the phase becomes Over.

What follows from this order (each is a test in section 9):
- A press before the step at clock c makes the crossing cover the steps at c to c + 17. So a
  hit landing at clock L strikes both units if the last swap came before any of the steps
  L - 17 to L, and only the new front unit if it came before the step at L - 18.
- A unit that falls at clock f is down for the steps f to f + 179 (no distance in those 180
  steps). In the step at f + 180 it stands up first, so it can heal, walk or be struck then.

## 5. Hits and falls

- No crossing: the hit lands on the front unit if it stands. Crossing: it lands on every unit
  that stands, BIG first, then SMALL, with the full damage each. If both units are down, it
  lands on nobody and is gone.
- The damage is taken off the HP. At 0 or less the unit falls: HP 0, down time 180.
- A fall is noted with: clock, unit, damage, HP of the unit just before the hit, HP of the
  other unit at that moment (or "down"), and whether a crossing was on.
- A big hit that lands with no crossing and leaves the unit standing is a blocked big hit.

## 6. The hits of a match

The whole list is made from the match seed before the match starts, so the same seed always
gives the same hits whatever the player does. Use a small seeded generator written in this
part (no extra crate). It need not give the same numbers as any earlier build of the game.
Divisions below drop the fraction.

1. The first hit is medium and lands at clock 90. It is already in view in Ready, standing
   still.
2. A cursor t starts at 216. While t < 2700, with f = t x 1000 / 2700:
   - draw n evenly from 0..=999. With A = 90 + f x 260 / 1000 and B = A + 260 + f x 100 / 1000,
     the hit is big if n < A, else medium if n < B, else small. It lands at t;
   - then draw g evenly from 0..=29 and move t on by 100 - f x 62 / 1000 + g.
   So hits come closer together and grow in size through the match.
3. Every match has a big hit landing between clock 480 and 600 (8 to 10 s). When the cursor is
   at 480 or later for the first time: if t <= 600, that hit is big whatever n says (n is still
   drawn); if t > 600, one more big hit is put at clock 540, before it, and the hit at t keeps
   its own size.

Landing clocks are strictly rising: never two hits in one step.

## 7. What the match must report

For the screen (later steps) the rules part keeps:
- phase, clock, steps left; front unit; for each unit its HP and down time; steps left of the
  crossing;
- the hits in view: not landed yet and landing at clock + 96 or earlier, nearest first;
- distance in mm; counts of swaps, wasted presses, blocked big hits; the list of falls;
- for balance checks: big hits taken in front with no crossing, for each unit;
- events since the last step, in order: swapped; wasted press; landed (unit, damage, in a
  crossing or not); blocked (unit, damage); fell; stood up (unit); match over.

## 8. Result lines (meaning only; the words come in G10)

- The fall to show: the one that was easiest to avoid. For each fall, the spare is the other
  unit's HP minus the damage if that is above 0, else none. The fall with the largest spare is
  shown; if two are equal, or no fall has a spare, the earlier one.
- What is said about it, and the "next time" line:
  1. it came in a crossing: the hit landed in the middle of a swap - finish the swap before the
     hit lands;
  2. else, there was a spare: who took what with how much HP, and how much the other had - put
     the other one in front before that hit;
  3. else: nobody could take it - swap earlier so that the hurt one can heal behind.
- No fall: both walked the whole way; next time the same seed with fewer swaps.
- The public game also had a "fewer presses that do nothing" line for matches without a fall.
  Under these rules a press is wasted only while a unit is down, so that line could never show.
  It is left out on purpose.
- The "to the best" line compares the distance with the best earlier distance for the same
  seed: first match / new best (by how much) / same / how far below.

## 9. Autoplayers and acceptance checks

Each autoplayer gives the start press. After that it looks at the match before each step, from
clock 0 on, and gives at most one press:
| Autoplayer | Presses |
|---|---|
| Idle | never again, so BIG stays in front until it falls |
| Mash | at every clock that is a multiple of 6, clock 0 included (10 a second) |
| SlowMash | at every clock that is a multiple of 15, clock 0 included (4 a second) |
| Planner | only when both stand, no crossing is on and the nearest hit in view lands in exactly 22 steps. It swaps if the front unit would fall to that hit and the one behind would not; or if the one behind would not fall and has more than 150 (15 HP) more than the front unit |
| EarlyFall | until the first fall: whenever both stand, no crossing is on and BIG is in front (so SMALL stays in front). After the first fall: like Planner |

So Mash and SlowMash press twice at clock 0: the start press, then their own first press, which
swaps back (SMALL in front, swaps 2, crossing 18) before the first step.

Checks (unit tests; write the results in this part of `05.md`):
1. Same seed, same hits and same result (distance, falls, counts) for every autoplayer, for
   seeds 2026, 1, 42, 99999. Seeds 1 and 2 give different hits.
2. For seeds 0..2000: the first hit is medium at clock 90; landing clocks strictly rise; a big
   hit lands in 480..=600.
3. Every autoplayer match ends in Over at clock 2700. A hit landing at clock 2699 counts.
4. The start press: front BIG, swaps 1, wasted 0, clock 0, crossing 18.
5. Crossing edges, each its own test: a swap before the step at L - 18 -> only the front unit is
   struck at L; before the step at L - 17 -> both; before the step at L -> both. Two presses
   before one step -> the same front unit as before, swaps + 2, crossing 18. A press during a
   crossing swaps back and starts 18 again.
6. Fall edges, each its own test:
   - no distance in the steps f to f + 179;
   - only the front unit falls at f and the one behind stands: in the step at f + 1 the one behind
     takes the front and a hit landing at f + 1 strikes it; no swap is counted and no new crossing
     starts. Two cases: the fall came outside a crossing (steps left stay 0), and the fall came in
     a crossing (the crossing already in progress keeps its remaining steps and goes on counting
     down by 1 a step);
   - only the unit behind falls at f (a hit in a crossing): the front unit stays in front;
   - both units fall at f (one hit in a crossing): nobody takes the front at f + 1; a hit landing
     at f + 179 lands on nobody, and one landing at f + 180 strikes the front unit, which is the
     same one as at f;
   - a press while one is down or both are down is wasted.
7. On every autoplayer match of seeds 1..=500: distance = 60 x (steps with both units standing
   and no crossing); it is never above 160920.
8. Over seeds 1..=500, comparing totals: Mash and SlowMash each walk less than 5% of Idle;
   Planner walks at least 115% of Idle and has fewer than 60% of Idle's falls.
9. No one answer is always right: over seeds 1..=500, SMALL takes between 30% and 60% of the big
   hits that Planner takes in front with no crossing.
10. A fall does not end the match: over seeds 1..=500, EarlyFall falls before clock 720 on at
    least 300 seeds, and on at least 99% of those it swaps again and blocks a big hit after the
    fall.
11. The default seed of this game is 2026 if 10 x Mash < Idle < Planner holds on it (distances);
    otherwise the smallest seed in 2027..=3026 where it holds. If none holds, the test fails.
    The chosen seed is written in this part of `05.md` and in the README "Check it" section, and
    a test keeps it fixed from then on.

If check 8, 9 or 10 fails, do not change a rule number or a limit to make it pass: stop, write
the measured values in `05.md` and report them. (Measured on the earlier build, with another
generator, as a guide only: mean distance Idle 106.8 m, Mash 1.1 m, SlowMash 2.5 m, Planner
132.4 m; falls per match Idle 5.63, Planner 2.29; SMALL share 45%; 438 of 500 seeds with an
early fall.)

## 10. The reference file

- File: `tests/data/frontline_swap_autoplay.txt` inside the Frontline Swap crate. ASCII, fields
  separated by one space, LF after every line, 15 lines.
- Lines 1-10: the default seed, then seed 4242; for each, Idle, Mash, SlowMash, Planner,
  EarlyFall:

```
seed=<n> player=<name> mm=<n> swaps=<n> wasted=<n> falls=<n> blocked=<n> fix=<kind>:<unit>:<damage>:<clock>
```

  `fix` is the fall of section 8: kind `crossing`, `other` or `nobody` (cases 1, 2, 3), unit
  `BIG` or `SMALL`, damage in tenths, clock of the fall. With no fall it is `none:-:0:0`.
- Lines 11-15: the totals over seeds 1..=500, same player order:

```
seeds=1..500 player=<name> mm=<total> min=<n> max=<n> swaps=<total> wasted=<total> falls=<total> blocked=<total> bigtaken=<BIG>:<SMALL>
```

- One test builds the 15 lines and compares them with the file byte for byte; on a mismatch it
  prints the first differing line from both sides. The file is written only by an explicit
  command that the README names; the normal tests never rewrite it. When a later step changes
  it on purpose, that step's part in `05.md` says why and gives the old and new SHA-256.

## 11. Acceptance checks for the file and the repository

12. The reference test passes twice in a row with the same result, and fails when one number is
    changed in a temporary duplicate of the file (show this once in the test log).
13. The SHA-256 of the file is in this part of `05.md` and in the README "Check it" section.
14. Cumulative file list: `git ls-files` equals the list after G6 plus only the Frontline Swap
    crate files (manifest, rules source, tests, the reference file and its writer). Existing
    files that may change: `README.md` ("Check it": the test and reference commands, the default
    seed, the SHA-256), `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv` (`parts`
    becomes 8), the workspace manifest and the lock file. Nothing of Gold Keeper changes: its
    source and `web/gold-keeper/` stay byte-same, and the G2 and G3 tests pass unchanged.
    Standing checks still hold: both trailers on every commit; no `/Users/` in any committed
    file; Hangul only where the G6 checks allow it; `materials/SHA256SUMS` passes and nothing
    under `materials/` changed.

## 12. Differences from the public game

The public game fixed its rules to the one set above (a swap costs a crossing; a fallen unit
stands up again); the other rule choices were developer keys and were switched off there, so
they are not part of this game. Two things differ on purpose: the generator (so a seed gives
other hits than before) and the unreachable result line of section 8.

## 13. Not in this step

No window, input devices, drawing, sound, words, storage or web build (G8 to G10 and later).
