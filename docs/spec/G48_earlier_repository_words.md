# G48 - Words only: what this session did in the repository of the earlier version

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05). One commit of its own.
`README.md` and `AI_SHOWCASE.md` say that our earlier public version of the two games was made with AI agents outside
JetBrains tools. That is true of most of it, not of all: session 05 worked in the repository of that version on two
days before it started this one. The head of `docs/air-sessions/05.md` already says that the session worked on another
repository of the team; the two pages do not.
F1 changes one line of `README.md` and F2 one line of `AI_SHOWCASE.md`. The words are given; put them in letter for
letter. No game, web page, script, test, picture or `.wasm` file changes.

## 1. What this takes the place of

The earlier specs stay in `docs/spec/` byte-same. A fix below holds where it differs from one of these lines:

| Earlier line | Fix |
|---|---|
| G25 2.2, item 11, the second block: the sentence on the earlier public version | F1 |
| G25 2.5, the block of `AI_SHOWCASE.md`: the last point under "What was made outside Air" | F2 |

The introduction of G25 says the same in its own words ("made with AI agents outside JetBrains tools"). It tells what
G25 was for and stays as it is. Everything else in the two blocks still holds.

## 2. The fixes

These facts are given by the team. This repository does not show them, apart from the head of the session notes:

- the first commit of the earlier repository brought the two games in as they were, made outside JetBrains tools;
- after it, on 16 and 17 December 2026, session 05 changed some of the code there and added a booth server.

The old words are too wide. That is what is wrong with them; it is no finding.

### F1 `README.md`, "How it was built": the sentence on the earlier public version

- The words that go:

```
made with AI agents outside JetBrains tools in December 2026
```

- The words that come:

```
made with AI agents, mostly outside JetBrains tools, in December 2026
```

The rest of the line stays.

### F2 `AI_SHOWCASE.md`, "What was made outside Air": the last point

- The line that goes:

```
- The rules, the screens and most of the words follow our earlier public version of the two games, made with AI agents outside JetBrains tools in December 2026 during this hackathon.
```

- The line that comes:

```
- The rules, the screens and most of the words follow our earlier public version of the two games, made with AI agents, mostly outside JetBrains tools, in December 2026 during this hackathon. Session 05 first worked in the repository of that version, on 16 and 17 December 2026: it changed some of the code and added a booth server.
```

## 3. Acceptance checks (write the results in the part of `05.md` of this commit)

1. In its file each text that comes stands once, letter for letter, and each text that goes not at all. `git diff` shows
   one changed line in `README.md` and one in `AI_SHOWCASE.md`, and in each of them nothing differs but the words above.
2. Read `README.md`, `AI_SHOWCASE.md` and the head of `docs/air-sessions/05.md` once more from the first to the last
   line. No sentence speaks against F1 or F2.
3. `README.md` still says "Every commit in this repository was made in a JetBrains Air session." and "The code, tests,
   pages and session notes were written in JetBrains Air sessions." once each. Both speak of this repository only.
4. Every earlier test passes unchanged, in both languages. No test is left out or ignored, apart from the writers of the
   two reference files.
5. The repository check of G17 passes with its limits unchanged. By check 16 the README has one word more than at the
   commit before this one (898, limit 900), and as many lines (150) and words to the end of "Run it" (217) as before.
6. Cumulative file list: `git ls-files` equals the list of the commit before this one plus only
   `docs/spec/G48_earlier_repository_words.md`. Existing files that may change: `README.md`, `AI_SHOWCASE.md`,
   `docs/air-sessions/05.md` and `docs/SESSIONS.csv` (`parts` becomes 53). Everything else stays byte-same. Standing
   checks still hold: both trailers on every commit; no home folder path in any committed file; Hangul only where the
   G17 checks allow it; every row of `materials/SHA256SUMS` passes.
