# One Button, Big Choices: Gold and Gone & Frontline Swap

## What the two games are

Two short one-button games for the computer at a Cloud9 booth. A match lasts 45 seconds, and a second screen shows the scores. Each press is a choice: stay for more gold or leave, and who stands in front. They are a hackathon entry, not affiliated with Cloud9 or JetBrains.

| Gold and Gone | Frontline Swap |
|---|---|
| ![A scout with a sack of gold, +58 above; a hunter with a lantern walks up from the right](materials/captures/en/gold-keeper_cover.jpg) | ![SMALL in front, BIG behind, a health bar over each; a hunter is close, its hit marked -38](materials/captures/en/frontline-swap_cover.jpg) |

| Game | What the player does | Score | Source |
|---|---|---|---|
| Gold and Gone | A scout picks up gold in an enemy camp, faster the longer it stays; one press starts the way home, and the gold counts only if the scout gets back before the hunter arrives. | The gold kept | `games/gold-keeper/` (its old name) |
| Frontline Swap | Two units, BIG and SMALL, walk in a line while hits land on the one in front; one press swaps them. | The distance walked with both units standing | `games/frontline-swap/` |

Names and scores stay in the browser's storage; the games send nothing to a server.

### What was made in JetBrains Air

Every commit in this repository was made in a JetBrains Air session.

| What was made | What was done in JetBrains Air | Evidence (parts are those of the session notes) |
|---|---|---|
| The two games | The code of both games, written again in Air after our earlier version: the rules as a plain Rust library, scripted players that test them, the drawing, the sound code and the browser builds | `games/`, `shared/`; parts 3 to 13, 22, 25, 28, 31 to 36, 40, 41, 42, 44 to 46 and 52 |
| The session notes | One part for each commit: what came in, what changed, the checks that ran and their results | [`docs/air-sessions/05.md`](docs/air-sessions/05.md); one row for each session in `docs/SESSIONS.csv`; the `Tool: Air` line of every commit message |
| The booth pages | The way from game to game, the loading and help screens, the menu, the scoreboard and the English set | `web/`, `web_en/`, `page_words/`; parts 14 to 17, 38, 39, 41, 48, 49, 51 and 52 |
| The booth server | A server for the booth computer with no outside crate, its 10-minute soak and the staff guide | `tools/booth-serve/`, `BOOTH.md`; parts 18, 19, 24, 38, 39, 43 and 54 |
| The licenses pages and the repository check | A program that writes the licenses pages, and one command with 16 checks on the files and the history | `tools/licenses-page/`, `tools/repo-check/`; parts 19 to 21, 24, 26, 27, 43, 44 and 52 |

### Made for a booth

| At a booth | What is here for it | Where to see it (parts are those of the session notes) |
|---|---|---|
| People wait in line | A match takes 45 seconds, and a second monitor shows today's best score, the one to beat. | `web_en/board.html`; parts 3, 9, 16 and 17 |
| Nobody has time to explain the rules | Each card on the menu plays a short clip of its game, with one line that says when to press. | `web_en/index.html`; parts 16, 17 and 23 |
| There may be no internet | Once the server is built, the booth computer serves every page and file itself. | `tools/booth-serve/`, `BOOTH.md`; part 18 |
| One player leaves, the next one comes | After 20 seconds without input between matches, the game forgets the name and goes back to the menu; the scores stay. | `games/gold-keeper/tests/booth.rs`, `games/frontline-swap/tests/booth.rs`; part 14 |
| A game crashes | The page tries to start it again after 5 seconds, at most 3 times in 2 minutes; scores already on the board stay. | `web/shared/shell.js`; part 15 |

## Run it

You need a desktop browser and Rust 1.100.0. From the top of the repository, start the booth server with the English set:

```
cargo run --release --locked -p booth-serve
```

Then open http://127.0.0.1:8080/ in a browser on the same computer; phones cannot reach it. To play, press Space, click or tap. The web files are committed; only the server is compiled. Ctrl+C stops it.

- The Korean set: `cargo run --release --locked -p booth-serve -- 127.0.0.1:8080 web`.
- A day at a booth: `BOOTH.md`.
- Each game in a native window, for development: `cargo run --release --locked -p gold_keeper --bin gold_keeper` and `cargo run --release --locked -p frontline_swap --bin frontline_swap` (add `--features korean` for Korean words).

## Check it

Run these at the top of the repository:

| What | Command | Expected |
|---|---|---|
| All tests of the workspace, English words | `cargo test --locked --workspace` | All pass; 2 are ignored, the two reference file writers below |
| All tests of the workspace, Korean words | `cargo test --locked --workspace --features gold_keeper/korean,frontline_swap/korean` | The same |
| Gold and Gone reference file | `cargo test --locked -p gold_keeper --test autoplay_reference -- --ignored write_reference_file` | Writes `games/gold-keeper/tests/data/gold_keeper_autoplay.txt` again, byte-same: SHA-256 `c35bc763e8263bfbcbd6e5629b9ef7d76bb2c82fd55f841cab258844bcfb4437` |
| Frontline Swap reference file | `cargo test --locked -p frontline_swap --test autoplay_reference -- --ignored write_reference_file` | Writes `games/frontline-swap/tests/data/frontline_swap_autoplay.txt` again, byte-same: SHA-256 `faf7b47099330089a05046917595c90244aa261d90d955561f895c8ba6e3ea10` |
| The default seed of Frontline Swap | `cargo test --locked -p frontline_swap --test rules seed_rule -- --nocapture` | The rule gives 2287. This match was picked from 10,000: in it a scripted player that does nothing after the start walks 38.1% as far as one that plans its swaps. Over seeds 1 to 500 it is 68.6% |
| The licenses pages | `cargo run --locked -p licenses-page -- check` | Both pages equal what the writer gives, and both notice files equal the toolchain's |
| The whole repository | `cargo run --release --locked -p repo-check -- --words FILE` | `16 checks: 16 ok, 0 FAIL, 0 SKIPPED` |
| The same, without the private word list | `cargo run --release --locked -p repo-check` | `0 FAIL, 1 SKIPPED`; `0 FAIL, 2 SKIPPED` (the second is the line for `docs/third-party.tsv`) where the crate sources or the toolchain files are not on the machine |
| The booth soak, 10 minutes | `cargo test --release --locked -p booth-serve --test soak` | The last line starts with `soak: pass` |

The reference file tests in the workspace runs compare each file with what the rules give, byte for byte. The default seed of Gold and Gone is 1207 and that of Frontline Swap is 2287; tests keep both fixed. The repository check looks at every tracked and staged file and at the whole history. `FILE` is the private word list, outside the repository; without `--words` its private words line says SKIPPED.

## Build the web files

This needs the `wasm32-unknown-unknown` target of Rust. From the top of the repository, each build is followed by the copy of its file into its web set (`web/` Korean, `web_en/` English):

```
RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}/registry/src=/cargo-registry" cargo build --release --locked --target wasm32-unknown-unknown -p gold_keeper --bin gold_keeper --features korean
cp target/wasm32-unknown-unknown/release/gold_keeper.wasm web/gold-and-gone/gold_and_gone.wasm
RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}/registry/src=/cargo-registry" cargo build --release --locked --target wasm32-unknown-unknown -p gold_keeper --bin gold_keeper
cp target/wasm32-unknown-unknown/release/gold_keeper.wasm web_en/gold-and-gone/gold_and_gone.wasm
RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}/registry/src=/cargo-registry" cargo build --release --locked --target wasm32-unknown-unknown -p frontline_swap --bin frontline_swap --features korean
cp target/wasm32-unknown-unknown/release/frontline_swap.wasm web/frontline-swap/frontline_swap.wasm
RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}/registry/src=/cargo-registry" cargo build --release --locked --target wasm32-unknown-unknown -p frontline_swap --bin frontline_swap
cp target/wasm32-unknown-unknown/release/frontline_swap.wasm web_en/frontline-swap/frontline_swap.wasm
```

The two path remaps keep home folder paths out of the files. The other files of the web sets are not built: they are pages and scripts kept in the repository, copies of files under `materials/`, and the files listed in `docs/third-party.tsv`. On a Mac with Apple silicon, the same toolchain version gives the same bytes in any folder.

| File | SHA-256 |
|---|---|
| `web/gold-and-gone/gold_and_gone.wasm` | `2233178dbf6f175d1624b942982e20fcec418710751751ac6ca3080b4fa38bc0` |
| `web_en/gold-and-gone/gold_and_gone.wasm` | `e01c467cc4ec45a5e218a022d4cb8c4ba939a5f33126f0eb6b0a1f31bb0c31c1` |
| `web/frontline-swap/frontline_swap.wasm` | `fff88af389446915a30923fb56f7cd05460324e70f75cdecdcae2b3db3156f97` |
| `web_en/frontline-swap/frontline_swap.wasm` | `bc52a28003b14a7a284a9aaddcb711c04b5c2b45503c7f39404f47b621b506fb` |

## How it was built

| Path | What it holds |
|---|---|
| `.gitignore` | The build folders and editor files git leaves out |
| `.idea/` | The project files the IDE made for this folder |
| `AGENTS.md` | The house rules for every change |
| `AI_SHOWCASE.md` | How an AI agent in JetBrains Air wrote the code: one step, three moments |
| `BOOTH.md` | The guide for the people at the booth |
| `Cargo.lock` | The exact versions of the Rust crates |
| `Cargo.toml` | The workspace and its members |
| `LICENSE` | The MIT License |
| `README.md` | This page |
| `docs/` | The design specs, the session notes, the list of third-party files and a picture of JetBrains Air |
| `games/` | The two games: rules, drawing, words, sound, tests and reference files |
| `materials/` | The pictures, sounds, font and captures, with their license texts |
| `page_words/` | The words of the browser pages, the menu and the scoreboard |
| `shared/` | The glyph sheet code both games use |
| `tools/` | The booth server, the licenses page writer and the repository check |
| `web/` | The Korean web set |
| `web_en/` | The English web set |

The code, tests, pages and session notes were written in JetBrains Air sessions.

Brought in unchanged:

- the design specs in `docs/spec/`, written as requirements with AI agents outside JetBrains Air;
- the materials in `materials/`, with their license texts and provenance table in `materials/licenses/`;
- the engine's browser files `gl.js` and `audio.js` and the Rust notice file `licenses-rust-std.html`, listed in `docs/third-party.tsv`;
- the Korean word files that stand next to the sources, each byte-same to its file in `docs/spec/`:
  - Gold and Gone: `games/gold-keeper/src/words_ko.tsv`, as `docs/spec/G5_words_ko.tsv`;
  - Frontline Swap: `games/frontline-swap/src/words_ko.tsv`, as `docs/spec/G10a_words_ko.tsv`;
  - the browser pages: `page_words/words_ko.tsv`, as `docs/spec/G12_words_ko.tsv`;
  - the menu and scoreboard: `page_words/menu_board_words_ko.tsv`, as `docs/spec/G13_words_ko.tsv`;
  - the licenses page: `tools/licenses-page/src/words_ko.tsv`, as `docs/spec/G16_licenses_ko.tsv`.

The English words on the screens come from the tables of the design specs; the English word files were written out from those tables.

The rules, the screens and most of the words on them follow our earlier public version of the two games, made with AI agents, mostly outside JetBrains tools, in December 2026 during this hackathon; the font, 25 of 26 game pictures and 5 of 9 sounds are the same files.

## Materials

The game pictures, sounds and font are in `materials/`, with their SHA-256 list in `materials/SHA256SUMS`; where each file came from is in `materials/licenses/provenance.tsv`. The 12 captures (clip, poster, cover per game and language) are in `materials/captures/`. The preview clip frames and the cover picture of each game, written into an empty folder: `cargo run --release --locked -p gold_keeper --bin gold_keeper_capture -- en FOLDER` and `cargo run --release --locked -p frontline_swap --bin frontline_swap_capture -- en FOLDER` (`ko` with `--features korean`).

The game art was made with AI image tools and image scripts; the loading covers and preview posters are screen captures of the games.

## Licenses

`LICENSE`: the MIT License, for the code and text written for this repository. It does not cover the font, the Rust crates, the engine's browser files, the pictures, the sounds, the loading covers or the preview clips; terms: the licenses pages; the Air picture: `AI_SHOWCASE.md`.

The licenses pages: `web/licenses.html` (Korean) and `web_en/licenses.html` (English), linked from each menu page, list the pictures, sounds, font, Rust crates and browser files of the web builds with their license texts; `licenses-rust-std.html` next to each is the notice file of the Rust standard library, copied unchanged from the toolchain. The pages are written by `tools/licenses-page` (standard library only): `cargo run --locked -p licenses-page -- write` writes both; the command that checks them is under "Check it". `materials/licenses/` holds the license texts of the sound packs and the font; `docs/third-party.tsv` lists the files of the web sets that come unchanged from elsewhere, with their SHA-256 and source.

This game bundle isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.

[JetBrains](https://www.jetbrains.com/) and JetBrains Air are trademarks of JetBrains s.r.o.
