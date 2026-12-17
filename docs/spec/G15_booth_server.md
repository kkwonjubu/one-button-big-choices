# G15 - Booth server and booth guide

Spec for a JetBrains Air instruction in `gold-keeper-frontline-swap` (session 05), after G14.
This step makes a small program that serves the web sets from the booth computer without the
internet, and `BOOTH.md`, the guide for the people at the booth. It says what the program must
do and how to check it. No code is given; names inside the code are yours.

## 1. The program

- A new member of the Cargo workspace in `tools/booth-serve/`, program name `booth-serve`.
  Standard library only: no outside crate. It is a tool for the booth computer and is never part
  of a web build.
- Two optional arguments, in this order: the address to listen on (default `127.0.0.1:8080`) and
  the folder to serve (default: the English web set of this repository, found whatever folder
  the program is started from).
- Start: if the folder has no `index.html`, print one line that names the folder to standard
  error and end with exit code 2. If the address cannot be used (for example another program has
  it), print one line that names the address and the reason to standard error and end with exit
  code 1. Otherwise print one line with the folder and the full `http://.../` address, then
  serve until the window is closed.
- It only gives out files. It never writes to the folder and never sends anything anywhere else.

## 2. Which file an address means

- Cut the address path at the first `?` or `#`. If what is left is empty or ends with `/`, add
  `index.html`. So `/` is the menu page and `/gold-keeper/` is the game page. A folder name
  without the last `/` is not a file and gets 404.
- Refuse the path, with 404, when any part between two `/` is empty, starts with a dot (this
  covers `..` and hidden files), or holds a backslash, a `%` or a `:`. A `:` matters on Windows,
  where a part such as `C:` would leave the folder. There is no percent decoding: no file name in
  the web sets needs it.
- A path that is refused and a file that does not exist give the same answer: 404, empty body.

## 3. Answers

- Methods: GET and HEAD. Any other method gets 405, an empty body and the header
  `Allow: GET, HEAD`. HEAD gets the same status and headers as a GET without a range, and no body.
- Content type by file extension, upper or lower case:

| Extension | Content type |
|---|---|
| html, htm | `text/html; charset=utf-8` |
| js | `text/javascript; charset=utf-8` |
| css | `text/css; charset=utf-8` |
| txt | `text/plain; charset=utf-8` |
| json | `application/json` |
| wasm | `application/wasm` |
| png | `image/png` |
| jpg, jpeg | `image/jpeg` |
| svg | `image/svg+xml` |
| mp4 | `video/mp4` |
| wav | `audio/wav` |
| ogg | `audio/ogg` |
| otf | `font/otf` |
| anything else, or none | `application/octet-stream` |

- The table is for files sent with 200 or 206. A 404, 405 or 416 answer has the type
  `text/plain; charset=utf-8` and length 0.
- Every answer carries the content type, the exact content length, `Accept-Ranges: bytes` and
  `Connection: close`. No caching headers.
- Byte ranges, for GET only (browsers use them for video). The header name may be in any letter
  case. For a file of N bytes:

| Range asked | Answer |
|---|---|
| `bytes=a-b`, a <= b, a < N | 206, bytes a to the smaller of b and N-1 |
| `bytes=a-`, a < N | 206, bytes a to N-1 |
| `bytes=-n`, n > 0 | 206, the last n bytes (the whole file if n > N) |
| a >= N, b < a, `bytes=-0`, or not numbers | 416, empty body, `Content-Range: bytes */N` |
| several ranges, a unit other than `bytes`, or an empty file | 200, the whole file |

  A 206 carries `Content-Range: bytes first-last/N`, and its content length is the length of the
  part sent.

## 4. Connections

- One request for each connection; the server closes the connection after the answer, also when
  the browser asks to keep it open.
- Connections are served side by side: one that is slow or silent never holds up another.
- Wait limit: while the request (its first line and headers) is coming in, if no new byte comes
  for 10 seconds the server closes the connection without an answer. A test may set a shorter
  limit; the program always uses 10 seconds.
- There is no time limit on the sending side: a browser may pause a video in the middle of a
  file.
- If taking in a new connection fails, the server goes on with the next one after 0.1 seconds.

## 5. The lines in the server window

Every connection that the server takes in prints exactly one line to standard output, whole
(lines of two connections are never mixed) and sent out at once:

- answered: `<status> <method> <path as asked>`, for example `200 GET /gold-keeper/`;
- not answered: `--- closed` when the other side ended the connection before the whole request
  had come in, or `--- waited` when the wait limit ran out. If part of the request had come in,
  its first 80 characters follow, with anything outside printable ASCII shown as `?`.

The reason for the second kind: in a long load test of the public game's server, 52 of 420,417
requests got no answer, and the window showed nothing for them. With this line, a request that
was taken in but never came through is seen, and one that never reached the program can be told
apart from it (no line at all).

## 6. The booth guide `BOOTH.md`

At the top of the repository, in plain English for someone who has never seen the project. One
page. It must say, in this order:

1. What is needed: one computer with Chrome or Edge, one screen for play, and a second monitor
   for the scoreboard if there is one. No internet. Rust is needed once, to build the server.
2. Start: the exact commands for the English set and for the Korean set. Why a server is needed
   at all (browsers do not load WebAssembly from a `file://` address). Keep the window open.
   What the lines mean: 200 and 206 are good; 404 means a missing file; a `---` line now and then
   is harmless, because browsers open spare connections and do not use them.
3. If the address is taken: the server is probably running in another window, so use that one.
   Do not switch to another port in the middle of the day: the browser keeps scores for each
   address, port included, so the scoreboard would start empty.
4. Pages: the play screen (the menu page) in one window, full screen; the scoreboard page in a
   second window of the same browser on the second monitor. Use the same address and the same
   browser profile for both. `localhost` and `127.0.0.1` count as two addresses. Scores come only
   from this browser on this computer. Switch off the computer's sleep and screen saver.
5. During the day: one button for everything (tap, click or Space); players pick a game on the
   menu page; what happens after a match with no input (the idle return of G11, with its time);
   how to open the staff page of G13 and what it can do.
   If a game stops: when the screen says `The game stopped`, it starts again by itself after a few seconds
   (G12 section 5.2); nobody has to do anything. When the picture stands still without any message and taps do
   nothing for 10 seconds, reload the page with the browser's own keys (Ctrl+R, on a Mac Cmd+R). If that does
   not help, close that browser window and open the same address again in the same browser. Scores that are
   already on the board stay; only the match that was running is lost.
6. End of the day: how to save the day's scores from the staff page, and that scores stay in the
   browser until they are deleted.
7. A two-minute check before opening: play one match of each game to its result screen, see that
   both scores are on the scoreboard page, and that no 404 line is in the server window.

Times, keys, page addresses and button words in the guide are those of the pages made in G11, G12,
G13 and G14. Where this spec and those pages differ, the pages are right.

## 7. Tests (part of the normal test run)

Tests take their files from the two web set folders as they are in the repository. They list the
folders themselves and hold no fixed file count, because later steps add files (the preview
videos come only in G18).

1. Content types: every row of the table in section 3, one extension in upper case, one unknown
   extension and one name without an extension.
2. Paths: refused are `/../README.md`, `/.git/HEAD`, `/a//b.png`, `/a%2e%2e/b`, `/a\b`,
   `/..\x` and `/C:/Windows/win.ini`. `/` and `/gold-keeper/` mean their `index.html`. A path
   with `?t=1#x` after it means the file without that tail.
3. Ranges: every row of the range table, each with its first, last and just-outside values.
4. Real requests over a socket on the English set, on a free port: the menu page, the game page
   and the `.wasm` file of each game, one picture, one sound, the font and the scoreboard page,
   each with the right status, type, length and bytes. Then a missing file (404), POST (405 with
   `Allow`), a range on a `.wasm` file (206, the exact bytes), a range past its end (416), and
   HEAD with and without a range (200, full length, no body).
5. An empty file made in a temporary folder, asked with a range: 200, length 0.
6. The Korean set: the menu page and both game pages answer 200, and three clients at the same
   time each get every file of the set, with every byte right.
7. Lines: a connection closed without a byte gives one `--- closed` line; one that sends half a
   first line and then nothing gives one `--- waited` line after the (shortened) limit, and
   while it waits another client gets its 200; one that sends a whole first line and one header,
   then ends its sending side before the empty line, gets no byte back and gives one
   `--- closed` line with the start of what it sent; a normal request gives one `200` line. One
   line for each connection, nothing else.

## 8. Booth soak (asked for by name, not part of the normal test run)

- A check written in Rust in the same crate, started by a command that the README names. It
  starts the release program twice on free ports, for the English and the Korean set.
- Three clients stand for three phones: two on the English set, one on the Korean set. Every
  20 seconds each client starts a pass: every file of its set, one after the other, a new
  connection for each, asking to keep the connection open as Chrome does. 30 passes, so
  600 seconds.
- Each answer is compared byte for byte with the file in the repository, and timed from the
  start of connecting to the last byte. Every 60 seconds the soak notes the resident memory of
  both programs.
- Expected:

| What | Expected |
|---|---|
| Requests | 30 x (2 x files in the English set + files in the Korean set) |
| Wrong status, length or byte | 0 |
| No answer within 10 s | 0 |
| Slower than 1 s | 0 |
| One whole pass slower than 5 s | 0 |
| `200` lines in the two windows together | equal to the number of requests |
| Any other line after the start line | 0 |
| Memory of each program at the end | at most 32 MB |
| Memory growth from minute 5 to the end | at most 2 MB for each program |

- It ends with one summary line for each client and one for each program, and fails if any row
  above is missed. If it fails, do not change the expected numbers: write the
  measured values in this part of `05.md`, stop before the commit, and report them.

## 9. Acceptance checks (write the results in this part of `05.md`)

1. The seven tests of section 7 pass, twice in a row.
2. The soak of section 8 passes once on the release build. Write its summary lines, the largest
   time of one request and the memory at minute 5 and at the end.
3. Start checks: no arguments, started from two different folders, serves the English set; a
   folder without `index.html` ends with code 2; an address in use ends with code 1.
4. The workspace lock file gains one package, `booth-serve`, and no other.
5. Both web sets, both game crates and everything under `materials/` are byte-same to before this
   step.
6. `BOOTH.md`: every command in it was run as written. Every button word and key name in it is
   found in the English set's files, except the two reload keys, which belong to the browser; they were
   tried on a game page: the preview opens again and the stored scores are still there. Every
   page address in it answers 200. One page: at most 80 lines.
7. Browser check (headless Chrome on a machine other than the main server, not committed): menu
   page, both games to their result screens and the scoreboard page, all from this server: no
   console errors, no 404 line, and no request to any address but the server's own.
8. Cumulative file list: `git ls-files` equals the list after G14 plus only `BOOTH.md` and the
   files of `tools/booth-serve/` (manifest, sources, tests, the soak). Existing files that may
   change: `README.md` ("Run it": a line that points to `BOOTH.md`; "Check it": the test and soak
   commands), `docs/air-sessions/05.md` (this part), `docs/SESSIONS.csv` (`parts` becomes 17),
   the workspace manifest and the lock file. No built program is committed. Standing checks still
   hold: both trailers on every commit; no `/Users/` in any committed file; Hangul only where the
   G14 checks allow it; `materials/SHA256SUMS` passes and nothing under `materials/` changed; all
   earlier tests pass unchanged.

## 10. Differences from the public game's server

Same on purpose: addresses, types, ranges, one request for each connection, the 10 second wait
limit and the refused paths. Different on purpose:

- A connection without a whole request now prints a line (section 5 gives the reason).
- A request whose headers stop before the empty line gets no answer; it used to be answered if
  the other side had closed. Half a request is not a request.
- After a failure to take in a new connection, the server waits 0.1 seconds; it used to try again
  at once, which can keep the processor busy while the cause lasts.
- The guide adds the taken address, the port rule and the sleep setting, because each of them can
  stop a booth or empty the scoreboard on the day.

## 11. Not in this step

Serving to other devices over a network (the guide is for one computer), https, any change to the
pages or games, and the preview videos (G18). After G18 the tests of section 7 run again as they
are and then also cover the video files.
