// Page shell for the game pages: loading cover with progress, help screen, file loading with retries, fit to the visible part of the screen.
(function () {
  "use strict";

  // Fixed values of the booth set (G11) and of this shell (G12 sections 4 and 5).
  var MENU = "../index.html";
  var NAME_KEY = "booth.v1.name";
  var RESET_KEY = "booth.v1.reset";
  var RESTARTS_KEY = "booth.v1.restarts";
  var TRIES = 3;
  var RETRY_MS = 1500;
  var STALL_MS = 10000;
  var SLOW_MS = 5000;
  var AT_ONCE = 5;
  var AT_ONCE_WITH_PICTURE = 4;
  var NO_READY_MS = 20000;
  var NOBODY_MS = 60000;
  var MENU_WAIT_MS = 10000;
  var COUNT_MS = 5000;
  var RESTART_LIMIT = 3;
  var RESTART_WINDOW_MS = 120000;
  var MB = 1048576;
  var DETAIL_MAX = 160;
  var REFIT_MS = 300;

  var cover = document.getElementById("cover");
  var canvasEl = document.getElementById("glcanvas");

  function now() {
    return Date.now();
  }

  // ---- The data block of the page: the .wasm name, the file list, the cover picture, the words.

  var data = null;
  var dataProblem = null;
  try {
    data = JSON.parse(document.getElementById("page-data").textContent);
  } catch (e) {
    dataProblem = "page data: " + firstLine(e);
  }
  var words = (data && data.words) || {};

  function word(key, values) {
    var t = String(words[key] || "");
    if (values) {
      Object.keys(values).forEach(function (k) {
        t = t.split("{" + k + "}").join(String(values[k]));
      });
    }
    return t;
  }

  function firstLine(e) {
    var t;
    if (e && typeof e === "object" && e.message !== undefined) {
      t = (e.name ? e.name + ": " : "") + e.message;
    } else {
      t = String(e);
    }
    t = t.split("\n")[0];
    return t.length > DETAIL_MAX ? t.slice(0, DETAIL_MAX) : t;
  }

  // ---- The cover and the help screen.

  function el(tag, cls, text) {
    var n = document.createElement(tag);
    if (cls) {
      n.className = cls;
    }
    if (text !== undefined) {
      n.textContent = text;
    }
    return n;
  }

  var box = el("div", "box");
  var nameLine = el("h1", "name", document.title);
  var statusLine = el("div", "status", "");
  var amountLine = el("div", "amount", "");
  cover.textContent = "";
  cover.appendChild(box);
  box.appendChild(nameLine);
  box.appendChild(statusLine);
  box.appendChild(amountLine);
  cover.setAttribute("tabindex", "-1");

  // "loading" (the three lines), "help" (the help screen) or "gone" (the game is on screen).
  var phase = "loading";
  var ready = false;
  var started = false;
  var scriptsIn = false;

  // The help screen: its kind ("file", "noready", "error" or "stopped"), when it came up.
  var helpKind = null;
  var helpAt = 0;
  var heading = null;
  var helpLine = null;
  var button = null;
  var detailLine = null;
  var reloading = false;
  var leaving = false;

  function inApp() {
    return /KAKAOTALK/i.test(navigator.userAgent || "");
  }

  // The help line is at most 30 letters M wide at its own size.
  function helpWidth(p) {
    var probe = el("span", "", "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMM");
    probe.style.visibility = "hidden";
    probe.style.position = "absolute";
    probe.style.whiteSpace = "nowrap";
    p.appendChild(probe);
    var w = probe.getBoundingClientRect().width;
    p.removeChild(probe);
    if (w > 0) {
      p.style.maxWidth = w + "px";
    }
  }

  function reload() {
    if (reloading) {
      return;
    }
    reloading = true;
    window.location.reload();
  }

  function showHelp(kind, detail) {
    if (phase === "help") {
      if (kind === "file") {
        // A file failure takes the place of an error of the third row, and stays.
        helpKind = "file";
        detailLine.textContent = detail;
      } else if (kind === "stopped") {
        heading.textContent = word("cover_stopped");
        detailLine.textContent = detail;
      }
      return;
    }
    phase = "help";
    helpKind = kind;
    helpAt = performance.now();
    cover.style.display = "";
    cover.style.backgroundImage = "";
    box.textContent = "";
    heading = el("h2", "heading", word(ready ? "cover_stopped" : "cover_noopen"));
    helpLine = el("p", "help", word(inApp() ? "cover_help_app" : "cover_help"));
    button = el("button", "reload", word("cover_reload"));
    button.type = "button";
    button.addEventListener("click", reload);
    detailLine = el("div", "detail", detail);
    box.appendChild(heading);
    box.appendChild(helpLine);
    box.appendChild(button);
    box.appendChild(detailLine);
    helpWidth(helpLine);
    button.focus();
    nobody.start();
    if (kind === "stopped") {
      again.start();
    }
    fit();
  }

  function hideHelp() {
    nobody.stop();
    again.stop();
    phase = "gone";
    helpKind = null;
    cover.style.display = "none";
  }

  // ---- 5.1 Nobody there: back to the menu page after 60 s without input.

  var held = { buttons: 0, fingers: 0 };
  var lastInput = 0;

  function input() {
    lastInput = performance.now();
    nobody.input();
  }

  var nobody = {
    on: false,
    base: 0,
    request: null,
    start: function () {
      this.on = true;
      this.base = performance.now();
    },
    stop: function () {
      this.on = false;
      this.abort();
    },
    abort: function () {
      if (this.request) {
        this.request.abort();
        this.request = null;
      }
    },
    input: function () {
      if (!this.on) {
        return;
      }
      this.abort();
      this.base = performance.now();
    },
    tick: function (t) {
      if (!this.on || leaving || reloading) {
        return;
      }
      if (held.buttons > 0 || held.fingers > 0) {
        this.input();
        return;
      }
      if (this.request || t - this.base < NOBODY_MS) {
        return;
      }
      // The next try comes after a further 60 s without input.
      this.base = t;
      var self = this;
      this.request = ask(MENU, MENU_WAIT_MS, function (ok) {
        self.request = null;
        if (ok && self.on) {
          goToMenu(true);
        }
      });
    }
  };

  // Requests an address past the browser's cache; `done(true)` only for an answer 200 within
  // `waitMs`. Returns a handle with `abort()`.
  function ask(address, waitMs, done) {
    var over = false;
    var ctl = typeof AbortController === "function" ? new AbortController() : null;
    var timer = setTimeout(function () {
      finish(false);
    }, waitMs);
    function finish(ok) {
      if (over) {
        return;
      }
      over = true;
      clearTimeout(timer);
      if (ctl) {
        ctl.abort();
      }
      done(ok);
    }
    try {
      var opts = { cache: "no-store" };
      if (ctl) {
        opts.signal = ctl.signal;
      }
      fetch(address, opts).then(function (r) {
        finish(r.status === 200);
      }, function () {
        finish(false);
      });
    } catch (e) {
      setTimeout(function () {
        finish(false);
      }, 0);
    }
    return {
      abort: function () {
        if (!over) {
          over = true;
          clearTimeout(timer);
          if (ctl) {
            ctl.abort();
          }
        }
      }
    };
  }

  function goToMenu(clearName) {
    if (leaving || reloading) {
      return;
    }
    leaving = true;
    again.stop();
    if (clearName) {
      try {
        window.localStorage.removeItem(NAME_KEY);
      } catch (e) {
        // Storage blocked: go all the same.
      }
    }
    window.location.replace(MENU);
  }

  // ---- 5.2 A stopped game starts again by itself.

  function readRestarts(t) {
    var raw;
    try {
      var s = window.sessionStorage;
      if (!s) {
        return null;
      }
      raw = s.getItem(RESTARTS_KEY);
    } catch (e) {
      return null;
    }
    var list = [];
    if (raw !== null) {
      try {
        var v = JSON.parse(raw);
        if (Array.isArray(v) && v.every(function (x) {
          return typeof x === "number" && isFinite(x);
        })) {
          list = v;
        }
      } catch (e) {
        list = [];
      }
    }
    return list.filter(function (x) {
      return x <= t && t - x <= RESTART_WINDOW_MS;
    });
  }

  function writeRestarts(list) {
    var text = JSON.stringify(list);
    try {
      window.sessionStorage.setItem(RESTARTS_KEY, text);
      return window.sessionStorage.getItem(RESTARTS_KEY) === text;
    } catch (e) {
      return false;
    }
  }

  var again = {
    on: false,
    at: 0,
    selfOk: false,
    request: null,
    start: function () {
      var list = readRestarts(now());
      if (list === null || !writeRestarts(list) || list.length >= RESTART_LIMIT) {
        return;
      }
      this.on = true;
      this.at = performance.now();
      this.selfOk = false;
      var self = this;
      this.request = ask(window.location.href, COUNT_MS, function (ok) {
        self.request = null;
        self.selfOk = ok;
      });
      this.show(COUNT_MS / 1000);
    },
    stop: function () {
      if (this.request) {
        this.request.abort();
        this.request = null;
      }
      this.on = false;
    },
    show: function (n) {
      helpLine.textContent = word("cover_again", { n: n });
    },
    end: function () {
      var ok = this.selfOk;
      this.stop();
      helpLine.textContent = word(inApp() ? "cover_help_app" : "cover_help");
      if (!ok || leaving || reloading) {
        return;
      }
      var t = now();
      var list = readRestarts(t);
      if (list === null || list.length >= RESTART_LIMIT) {
        return;
      }
      list.push(t);
      if (!writeRestarts(list)) {
        return;
      }
      var back = readRestarts(t);
      if (back === null || back.indexOf(t) < 0) {
        return;
      }
      reload();
    },
    tick: function (t) {
      if (!this.on) {
        return;
      }
      var left = COUNT_MS - (t - this.at);
      if (left <= 0) {
        this.end();
      } else {
        this.show(Math.ceil(left / 1000));
      }
    }
  };

  // ---- Getting the files.

  function entry(path, listed) {
    return { path: path, listed: listed, tries: 0, state: "wait", bytes: null, reason: "", waiters: [] };
  }

  var wasm = entry((data && data.wasm) || "", false);
  var files = ((data && data.files) || []).map(function (p) {
    return entry(p, true);
  });
  var byPath = {};
  files.forEach(function (f) {
    byPath[f.path] = f;
  });
  var queue = files.slice();
  var busy = 0;
  var pictureBusy = false;
  var finished = 0;
  var total = files.length + 1;
  var received = 0;
  var lastByte = performance.now();
  var lastFile = 0;
  var allIn = false;

  function gotBytes(n) {
    received += n;
    lastByte = performance.now();
    showAmount();
  }

  function pump() {
    var limit = pictureBusy ? AT_ONCE_WITH_PICTURE : AT_ONCE;
    while (busy < limit && queue.length > 0) {
      busy += 1;
      startTry(queue.shift());
    }
  }

  // One try of one file: it fails on an answer other than 200, a broken connection, or 10 s
  // without a new byte since the try began or since its last byte.
  function startTry(f) {
    f.tries += 1;
    f.state = "busy";
    var over = false;
    var timer = null;
    var ctl = typeof AbortController === "function" ? new AbortController() : null;
    function arm() {
      clearTimeout(timer);
      timer = setTimeout(function () {
        fail("no data for 10 s");
      }, STALL_MS);
    }
    function fail(reason) {
      if (over) {
        return;
      }
      over = true;
      clearTimeout(timer);
      if (ctl) {
        ctl.abort();
      }
      tryFailed(f, reason);
    }
    function done(bytes) {
      if (over) {
        return;
      }
      over = true;
      clearTimeout(timer);
      fileDone(f, bytes);
    }
    arm();
    var opts = {};
    if (ctl) {
      opts.signal = ctl.signal;
    }
    var req;
    try {
      req = fetch(f.path, opts);
    } catch (e) {
      setTimeout(function () {
        fail(firstLine(e));
      }, 0);
      return;
    }
    req.then(function (r) {
      if (over) {
        return;
      }
      if (r.status !== 200) {
        fail("HTTP " + r.status);
        return;
      }
      if (r.body && typeof r.body.getReader === "function") {
        var reader = r.body.getReader();
        var parts = [];
        var size = 0;
        var next = function () {
          reader.read().then(function (x) {
            if (over) {
              return;
            }
            if (x.done) {
              var all = new Uint8Array(size);
              var at = 0;
              parts.forEach(function (p) {
                all.set(p, at);
                at += p.length;
              });
              done(all);
              return;
            }
            parts.push(x.value);
            size += x.value.length;
            gotBytes(x.value.length);
            arm();
            next();
          }, function () {
            fail("connection broken");
          });
        };
        next();
      } else {
        r.arrayBuffer().then(function (b) {
          gotBytes(b.byteLength);
          done(new Uint8Array(b));
        }, function () {
          fail("connection broken");
        });
      }
    }, function () {
      fail("connection broken");
    });
  }

  function tryFailed(f, reason) {
    f.reason = reason;
    if (f.tries < TRIES) {
      f.state = "wait";
      setTimeout(function () {
        startTry(f);
      }, RETRY_MS);
      return;
    }
    f.state = "failed";
    if (f.listed) {
      busy -= 1;
      pump();
    }
    f.waiters.forEach(function (id) {
      giveLater(f, id);
    });
    f.waiters = [];
    showHelp("file", firstLine(f.path + ": " + reason));
  }

  function fileDone(f, bytes) {
    f.state = "done";
    f.bytes = bytes;
    finished += 1;
    lastFile = performance.now();
    if (f.listed) {
      busy -= 1;
      pump();
      f.waiters.forEach(function (id) {
        giveLater(f, id);
      });
      f.waiters = [];
    } else {
      startGame();
    }
    allIn = wasm.state === "done" && files.every(function (x) {
      return x.state === "done";
    });
    showStatus();
  }

  // Hands a file to the game outside the game's own call, as the engine's loader does.
  function giveLater(f, id) {
    setTimeout(function () {
      FS.loaded_files[id] = f.state === "done" ? f.bytes : null;
      lastFile = performance.now();
      wasm_exports.file_loaded(id);
    }, 0);
  }

  // The engine's file loading function, in place of its own while the page runs: listed files
  // come from memory, any other file goes the engine's own way.
  function plugin(importObject) {
    var env = importObject.env;
    var engineLoad = env.fs_load_file;
    env.fs_load_file = function (ptr, len) {
      var f = byPath[UTF8ToString(ptr, len)];
      if (!f) {
        return engineLoad(ptr, len);
      }
      var id = FS.unique_id;
      FS.unique_id += 1;
      if (f.state === "done" || f.state === "failed") {
        giveLater(f, id);
      } else {
        f.waiters.push(id);
      }
      return id;
    };
    var engineError = env.console_error;
    env.console_error = function (ptr) {
      engineError(ptr);
      problem("error", firstLine(UTF8ToString(ptr)));
    };
    env.shell_ready = onReady;
  }

  function startGame() {
    if (started || !scriptsIn || wasm.state !== "done") {
      return;
    }
    started = true;
    try {
      if (typeof WebAssembly !== "object" || WebAssembly === null) {
        throw new Error("no WebAssembly in this browser");
      }
      if (!WebAssembly.validate(wasm.bytes)) {
        throw new Error(wasm.path + ": not a valid WebAssembly file");
      }
      if (typeof load !== "function" || typeof miniquad_add_plugin !== "function") {
        throw new Error("the engine loader did not start");
      }
      miniquad_add_plugin({ register_plugin: plugin, name: "shell", version: 1 });
      var address = URL.createObjectURL(new Blob([wasm.bytes], { type: "application/wasm" }));
      wasm.bytes = null;
      load(address);
    } catch (e) {
      problem("error", firstLine(e));
    }
  }

  // ---- The ready signal: the game tells the page once, after its first full preview frame.
  // The answer is 1 when a help screen stays up (the game then does not count its idle time).

  function onReady() {
    if (!ready) {
      ready = true;
      if (phase === "help" && helpKind !== "file") {
        hideHelp();
      } else if (phase === "loading") {
        phase = "gone";
        cover.style.display = "none";
      }
      if (phase === "gone") {
        canvasEl.focus();
      }
    }
    return phase === "help" ? 1 : 0;
  }

  // ---- Problems: before the ready signal each one brings the help screen; after it only the
  // game's own program stopping does.

  function problem(kind, detail) {
    if (ready || leaving || reloading) {
      return;
    }
    showHelp(kind, detail);
  }

  function stopped(detail) {
    if (leaving || reloading) {
      return;
    }
    if (!ready) {
      showHelp("error", detail);
    } else {
      showHelp("stopped", detail);
    }
  }

  function isStop(err) {
    return typeof WebAssembly === "object" && WebAssembly !== null && err instanceof WebAssembly.RuntimeError;
  }

  window.addEventListener("error", function (ev) {
    var t = ev.target;
    if (t && t !== window && t.tagName === "SCRIPT") {
      problem("error", firstLine("script " + (t.getAttribute("src") || "") + " did not load"));
      return;
    }
    if (t && t !== window) {
      return;
    }
    var err = ev.error;
    var detail = firstLine(err !== undefined && err !== null ? err : ev.message);
    if (isStop(err)) {
      stopped(detail);
    } else {
      problem("error", detail);
    }
  }, true);

  window.addEventListener("unhandledrejection", function (ev) {
    var err = ev.reason;
    if (isStop(err)) {
      stopped(firstLine(err));
    } else {
      problem("error", firstLine(err));
    }
  });

  // ---- Input: while the cover or the help screen is up nothing reaches the game.

  function blockKeys(ev) {
    if (phase !== "gone" && ev.target === canvasEl) {
      ev.stopPropagation();
      ev.preventDefault();
    }
  }
  ["keydown", "keyup", "keypress"].forEach(function (name) {
    window.addEventListener(name, blockKeys, true);
  });
  window.addEventListener("keydown", input, true);
  window.addEventListener("mousedown", function () {
    held.buttons += 1;
    input();
  }, true);
  window.addEventListener("mouseup", function () {
    held.buttons = Math.max(0, held.buttons - 1);
    input();
  }, true);
  window.addEventListener("touchstart", function (ev) {
    held.fingers = ev.touches ? ev.touches.length : 1;
    input();
  }, true);
  ["touchend", "touchcancel"].forEach(function (name) {
    window.addEventListener(name, function (ev) {
      held.fingers = ev.touches ? ev.touches.length : 0;
      input();
    }, true);
  });

  // "Next player" (G11 section 5) while the help screen is up: the game may not be there to
  // take it, so the shell goes to the menu page itself.
  window.addEventListener("storage", function (e) {
    if (e.key === RESET_KEY && e.newValue !== e.oldValue && phase === "help") {
      goToMenu(false);
    }
  });

  // ---- Section 6: the canvas and the cover take exactly the visible part of the page.

  function fit() {
    var vv = window.visualViewport;
    var w = vv ? vv.width : window.innerWidth;
    var h = vv ? vv.height : window.innerHeight;
    var left = vv ? vv.offsetLeft : 0;
    var top = vv ? vv.offsetTop : 0;
    [canvasEl, cover].forEach(function (e) {
      e.style.left = left + "px";
      e.style.top = top + "px";
      e.style.width = w + "px";
      e.style.height = h + "px";
    });
    try {
      if (started && typeof wasm_exports === "object" && wasm_exports && typeof resize === "function") {
        resize(canvasEl, wasm_exports.resize);
      }
    } catch (e) {
      // Not running yet.
    }
  }

  var refit = null;
  function fitTwice() {
    fit();
    clearTimeout(refit);
    refit = setTimeout(fit, REFIT_MS);
  }
  window.addEventListener("resize", fitTwice);
  window.addEventListener("orientationchange", fitTwice);
  if (window.visualViewport) {
    window.visualViewport.addEventListener("resize", fitTwice);
    window.visualViewport.addEventListener("scroll", fitTwice);
  }

  // ---- The lines of the cover.

  function showStatus() {
    if (phase !== "loading") {
      return;
    }
    statusLine.textContent = allIn ? word("cover_ready") : word("cover_load", { n: finished, total: total });
    showAmount();
  }

  function showAmount() {
    if (phase !== "loading") {
      return;
    }
    var slow = !allIn && performance.now() - lastByte >= SLOW_MS;
    amountLine.textContent = slow ? word("cover_slow") : word("cover_mb", { mb: (received / MB).toFixed(1) });
  }

  function tick() {
    var t = performance.now();
    showAmount();
    if (phase === "loading" && allIn && !ready && t - lastFile >= NO_READY_MS) {
      showHelp("noready", "no ready signal " + NO_READY_MS / 1000 + " s after the last file");
    }
    if (phase === "help") {
      again.tick(t);
      nobody.tick(t);
    }
  }

  // ---- Start: the cover picture (if any), the .wasm file first, then the listed files.

  function startPicture(path) {
    pictureBusy = true;
    var settle = function () {
      pictureBusy = false;
      pump();
    };
    var img = new Image();
    img.onload = function () {
      if (phase === "loading") {
        cover.style.backgroundImage = "linear-gradient(rgba(20, 22, 28, 0.7), rgba(20, 22, 28, 0.7)), url(\"" + path.replace(/"/g, "%22") + "\")";
        cover.style.backgroundSize = "cover";
        cover.style.backgroundPosition = "center";
      }
      settle();
    };
    img.onerror = settle;
    img.src = path;
  }

  fit();
  showStatus();
  setInterval(tick, 100);
  if (dataProblem !== null) {
    showHelp("file", dataProblem);
  } else {
    if (data.cover) {
      startPicture(String(data.cover));
    }
    wasm.state = "busy";
    startTry(wasm);
    pump();
  }
  document.addEventListener("DOMContentLoaded", function () {
    scriptsIn = true;
    if (phase === "loading") {
      cover.focus();
    }
    startGame();
  });
})();
