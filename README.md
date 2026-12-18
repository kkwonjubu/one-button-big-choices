# Gold Keeper and Frontline Swap

## What the two games are

Two short booth games for a phone or a laptop. Each game is played with one button, a match lasts 45 seconds, and a scoreboard follows both games on a second screen.

| Game | What the player does | Score | Source |
|---|---|---|---|
| Gold Keeper | A scout picks up gold in an enemy camp, faster the longer it stays; one press starts the way home, and the gold counts only if the scout gets back before the hunter arrives. | The gold kept | `games/gold-keeper/` |
| Frontline Swap | Two units, BIG and SMALL, walk in a line while hits land on the one in front; one press swaps them. | The distance walked with both units standing | `games/frontline-swap/` |

Names and scores stay in the browser's storage; the games send nothing to a server.

## Run it

You need a desktop browser and Rust 1.100.0. From the top of the repository, start the booth server with the English set:

```
cargo run --release --locked -p booth-serve
```

Then open http://127.0.0.1:8080/ in the browser. The web files are committed, so nothing else is built. The first start compiles the server; here that took 1.5 s.

To play, press Space, click or tap.

- The Korean set: `cargo run --release --locked -p booth-serve -- 127.0.0.1:8080 web`.
- A day at a booth: `BOOTH.md`.
- Each game in a native window, for development: `cargo run --release --locked -p gold_keeper --bin gold_keeper` and `cargo run --release --locked -p frontline_swap --bin frontline_swap` (add `--features korean` for Korean words).
- The frames of the preview clip and the cover picture of each game, written into an empty folder: `cargo run --release --locked -p gold_keeper --bin gold_keeper_capture -- en FOLDER` and `cargo run --release --locked -p frontline_swap --bin frontline_swap_capture -- en FOLDER` (`ko` with `--features korean`); 108 and 111 frames, 2 to 3 s a run here once built.

## Check it

Run these at the top of the repository:

| What | Command | Expected |
|---|---|---|
| All tests of the workspace, English words | `cargo test --locked --workspace` | All pass; 2 are ignored, the two reference file writers below |
| All tests of the workspace, Korean words | `cargo test --locked --workspace --features gold_keeper/korean,frontline_swap/korean` | The same |
| Gold Keeper reference file | `cargo test --locked -p gold_keeper --test autoplay_reference -- --ignored write_reference_file` | Writes `games/gold-keeper/tests/data/gold_keeper_autoplay.txt` again, byte-same: SHA-256 `c35bc763e8263bfbcbd6e5629b9ef7d76bb2c82fd55f841cab258844bcfb4437` |
| Frontline Swap reference file | `cargo test --locked -p frontline_swap --test autoplay_reference -- --ignored write_reference_file` | Writes `games/frontline-swap/tests/data/frontline_swap_autoplay.txt` again, byte-same: SHA-256 `3dca7d14b357711853ee34d351a9011260e057197183109203dd57d7c5281e94` |
| The licenses pages | `cargo run --locked -p licenses-page -- check` | Both pages equal what the writer gives, and both notice files equal the toolchain's |
| The whole repository | `cargo run --release --locked -p repo-check -- --words FILE` | `16 checks: 16 ok, 0 FAIL, 0 SKIPPED` |
| The booth soak, 10 minutes | `cargo test --release --locked -p booth-serve --test soak` | The last line starts with `soak: pass` |

The reference file tests in the workspace runs compare each file with what the rules give, byte for byte.

The repository check looks at every tracked and staged file and at the whole history. `FILE` is the private word list, outside the repository; without `--words` its private words line says SKIPPED. Its line for `docs/third-party.tsv` also says SKIPPED where the crate sources or the toolchain files are not on the machine.

The default seed of Gold Keeper is 1207 and that of Frontline Swap is 2026; tests keep both fixed.

## Build the web files

This needs the `wasm32-unknown-unknown` target of Rust. From the top of the repository, each build is followed by the copy of its file into its web set (`web/` Korean, `web_en/` English):

```
RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=$HOME/.cargo/registry/src=/cargo-registry" cargo build --release --locked --target wasm32-unknown-unknown -p gold_keeper --bin gold_keeper --features korean
cp target/wasm32-unknown-unknown/release/gold_keeper.wasm web/gold-keeper/gold_keeper.wasm
RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=$HOME/.cargo/registry/src=/cargo-registry" cargo build --release --locked --target wasm32-unknown-unknown -p gold_keeper --bin gold_keeper
cp target/wasm32-unknown-unknown/release/gold_keeper.wasm web_en/gold-keeper/gold_keeper.wasm
RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=$HOME/.cargo/registry/src=/cargo-registry" cargo build --release --locked --target wasm32-unknown-unknown -p frontline_swap --bin frontline_swap --features korean
cp target/wasm32-unknown-unknown/release/frontline_swap.wasm web/frontline-swap/frontline_swap.wasm
RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=$HOME/.cargo/registry/src=/cargo-registry" cargo build --release --locked --target wasm32-unknown-unknown -p frontline_swap --bin frontline_swap
cp target/wasm32-unknown-unknown/release/frontline_swap.wasm web_en/frontline-swap/frontline_swap.wasm
```

The two path remaps keep home folder paths out of the files. The other files of the web sets are not built: they are pages and scripts kept in the repository, copies of files under `materials/`, and the files listed in `docs/third-party.tsv`.

| File | SHA-256 |
|---|---|
| `web/gold-keeper/gold_keeper.wasm` | `7289b9fbbc965eb521ab1e2b3b9a4a8cfa231753a8d653b8ce75cb8e9cecb16c` |
| `web_en/gold-keeper/gold_keeper.wasm` | `bf80995943abbc01c3ecb871f44ea7cca42310b7b399487c8eec449ebd49017b` |
| `web/frontline-swap/frontline_swap.wasm` | `36b32bdac009a36ee229f0eb128b66481ffcc9ec3fd7c0a012031b54a91ca439` |
| `web_en/frontline-swap/frontline_swap.wasm` | `e099c226877938af137e620eda7d66013ba968df20dd2e7d72cbde921045bab0` |

The same toolchain version gives the same bytes.

## How it was built

| Path | What it holds |
|---|---|
| `.gitignore` | The build folders and editor files git leaves out |
| `AGENTS.md` | The house rules for every change |
| `BOOTH.md` | The guide for the people at the booth |
| `Cargo.lock` | The exact versions of the Rust crates |
| `Cargo.toml` | The workspace and its members |
| `LICENSE` | The MIT License |
| `README.md` | This page |
| `docs/` | The design specs, the session notes and the list of third-party files |
| `games/` | The two games: rules, drawing, words, sound, tests and reference files |
| `materials/` | The pictures, sounds, font and captures, with their license texts |
| `page_words/` | The words of the browser pages, the menu and the scoreboard |
| `shared/` | The glyph sheet code both games use |
| `tools/` | The booth server, the licenses page writer and the repository check |
| `web/` | The Korean web set |
| `web_en/` | The English web set |

Brought in unchanged:

- the design specs in `docs/spec/`, written by the project team as requirements;
- the materials in `materials/`, with their license texts and provenance table in `materials/licenses/`;
- the engine's browser files `gl.js` and `audio.js` and the Rust notice file `licenses-rust-std.html`, listed in `docs/third-party.tsv`;
- the Korean word files that stand next to the sources, each byte-same to its file in `docs/spec/`:
  - Gold Keeper: `games/gold-keeper/src/words_ko.tsv`, as `docs/spec/G5_words_ko.tsv`;
  - Frontline Swap: `games/frontline-swap/src/words_ko.tsv`, as `docs/spec/G10a_words_ko.tsv`;
  - the browser pages: `page_words/words_ko.tsv`, as `docs/spec/G12_words_ko.tsv`;
  - the menu and scoreboard: `page_words/menu_board_words_ko.tsv`, as `docs/spec/G13_words_ko.tsv`;
  - the licenses page: `tools/licenses-page/src/words_ko.tsv`, as `docs/spec/G16_licenses_ko.tsv`.

The English words on the screens come from the tables of the design specs; the English word files were written out from those tables.

Every commit has one part in the session notes (`docs/air-sessions/`), with what changed and which checks ran; `docs/SESSIONS.csv` has one row for each session.

## Materials

The pictures, sounds and the font are in `materials/`, with their SHA-256 list in `materials/SHA256SUMS`; where each file came from is in `materials/licenses/provenance.tsv`. The 12 captures (clip, poster, cover per game and language; clips 258 to 395 KB, pictures 47 to 179 KB) are in `materials/captures/`.

![Gold Keeper: the scout in the camp, the hunter coming](materials/captures/en/gold-keeper.jpg)

![Frontline Swap: BIG and SMALL walking, a hit coming](materials/captures/en/frontline-swap.jpg)

The game art was made with AI image tools and image scripts; the loading covers and preview posters are screen captures of the games.

## Licenses

`LICENSE`: the MIT License, for the code and text written for this repository. It does not cover the font, the Rust crates, the engine's browser files, the pictures, the sounds, the loading covers or the preview clips; their terms are on the licenses pages.

The licenses pages: `web/licenses.html` (Korean) and `web_en/licenses.html` (English), linked from each menu page, list the pictures, sounds, font, Rust crates and browser files of the web builds with their license texts; `licenses-rust-std.html` next to each is the notice file of the Rust standard library, copied unchanged from the toolchain.

The pages are written by `tools/licenses-page` (standard library only): `cargo run --locked -p licenses-page -- write` writes both pages, and `cargo run --locked -p licenses-page -- check` checks that the committed pages equal what it would write and that both copies of the notice file equal the toolchain's.

`materials/licenses/` holds the license texts of the sound packs and the font and `provenance.tsv`, where each material file came from; `docs/third-party.tsv` lists the files of the web sets that come unchanged from elsewhere (the engine's `gl.js` and `audio.js` and the notice file of the Rust standard library), with their SHA-256 and source.

This game bundle isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
