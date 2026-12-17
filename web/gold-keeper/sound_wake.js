// Sound wake: resumes the game's sound context on a real user gesture and stops listening once it runs.
(function () {
  "use strict";
  var events = ["touchend", "pointerup", "click", "keydown"];
  var listening = false;

  // The sound context of the engine's audio file (a global of that script), once it exists.
  function context() {
    try {
      return typeof audio_context === "undefined" ? null : audio_context;
    } catch (e) {
      return null;
    }
  }

  function stop() {
    if (!listening) {
      return;
    }
    listening = false;
    events.forEach(function (name) {
      window.removeEventListener(name, wake, true);
    });
  }

  function wake() {
    var ctx = context();
    if (ctx == null) {
      return;
    }
    if (ctx.state === "running") {
      stop();
      return;
    }
    try {
      var p = ctx.resume();
      if (p && typeof p.then === "function") {
        p.then(function () {
          if (ctx.state === "running") {
            stop();
          }
        }, function () {});
      }
    } catch (e) {
      // Not resumable from this event; keep listening.
    }
  }

  listening = true;
  events.forEach(function (name) {
    window.addEventListener(name, wake, true);
  });
})();
