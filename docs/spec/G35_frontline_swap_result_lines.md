# G35 - Frontline Swap: the lines that say what went wrong are larger

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05).
One commit of its own. After a match of Frontline Swap, two lines say what went wrong and what to do next time.
They are the reason to press again, and at 24 px they are among the smallest lines of that screen. The grey line under
them does not say what went wrong or what to do. This step leaves it out, puts what happened on a line of its own,
draws these lines at 32 px, and moves the last line of the screen, the one that asks for a press, away from them. The
rules do not change, and no word of the lines that stay changes. Where a place is not given, you choose it and write
the chosen values in `05.md`. No code is given; names are yours.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. Where section 2 and one of these lines differ, section 2 holds:

| Earlier line | Section |
|---|---|
| G10a section 6, the rows "fall line", "next line" and `res_counts` of its table | 2.1, 2.2 |
| G10a section 6, the row `res_again` of its table: the base line, also for `res_enter_name` (G10b section 3) | 2.2 |
| G10a section 6: "The space y 180..322 is kept free for the BEST 3 box of G10b" | 2.2 |
| G10a section 2, the row `res_counts`; section 8, check 1: "exactly the 46 keys" | 2.1 |
| `docs/spec/G10a_words_ko.tsv` as a whole; G27 2.7: "`res_counts` stays as it is" | 2.1 |
| G19 2.5, G22 2.2, G24 2.2, G26 2.2 and G34 2.2, where they say that the lines of the result screen stay as they are or that this screen does not change: for the lines of 2.1 and 2.2 only. What they say of the BEST 3 box, the dark layer and what shows under it still holds | 2.1, 2.2 |
| G27 2.7: "the three lines keep their places, sizes and colours", for the place and size of `next_none` and the place of `res_again` | 2.2 |
| G10a section 3: "A Korean word at another size is drawn from the nearest of 16, 26, 40 and scaled", for the lines of 2.2 | 2.3 |
| The README as the commit before this one has it, row "The two games": the parts it names, and the SHA-256 values of the two Frontline Swap `.wasm` files | 2.4 |

## 2. The changes

### 2.1 The grey line goes

- `res_counts` is not drawn any more, and the key leaves both word files: 45 keys, in the order they have today.
- The new `docs/spec/G10a_words_ko.tsv` is given with this spec: 46 lines, SHA-256
  `09e3a83740000049032499838a451a19fa880ddb289e9fd5e8f58751d5563a06`. It is the file before it without the line of
  `res_counts`. It is put next to the game source byte for byte, as G10a says.
- The rules go on counting swaps, wasted presses and blocked hits. The reference file and `hud_wasted` stay.
- Gold Keeper has a key of the same name. It stays, and so does everything else of Gold Keeper.

### 2.2 The lines

- Goal: after a match, someone who stands in front of the screen takes in at one look what went wrong and what to do.
- The three texts of a fall (`fall_crossing`, `fall_other`, `fall_nobody`) are drawn on two lines. The first ends
  with the first colon of the text, the second starts with the first letter after it. The game makes this break; the
  word files do not mark it. `fall_none` and the four `next_` texts stay on one line each. For example:

```
Fall to fix, at {secs} s:
{unit} took {dmg} with {hp} HP. {other} had {other_hp} HP behind.
Next time: put {other} in front before that {dmg}.
```

- All of these lines are 32 px and centred at x 480. The colours stay: yellow for the fall, white for the next line.
- None of them is made smaller to fit, in either language, with the longest values the game can show.
- Between any two lines of the result screen, the rows of the BEST 3 box and `board_mine` among them, at least 4 px
  stay free from the letters of the one to the letters of the other. This holds for the longest letters, with
  `board_mine` and without it, and with `res_enter_name` in the place of `res_again`.
- Between `board_mine` and the first of the lines of this section at least 16 px stay free, from letters to letters,
  so that the place of this match is not taken for a part of what went wrong.
- With `fall_none` there are two lines, not three. They stand together: from base line to base line they are as far
  apart as the last two lines are after a fall, to within 1 px. The middle of the two, from the top of the upper
  letters to the bottom of the lower ones, is where the middle of the three is, to within 2 px. No line stays empty.
- `res_again` moves down, and `res_enter_name` with it, to one place for both. From the lowest part of the letters of
  the next line to the highest part of the letters of this line at least 24 px stay free, and from its lowest part to
  the bottom of the screen at least 16 px. Its size, colour, words and the time at which it shows stay.
- The name keypad lies over the result screen with a layer that lets a little of it through. While the keypad is open,
  the lines of this section, `res_again` and `res_enter_name` are not drawn, so that none of them shows behind the
  words of the keypad.
- The places depend on the language and on the number of lines only, not on whether `board_mine` shows.
- Limits: `res_title`, `res_distance`, the BEST 3 box with `board_mine`, the GAMES button and the dark layer keep
  their places, sizes, colours and words, and so does the keypad. What a press does, and when, stays.

### 2.3 The letters

- The game makes every letter picture once while it loads, and it leaves out, without a sign, a letter that it did
  not make. So the letters of these lines at their new size are made while loading too.
- Korean letters of these lines are not drawn from pictures made at a smaller size than 32 px. The set of 40 px that
  the game has already may be used; which one you take is yours. The other Korean words keep their sets.
- No sheet of letters is wider or higher than today's limit of 2048 px. A second sheet is allowed.

### 2.4 The README

- In the table "What was made in JetBrains Air", the row "The two games" names this part too.
- The SHA-256 values of the two Frontline Swap `.wasm` files are brought up to date. Nothing else changes.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. A test, which opens no window, for both languages. It takes the lines as the game itself draws them on the result
   screen: their texts, sizes, places and letter sets, not a list made for the test.
   - Texts: the four cases, each with both units where it names one. Every value that a line shows goes through its
     whole range, one value at a time, while the others are at their longest: seconds from 0.0 to 45.0, the three
     sizes of a hit, HP and the HP of the other from 1 to full.
   - No letter is missing in any of them. The same check fails, and names the letter, when one letter of these lines
     is taken out of the letters made while loading, for this test only, once in each language.
   - Every line is at 32 px and at most 900 px wide. `05.md` gives the widest line of each language and its width.
2. A test, both languages: no letter is missing in any word or number of any picture that the picture program makes.
3. A test, both languages, with the four cases of check 1 at their longest, without `board_mine`, with `board_mine`
   at rank 12 with a name of eight times W, and with `res_enter_name`: the gaps of 2.2 are at least 4 px, and the two
   lines of `fall_none` stand as 2.2 says. At least 16 px stay free under `board_mine`, 24 px over the last line and
   16 px under it. `05.md` gives the smallest gap of each language and between which lines, the space under
   `board_mine` and the two spaces of the last line. With the keypad open over the result screen, none of these lines
   is among what the screen draws; after OK the lines of 2.2 are back at once, and `res_again` at the time it has
   today.
   The same check must fail on each of these four copies of the places, in both languages, and each time only at the
   limit that is named. The spaces are those between the letters, as above:
   - one line above the last line moved so that 3 px are left between it and another line: the 4 px;
   - the last line moved up so that 23 px are left over it, with at least 16 px under it: the 24 px;
   - the last line moved down so that 15 px are left under it, with at least 24 px over it: the 16 px under it;
   - the lines above the last line moved up together so that 15 px are left between `board_mine` and the first of
     them, the last line in its place: the 16 px under `board_mine`.
4. `res_counts` is in neither word file of Frontline Swap and in no list of keys of its source; only the picture
   program may name it, for the old boxes of check 6. The word checks 1 to 4 of G10a pass with 45 keys. In its check 4
   the lines of 2.2 are looked at as they are drawn, at 32 px.
5. Every other earlier test passes. A test line may change only where it pins a place, a size, a key or a number of
   keys that section 1 names, or where it calls a function whose form changes because a text of a fall now has two
   lines; the words that it checks stay the same. `05.md` names each changed test line with its reason. No test is
   left out or ignored. Both reference files are byte-same.
6. Picture programs, both games, both languages, compared with the pictures written at the commit before this one:
   - every Gold Keeper picture is byte-same;
   - of Frontline Swap only the pictures with the result screen differ, also when the keypad lies over it. In them
     only pixels in the boxes of the old and the new lines, and in those of `res_again` and `res_enter_name` at their
     old and new places, differ. If another pixel differs, stop and say which picture and where;
   - the program reports no letter that was not made while loading.
7. New pictures, not committed, both languages: the four cases of check 1 at their longest, with `board_mine` as in
   check 3. Before the commit the team looks at them and at the changed pictures; the session waits for the word to
   go on.
8. What the letters cost, before and after this step, both measured on the same machine: the number of letter
   pictures, the size of each sheet, the time the picture program gives for loading them, and the size of the two
   Frontline Swap `.wasm` files in bytes. These are written down; only the limit of 2.3 has to hold.
9. Build: the Frontline Swap `.wasm` of both web sets is built again as in check 1 of G31, in two folders with the
   same bytes; no `/Users/` in it; SHA-256 and size in `05.md`. The Gold Keeper `.wasm` files stay byte-same. The
   pair check of G14 and the tests of the booth server (G15 section 7) pass.
10. Made by the team outside the session and not on the main server (not committed), in headless Chrome, both
    languages, in a window of 1280 x 720 and of 844 x 390: the Frontline Swap page opens to its preview within 10 s
    with no console errors; one match with a fall and one without are played to the result screen, and the lines
    there are the ones of 2.2. After the first match a name is typed. Before the keypad opens, while it is open and
    after OK, no line is cut off in either window, and none of the lines of 2.2 shows through the keypad.
11. The capture commands are not run in this step: the clip, the poster and the cover do not show the result screen.
    If one of them does, stop and say which.
12. The repository check of G17 passes, with its limits unchanged; `05.md` gives the README's lines and words.
13. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
    `docs/spec/G35_frontline_swap_result_lines.md`. Existing files that may change: the Frontline Swap game source,
    its picture program and its tests (only where section 2 asks); both Frontline Swap word files and
    `docs/spec/G10a_words_ko.tsv` (one line less each); the Frontline Swap `.wasm` in both web sets; `README.md`
    (2.4); `docs/air-sessions/05.md`; `docs/SESSIONS.csv` (`parts` becomes one more than at the commit before this
    one). The Gold Keeper files, `shared/`, every other file of the web sets and everything under `materials/` stay
    byte-same. Standing checks still hold: both trailers on every commit; no `/Users/` in any committed file; Hangul
    only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
