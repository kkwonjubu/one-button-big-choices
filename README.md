# Gold Keeper and Frontline Swap

## What the two games are

Two short booth games for a phone or a laptop. Each game is played with one button, and a scoreboard runs on a second screen.

## Run it

How to start the games and the scoreboard on a local machine.

Gold Keeper in a window, with English words (Space, a left click or a touch is the one button): `cargo run --release --offline --locked -p gold_keeper --bin gold_keeper`.

The same with Korean words: add `--features korean`, as in `cargo run --release --offline --locked -p gold_keeper --bin gold_keeper --features korean`.

Frontline Swap in a window, with English words, pictures and sound (Space, a left click or a touch is the one button; after the first match a name keypad and the BEST 3 box, with the scores kept for the run only): `cargo run --release --offline --locked -p frontline_swap --bin frontline_swap`.

Frontline Swap with Korean words: add `--features korean`, as in `cargo run --release --offline --locked -p frontline_swap --bin frontline_swap --features korean`.

Play in the browser: serve the `web/` folder with any static file server and open `gold-keeper/` or `frontline-swap/` there (the pages load `../shared/`; each game with Korean words; the scores stay in the browser, under the keys `gold-keeper.v1.board` and `frontline-swap.v1.board`). The `.wasm` of Frontline Swap is built as the Gold Keeper one below, with `-p frontline_swap --bin frontline_swap --features korean`, and copied to `web/frontline-swap/frontline_swap.wasm`.

On the two web pages, the GAMES button (or Esc) goes back to the menu page `../index.html`, 20 s without input outside a match goes back there too and forgets the name, and a name typed in one game (under the key `booth.v1.name`) is used by the other until then.

Both pages show a loading cover with progress until the game is ready, and a help screen with a Reload button when a file or the game fails; their browser files (the new `shell.js`, the engine's `gl.js` and `audio.js`, `sound_wake.js`, `local_store.js` and `booth.js`) are one shared set in `web/shared/`, so serve the whole `web/` folder.

The menu page `web/index.html` picks one of the two games and shows the best scores of each, and the scoreboard page `web/board.html` follows both boards on a second screen; its staff page, at `board.html#admin`, saves all rows as a file, deletes rows and ends the current player.

The same pages in English: serve the `web_en/` folder instead and open it the same way. It holds the same files at the same places, with English words and the English `.wasm` files, and never points to `web/`. Both sets use the same storage keys, so served from one address they share the boards and the name.

At a booth, serve a set with the booth server `tools/booth-serve` (standard library only, no internet): `BOOTH.md` tells the people at the booth how to start it, which pages to open, what to do when a game stops and how to save the day's scores.

## Check it

Run `cargo test --offline --locked` at the top of the repository. It runs the tests of the whole workspace: Gold Keeper, the glyph sheets and Frontline Swap.

Gold Keeper: the rules tests, including the acceptance checks of `docs/spec/G2_gold_keeper_rules.md`. The default seed of Gold Keeper is 1207; a test keeps it fixed. The autoplay reference file `games/gold-keeper/tests/data/gold_keeper_autoplay.txt` (SHA-256 `c35bc763e8263bfbcbd6e5629b9ef7d76bb2c82fd55f841cab258844bcfb4437`) holds the results of the six autoplayers for seeds 1207 and 4242, and a test must produce it byte for byte; only this command writes it: `cargo test --offline --locked -p gold_keeper --test autoplay_reference -- --ignored write_reference_file`.

Frontline Swap: `cargo test --offline --locked -p frontline_swap` runs its rules tests, including the acceptance checks of `docs/spec/G7_frontline_swap_rules.md`. The default seed of Frontline Swap is 2026; a test keeps it fixed. The autoplay reference file `games/frontline-swap/tests/data/frontline_swap_autoplay.txt` (SHA-256 `3dca7d14b357711853ee34d351a9011260e057197183109203dd57d7c5281e94`) holds the results of the five autoplayers for seeds 2026 and 4242 and their totals over seeds 1 to 500, and a test must produce it byte for byte; only this command writes it: `cargo test --offline --locked -p frontline_swap --test autoplay_reference -- --ignored write_reference_file`.

Booth server: `cargo test --offline --locked -p booth-serve` runs its tests (types, paths, ranges, real requests on both web sets, the lines of its window). The ten-minute booth soak, three clients on the release build, is not part of the normal run and is asked for by name: `cargo test --release --offline --locked -p booth-serve --test soak`.

## Build the web files

The build lines that make the web files for the Korean and the English sets.

Gold Keeper for the Korean set, from the top of the repository (the `wasm32-unknown-unknown` target must be installed):

`RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=$HOME/.cargo/registry/src=/cargo-registry" cargo build --release --offline --locked --target wasm32-unknown-unknown -p gold_keeper --bin gold_keeper --features korean`

Then copy `target/wasm32-unknown-unknown/release/gold_keeper.wasm` to `web/gold-keeper/gold_keeper.wasm`. The two path remaps keep home folder paths out of the file, and two clean builds give the same bytes. The other files of `web/gold-keeper/` are not built: `assets/` holds byte-same copies of files under `materials/`. The engine's loader files `gl.js` and `audio.js` in `web/shared/` are not built either, but copied unchanged (see `docs/third-party.tsv`).

For the English set, build the same way without `--features korean`:

`RUSTFLAGS="-Clink-arg=--allow-undefined --remap-path-prefix=$HOME=/build --remap-path-prefix=$HOME/.cargo/registry/src=/cargo-registry" cargo build --release --offline --locked --target wasm32-unknown-unknown -p gold_keeper --bin gold_keeper`

Then copy `target/wasm32-unknown-unknown/release/gold_keeper.wasm` to `web_en/gold-keeper/gold_keeper.wasm`. Frontline Swap is built the same way with `-p frontline_swap --bin frontline_swap` and copied to `web_en/frontline-swap/frontline_swap.wasm` (with `--features korean`, to `web/frontline-swap/frontline_swap.wasm`). All other files of `web_en/` are the same as in `web/`, apart from the words and `lang` of the four pages.

## How it was built

How the code and prose were written in JetBrains Air sessions, with links to the session notes.

## Materials

The pictures, sounds and the font are in `materials/`, with their SHA-256 list in `materials/SHA256SUMS` and where each came from in `materials/licenses/provenance.tsv`. The game art was made with AI image tools and image scripts; the loading covers and preview posters are screen captures of the games.

## Licenses

The license of this repository and the licenses of the materials and outside crates.

`LICENSE`: the MIT License, for the code and text written for this repository. It does not cover the materials, the Rust crates or the engine's browser files.

The licenses pages: `web/licenses.html` (Korean) and `web_en/licenses.html` (English), linked from each menu page, list the pictures, sounds, font, Rust crates and browser files of the web builds with their license texts; `licenses-rust-std.html` next to each is the notice file of the Rust standard library, copied unchanged from the toolchain.

The pages are written by `tools/licenses-page` (standard library only): `cargo run --offline --locked -p licenses-page -- write` writes both pages, and `cargo run --offline --locked -p licenses-page -- check` checks that the committed pages equal what it would write and that both copies of the notice file equal the toolchain's.

`materials/licenses/` holds the license texts of the sound packs and the font and `provenance.tsv`, where each material file came from; `docs/third-party.tsv` lists the files of the web sets that come unchanged from elsewhere (the engine's `gl.js` and `audio.js` and the notice file of the Rust standard library), with their SHA-256 and source.
