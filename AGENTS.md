# House rules for this repository

These rules hold for every step and every commit.

1. Game code, tools and checks are written in Rust. No Python, in any form. No new shell script files.
2. Browser glue is plain JavaScript. The Korean and the English web sets use the same JavaScript files, byte for byte; once the web sets exist, a check shows this.
3. Every change comes with a test or a named check, and the commit message names the checks that ran.
4. Prose, comments and commit messages are in English. Korean appears only in the Korean on-screen text files and in material files brought in unchanged.
5. No committed file, built `.wasm` files included, contains an absolute home folder path or a user name. Builds remap path prefixes from the first build on.
6. Materials (pictures, sounds, fonts) come in only through an import step that lists each file with its SHA-256 and its source. Materials are never edited in place; a changed material is a new import.
7. Every commit ends with exactly two trailers, `Tool: Air` and `Session: docs/air-sessions/05.md`, and no other trailers.
8. One step is one commit, unless the instruction says otherwise.
9. Run the repository check, `cargo run --release --locked -p repo-check -- --words FILE` with the private word list outside the repository as `FILE`, before every commit (on the staged files) and again after it (on the commit).
