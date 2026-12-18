# G20 - Captures again, and small fixes around the licenses

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G19.
G19 changed what Frontline Swap shows, so the captures of G18 are made again from its commit and brought in
here. Small fixes around the licenses go with them in the same commit. Each fix below gives a goal and its
limits; where a place or size is not given, you choose it and write the chosen values in `05.md`. The games
do not change: every `.wasm` file stays byte-same. No code is given; names are yours.

## 1. What this takes the place of

G16 stays in `docs/spec/` byte-same. Where a fix below and one of its lines differ, the fix holds:

| Earlier line or file | Fix |
|---|---|
| `docs/spec/G16_licenses_ko.tsv` (given with G16): the file as a whole | 2.1 |
| G16 section 7: the menu link "with the `title` word as its text", as it is built now | 2.2 |

## 2. The fixes

### 2.1 Korean reference translation of the Riot Games notice

- Goal: the Korean reference line under the Riot Games notice says "not endorsed" with the word for
  official approval, not with the word that can be taken as a warranty.
- The new `docs/spec/G16_licenses_ko.tsv` is given with this spec. It differs from the one before in the
  line `riot_ko` only; keys, order and every other line are byte-same. Put it in `docs/spec/` and next to
  the writer's source byte for byte; the old bytes stay in the git history.
- The English notice stays letter for letter as G16 gives it, on both pages.
- Write the two license pages again with their command. Only the Korean page changes, in that one
  sentence.
- Check: G16 checks 1, 6 and 10 pass (check mode on the committed pages; the notice on both pages letter
  for letter; the word file next to the source byte-same to the one in `docs/spec/`).

### 2.2 The license link on the menu

- Goal: the license link of each menu page shows the `title` word of its language (G16), not only a
  letter, as G16 section 7 says.
- Limits: it stays small, in its corner; it covers nothing (the cards, the title, the clips and posters,
  the other words of the page); there is one such link on each menu page. Its accessible name is the same
  word. The two sets stay as alike as the pair check of G14 asks.
- Check (headless Chrome on a machine other than the main server, not committed), both languages, at the
  usual size and at 360 px wide: the link shows the word, the page does not scroll sideways, the box of the
  link has a gap (as G19 section 1 says) of at least 6 px to every other thing on the page, the link opens
  `licenses.html`, and a tap on a card still opens its game. `05.md` gives the smallest gap.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. Captures, as G18 section 4 (last line) asks: the twelve files are made again with the capture command
   from the commit of G19, outside the session, and given with their SHA-256 list. Before anything is put in
   place they agree with that list (G18 check 3). Under `materials/captures/` and in both web sets they
   take the place of the old ones, byte-same; a file whose bytes did not change stays as it is.
2. For each file that changed, its rows in `materials/SHA256SUMS` and `materials/licenses/provenance.tsv`
   are brought up to date by the rules of G1; `made_with` names the commit of G19. The number of rows
   in each stays as it is.
3. G18 checks 4 to 9 run again and pass with the new files (form, places and pair check, menu clips,
   loading cover, booth server, license pages).
4. Before the commit the team looks at the menu pages, the loading covers and the Korean license page; the
   session waits for the word to go on.
5. Every earlier test passes; the G2, G3 and G7 tests and reference files pass unchanged. The repository
   check of G17 passes.
6. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G20_captures_and_license_fixes.md`. Existing files that may change:
   - `docs/spec/G16_licenses_ko.tsv` and the Korean word file next to the license writer (2.1);
   - `web/licenses.html` (2.1);
   - the changed capture files under `materials/captures/` and the same files in both web sets;
   - `materials/SHA256SUMS` and `materials/licenses/provenance.tsv` (the rows of the changed files only);
   - the menu pages and the menu script they share, in both sets (2.2);
   - `README.md` (capture sizes), `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts` becomes 26).
   Every `.wasm` file, all game source and `web_en/licenses.html` stay byte-same. Standing checks still
   hold: both trailers on every commit; no `/Users/` in any committed file; Hangul only where the G17
   checks allow it; every row of `materials/SHA256SUMS` passes.
