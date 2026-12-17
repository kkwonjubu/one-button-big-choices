# G0 - Start the repository

Spec for the first JetBrains Air instruction in the new repository `gold-keeper-frontline-swap`
(JetBrains Air session 05). This text says what must exist after the step and how to check it.
It does not give code. Write everything yourself.

## 1. Goal

An empty folder becomes a git repository with the house rules, a README outline, a license,
the session notes files and the design specs. Nothing that runs yet.

## 2. What must exist after this step

1. A git repository in the folder `gold-keeper-frontline-swap`, on branch `main`, with one commit.
   - Set the commit author for this repository only (local config), to the name and address
     given in the instruction. Do not change global git settings.
2. `AGENTS.md` - the house rules for every later step (section 3 below, in your own words).
3. `README.md` - an outline with these headings, in this order, each with one line that says
   what will go there:
   - the title `Gold Keeper and Frontline Swap`
   - what the two games are (one short paragraph: two short booth games for a phone or a
     laptop, one button each, a scoreboard on a second screen)
   - Run it
   - Check it
   - Build the web files
   - How it was built
   - Materials
   - Licenses
4. `LICENSE` - the MIT License text, year 2026, holder line as given in the instruction.
5. `.gitignore` - ignores build output folders and editor caches. It must not ignore the
   web build folders that are committed on purpose (later steps add them).
6. `docs/air-sessions/05.md` - the notes for this session (format in section 4).
7. `docs/SESSIONS.csv` - one header row and one row for session 05 (format in section 4).
8. `docs/spec/` - `README.md` and the design specs given with this instruction, committed unchanged. Each later
   step gets its own spec (and the word table that goes with it) and commits it here in the same commit, under
   the file name given in the instruction, without a version number. A spec that is corrected later replaces
   the file of the same name, and `05.md` says so.
   The first line of `docs/spec/README.md` says: these specs were written by the project team
   as requirements; the code and prose written for this repository are written in JetBrains
   Air sessions; the specs in `docs/spec/`, the materials in `materials/` (with their license
   texts and provenance table) are brought in unchanged and are not written in those sessions.

## 3. House rules for `AGENTS.md`

Write these as short rules. Keep the meaning; the wording is yours.

- Game code, tools and checks are written in Rust. No Python. No new shell script files.
- Browser glue is plain JavaScript; the Korean and the English web sets use the same JavaScript
  files byte for byte (a check must show this once the web sets exist).
- Every change comes with a test or a named check, and the commit message says which ran.
- Prose, comments and commit messages are in English. Korean appears only in the Korean
  on-screen text files and in material files brought in unchanged.
- Committed files, including built `.wasm` files, contain no absolute home paths or user
  names. Build with path prefixes remapped from the first build on.
- Materials (pictures, sounds, fonts) come in only by an import step that lists each file
  with its SHA-256 and where it came from. Materials are never edited in place; a changed
  material is a new import.
- Every commit carries two trailers: `Tool: Air` and
  `Session: docs/air-sessions/05.md`. No other trailers.
- One step, one commit, unless the instruction says otherwise.

## 4. Session notes format

`docs/air-sessions/05.md`:
- a title line naming session 05 and the repository;
- a line saying that this session worked on another repository of the team before this one, and that no game
  source, web file or prose of that repository is opened or copied here. Only its local author settings, the
  holder line of its license and its git state (commit id, status) are read;
- one part per commit: part number, short commit id (filled in by the next part or by a
  follow-up line), what changed, which checks ran and their result.

`docs/SESSIONS.csv` columns, in this order: `session,started,tool,repository,parts`.
Row for this step: `05,<today's date>,Air,gold-keeper-frontline-swap,1`.
`started` is the day the session began its work on this repository. Later steps update `parts`. It goes up by 1
with every commit. The `parts` numbers in later specs count the design steps only; when correction commits come between them, the real number of commits is the right one.

## 5. Acceptance checks (run them and write the results in part 1 of `05.md`)

1. `git log` shows exactly one commit, with both trailers, and the local author.
2. `git ls-files` lists exactly the files in section 2, with the spec files that came with this instruction.
   One meaning holds for the file lists of all later specs: the files under `docs/spec/` that come with an
   instruction, new or replaced, are always allowed, also where the list says "plus only". The session names
   them in `05.md` and checks their SHA-256 against the instruction.
3. No committed file contains a home folder path: `/Users/`, `/home/` or `C:\Users\`,
   each followed by a letter or a digit. (The specs name the bare words; that is allowed.) Where a later spec says "no
   `/Users/` in any committed file", it means this check. In a `.wasm` file the bare word `/Users/` must not
   be there at all.
4. Outside `docs/spec/`, no committed file contains Hangul. Later specs widen this with named files. One
   meaning holds for all of them: a file that is byte-same to a file under `materials/` counts as that
   material, wherever it lies (for example in the `assets/` folder of a web set), so Hangul in it is allowed.
   (Some frame data files carry Korean note lines and are brought in unchanged.)
5. `docs/SESSIONS.csv` has 2 lines and 5 columns in each.
6. `README.md` has the 8 headings of section 2.3, in that order.

## 6. Not in this step

No game code, no Cargo project, no materials, no web files. Those come in G1 and later.
