# G2 - Gold Keeper: the rules of one match

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05).
This step writes the game rules as a pure Rust library part (no drawing, no sound, no window)
plus unit tests and autoplayers. It says what must happen and how to check it.
It gives no code. Names of types, functions and files are yours.

## 1. The game in one paragraph

A scout goes from the base to an enemy camp and picks up gold there. The longer the scout
stays, the more quickly gold piles up. At some point a warning shows that a hunter is coming, and the
hunter arrives a little later. The player has one button. Pressing it in the camp starts the
way home; the gold is kept only when the scout reaches the base. If the hunter arrives first,
the gold being carried is lost. A match lasts 45 seconds. The score is the gold kept.

## 2. Time

- The rules run in fixed steps ("ticks") of 1/60 s. All times below are in ticks; the
  seconds are a guide.
- One step takes "was the button pressed in this tick" (yes/no) and advances the match by one
  tick. The press is handled first, then time moves on.
- The match clock starts at the first press (the start press). Before that the match waits and
  only counts how long it waited. The step that takes the start press does not advance the
  clock: after it the clock is 0 and the phase is Outbound; the next step is clock 1. A match is
  2700 ticks (45 s) of match clock.

### 2.1 Order inside one step (when things fall on the same tick)

1. The press (if any) is handled in the phase the step began in. "A press at clock c" means
   the clock was at c when that step began; after the step it is at c + 1.
2. The clock and the phase timers move on by one tick.
3. The phase is checked, in this order: in Camp and Recall the hunter's arrival is checked
   first; only if the hunter has not arrived does Recall end (so a hunter arriving on the
   same tick that Recall would end reaches the scout). A Homeward that ends on this tick adds
   its gold to the score now.
4. Then the end of the match is checked: if the clock is 2700, carried gold expires and the
   phase becomes Over. So gold that reaches the base on tick 2700 is kept, and a hunter
   arriving on tick 2700 takes the gold (a loss, not an expiry).

## 3. Phases of a sortie

| Phase | Lasts | What happens |
|---|---|---|
| Ready | until the start press | the start press begins the first sortie; it is not a recall and not a wasted press |
| Outbound | 60 ticks (1.0 s) | the scout walks to the camp; at the end the plan for this sortie is fixed (section 4) and the camp timer starts at 0 |
| Camp | until a press or the hunter | gold carried = gold formula (section 5) of the camp timer. A press here is a recall: the gold carried at that tick is fixed and the phase becomes Recall |
| Recall | 30 ticks (0.5 s) | the camp timer keeps running. If it reaches the hunter's arrival before these 30 ticks end, the hunter reaches the scout (phase Lost) |
| Homeward | 48 ticks (0.8 s) | safe from the hunter; when it ends, the fixed gold is added to the score and the next sortie starts with Outbound |
| Lost | 120 ticks (2.0 s) | the carried gold is lost; then the next sortie starts with Outbound |
| Over | - | the match has ended; presses do nothing |

- Lost in Camp: when the camp timer reaches the arrival tick, the hunter takes the gold of the
  formula at that tick.
- Lost in Recall: the gold fixed at the press is lost.
- A press in Outbound, Recall, Homeward or Lost is a wasted press. It is counted and costs
  nothing. (The only cost of a bad press is pressing early and so carrying less gold.)

## 4. The plan of a sortie

Each sortie has a plan made from the match seed and the sortie number only, so the same seed
gives the same plans whatever the player does.
- Use a 64-bit seeded random generator written in the crate (no outside crate). Mix the
  sortie number into the seed so that each sortie draws its own numbers.
- Warning tick (camp timer when the warning first shows): sortie 1 (the first) a whole number
  in 180..=240 (3.0-4.0 s); later sorties 180..=420 (3.0-7.0 s).
- Approach (ticks from the warning to the hunter's arrival): a whole number in 84..=156
  (1.4-2.6 s).
- Arrival tick = warning tick + approach.
- Direction angle: drawn evenly between -70 and +70 degrees and kept in the plan (it keeps the
  draw order of the generator fixed). The play view of G4 does not use it: the hunter always
  comes from the right.
- Warning strength: 1.0 for the first sortie, 0.14 less for each later sortie, never below
  0.22 (used by the drawing).

## 5. Gold

Gold carried after t seconds in the camp = floor(4 t + 1.5 t^2), t = camp ticks / 60.
(At 3 s: 25. At 5 s: 57. At 7 s: 101.)

## 6. End of the match

When the match clock reaches 2700 ticks:
- gold carried in Camp, Recall or Homeward is not kept (it "expires");
- the phase becomes Over and the match reports that it is over.

## 7. What the match must report

For the screen and for the log of a match, the rules part keeps:
- events in order with their tick: kept (sortie, gold), reached (sortie, gold lost),
  wasted press, expired (gold), match over;
- every press with its tick and the phase at that moment;
- every recall: sortie, press tick, camp timer, warning strength, ticks since the warning
  (or "before the warning"), gold fixed, ticks left to the arrival, and in the end kept or
  lost;
- counts: sorties started; kept; reached (the hunter reached the scout, in Camp or Recall -
  gold that expires at the end is not counted here); expired (1 if gold was carried when the
  match ended, else 0); wasted presses; the biggest single loss. Total losses = reached +
  expired;
- the worst loss: the single largest loss of the match (reached or expired; if two are equal,
  the earlier one), with whether a
  recall was pressed and how long after the warning the press came (or the hunter arrived);
- seconds left; gold carried now; the hunter's progress from 0.0 (warning) to 1.0 (arrival)
  while in Camp or Recall after the warning; and during Homeward the same progress continued
  for the drawing only (it changes nothing).

## 8. Result lines (meaning only; the words come in G5)

- The "one thing to fix" line, chosen in this order:
  1. if there was a loss: the worst loss - expired at the end, or reached after a late recall
     (with seconds from warning to press, one decimal), or reached with no recall (with seconds
     from warning to the hunter);
  2. else, if wasted presses are at least 10 and at least half of all match presses: the count
     of wasted presses and that one press recalls;
  3. else, if the score is 0: that gold piles up while you stay in the camp;
  4. else: no loss, and the best single kept sortie (number and gold; if two kept the same
     gold, the earlier sortie).
- The "to the best" line compares the score with the best earlier score for the same seed:
  first match / new best (and by how much) / same as the best / how far below.

## 9. Test players (autoplayers)

Each autoplayer presses on the start screen to begin, then:
| Autoplayer | Presses |
|---|---|
| Mash | every 6 ticks (0.1 s) |
| React | in Camp, 18 ticks (0.3 s) after the warning tick |
| Ideal | in Camp, at arrival - 36 ticks (the 30 of Recall plus 6 spare) |
| LateThenIdeal | first sortie in Camp at arrival - 24 (too late: reached in Recall); later sorties like Ideal |
| Early | in Camp at camp timer 180 - the earliest tick a warning can show; it never looks at the warning |
| Never | never in the match |

## 10. Acceptance checks (unit tests; write the results in this part of `05.md`)

1. Same seed, same plans for sorties 1-12, and the same score and event list for every autoplayer,
   for seeds 1207, 1, 42, 99999. Two different seeds give different plans.
2. Every autoplayer match ends in phase Over at exactly 2700 ticks of match clock.
3. Never keeps 0 on seeds 1..=200.
4. For every seed in 1..=200, the first sortie is settled within 10 s of the start press
   (60 + latest arrival <= 600 ticks), and its warning tick is in 180..=240.
5. Mash scores less than one fifth of React and of Ideal on each seed in 1..=200.
6. React's total over seeds 1..=200 is higher than Early's total (watching the warning pays).
7. LateThenIdeal on seeds 1..=200: reached exactly once (expiry at the end not counted), kept at least twice, and the first
   kept sortie comes before the end.
8. Per seed, Mash < React on all of seeds 1..=1000, and React < Ideal on at least 900 of them.
9. Gold is kept only at the base. Two fixed cases (the test finds a seed and a press tick that
   meet the condition, and fails if it finds none in seeds 1..=1000):
   a. the match ends during Recall: the recall press is at clock 2671..=2699 and the hunter's
      arrival is more than 30 ticks after the press (so the hunter cannot arrive before the end);
   b. the match ends during Homeward: the press is at clock 2623..=2670 with the same hunter
      condition.
   In both: no kept event for that sortie, one expired event with the fixed gold, and the score
   equals the score just before the press.
10. A kept sortie is scored exactly 30 + 48 ticks after its recall press (press at clock c ->
    kept at clock c + 78; so a press at clock 2622 is still kept).
11. The default seed of the game is 1207 if Mash < React < Ideal holds on it; otherwise the
    smallest seed in 1208..=2207 where it holds. If none holds, the test fails. The chosen seed
    is written in this part of `05.md` and in the README "Check it" section in this step, and a
    test keeps it fixed from then on.
12. Cumulative file list: `git ls-files` equals the list after G1 plus only the new Cargo
    files (manifest and lock), the rules source files and their test files. Exactly three
    existing files change: `README.md` ("Check it": the test command and the default seed),
    `docs/air-sessions/05.md` (this part) and `docs/SESSIONS.csv` (`parts` becomes 3).
    Standing checks still hold: every commit has both trailers; no committed file contains
    `/Users/`; Hangul only under `materials/` and `docs/spec/`; `materials/SHA256SUMS`
    passes and nothing under `materials/` changed.
13. Same-tick order (section 2.1), each as its own test: the start press leaves the clock at 0;
    a hunter arriving on the tick Recall would end reaches the scout; gold reaching the base on
    tick 2700 is kept; a hunter arriving on tick 2700 is a loss, not an expiry.

## 11. Not in this step

No window, drawing, sound, text, storage or web build. The reference file of
autoplayer results (12 lines) comes in G3.
