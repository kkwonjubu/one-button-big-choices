# G16 - Licenses: two pages, Korean and English

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G15.
This step adds one licenses page to each web set. The pages are built from files that are
already in the repository and from the crate packages of the locked build, so nothing on them is
typed twice. No code is given; names are yours.

## 1. The pages and what writes them

- `web/licenses.html` (Korean set, `lang="ko"`) and `web_en/licenses.html` (English set,
  `lang="en"`). If G14 gave the English set another folder name, use that one.
- A small Rust command in this repository writes both pages. It uses no outside crate. It has two
  modes: write the pages, and check that the committed pages equal what it would write. The README
  names both.
- Sources, and nothing else:
  - the words of section 3 (English) and `G16_licenses_ko.tsv` (Korean);
  - `materials/licenses/provenance.tsv` and the three license texts next to it (G1);
  - `docs/third-party.tsv` (G6);
  - the crate list of the locked build and the crate packages in the cargo registry (section 4);
  - the notice file of the Rust toolchain (section 5).
- Same sources -> same bytes. No date, no machine name and no home path on the pages.
- Look: one column at most 860 px wide, background `#14161c`, light text, tables with thin lines,
  license texts in `<pre>` blocks that wrap. Every license text sits in a `<details>` block whose
  summary names the package, its version and the file name. On a phone 360 px wide, wide tables scroll
  inside their own box and the page itself does not scroll sideways.
- Page text uses the system fonts of the device, with Korean ones named in the list, and the `<pre>` blocks a
  system monospace font. The pages do not load the game font (it holds just the letters of the games).
- No JavaScript, no outside files, no outside links. The only links are `back` (to `./`) and
  `std_link` (section 5).
- The head of both pages has the same empty icon line (`data:,`) as the other pages of the set (G12, G13),
  so that the browser asks the server for no icon and the booth server (G15) writes no 404 line for one.

## 2. Order of the page

1. `back`, `title`, `intro`, `mit`.
2. The Riot Games notice, this English text letter for letter on both pages (one line, marked
   `lang="en"` on the Korean page, where `riot_ko` follows it):

```
This game bundle isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
```

3. `air_line` - a held place. Its text is `HOLD` in both word files. While it is `HOLD`, the writer
   leaves the line out, and neither page says anything about how the code was made. A later
   instruction gives the exact words. Do not fill it in yourself.
4. `h_art`: first this line, letter for letter on both pages (marked `lang="en"` on the Korean page,
   where `art_ko` follows it):

```
The game art was made with AI image tools and image scripts; the loading covers and preview posters are screen captures of the games.
```

   then `art_groups`, `art_c2pa`, `art_caps`, `art_riot`, a table of the rows of kind `picture` and
   `frame sheet` of `provenance.tsv` (columns path, made_with, license, as they stand in the file), and
   `art_data` for the rows of kind `frame data`. Rows of kind `screen capture` (none yet; G18 brings
   them) get no table: `art_caps` speaks for all of them. A kind that this spec does not name makes the
   writer fail, so that no file is left out unseen.
5. `h_sound`: `sound_1`, `sound_wind`, `sound_credit`, a table of the sound rows, the two sound pack
   license texts.
6. `h_font`: `font_noto`, `font_proggy`, the font license text.
7. `h_crates`: `crates_1`, the crate table, `crates_nofile`, `crates_full`, the texts; then `std_1`
   and `std_link` (section 5).
8. `h_browser`: `loader_1`, a table of the engine loader rows of `docs/third-party.tsv` (file name,
   source crate and version, license; a file that is in both sets is one row and counts once),
   `loader_own` and `loader_swap` (it is true of the shell file of G12 section 4).

## 3. Words

`key<TAB>text` files in the form of G5. The English file is written from this table. The Korean file
is `docs/spec/G16_licenses_ko.tsv`, given with this spec and put next to the writer's source byte for
byte; the Korean words of this page come from no other place. Both files have the same keys in
the same order. `-` as a text means that the page of that language does not show the key.

| Key | English |
|---|---|
| title | Licenses |
| back | Back to start |
| intro | Gold Keeper and Frontline Swap are unofficial games. This page lists what is in the two web builds. |
| mit | The code and text written for this repository are under the MIT License (LICENSE in the repository). That license does not cover the font, the Rust crates, the engine's browser files, the pictures, the sounds, the loading covers or the preview clips; their terms are below. |
| riot_ko | - |
| air_line | HOLD |
| h_art | 1. Art |
| art_ko | - |
| art_groups | The pictures were made with AI image tools and image scripts, in three groups: a Higgsfield 2D output (OpenAI GPT Image 2.6), processed; frames rendered with Blender (bpy) scripts from 3D models made with Hyper3D Rodin 2.5 via Higgsfield; and images made with Blender (bpy) scripts and ImageMagick commands. The table names the way for each file. |
| art_c2pa | The first Higgsfield output behind {bg} and {wall} carries provenance metadata (C2PA); the widened output that Higgsfield made from it, as kept in our working files, and these two files carry none. |
| art_caps | The loading covers, the preview posters and the preview clips (no sound) are screen captures of the two games; they are not new pictures. |
| art_riot | No Riot Games names, art, sounds or other assets are used in the games. |
| art_data | {count} frame data files (.txt) hold numbers taken from the 3D renders of the frame sheet of the same name. |
| th_path | File (path in the repository) |
| th_made | Made with |
| th_license | License |
| h_sound | 2. Sound |
| sound_1 | The sounds come from two Kenney packs, Impact Sounds (1.0) and RPG Audio, both CC0 1.0. Two files are unchanged; the others were processed with ffmpeg. |
| sound_wind | The wind sound of Gold Keeper is not from Kenney. It was generated in software (ffmpeg pink noise). |
| sound_credit | CC0 does not ask for credit. We credit Kenney here and keep the two license texts unchanged below. |
| h_font | 3. Fonts |
| font_noto | On-screen text uses Noto Sans CJK KR Medium (2.004) under the SIL Open Font License 1.1. Copyright 2014-2021 Adobe (http://www.adobe.com/). Noto is a trademark of Google Inc. The file {font} holds just the characters the games use, so it is a modified version. The license text is below, unchanged. |
| font_proggy | The macroquad engine carries a built-in font, ProggyClean: Copyright (c) 2004, 2005 Tristan Grimmer, MIT License. It can show before the font file has loaded, or if that file does not load. The engine package has no license text for it; the terms are as given in the Dear ImGui and Qt notices for ProggyClean.ttf, and the MIT terms are in section 4. |
| h_crates | 4. Rust crates in the web builds |
| crates_1 | Both games are Rust compiled to WebAssembly with the macroquad engine. The table lists every crate in the two builds ({count} rows). Where a crate offers a choice of licenses we use MIT; a crate that offers one license is used under that one. |
| th_crate | Crate |
| th_version | Version |
| th_offers | License (Cargo.toml) |
| th_used | Used |
| crates_nofile | These packages have no license file: {names}. Their Cargo.toml states the license in the table. The MIT text of macroquad and miniquad, by the same author, is below. |
| crates_full | Full license texts (unchanged) |
| std_1 | The builds also hold parts of the Rust standard library ({version}) and of the crates it is built with. The notice file that comes with it is kept here unchanged: |
| std_link | Rust standard library notices |
| h_browser | 5. Browser files |
| loader_1 | {count} browser files come with the engine packages and are unchanged: |
| th_from | From |
| loader_own | The other JavaScript files were written for this repository and are under its MIT License. |
| loader_swap | While a page runs, the loading script puts its own function in place of the file loading function of the engine's browser file; the file itself is unchanged. |

- `{bg}` is `materials/gold-keeper/art/bg.png`, `{wall}` is
  `materials/frontline-swap/art/bg8_wall.png`, `{font}` is `materials/font/c9_ko_subset.otf`.
  `{count}`, `{names}` and `{version}` are worked out by the writer, never typed.
- Tool and model names appear on these two pages, in the writer's word files and under
  `materials/licenses/` and `docs/spec/` only (G1 section 5).

## 4. Crate list and license texts

- The list is what cargo reports for both games from the committed lock file, target
  `wasm32-unknown-unknown`, normal dependencies, with the same options as the web builds; the two
  lists joined, each name and version once, without this repository's own crates, sorted by name and
  then version. A crate with two versions has two rows.
- "Used": MIT if the crate offers it; if it offers one license, that one. If neither fits, stop and
  write the crate and its license line in `05.md`; do not choose.
- Texts, from the package folder of the exact locked version in the cargo registry: the root license
  file of the license used, and every file under a root `licenses/` folder of the package (notices
  for code carried inside it; `fontdue` has such a folder). Test and example folders are left out.
- A package with no root license file goes into `crates_nofile`. If such a package is not by the author
  of macroquad and miniquad, stop and write it in `05.md`.
- A text goes on the page as it is: the escapes for `&`, `<` and `>` and LF line ends are the only
  changes allowed. Never retype one, shorten one or join two that look alike.

## 5. Rust standard library

- The compiled games hold code of the standard library and of crates it is built with (for
  example its memory allocator), and cargo does not list those. The toolchain ships a notice file for
  them: `share/doc/rust/COPYRIGHT-library.html` in the folder of the toolchain that builds the
  `.wasm` files.
- Put it in both web sets as `licenses-rust-std.html`, byte-same, with one row each in
  `docs/third-party.tsv` (path, SHA-256, toolchain and exact version, path inside the toolchain,
  `Apache-2.0 OR MIT, others named inside`). `std_link` points to it. It is about 1.5 MB and opens
  only from that link; the games and the menu do not load it.
- If the toolchain has no such file, stop and write that in `05.md`; do not take it from elsewhere.

## 6. Mail addresses in license texts

Some web hosts rewrite mail addresses inside a page, which would change a license text. So each
`<pre>` block whose text holds a mail address has a comment right before it and one right after it:
`<!--email_off-->` and `<!--/email_off-->`. The text inside stays unchanged. Blocks without an
address get no comment. The file of section 5 stays byte-same and so gets none; a host that rewrites
addresses may change how that one file is served, not the file in the repository.

## 7. Links to the pages

- The game menu page of each set (G13, G14) has one link to its own `licenses.html`; add it if it is
  not there, with the `title` word as its text.
- README "Licenses": one line for `LICENSE`, one for the two pages, one for the write and check
  commands, one for `materials/licenses/` and `docs/third-party.tsv`.

## 8. Acceptance checks (write the results in this part of `05.md`)

1. Check mode passes on the committed pages, and fails when one letter of a page is changed in a
   temporary duplicate (show this once in the test log).
2. Every license text on both pages, taken out of its `<pre>` block with the escapes undone, equals
   its source file: crate texts against the registry, the sound and font texts against
   `materials/licenses/`. `05.md` gives the number of texts compared.
3. No crate is missing: the table equals cargo's list of section 4, and every row has its text or
   is named in `crates_nofile`. Name the packages without a file.
4. Cross-check from the other side: each `name-version` of a package that shows in the text strings of
   the two sets' `.wasm` files is in the crate table or in `licenses-rust-std.html`. List any that is
   in neither; there must be none.
5. Both `licenses-rust-std.html` files are byte-same to the toolchain file, and the toolchain version in
   `std_1` is the one that built the committed `.wasm` files.
6. The Riot Games notice and the art line are on both pages letter for letter, once each. The art
   line equals the one in `README.md`.
7. `HOLD` is on neither page, and neither page has a `{` left from a placeholder in its own words.
8. Mail address comments: on each page the number of opening comments, of closing comments and of `<pre>`
   blocks with a mail address are the same. Give the number in `05.md`.
9. Every row of `provenance.tsv` is covered once: by the picture table, the sound table, the count in
   `art_data`, the font, or (kind `screen capture`) `art_caps`. The test works out the number of rows; none
   is written in it. A made-up row of an unknown kind makes the writer fail.
10. Both word files have the same keys in the same order; `G16_licenses_ko.tsv` next to the source is
    byte-same to the one in `docs/spec/`.
11. Headless browser check on a machine other than the main server, not committed: both pages and
    `licenses-rust-std.html` open with no console errors and no request to another site (that file has
    links to other sites, but loads nothing by itself); at 360 px wide the two pages do not scroll sideways;
    `back` and `std_link` work.
    Through the booth server of G15 as well: both `licenses.html` pages opened in a new browser profile
    leave no 404 line in the server window, a request for an icon included. `licenses-rust-std.html`, opened
    the same way, is a byte-same duplicate of the toolchain file and cannot take the icon line: it may leave
    one 404 line for `/favicon.ico` and no other 404 line. `05.md` gives the server window lines of that
    opening as they are.
12. Cumulative file list: `git ls-files` equals the list after G15 plus only `licenses.html` and
    `licenses-rust-std.html` in each web set, the writer's source files, its two word files and its
    tests, and `docs/spec/G16_licenses_ko.tsv` if not already in `docs/spec/`. Existing files that
    may change: the two menu pages (the link), `docs/third-party.tsv` (two rows), `README.md`,
    `BOOTH.md` (section 7, one line only: one 404 line for `/favicon.ico` when the license page of the Rust
    standard library is opened does not count, because that page is a byte-same duplicate of the toolchain
    file and takes no icon line),
    `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv` (`parts` goes up by 1; 18 when
    no correction commit came before), the workspace manifest and the lock file (this repository's own new crate only). Standing checks still hold:
    both trailers on every commit; no home path in any committed file (G0 check 3); Hangul only where the
    earlier checks allow it, plus `web/licenses.html` and the Korean word file of this step;
    `materials/SHA256SUMS` passes and nothing under `materials/` changed; the game `.wasm` files stay
    byte-same; the G3 and G7 reference tests pass unchanged.

## 9. Differences from the public pages

- The Rust standard library notices are new here: the public pages list only what cargo reports.
- The section on the native test build is gone: this repository hands out no native game build.
- File tables come from the provenance table; the public pages described the files in prose.

## 10. Not in this step

The words of `air_line`; the loading covers, posters and clips (G18 adds them; the art line and
`art_caps` already cover them); the last pass over README and session notes (G17).
