// Local storage plugin for the game: gets and sets one string by key in the browser's local storage.
(function () {
  "use strict";
  // The value of the last get, waiting for the game to take it.
  var pending = null;

  function storage() {
    try {
      return window.localStorage || null;
    } catch (e) {
      return null;
    }
  }

  function text(ptr, len) {
    return new TextDecoder("utf-8").decode(new Uint8Array(wasm_memory.buffer, ptr, len));
  }

  // Returns the byte length of the value, -1 for "no such key", -2 for "could not get".
  function get(keyPtr, keyLen) {
    pending = null;
    try {
      var s = storage();
      if (s == null) {
        return -2;
      }
      var v = s.getItem(text(keyPtr, keyLen));
      if (v === null) {
        return -1;
      }
      pending = new TextEncoder().encode(v);
      return pending.length;
    } catch (e) {
      return -2;
    }
  }

  function take(ptr, len) {
    if (pending != null) {
      new Uint8Array(wasm_memory.buffer, ptr, len).set(pending.subarray(0, len));
    }
    pending = null;
  }

  // Does nothing when storage is blocked or full.
  function set(keyPtr, keyLen, valuePtr, valueLen) {
    try {
      var s = storage();
      if (s != null) {
        s.setItem(text(keyPtr, keyLen), text(valuePtr, valueLen));
      }
    } catch (e) {
      // Blocked or full.
    }
  }

  function now() {
    return Date.now();
  }

  miniquad_add_plugin({
    register_plugin: function (importObject) {
      importObject.env.gk_store_get = get;
      importObject.env.gk_store_take = take;
      importObject.env.gk_store_set = set;
      importObject.env.gk_now_ms = now;
    },
    name: "gold_keeper_store",
    version: 1
  });
})();
