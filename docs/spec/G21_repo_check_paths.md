# G21 - Repository check: private words in paths

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G20.
Check 4 of the repository check (G17 section 5) looks for the listed private words in the bytes of files and
in commit messages, but not in the names of files and folders. So a listed word that stood only in a path
would pass every check. This step closes that gap in one commit. Only the repository check changes; the
games, the web sets and the materials do not. No code is given; names are yours.

## 1. What this takes the place of

G17 stays in `docs/spec/` byte-same. Where this spec and one of its lines differ, this spec holds:

| Earlier line | Now |
|---|---|
| G17 section 5, check 4: the places where a listed word is looked for (file bytes, commit messages) | 2.1 |
| G17 section 5, the first part: "just its path, line and kind", for a word found in a path | 2.2 |
| G17 section 5, "Tests": the cases of check 4 | 2.3 |

## 2. Check 4 looks at paths too

### 2.1 Where it looks

- Goal: check 4 also looks at every path of the repository and of its history, and FAILs on a listed word in a
  path.
- Paths: every path that git tracks or has staged now, and every path in the tree of every commit (files
  since renamed or taken away included). A path is taken whole: every folder name and the file name.
- A path is text: a listed word counts wherever it stands in it, letter case not mattering, as in a text
  file. The rule for pictures, clips, sounds and fonts (no letter right before or after) does not apply to
  paths.
- The list, its file outside the repository, the `SKIPPED` line without a list and the rule that its words
  are never written in `05.md` stay as G17 gives them.

### 2.2 What it prints

- A FAIL for a path names only the place and the kind, never the word: the commit id when the path is
  found in the history only, and the path with every listed word in it hidden by the same mark the command
  already uses to hide values in its output.
- Nothing the command writes, on either output, holds a listed word: no line of a check, no error line.

### 2.3 Tests

- In the existing test files of the command (no new file). Made-up words are put together from pieces, as
  G17 asks.
- A made-up repository whose made-up listed word is only in a file name fails check 4; the same with the
  word only in a folder name; the same with the word only in a path of an earlier commit (the file renamed
  since). In each, the output names the place and the kind, and holds the word 0 times, in any letter case.
- A made-up repository with no listed word in any path, file or message passes check 4.
- All earlier tests of the command pass.

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. The tests of 2.3 and every earlier test pass; the G2, G3 and G7 tests and reference files pass unchanged.
2. The repository check on this repository, with the list the instruction names: 16 `ok`, no `FAIL`, and a
   listed word 0 times in its output. If a listed word stands by chance inside a longer word of a real path,
   the session stops and says so, naming only the place.
3. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G21_repo_check_paths.md`. Existing files that may change: the source and the test files of the
   repository check under `tools/repo-check/`, `docs/air-sessions/05.md`, `docs/SESSIONS.csv` (`parts`
   becomes 27). Every `.wasm` file, all game source, both web sets and everything under `materials/` stay
   byte-same. Standing checks still hold: both trailers on every commit; no `/Users/` in any committed file;
   Hangul only where the G17 checks allow it; every row of `materials/SHA256SUMS` passes.
