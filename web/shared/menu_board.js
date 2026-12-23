// Menu page and scoreboard page of the booth set: reads the boards of both games from local storage, shows them, and runs the staff page.
(function () {
  "use strict";

  var NAME_KEY = "booth.v1.name";
  var RESET_KEY = "booth.v1.reset";
  var IDLE_MS = 20000;
  var DOOR_MS = 3000;
  var SURE_MS = 3000;
  var FOLLOW_MS = 5000;
  var BLINK_MS = 8000;
  var NEW_MS = 8000;
  var U64_MAX = "18446744073709551615";
  // The largest whole number that a JavaScript number holds exactly.
  var SAFE_MAX = "9007199254740991";

  // The two boards, in the form the games write them.
  var GAMES = [
    { id: "gold-keeper", key: "gold-keeper.v1.board", header: "name\tscore\tseed\tms", unit: "gold", nameWord: "name_gk", metres: false },
    { id: "frontline-swap", key: "frontline-swap.v1.board", header: "name\tmm\tseed\tms", unit: "mm", nameWord: "name_fs", metres: true }
  ];

  var data = JSON.parse(document.getElementById("page-data").textContent);
  var words = data.words;

  function word(key) {
    return Object.prototype.hasOwnProperty.call(words, key) ? words[key] : "";
  }

  function fill(key, name, value) {
    return word(key).split("{" + name + "}").join(value);
  }

  // ---- Storage: every call answers, even when storage is blocked.

  // { ok: false } when storage cannot be read; value null when there is no such key.
  function get(key) {
    try {
      var s = window.localStorage;
      if (s == null) {
        return { ok: false, value: null };
      }
      return { ok: true, value: s.getItem(key) };
    } catch (e) {
      return { ok: false, value: null };
    }
  }

  function set(key, value) {
    try {
      window.localStorage.setItem(key, value);
    } catch (e) {
      // Blocked or full: the read back tells.
    }
  }

  function remove(key) {
    try {
      window.localStorage.removeItem(key);
    } catch (e) {
      // Blocked: the read back tells.
    }
  }

  // ---- The shared name and the "next player" signal (G11 section 1).

  // The stored name as the games clean it: every character that is not an ASCII letter or digit
  // goes, then small letters become capitals, then the first 8 stay. Null when nothing is left,
  // when there is no name, or when storage cannot be read. Nothing is written back.
  function storedName() {
    var got = get(NAME_KEY);
    if (!got.ok || got.value === null) {
      return null;
    }
    var name = got.value.replace(/[^A-Za-z0-9]/g, "").toUpperCase().slice(0, 8);
    return name === "" ? null : name;
  }

  // Removes the shared name and writes the time now to the "next player" key, always a value that
  // differs from the one before, so a game window open elsewhere goes to the menu. The scores
  // stay. True when the storage then holds no name and the new time.
  function clearPlayer() {
    var old = get(RESET_KEY);
    var stamp = Date.now();
    if (old.ok && old.value === String(stamp)) {
      stamp += 1;
    }
    remove(NAME_KEY);
    set(RESET_KEY, String(stamp));
    var name = get(NAME_KEY);
    var reset = get(RESET_KEY);
    return name.ok && name.value === null && reset.ok && reset.value === String(stamp);
  }

  // ---- Rows, read as the games read them.

  // A whole number: digits only and within 64 bits; given back without leading zeros.
  function whole(s) {
    if (!/^[0-9]+$/.test(s)) {
      return null;
    }
    var t = s.replace(/^0+(?=[0-9])/, "");
    if (t.length > 20 || (t.length === 20 && t > U64_MAX)) {
      return null;
    }
    return t;
  }

  // One line as a row, or null: four columns, a name that is not empty, three whole numbers.
  // The header does not parse. `line` is the row as the games write it.
  function parseLine(text) {
    var cols = text.split("\t");
    if (cols.length !== 4 || cols[0] === "") {
      return null;
    }
    var value = whole(cols[1]);
    var seed = whole(cols[2]);
    var ms = whole(cols[3]);
    if (value === null || seed === null || ms === null) {
      return null;
    }
    return { name: cols[0], value: value, seed: seed, ms: ms, line: cols[0] + "\t" + value + "\t" + seed + "\t" + ms };
  }

  function parse(text) {
    var rows = [];
    if (text == null) {
      return rows;
    }
    var lines = text.split("\n");
    for (var i = 0; i < lines.length; i++) {
      var row = parseLine(lines[i]);
      if (row !== null) {
        rows.push(row);
      }
    }
    return rows;
  }

  // Compares two whole numbers given as text.
  function compareWhole(a, b) {
    if (a.length !== b.length) {
      return a.length - b.length;
    }
    return a < b ? -1 : a > b ? 1 : 0;
  }

  // Best first: value high to low; equal values keep the stored order.
  function ranked(rows) {
    var list = rows.map(function (row, i) {
      return { row: row, i: i };
    });
    list.sort(function (a, b) {
      return compareWhole(b.row.value, a.row.value) || a.i - b.i;
    });
    return list.map(function (x) {
      return x.row;
    });
  }

  // Whether the time of a row lies on the same calendar day as now, in the computer's own time.
  function sameDay(ms, now) {
    if (ms === "0") {
      return false;
    }
    var d = new Date(Number(ms));
    if (isNaN(d.getTime())) {
      return false;
    }
    return d.getFullYear() === now.getFullYear() && d.getMonth() === now.getMonth() && d.getDate() === now.getDate();
  }

  // All rows of a board in stored order; blocked storage gives no rows.
  function rowsOf(game) {
    var got = get(game.key);
    return got.ok ? parse(got.value) : [];
  }

  // The ranked rows of the default seed, today's first and the best of all days.
  function summary(game, rows, now) {
    var seed = String(data.seeds[game.id]);
    var list = ranked(rows.filter(function (row) {
      return row.seed === seed;
    }));
    var today = null;
    for (var i = 0; i < list.length; i++) {
      if (sameDay(list[i].ms, now)) {
        today = list[i];
        break;
      }
    }
    return { today: today, best: list.slice(0, 3) };
  }

  // Millimetres to the nearest tenth of a metre, a half up, as the distance game shows them. The
  // rows and the total of the board both take their tenths from here.
  function tenthsOf(mm) {
    return Math.floor((Number(mm) + 50) / 100);
  }

  // The gold game: the whole number. The distance game: metres to the nearest tenth, as that game shows them.
  function valueText(game, value) {
    if (!game.metres) {
      return value;
    }
    var tenths = tenthsOf(value);
    return Math.floor(tenths / 10) + "." + (tenths % 10) + " m";
  }

  // A comma between groups of three digits, the same in both languages and on every computer.
  function grouped(digits) {
    return digits.replace(/\B(?=([0-9]{3})+$)/g, ",");
  }

  function pad(n) {
    return (n < 10 ? "0" : "") + n;
  }

  // ---- Parts of both pages.

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) {
      e.className = cls;
    }
    if (text != null) {
      e.textContent = text;
    }
    return e;
  }

  function fillWords() {
    var list = document.querySelectorAll("[data-w]");
    for (var i = 0; i < list.length; i++) {
      list[i].textContent = word(list[i].getAttribute("data-w"));
    }
    list = document.querySelectorAll("[data-w-label]");
    for (var j = 0; j < list.length; j++) {
      var w = word(list[j].getAttribute("data-w-label"));
      list[j].setAttribute("aria-label", w);
      list[j].setAttribute("title", w);
    }
  }

  // A click that ends a press which opened the staff door does nothing.
  var swallowClick = false;

  // Holding the top left corner for 3 s, or Ctrl + Alt + A, opens the staff door.
  function staffDoor(size, open) {
    var timer = 0;
    var id = null;
    function stop() {
      clearTimeout(timer);
      id = null;
    }
    document.addEventListener("pointerdown", function (e) {
      swallowClick = false;
      stop();
      if (e.isPrimary && e.clientX < size && e.clientY < size) {
        id = e.pointerId;
        timer = setTimeout(function () {
          id = null;
          swallowClick = true;
          open();
        }, DOOR_MS);
      }
    }, true);
    function end(e) {
      if (e.pointerId === id) {
        stop();
      }
    }
    document.addEventListener("pointerup", end, true);
    document.addEventListener("pointercancel", end, true);
    document.addEventListener("pointermove", function (e) {
      if (e.pointerId === id && (e.clientX >= size || e.clientY >= size)) {
        stop();
      }
    }, true);
    document.addEventListener("click", function (e) {
      if (swallowClick) {
        swallowClick = false;
        e.preventDefault();
        e.stopPropagation();
      }
    }, true);
    document.addEventListener("keydown", function (e) {
      if (e.ctrlKey && e.altKey && !e.metaKey && e.code === "KeyA") {
        e.preventDefault();
        if (!e.repeat) {
          open();
        }
      }
    }, true);
  }

  document.addEventListener("contextmenu", function (e) {
    e.preventDefault();
  });

  // ---- Menu page.

  function menu() {
    var cards = Array.prototype.slice.call(document.querySelectorAll(".card"));
    var lineText = document.querySelector(".line .text");
    var nextButton = document.querySelector(".line .next");
    var picked = -1;
    var leaving = false;
    var idle = 0;

    // The line under the heading shows what the storage holds: the name with the menu_next
    // button, or the menu_top words when there is no name.
    function showLine() {
      var name = storedName();
      lineText.textContent = name === null ? word("menu_top") : fill("menu_name", "name", name);
      nextButton.hidden = name === null;
    }

    // The menu_next button or the key N: what next_player of the staff page does, and only
    // while a name is stored. It picks no card, opens no game and starts the 20 s again. The
    // line is then drawn from the storage again.
    function nextPlayer() {
      if (storedName() !== null) {
        clearPlayer();
      }
      showLine();
      input();
    }

    function scoreLine(game, kind, row) {
      var line = document.querySelector(".score[data-game=\"" + game.id + "\"][data-kind=\"" + kind + "\"]");
      if (line === null) {
        return;
      }
      line.textContent = "";
      line.appendChild(el("span", "label", word(kind)));
      line.appendChild(document.createTextNode(" "));
      line.appendChild(el("span", "who", row ? row.name : "-"));
      line.appendChild(document.createTextNode(" "));
      line.appendChild(el("span", "val", row ? valueText(game, row.value) : word("none")));
    }

    function scores() {
      var now = new Date();
      GAMES.forEach(function (game) {
        var s = summary(game, rowsOf(game), now);
        scoreLine(game, "today", s.today);
        scoreLine(game, "best", s.best.length > 0 ? s.best[0] : null);
      });
    }

    // 20 s without a tap, click or key removes the shared name; the page stays.
    function input() {
      clearTimeout(idle);
      idle = setTimeout(function () {
        remove(NAME_KEY);
        showLine();
      }, IDLE_MS);
    }

    function pick(i) {
      picked = i;
      cards.forEach(function (card, k) {
        card.classList.toggle("picked", k === i);
      });
    }

    function open(i) {
      if (leaving || i < 0 || i >= cards.length) {
        return;
      }
      leaving = true;
      window.location.assign(cards[i].getAttribute("href"));
    }

    cards.forEach(function (card, i) {
      card.addEventListener("click", function (e) {
        e.preventDefault();
        open(i);
      });
    });

    // The button never keeps the focus, so Space and Enter stay with the cards; a click that a
    // key makes on a button has no pointer behind it (detail 0) and does nothing. A tap or click
    // on the button goes no further.
    nextButton.addEventListener("mousedown", function (e) {
      e.preventDefault();
    });
    nextButton.addEventListener("focus", function () {
      nextButton.blur();
    });
    nextButton.addEventListener("click", function (e) {
      e.preventDefault();
      e.stopPropagation();
      if (e.detail === 0) {
        return;
      }
      nextPlayer();
    });

    document.addEventListener("pointerdown", input, true);
    document.addEventListener("keydown", function (e) {
      input();
      if (e.ctrlKey || e.altKey || e.metaKey) {
        return;
      }
      if (e.key === "ArrowLeft" || e.key === "1") {
        e.preventDefault();
        pick(0);
      } else if (e.key === "ArrowRight" || e.key === "2") {
        e.preventDefault();
        pick(1);
      } else if (e.code === "KeyN" || e.key === "n" || e.key === "N") {
        e.preventDefault();
        if (!e.repeat) {
          nextPlayer();
        }
      } else if (e.key === " " || e.key === "Spacebar" || e.key === "Enter") {
        e.preventDefault();
        if (!e.repeat) {
          open(picked);
        }
      }
    });

    staffDoor(120, function () {
      if (leaving) {
        return;
      }
      leaving = true;
      window.location.replace("board.html#admin");
    });

    window.addEventListener("storage", function (e) {
      if (e.key === null || e.key === GAMES[0].key || e.key === GAMES[1].key) {
        scores();
      }
      if (e.key === null || e.key === NAME_KEY) {
        showLine();
      }
    });
    // Also when the page comes back from the browser's history.
    window.addEventListener("pageshow", function () {
      leaving = false;
      swallowClick = false;
      pick(-1);
      scores();
      showLine();
      input();
    });

    scores();
    showLine();
    input();
  }

  // ---- The board page and its staff page.

  function board() {
    var last = null;
    var blinks = {};
    var shown = "";
    var staffShown = "";
    var staffOpen = false;
    var fromMenu = window.location.hash === "#admin";
    var layer = document.getElementById("staff");
    var message = document.getElementById("message");
    var armed = null;

    function count(rows) {
      var c = {};
      rows.forEach(function (row) {
        c[row.line] = (c[row.line] || 0) + 1;
      });
      return c;
    }

    function blinkOf(game, row, t) {
      var start = blinks[game.id + "\n" + row.line];
      return start !== undefined && t - start < BLINK_MS ? start : null;
    }

    function rowLine(game, cls, rank, row, t) {
      var li = el("div", cls);
      if (rank !== null) {
        li.appendChild(el("span", "rank", String(rank)));
      }
      li.appendChild(el("span", "who", row ? row.name : "---"));
      li.appendChild(el("span", "val", row ? valueText(game, row.value) : ""));
      var start = row ? blinkOf(game, row, t) : null;
      if (start !== null) {
        li.classList.add("blink");
        li.style.animationDelay = (start - t) + "ms";
      }
      return li;
    }

    // Today's first: name and value on one line at the size of the style sheet. When they do not
    // fit there with the space between them, both become smaller together, just as far as they
    // need to and never below half of that size (G39 F1). It starts from the size of the style
    // sheet each time, so a short name after a long one is large again.
    function fitFirst(first) {
      var top = first.querySelector(".top");
      if (top === null) {
        return;
      }
      top.style.fontSize = "";
      var who = top.querySelector(".who");
      var val = top.querySelector(".val");
      var full = parseFloat(window.getComputedStyle(top).fontSize);
      var size = full;
      for (var i = 0; i < 8 && size > full / 2 && who.scrollWidth > who.clientWidth; i++) {
        var room = top.clientWidth - (parseFloat(window.getComputedStyle(top).columnGap) || 0);
        var need = who.scrollWidth + val.getBoundingClientRect().width;
        size = Math.max(full / 2, Math.min(size * room / need, size * 0.995));
        top.style.fontSize = size + "px";
      }
    }

    function render(lists, t) {
      var now = new Date(t);
      GAMES.forEach(function (game, k) {
        var half = document.querySelector(".half[data-game=\"" + game.id + "\"]");
        var s = summary(game, lists[k], now);
        var first = half.querySelector(".first");
        first.textContent = "";
        if (s.today) {
          first.appendChild(rowLine(game, "top", null, s.today, t));
          fitFirst(first);
        } else {
          first.appendChild(el("div", "none", word("board_none")));
        }
        var best = half.querySelector(".best");
        best.textContent = "";
        for (var i = 0; i < 3; i++) {
          best.appendChild(rowLine(game, "row", i + 1, s.best[i] || null, t));
        }
      });
    }

    // ---- What all matches of today add up to, and the match that just ended (G33 2.2 to 2.4).

    // For each game: the matches of today at the last look at which the storage answered (key ->
    // how many), null before the first such look; the rows of today at the last look; and the new
    // match that is shown, with the time it was seen and its own timer.
    var before = [null, null];
    var todays = [[], []];
    var fresh = [null, null];

    // A match is the same match when value, seed and ms are the same; the name does not count.
    function matchKey(row) {
      return row.value + "\t" + row.seed + "\t" + row.ms;
    }

    // The rows that the board ranks and whose time is today, in stored order.
    function todayRows(game, rows, now) {
      var seed = String(data.seeds[game.id]);
      return rows.filter(function (row) {
        return row.seed === seed && sameDay(row.ms, now);
      });
    }

    // The amount a row adds: the gold, or the tenths of a metre that the page shows.
    function amountOf(game, row) {
      return game.metres ? tenthsOf(row.value) : Number(row.value);
    }

    function stopFresh(k) {
      if (fresh[k] !== null) {
        clearTimeout(fresh[k].timer);
        fresh[k] = null;
      }
    }

    // A new match stands for 8 s, which end by their own timer, not at the next look.
    function startFresh(k, key, t) {
      stopFresh(k);
      var entry = { key: key, start: t, timer: 0 };
      entry.timer = setTimeout(function () {
        if (fresh[k] === entry) {
          fresh[k] = null;
          showSum(k);
        }
      }, NEW_MS);
      fresh[k] = entry;
    }

    // Takes the rows of one game at one look. A look at which the storage gives an error shows no
    // rows and keeps what was seen before it, so the old rows are not new when it answers again.
    // On the first look that answers, nothing is new.
    function follow(k, read, now) {
      var game = GAMES[k];
      if (!read.ok) {
        todays[k] = [];
        return;
      }
      var rows = todayRows(game, read.rows, now);
      var counts = {};
      var newest = null;
      rows.forEach(function (row) {
        var key = matchKey(row);
        counts[key] = (counts[key] || 0) + 1;
        // More of this match than at the last look: the extra ones are new. Of new matches the
        // later one by ms is shown, and if equal, the later row.
        if (before[k] !== null && counts[key] > (before[k][key] || 0)) {
          if (newest === null || compareWhole(row.ms, newest.ms) >= 0) {
            newest = row;
          }
        }
      });
      // A row that goes away is never new; when it is the one shown, it stops being shown now.
      if (fresh[k] !== null && before[k] !== null && (counts[fresh[k].key] || 0) < (before[k][fresh[k].key] || 0)) {
        stopFresh(k);
      }
      if (newest !== null) {
        startFresh(k, matchKey(newest), now.getTime());
      }
      before[k] = counts;
      todays[k] = rows;
    }

    // Makes the added value smaller when a long name does not fit beside the total; never cut off.
    function fitAdd(num, total, add) {
      add.style.fontSize = "";
      var gap = parseFloat(window.getComputedStyle(num).columnGap) || 0;
      var room = num.clientWidth - total.offsetWidth - gap;
      var need = add.offsetWidth;
      if (need > room && room > 0) {
        var size = parseFloat(window.getComputedStyle(add).fontSize);
        add.style.fontSize = (size * room / need) + "px";
      }
    }

    // Shows the block of one game from the rows of today, worked out again at every look and
    // never kept as a number of its own. Its parts are only made invisible, so nothing moves.
    function showSum(k) {
      var game = GAMES[k];
      var half = document.querySelector(".half[data-game=\"" + game.id + "\"]");
      var label = half.querySelector(".sum .label");
      var num = half.querySelector(".sum .num");
      var total = half.querySelector(".sum .total");
      var add = half.querySelector(".sum .add");
      var note = half.querySelector(".sum .note");
      var rows = todays[k];
      var sum = 0;
      var exact = true;
      rows.forEach(function (row) {
        if (compareWhole(row.value, SAFE_MAX) > 0) {
          exact = false;
          return;
        }
        sum += amountOf(game, row);
        if (sum > Number(SAFE_MAX)) {
          exact = false;
        }
      });
      // A sum that a whole number of JavaScript cannot hold exactly: the block is hidden.
      if (!exact) {
        [label, num, note].forEach(function (part) {
          part.style.visibility = "hidden";
        });
        note.classList.remove("new");
        return;
      }
      var shown = null;
      if (fresh[k] !== null) {
        for (var i = rows.length - 1; i >= 0; i--) {
          if (matchKey(rows[i]) === fresh[k].key) {
            shown = rows[i];
            break;
          }
        }
      }
      // While the total is 0 its label, its number and the added value are hidden; the note shows
      // from the first match of today on.
      var visible = sum > 0 ? "visible" : "hidden";
      label.style.visibility = visible;
      num.style.visibility = visible;
      total.textContent = game.metres ? grouped(String(Math.floor(sum / 10))) + "." + (sum % 10) + " m" : grouped(String(sum));
      note.style.visibility = rows.length > 0 ? "visible" : "hidden";
      note.textContent = fill("total_note", "count", String(rows.length));
      // The new match: its value with the name after it in gold, or for a value of 0 a gold note.
      var zero = shown !== null && amountOf(game, shown) === 0;
      note.classList.toggle("new", zero);
      if (shown !== null && !zero) {
        add.querySelector(".plus").textContent = fill("total_add", "value", valueText(game, shown.value));
        add.querySelector(".by").textContent = shown.name === "---" ? "" : shown.name;
        add.style.visibility = "";
        fitAdd(num, total, add);
      } else {
        add.querySelector(".plus").textContent = "";
        add.querySelector(".by").textContent = "";
        add.style.visibility = "hidden";
      }
    }

    // One look at both boards: new rows blink, and the page changes only when something did.
    function look() {
      var t = Date.now();
      var reads = GAMES.map(function (game) {
        var got = get(game.key);
        return { ok: got.ok, rows: got.ok ? parse(got.value) : [] };
      });
      var lists = reads.map(function (read) {
        return read.rows;
      });
      reads.forEach(function (read, k) {
        follow(k, read, new Date(t));
        showSum(k);
      });
      var seen = lists.map(count);
      if (last !== null) {
        GAMES.forEach(function (game, k) {
          Object.keys(seen[k]).forEach(function (line) {
            if (seen[k][line] > (last[k][line] || 0)) {
              blinks[game.id + "\n" + line] = t;
            }
          });
        });
      }
      last = seen;
      Object.keys(blinks).forEach(function (key) {
        if (t - blinks[key] >= BLINK_MS) {
          delete blinks[key];
        }
      });
      var sign = new Date(t).toDateString() + "\n" + JSON.stringify(blinks) + "\n" + JSON.stringify(lists);
      if (sign !== shown) {
        shown = sign;
        render(lists, t);
      }
      if (staffOpen) {
        var staffSign = JSON.stringify(lists);
        if (staffSign !== staffShown) {
          staffList(lists);
        }
      }
    }

    // ---- Staff page.

    function say(text) {
      message.textContent = text;
    }

    function disarm() {
      if (armed !== null) {
        clearTimeout(armed.timer);
        armed.button.textContent = word(armed.plain);
        armed.button.classList.remove("sure");
        armed = null;
      }
    }

    // The first press asks, the second on the same button within 3 s does it.
    function twice(button, plain, sure, act) {
      if (armed !== null && armed.button === button) {
        disarm();
        act();
        return;
      }
      disarm();
      button.textContent = word(sure);
      button.classList.add("sure");
      armed = { button: button, plain: plain, timer: setTimeout(disarm, SURE_MS) };
    }

    function button(cls, key, act) {
      var b = el("button", cls, word(key));
      b.type = "button";
      b.addEventListener("click", act);
      return b;
    }

    // Writes a board, gets it again and compares.
    function write(game, text) {
      set(game.key, text);
      var back = get(game.key);
      say(back.ok && back.value === text ? "" : word("store_fail"));
      look();
      staffList(GAMES.map(rowsOf));
    }

    // Takes away one row, found again by its full line in the stored list.
    function removeRow(game, line) {
      var got = get(game.key);
      if (!got.ok) {
        say(word("store_fail"));
        return;
      }
      var out = game.header + "\n";
      var gone = false;
      parse(got.value).forEach(function (row) {
        if (!gone && row.line === line) {
          gone = true;
        } else {
          out += row.line + "\n";
        }
      });
      if (!gone) {
        staffList(GAMES.map(rowsOf));
        return;
      }
      write(game, out);
    }

    function when(ms) {
      if (ms === "0") {
        return "-";
      }
      var d = new Date(Number(ms));
      if (isNaN(d.getTime())) {
        return "-";
      }
      return (d.getMonth() + 1) + "/" + d.getDate() + " " + pad(d.getHours()) + ":" + pad(d.getMinutes());
    }

    function staffList(lists) {
      disarm();
      staffShown = JSON.stringify(lists);
      GAMES.forEach(function (game, k) {
        var part = document.querySelector(".list[data-game=\"" + game.id + "\"]");
        var rows = ranked(lists[k]);
        part.textContent = "";
        var head = el("div", "head");
        head.appendChild(el("h2", null, word(game.nameWord)));
        head.appendChild(el("span", "count", fill("rows", "count", String(rows.length))));
        head.appendChild(button("all", "all", function (e) {
          twice(e.currentTarget, "all", "all_sure", function () {
            write(game, game.header + "\n");
          });
        }));
        part.appendChild(head);
        var body = el("div", "rows");
        if (rows.length === 0) {
          body.appendChild(el("p", "empty", word("no_rows")));
        }
        rows.forEach(function (row, i) {
          var line = el("div", "line");
          line.appendChild(el("span", "rank", String(i + 1)));
          line.appendChild(el("span", "who", row.name));
          line.appendChild(el("span", "val", valueText(game, row.value)));
          line.appendChild(el("span", "when", when(row.ms)));
          line.appendChild(button("del", "del", function (e) {
            twice(e.currentTarget, "del", "del_sure", function () {
              removeRow(game, row.line);
            });
          }));
          body.appendChild(line);
        });
        part.appendChild(body);
      });
    }

    function utc(ms) {
      if (ms === "0") {
        return "";
      }
      var d = new Date(Number(ms));
      if (isNaN(d.getTime())) {
        return "";
      }
      return d.toISOString().slice(0, 19) + "Z";
    }

    // The browser saves the rows of both games as a file; nothing goes over the network.
    function save() {
      disarm();
      var now = new Date();
      var out = "game\tname\tvalue\tunit\tutc_time\tms\tseed\n";
      GAMES.forEach(function (game) {
        ranked(rowsOf(game)).forEach(function (row) {
          out += [game.id, row.name, row.value, game.unit, utc(row.ms), row.ms, row.seed].join("\t") + "\n";
        });
      });
      var file = "scores_" + now.getFullYear() + pad(now.getMonth() + 1) + pad(now.getDate()) + "_" + pad(now.getHours()) + pad(now.getMinutes()) + ".tsv";
      var url = URL.createObjectURL(new Blob([out], { type: "text/tab-separated-values" }));
      var a = document.createElement("a");
      a.href = url;
      a.download = file;
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      setTimeout(function () {
        URL.revokeObjectURL(url);
      }, 10000);
      say(fill("save_done", "file", file));
    }

    // Clears the shared name and gives the "next player" signal to the game windows.
    function nextPlayer() {
      disarm();
      say(clearPlayer() ? word("next_done") : word("store_fail"));
    }

    function openStaff() {
      if (staffOpen) {
        return;
      }
      staffOpen = true;
      say("");
      layer.hidden = false;
      staffList(GAMES.map(rowsOf));
    }

    function closeStaff() {
      disarm();
      if (fromMenu) {
        window.location.replace("index.html");
        return;
      }
      staffOpen = false;
      layer.hidden = true;
    }

    document.getElementById("save").addEventListener("click", save);
    document.getElementById("next").addEventListener("click", nextPlayer);
    document.getElementById("close").addEventListener("click", closeStaff);
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && staffOpen) {
        e.preventDefault();
        closeStaff();
      }
    });
    staffDoor(90, openStaff);

    window.addEventListener("storage", function () {
      look();
    });
    window.addEventListener("resize", function () {
      showSum(0);
      showSum(1);
      GAMES.forEach(function (game) {
        fitFirst(document.querySelector(".half[data-game=\"" + game.id + "\"] .first"));
      });
    });
    setInterval(look, FOLLOW_MS);
    look();
    if (fromMenu) {
      openStaff();
    }
  }

  fillWords();
  if (data.page === "menu") {
    menu();
  } else if (data.page === "board") {
    board();
  }
})();
