// Page change for the booth set: leaves only to a relative address on the same site and answers the next-player signal.
(function () {
  "use strict";
  // The key of the "next player" signal; only a change after the page opened counts.
  var RESET_KEY = "booth.v1.reset";
  var resetSeen = false;
  // Once the page is told to change, nothing else is done.
  var leaving = false;

  function text(ptr, len) {
    return new TextDecoder("utf-8").decode(new Uint8Array(wasm_memory.buffer, ptr, len));
  }

  // The rule of the game: no scheme, not starting with "/" or a blank, and no backslash or
  // control character anywhere (browsers take a backslash for a slash and skip blanks in front).
  function accepted(address) {
    if (address.length === 0 || address.charAt(0) === "/" || /^\s/.test(address)) {
      return false;
    }
    for (var i = 0; i < address.length; i++) {
      var c = address.charCodeAt(i);
      if (address.charAt(i) === "\\" || c < 32 || (c >= 127 && c <= 159)) {
        return false;
      }
    }
    var first = address.search(/[:\/?#]/);
    return first < 0 || address.charAt(first) !== ":";
  }

  // Changes the page with a replace, so the game does not stay in the history of the tab.
  // Returns 1 when the page is changing, 0 when the address was refused.
  function go(ptr, len) {
    if (leaving) {
      return 0;
    }
    var address = text(ptr, len);
    if (!accepted(address)) {
      return 0;
    }
    leaving = true;
    window.location.replace(address);
    return 1;
  }

  function reset() {
    return resetSeen ? 1 : 0;
  }

  // Does nothing when storage is blocked.
  function remove(ptr, len) {
    try {
      var s = window.localStorage;
      if (s != null) {
        s.removeItem(text(ptr, len));
      }
    } catch (e) {
      // Blocked.
    }
  }

  // A storage event comes only from another window of the same site.
  window.addEventListener("storage", function (e) {
    if (e.key === RESET_KEY && e.newValue !== e.oldValue) {
      resetSeen = true;
    }
  });

  miniquad_add_plugin({
    register_plugin: function (importObject) {
      importObject.env.booth_go = go;
      importObject.env.booth_reset_seen = reset;
      importObject.env.booth_remove = remove;
    },
    name: "booth",
    version: 1
  });
})();
