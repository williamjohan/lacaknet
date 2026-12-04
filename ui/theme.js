// Applied before first paint so the window never flashes the wrong theme.
// ?theme=light|dark is for browser previews only.
(function () {
  var forced = new URLSearchParams(location.search).get("theme");
  var saved = forced || localStorage.getItem("theme");
  var dark = saved ? saved === "dark" : !matchMedia("(prefers-color-scheme: light)").matches;
  document.documentElement.dataset.theme = dark ? "dark" : "light";
})();
