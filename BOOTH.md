# Running the booth

This page is for the people at the booth. It needs no knowledge of the project.

## 1. What you need

- One computer with Chrome or Edge, and one screen for play (a touch screen works too).
- A second monitor for the scoreboard, if there is one.
- No internet on the day. Before the day, the computer needs internet once: install Rust from
  rustup.rs (tested with 1.100.0), then do the step below.

Once, with internet, open a terminal at the top of this repository and run:

    cargo run --release --locked -p booth-serve

It gets what the build needs and builds the server. When a line that starts with `Serving` shows,
close the window. From then on the commands of section 2 work without internet. On another
computer, do this step again.

## 2. Start

Open a terminal at the top of this repository and start the server. For the English set:

    cargo run --release --offline --locked -p booth-serve

For the Korean set:

    cargo run --release --offline --locked -p booth-serve -- 127.0.0.1:8080 web

A server is needed because browsers do not load WebAssembly from a `file://` address.
Keep this window open all day; closing it stops the server. It prints one line for each request:

- `200` and `206` are good.
- `404` means a missing file. Tell the team.
- A `---` line now and then is harmless: browsers open spare connections and do not use them.

## 3. If the address is taken

If the server says `cannot listen on 127.0.0.1:8080`, it is probably running in another window
already: use that one. Do not switch to another port in the middle of the day. The browser keeps
the scores for each address, port included, so on a new port the scoreboard would start empty.

## 4. Pages

- Play screen, in one window, full screen: http://127.0.0.1:8080/
- Scoreboard, in a second window of the same browser, full screen on the second monitor: http://127.0.0.1:8080/board.html
  Not in a new tab: a game can pause while its tab is behind another tab.
- Under today's best, the scoreboard adds up all matches of today and shows what the last one added.
  A row deleted on the staff page leaves the total too.
- Use the same address and the same browser profile for both. `localhost` and `127.0.0.1` count
  as two addresses: always type `127.0.0.1`.
- Scores come only from this browser on this computer.
- Switch off the computer's sleep and screen saver.
- Keep other windows off both pages: a covered page can stop drawing until it shows again.

## 5. During the day

- One button during a match: tap, click or Space. To pick a game or enter a name, use the screen
  or the keyboard.
- Players pick a game on the menu page: tap a card, or Left or 1, Right or 2, then Space or Enter.
- The GAMES button (or Esc) goes back to the menu. After a match, 20 s without input also goes
  back to the menu and forgets the player's name.
- When somebody is waiting, the next player presses NEXT PLAYER on the menu page (or the key N):
  it clears the name at once. The scores stay.
- Staff page: on the menu or the scoreboard, hold the top left corner for 3 s, or press
  Ctrl + Alt + A. Address: http://127.0.0.1:8080/board.html#admin
  - Download TSV saves all scores as a file.
  - End this player clears the name and sends the game window to the menu.
  - Delete removes one row, Delete all for this game removes all rows of that game: press twice
    within 3 s.
  - Exit closes the staff page.

If a game stops:

- When the screen says `The game stopped` and counts down, it tries to start again by itself. When
  it says `Press Reload`, press that button.
- When the picture stands still without any message and taps do nothing for 10 seconds, reload
  the page with the browser's own keys (Ctrl+R, on a Mac Cmd+R).
- If that does not help, close that browser window and open the same address again in the same
  browser.
- Scores that are already on the board stay; only the match that was running is lost.

## 6. End of the day

Open the staff page and press Download TSV. The browser saves `scores_YYYYMMDD_HHMM.tsv` to its
download folder, with the scores of both games. The scores stay in the browser until they are
deleted on the staff page, so the board of the next day still shows the all-time best.

## 7. Two-minute check before opening

1. Play one match of each game to its result screen.
2. See that both scores are on the scoreboard page.
3. See that no `404` line is in the server window.
   One `404 GET /favicon.ico` after opening `licenses-rust-std.html` does not count.
