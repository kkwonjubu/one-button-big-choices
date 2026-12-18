# G17 - README, session notes and a check of the whole repository

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G16.
This step turns the README outline into a finished README, brings the session notes into their
closing form, and adds one command that checks the whole repository. Every later step runs that
command before its commit. No code is given; names are yours. No game, page or server changes.

## 1. Who the README is for

Someone who has never seen the project and has two minutes. After the first screen they know what
the two games are; after "Run it" they have played one; "Check it" shows them how to test the
claims. Everything else is for a person who wants to build or change it.

- Plain English, short sentences, present tense. Say what is there, not how good it is.
- Keep the 8 headings of G0 in their order. Under a heading, sub-headings are allowed.
- Length: at most 150 lines. At most 250 words from the title to the end of "Run it", tables and
  command blocks not counted; at most 900 words in all, counted the same way.
- Every number in it (tests, files, hashes, sizes, times) was measured in this step or is checked by
  the command of section 5. A number that would go stale unseen is left out.
- Names of tools and models for the materials stay out of the README (G1 section 5).

## 2. What each README section holds

1. Title, then "what the two games are":
   - one short paragraph: two short booth games for a phone or a laptop, one button each, a match of
     45 seconds, a scoreboard for a second screen;
   - a table, one row for each game: name, what the player does in one line, what the score is, source
     folder. The one-line texts say the same as the G2 and G7 first sections;
   - one line: names and scores stay in the browser's storage; the games send nothing to a server.
2. Run it:
   - what is needed: a desktop browser, and Rust in the exact version used here (one line);
   - one command block from the repository root that starts the booth server with the English set, and
     the address to open. The web sets are committed, so no web build is needed. Say that the first
     start compiles the server, and how long that took in this step;
   - how to play: Space, click or tap;
   - one line each: the Korean set, `BOOTH.md`, and the native window of each game (for development).
3. Check it:
   - one table: what is checked, the command, the expected result. Rows: all tests of the workspace;
     the two reference files (with the command that writes them and their SHA-256); the licenses pages
     (G16); the whole repository (section 5); the booth soak (G15), marked as taking 10 minutes;
   - the default seed of each game.
4. Build the web files:
   - the commands for the four `.wasm` files (two games, two languages), path remapping included, ready
     to paste, and where each file goes;
   - a table of the four files with their SHA-256, and one line: the same toolchain version gives the
     same bytes.
5. How it was built:
   - a map of the repository, one line for each top folder and each top file;
   - "Brought in unchanged", as a list: the design specs in `docs/spec/` (written by the project team as
     requirements); the materials in `materials/` with their license texts and provenance table; the
     engine's browser files and the Rust notice file, listed in `docs/third-party.tsv`; the Korean word files
     that stand next to the sources (the two games, the browser pages, the menu and scoreboard, the licenses
     page), each byte-same to its file in `docs/spec/`. This list is never shortened or softened;
   - right after the list, one sentence: the English words on the screens come from the tables of the design
     specs; the English word files were written out from those tables;
   - one line: every commit has one part in the session notes (`docs/air-sessions/`), with what changed
     and which checks ran; `docs/SESSIONS.csv` has one row for each session.
6. Materials: the G1 line on the game art, letter for letter, once; the pointer to `materials/` and to the
   provenance table.
7. Licenses: as G16 section 7, what the MIT License does not cover (the meaning of the `mit` word of
   G16), and then the Riot Games notice of G16 section 2, letter for letter, on one line.

### Held places

These three are left out of the README and no marker is put in their place. List them in this part of
`05.md` as "held, words to come". Do not write your own words for them.

| Held | Where it will go |
|---|---|
| a sentence on what was made in JetBrains Air sessions | "How it was built", before "Brought in unchanged" |
| a sentence on the earlier public version of the two games | "How it was built", after that list |
| the address of the public demo and one picture of each game | the first section (address: when it is final; pictures: G18) |

## 3. Session notes: closing form

- `docs/air-sessions/05.md` starts with: the title line; the line of G0 section 4 about the earlier work of this
  session on another repository, kept as it is; three lines at most on how to use the notes (one
  part for each commit; spec in, change, checks, commit); and a table with one row for each part: part,
  step (G number or a short name), short commit id, one-line change. Below it the parts stay as they
  were written. Old parts are not rewritten; a correction is a dated line at the end of its part.
- Commit ids: a part cannot name its own commit, so its row says `this commit` until the next part fills
  in the id. After this step, one row at most says so.
- Each part names the checks that ran with their results, and says plainly which check did not run and
  why. A check that failed and was then fixed stays in the notes with both results.
- `docs/SESSIONS.csv`: one row for each session, columns as in G0. If a later session is opened, it gets its
  own row and its own notes file, and its commits name that file in their `Session:` trailer.
- `AGENTS.md`: one new rule: run the command of section 5 before every commit and after it.
- `docs/spec/README.md`: take out its table of files and steps, with whatever rows it has by then. It was not kept
  up to date, and each file name already says its step. The two paragraphs above the table stay word for word.
  This is the one change under `docs/spec/` here, apart from the spec of this step.

## 4. Where a fault is fixed

- A fault in the README, the session notes, `docs/SESSIONS.csv`, `AGENTS.md` or the new command is fixed
  in this step.
- A fault anywhere else is not fixed here. Write it under "Open findings" in this part of `05.md` (path,
  which check, what is wrong), keep the check failing, finish the rest and commit; the commit message
  says that the check has open findings. Never loosen a check to make it pass.
- One exception: a secret or private data (section 5, group A) in a file or in the history. Then make no
  commit, change nothing in the history, and report the path and the kind, never the value.

## 5. The repository check

One Rust command in the workspace, no outside crate. It looks at the files git tracks or has staged, and
at the history. It prints one line for each check (`ok`, `FAIL` with paths, or `SKIPPED` with the reason), ends
with a count of each, and has exit code 0 when there is no `FAIL`. It changes nothing. It never
prints a value found by group A, just its path, line and kind.

A. Private data, in every tracked file (`.wasm` and other binary files included), in every file version of
   every commit, and in every commit message:
   1. home paths: `/Users/`, `/home/` or `C:\Users\`, each followed by a letter or a digit. The bare words, as
      the specs use them, are not home paths. In a `.wasm` file the bare word `/Users/` fails too (G0 check 3);
   2. keys and tokens: private key headers, the usual prefixes of access tokens, files named `.env` or ending
      in `.pem` or `.key`;
   3. mail addresses: allowed in license texts (the files under `materials/licenses/`, their duplicates in
      the web sets, the licenses pages, the Rust notice file) and nowhere else. In pictures, clips, sounds and
      fonts the bytes can look like a short address by chance (two of the pictures in `materials/` do). There a
      match counts when it has at least 3 characters before the `@`, a first domain part of at least 3, and an
      ending of at least 2 small letters. Text files and `.wasm` files get the usual, wider form;
   4. private words: a list in a file outside the repository, whose path is given on the command line, one
      word for each line. Letter case does not matter. In pictures, clips, sounds
      and fonts a word counts when no letter stands right before or after it, since a short word turns up in such
      bytes by chance. The holder line of `LICENSE` and the author fields
      of git are left out. With no list given, the line says `SKIPPED`, not `ok`. The instruction names
      the list; it is never committed and its words are never written in `05.md`.

   The command's own source must not trip these checks: build the patterns from pieces; do not leave the
   file out.

B. The two web sets:
   5. the same relative file list in both. A file that is in one set alone is allowed when the command lists it by
      name with the reason; the list starts empty, since both sets hold the same files (G14). A file on that list
      that is in both sets, or in neither, fails, so the list stays true;
   6. byte-same in both, except the pages written here, the game `.wasm` files and the captures with words of one
      language (covers, posters and clips, from G18 on). The command lists all of these by name;
   7. no file without a source. Each file is one of: a page or script written here or a game `.wasm` (the command
      lists these by name), byte-same to a file under `materials/`, or byte-same to a file that has a row in
      `docs/third-party.tsv` (one row may stand for the same file in both sets);
   8. addresses in the pages, in two kinds. What the browser loads by itself (scripts, pictures, sounds, fonts,
      clips, the files named in a data block) is always a file of the same set; an empty icon (`data:,`) and an
      empty cover path are fine. Links that a person follows go to a file of the same set or to a place in the
      page. Links to other sites are allowed in one file, `licenses-rust-std.html`: it is brought in
      unchanged and names its sources with such links. It must load nothing by itself.

C. Words:
   9. each pair of word files (English, Korean) has the same keys in the same order and the same
      placeholders in each key;
   10. Hangul in text files is found in these places and no others: `docs/spec/`, `materials/`, the Korean word
       files, the pages of the Korean set, and any file that is byte-same to a file under `materials/`
       (frame data files with Korean note lines lie in both web sets). Pictures, sounds, fonts and `.wasm`
       files are not looked at here: the Korean `.wasm` files hold Korean words, and the test of G14 looks at
       the English ones. The command holds this list once; a later step that needs a new place adds it there
       and says so in `05.md`.

D. Materials and third-party files:
   11. every line of `materials/SHA256SUMS` holds, and every file under `materials/` is in it, apart from these
       five: `SHA256SUMS` itself, `licenses/provenance.tsv` and the three license texts in `licenses/`;
   12. `provenance.tsv` has one row for each file of that list, 5 filled columns each;
   13. every row of `docs/third-party.tsv` has its file with that SHA-256. If the package or toolchain folder is
       on this machine, the file is compared with it too; if not, `SKIPPED`.

E. Session notes and README:
   14. every commit has exactly the two trailers of G0, and its `Session:` file exists;
   15. parts in the notes, rows of the table, `parts` in `docs/SESSIONS.csv` and the number of commits agree;
       before a commit, the part being written counts as one more. The real number of commits is the right one:
       the numbers in the specs count design steps, and a correction commit in between adds 1. Each commit
       id in the table is the commit at that place in the history;
   16. README: the 8 headings in order; the length limits of section 1; every path it names exists; the art
       line and the Riot Games notice letter for letter, once each; the four `.wasm` SHA-256 values and the
       two reference file values equal the files.

Tests: for each of the 16 checks at least one small made-up repository in a temporary folder that passes and
one that fails. Made-up private data in the tests is put together from pieces too. For checks 3 and 4
there are two more cases each: a made-up picture whose bytes match by chance passes, and one that holds a full
address, or a listed word on its own, in its metadata fails.

## 6. Last measure of the whole

Do these from a fresh clone of the commit in a new folder, not from the working folder:

1. Follow "Run it" word for word. The menu page, both game pages and the scoreboard page answer 200.
2. Run every command of "Check it" except the soak, and compare with the expected column. The soak ran in
   G15; run it again if a file of the web sets or the server changed after it.
3. Run "Build the web files" word for word with an empty build folder. The four SHA-256 values equal the
   committed files, and none of the four holds a home path or the name of the local user.
4. `git status` in the clone shows no change after all of this, and no file waits to be added.

## 7. Acceptance checks (write the results in this part of `05.md`)

1. The repository check, with the private word list given: 0 `FAIL`, and a `SKIPPED` line has its reason. Run
   it before the commit and again on the commit.
2. Section 6, steps 1 to 4, each with its result and the time it took.
3. All tests of the workspace pass in the fresh clone; give the number for each package.
4. Each of the 16 checks fails on its made-up fault (the tests of section 5).
5. The README has no word on the three held places, and `05.md` lists them. Every Korean word file that the
   README names is byte-same to its file in `docs/spec/` (`cmp`, each pair in `05.md`), and no other is in the
   repository.
6. The notes table has one row for each commit; every id but the last one is filled in.
   `docs/spec/README.md` has no table, and its two paragraphs are the same as before this step.
7. Cumulative file list: `git ls-files` equals the list after G16 plus only the files of the new command (manifest,
   sources, tests). Existing files that may change: `README.md`, `AGENTS.md`, `docs/spec/README.md` (the table
   goes), `docs/air-sessions/05.md` (the head, the table and this part), `docs/SESSIONS.csv` (`parts` goes up by 1; 19
   when no correction commit came before), the workspace manifest and the lock file (one package more, no
   outside crate). Standing checks still hold: both trailers on every commit; no home path in any committed
   file; Hangul where check 10 allows it; `materials/SHA256SUMS` passes and nothing under `materials/` changed; both web sets stay
   byte-same; all earlier tests pass unchanged.

## 8. Not in this step

The words of the held places; loading covers, posters, clips and README pictures (G18, two commits, which run
the check again and update the lists and numbers they change); making the repository or the demo public.
