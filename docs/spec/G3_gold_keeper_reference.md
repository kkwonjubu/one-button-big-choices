# G3 - Gold Keeper: the autoplay reference file

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G2.
This step pins the behaviour of the G2 rules with a small text file of autoplayer results and
a test that must produce that file byte for byte. Any later change that moves a score in
these 12 (seed, autoplayer) cases shows up as a failing test. No code is given; names are yours except the file name below.

## 1. What the file holds

One line per (seed, autoplayer), 12 lines in all:
- seeds, in this order: the default seed chosen in G2, then 4242;
- autoplayers, in this order: Mash, React, Ideal, LateThenIdeal, Early, Never.

Each line is ASCII, fields separated by one space, ending with a newline (LF), in this order:

```
seed=<n> player=<name> score=<n> sorties=<n> kept=<n> reached=<n> expired=<n> wasted=<n> fix=<kind>:<a>:<b>
```

- `sorties` = sorties started in the match (the one in progress at the end counts).
- `kept` = sorties whose gold reached the base.
- `reached` = sorties where the hunter reached the scout (in Camp or in Recall). Gold that
  expires at the end is not counted here.
- `expired` = 1 if gold was carried when the match ended (G2 section 6), else 0.
- Total losses of a match = `reached` + `expired`.
- `wasted` = wasted presses (G2 section 3).
- Ties: the worst loss is the largest loss; if two losses are equal, the earlier one counts.
  The best kept sortie is the largest kept gold; if two are equal, the earlier sortie counts.
  (Same rules as G2 sections 7 and 8.)
- `fix` = which "one thing to fix" line G2 section 8 picks, as a kind and two numbers, so
  the file does not depend on screen words (those come in G5):
  - `expired:<gold>:0` - worst loss expired at the end;
  - `late:<gold>:<tenths>` - worst loss reached after a recall, `<tenths>` = tenths of a second
    from warning to press, fraction dropped;
  - `norecall:<gold>:<tenths>` - worst loss reached with no recall, tenths from warning to the
    hunter's arrival;
  - `wasted:<count>:0` - the wasted-press line;
  - `empty:0:0` - score 0 with no loss and few wasted presses;
  - `best:<sortie>:<gold>` - no loss; best kept sortie (1-based) and its gold.

## 2. Where it sits and how it is made

- File: `tests/data/gold_keeper_autoplay.txt` inside the Gold Keeper crate.
- One test builds the 12 lines from the rules part and compares them with the file, byte for
  byte. On a mismatch it prints the first differing line from both sides.
- The file is written only by an explicit command (an ignored test or a small example binary,
  your choice) that the README names. Running the normal tests never rewrites it.
- When a later step changes the file on purpose, that step's part in `05.md` says why and
  gives the old and new SHA-256 of the file.

## 3. Acceptance checks (write the results in this part of `05.md`)

1. The reference test passes; running it twice gives the same result.
2. The file has exactly 12 lines, is pure ASCII with LF endings, and every line matches the
   field order of section 1.
3. Seed order and autoplayer order are as in section 1.
4. Cross-checks against G2 rules, from the file itself:
   - `Never` lines have `score=0` and `kept=0`; their `expired` is 1 exactly when gold was
     carried at the end of that match (Camp at clock 2700), else 0 - do not assume either;
   - on every line, `expired` is 0 or 1 and matches whether an expired event is in the match;
   - every `Mash` score is below one fifth of the `React` and `Ideal` scores of the same seed;
   - every `LateThenIdeal` line has `reached=1` (the end may still add `expired=1`; that is
     counted apart).
5. Changing any one number in the file makes the test fail (show this once in the test log
   with a temporary duplicate, not by editing the committed file).
6. The SHA-256 of the file is written in this part of `05.md` and in the README "Check it"
   section.
7. Cumulative file list: `git ls-files` equals the list after G2 plus only the reference file
   and the test (and the writer, if it is a separate file). Existing files that may change:
   `README.md` ("Check it": the reference command and SHA-256), `docs/air-sessions/05.md`
   (this part), `docs/SESSIONS.csv` (`parts` becomes 4), and the rules source only to add the
   `fix` kind and numbers, the `expired` flag and the two tie rules if the G2 code does not
   have them yet. No rule behaviour changes: every G2 test passes unchanged.
   Standing checks still hold: both trailers on every commit; no `/Users/` in any committed
   file; Hangul only under `materials/` and `docs/spec/`; `materials/SHA256SUMS` passes and
   nothing under `materials/` changed.

## 4. Not in this step

No drawing, no screen words, no match log for players, no web build.
