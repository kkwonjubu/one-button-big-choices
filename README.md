# Gold Keeper and Frontline Swap

## What the two games are

Two short booth games for a phone or a laptop. Each game is played with one button, and a scoreboard runs on a second screen.

## Run it

How to start the games and the scoreboard on a local machine.

Gold Keeper in a window, with English words (Space, a left click or a touch is the one button): `cargo run --release --offline --locked -p gold_keeper --bin gold_keeper`.

The same with Korean words: add `--features korean`, as in `cargo run --release --offline --locked -p gold_keeper --bin gold_keeper --features korean`.

## Check it

Run `cargo test --offline --locked` at the top of the repository. It runs the rules tests of Gold Keeper, including the acceptance checks of `docs/spec/G2_gold_keeper_rules.md`. The default seed of Gold Keeper is 1207; a test keeps it fixed. The autoplay reference file `games/gold-keeper/tests/data/gold_keeper_autoplay.txt` (SHA-256 `c35bc763e8263bfbcbd6e5629b9ef7d76bb2c82fd55f841cab258844bcfb4437`) holds the results of the six autoplayers for seeds 1207 and 4242, and a test must produce it byte for byte; only this command writes it: `cargo test --offline --locked -p gold_keeper --test autoplay_reference -- --ignored write_reference_file`.

## Build the web files

The build lines that make the web files for the Korean and the English sets.

## How it was built

How the code and prose were written in JetBrains Air sessions, with links to the session notes.

## Materials

The pictures, sounds and the font are in `materials/`, with their SHA-256 list in `materials/SHA256SUMS` and where each came from in `materials/licenses/provenance.tsv`. The game art was made with AI image tools and image scripts; the loading covers and preview posters are screen captures of the games.

## Licenses

The license of this repository and the licenses of the materials and outside crates.
