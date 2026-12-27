"use strict";
const $ = (q) => document.querySelector(q),
  $$ = (q) => [...document.querySelectorAll(q)];
const send = (op, value, more) =>
  window.ipc.postMessage(JSON.stringify({ op, value, ...more }));
const svg = (k) => '<svg class="i"><use href="#i-' + k + '"/></svg>';
const paths = {
  more: "M5 12h.2M12 12h.2M19 12h.2",
  arrow: "m9 5 7 7-7 7",
  newWindow:
    "M14 4h6v6m0-6-9 9M10 5H5a1 1 0 0 0-1 1v13a1 1 0 0 0 1 1h13a1 1 0 0 0 1-1v-5",
  folder:
    "M2.5 17V6q0-2 2-2H9l3 3h7q2 0 2 2M3 19l2.5-8h17l-2.5 8q-.3 1-2 1H5q-2 0-2.5-2",
  history: "M3 4v6h6 M3 10a9 9 0 1 1 1 7 M12 7v5l3 2",
  info: "M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0M12 11v6M12 7v.5",
  pin: "M9 4l11 11M10 5l-5 7-3 1 9 9 1-4 7-4M6.5 17.5 2 22",
  sun: "M17 12a5 5 0 1 0-10 0 5 5 0 1 0 10 0M12 1v2m0 18v2M1 12h2m18 0h2M4 4l1.6 1.6m12.8 12.8L20 20M4 20l1.6-1.6M18.4 5.6 20 4",
  moon: "M21 14A9.5 9.5 0 1 1 10 3a8 8 0 0 0 11 11Z",
  sliders:
    "M3 7h3m6 0h9M3 17h9m6 0h3M12 7a3 3 0 1 1-6 0 3 3 0 0 1 6 0M18 17a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
  min: "M4 12h16",
  max: "M6 4h12q2 0 2 2v12q0 2-2 2H6q-2 0-2-2V6q0-2 2-2Z",
  restore: "M8 8V4h12v12h-4M4 8h12v12H4Z",
  close: "M5 5l14 14M5 19 19 5",
  volume: "M3 9h4l5-5v16l-5-5H3ZM16 8q4 4 0 8M19 5q6 7 0 14",
  mute: "M3 9h4l5-5v16l-5-5H3ZM16 9l6 6m0-6-6 6",
  order: "M3 6h17M3 12h17M3 18h14m-3-3 3 3-3 3",
  loop: "M3 10V8q0-3 3-3h13m-3-3 3 3-3 3M21 14v2q0 3-3 3H5m3-3-3 3 3 3",
  one: "M3 10V8q0-3 3-3h13m-3-3 3 3-3 3M21 14v2q0 3-3 3H5m3-3-3 3 3 3M10 11l2-2v6",
  shuffle:
    "M3 6h3c5 0 6 12 12 12h3l-3-3m0 6 3-3M3 18h3q2 0 3-2m5-9q2-1 4-1h3l-3-3m0 6 3-3",
  prev: "M5 5v14H4V5ZM19 5 9 12l10 7Z",
  next: "M19 5v14h1V5ZM5 5l10 7-10 7Z",
  play: "M7 4 20 12 7 20Z",
  pause: "M6 5h3v14H6ZM15 5h3v14h-3Z",
  stop: "M5 5h14v14H5Z",
  cc: "M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2M6 12h3m3 0h6M6 15h7m3 0h2",
  plus: "M12 4v16M4 12h16",
  grid: "M3 3h7v7H3ZM14 3h7v7h-7ZM3 14h7v7H3ZM14 14h7v7h-7Z",
  list: "M3 6h18M3 12h10M3 18h9M17 12l5 3.5-5 3.5Z",
  full: "M3 9V4h6M15 4h6v5M3 15v5h6M15 20h6v-5",
  exit: "M9 3v6H3M15 3v6h6M3 15h6v6M21 15h-6v6",
};
$("#symbols").innerHTML = Object.entries(paths)
  .map(
    ([k, v]) =>
      '<symbol id="i-' +
      k +
      '" viewBox="0 0 24 24"><path d="' +
      v +
      '" fill="' +
      (["play", "prev", "next", "pause"].includes(k)
        ? "currentColor"
        : "none") +
      '"/></symbol>',
  )
  .join("");
$$("[data-i]").forEach((b) =>
  b.insertAdjacentHTML("afterbegin", svg(b.dataset.i)),
);
for (let i = 0; i < 38; i++) {
  const y = 215 + i * 3.6;
  $("#waves g").insertAdjacentHTML(
    "beforeend",
    '<path opacity="' +
      (0.32 + 0.23 * Math.cos(i * 0.15)) +
      '" d="M-50 ' +
      (y + i * 1.6) +
      " C210 " +
      (30 + i * 10) +
      " 310 " +
      (490 - i * 3) +
      " 610 276 S 940 " +
      (70 + i * 10) +
      " 1250 " +
      (243 - i * 2.3) +
      '"/>',
  );
}
for (const dir of ["n", "s", "w", "e", "nw", "ne", "sw", "se"]) {
  const edge = document.createElement("div"),
    d = dir.length === 1 ? 5 : 9;
  edge.style.cssText =
    "cursor:" +
    dir +
    "-resize;" +
    (dir.includes("w")
      ? "left:0;width:" + d + "px"
      : dir.includes("e")
        ? "right:0;width:" + d + "px"
        : "left:8px;right:8px") +
    ";" +
    (dir.includes("n")
      ? "top:0;height:" + d + "px"
      : dir.includes("s")
        ? "bottom:0;height:" + d + "px"
        : "top:8px;bottom:8px");
  edge.onmousedown = (e) => {
    if (!e.button) send("resize", dir);
  };
  $("#edges").append(edge);
}
const bar = $("#seek"),
  vol = $("#volume"),
  aside = $("aside"),
  stage = $("#stage"),
  content = $("#content"),
  rate = $("#rate");
content.addEventListener("scroll", () => {
  $(".libraryHead")?.classList.toggle("scrolled", content.scrollTop > 1);
});
const button = (k) => $('[data-a="' + k + '"]');
const icon = (k, i) => {
  let b = button(k);
  if (b.dataset.i !== i) {
    b.innerHTML = svg(i);
    b.dataset.i = i;
  }
};
const baseSpeeds = [0.25, 0.5, 0.75, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4];
let speeds = baseSpeeds,
  menu = false;
/*library*/
/*controls*/
const defaults = {
  dark: true,
  glass: true,
  frost: 65,
  tint: 74,
  cardTint: 50,
  panelSizes: {},
  startupPanel: "queue",
  fixedTop: false,
  externalOpen: "new",
  speed: 1,
  saturation: 56,
  refraction: 67,
  font: "Segoe UI",
  size: 14,
  volume: 70,
  hw: "auto",
  hdr: "auto",
  vsr: false,
  rtx: false,
  vfg: false,
  fpsLimit: -1,
  resLimit: 2160,
  multiple: 2,
  autoUpdate: true,
  up: "]",
  down: "[",
  normal: "Backspace",
  toggle: "V",
  fast: 2,
  presets: [],
  thumbnails: true,
  seekMode: "auto",
  forward: 5,
  backward: 5,
  resume: true,
  mode: 0,
};
let p = { ...defaults },
  queue = [],
  historyList = [],
  fonts = [],
  thumb = false,
  vfg = false,
  downloading = false,
  vfgPercent = 0,
  vfgPrompt = false,
  vfgError = "",
  vfgRunning = false,
  vfgStatus = 0,
  frameRate = 0,
  drops = 0,
  infoOpen = false,
  version = "",
  checking = false,
  updateText = "",
  newer = false,
  doubleClick = 500,
  lastClick = 0,
  pendingSeek = false,
  dirRequest = 0,
  folderMode = "folder",
  folder = { items: [], path: "", parent: "" },
  panel = "",
  current = "",
  openedAt = 0,
  loaded = false,
  paused = true,
  ended = false,
  pos = 0,
  dur = 0,
  meta = {},
  full = false,
  seeking = false,
  pin = false,
  binding = "",
  timer,
  saveTimer,
  hideTimer,
  warning = "",
  lastSave = 0,
  revision = 0,
  overTop = false,
  secondary = false,
  failed = "";
const basename = (s) => s.split(/[\\/]/).pop();
const fmt = (t) => {
  t = Math.floor(Math.max(t, 0)) || 0;
  return [Math.floor(t / 3600), Math.floor(t / 60) % 60, t % 60]
    .slice(t >= 3600 ? 0 : 1)
    .map((x) => String(x).padStart(2, "0"))
    .join(":");
};
function toast(s, ms = 1900) {
  clearTimeout(timer);
  const el = $("#toast");
  el.textContent = s;
  el.hidden = false;
  wake();
  timer = setTimeout(() => (el.hidden = true), ms);
}
function save(edited = "") {
  clearTimeout(saveTimer);
  send(
    "save",
    { prefs: p, tabs, selectedTab, history: historyList },
    { revision: ++revision, edited },
  );
  lastSave = Date.now();
}
function later() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(save, 320);
}
function remember() {
  if (!loaded || !current) return;
  const entry = historyList.find((x) => x.path === current);
  if (entry && entry.opened === openedAt) {
    entry.pos = ended ? 0 : pos;
    entry.duration = dur;
    entry.finished = ended;
    if (panel === "queue")
      paintProgress(content.querySelector(".episode.active"), entry);
  }
}
function look() {
  const el = document.documentElement;
  el.classList.toggle("light", !p.dark);
  el.classList.toggle("solid", !p.glass);
  el.style.fontFamily =
    '"' + p.font.replace(/"/g, "") + '","Microsoft YaHei UI",sans-serif';
  el.style.fontSize = p.size + "px";
  icon("theme", p.dark ? "sun" : "moon");
  const bg = $("#panelBackdrop");
  bg.style.setProperty("--blur", 6 + p.frost * 0.23 + "px");
  bg.style.setProperty("--sat", 0.42 + p.saturation * 0.012);
  bg.style.setProperty(
    "--alpha",
    (p.dark ? 0.52 : 0.66) + p.tint * (p.dark ? 0.0036 : 0.0028),
  );
  if (!p.glass) backdrop("");
  send("look", p);
  layout();
  refreshCard();
}
/*panels*/
const backdrop = makeBackdrop($("#panelBackdrop"));
let cardHeight = 0,
  folded = false;
const clampSize = (n, min, max) => Math.min(max, Math.max(min, Math.round(n)));
function panelBounds(key) {
  const main = $("main");
  const info = key === "info";
  const both = infoOpen && current && panel;
  const width = Math.max(1, main.clientWidth - 26);
  const height = Math.max(1, main.clientHeight - 26);
  const minW = info ? 246 : 298;
  const reserved = both ? 12 + (info ? aside.offsetWidth : 246) : 0;
  const maxW = Math.max(
    1,
    Math.min(width - reserved, Math.max(minW, Math.floor(width * 0.76))),
  );
  const minH = info ? 124 : 214;
  return {
    width: (n) => clampSize(n, minW, maxW),
    height: (n) => clampSize(n, minH, height),
  };
}
function resizePanel(key, size) {
  if (!key) return;
  if (size.done) return save();
  if (size.reset) delete p.panelSizes[key];
  else {
    const limits = panelBounds(key);
    const dimensions = (p.panelSizes[key] ??= {});
    if (Number.isFinite(size.width))
      dimensions.width = limits.width(size.width);
    if (Number.isFinite(size.height))
      dimensions.height = limits.height(size.height);
  }
  layout();
  if (size.reset) save();
  else later();
}
addGrips(aside, "w", (size) => resizePanel(panel, size));
function layout() {
  document.body.classList.toggle("autoTop", !p.fixedTop);
  document.body.classList.toggle("overTop", overTop && !full);
  const px = (n) => Math.round(n * devicePixelRatio);
  function rect(el) {
    const { left, top, right, bottom } = el.getBoundingClientRect();
    return [px(left), px(top), px(right) - px(left), px(bottom) - px(top)];
  }
  const main = $("main");
  if (panel) {
    const limits = panelBounds(panel);
    const size = p.panelSizes[panel] || {};
    const width = limits.width(
      size.width || (panel === "queue" ? 30 : 26) * p.size,
    );
    aside.style.width = width + "px";
    aside.style.height = limits.height(size.height || main.clientHeight) + "px";
    main.style.setProperty("--side", width + "px");
  }
  const area = current ? rect(stage) : null;
  const pane = panel ? rect(aside) : null;
  let info = null,
    side = null;
  if (area && pane) {
    side = [pane[0] - area[0], pane[1] - area[1], pane[2], pane[3]];
  }
  if (area && loaded && infoOpen && cardHeight) {
    const limits = panelBounds("info"),
      size = p.panelSizes.info || {};
    const height = folded
      ? cardHeight
      : limits.height(size.height || cardHeight);
    info = [px(13), px(13), px(limits.width(size.width || 332)), px(height)];
  }
  const bar = current && !full && !p.fixedTop && overTop ? px(48) : 0;
  send("stage", area, { info, side, bar, glass: p.glass });
}
new ResizeObserver(layout).observe($("main"));
function wake() {
  clearTimeout(hideTimer);
  if (!full) document.body.classList.remove("hide");
  if (full && !panel && !document.body.classList.contains("hide"))
    hideTimer = setTimeout(() => {
      document.body.classList.add("hide");
      layout();
    }, 2000);
}
function pointer(y) {
  if (!full || panel) return;
  if (y >= innerHeight - 14) document.body.classList.remove("hide");
  if (y >= innerHeight - 90) wake();
}
function range(el) {
  el.style.setProperty(
    "--at",
    ((el.value - el.min) / (el.max - el.min)) * 100 + "%",
  );
}
function update() {
  $("#now").textContent = fmt(seeking ? +bar.value : pos);
  $("#end").textContent = fmt(dur);
  bar.disabled = !loaded || !dur;
  if (!seeking) {
    bar.max = dur || 1;
    bar.value = pos;
    range(bar);
  }
  icon("play", paused || !loaded ? "play" : "pause");
  const name = basename(current);
  if ($("#title").textContent !== name) {
    $("#title").textContent = name;
    $("#title").title = current;
    send("title", name ? name + "  ·  " : "");
  }
  $("#empty").hidden = !!current;
}
function play(file, start, keepPause = false) {
  lastClick = 0;
  if (failed) return toast(failed, 8000);
  if (!file) return;
  remember();
  let old = historyList.find((x) => keyPath(x.path) === keyPath(file));
  let t =
    start ??
    (p.resume && old?.pos >= 2 && old.pos < old.duration - 2 ? old.pos : 0);
  clearSeek();
  if (queue.includes(file)) playingTab = tabs[selectedTab];
  else if (!playingTab?.items.includes(file))
    playingTab = tabs.find((t) => t.items.includes(file));
  seeking = false;
  vfgStatus = frameRate = drops = 0;
  vfgRunning = false;
  backdrop("");
  current = file;
  revealBranch(playingTab, file);
  loaded = false;
  ended = false;
  paused = keepPause;
  pos = t;
  dur = old?.duration || 0;
  meta = {};
  warning = "";
  refreshCard();
  update();
  layout();
  send("play", file, { start: t, paused: keepPause });
  if (t > 0 && start == null) toast("从 " + fmt(t) + " 继续播放");
  if (panel && panel !== "folder") render();
  if (panel === "queue")
    content
      .querySelector(".episode.active")
      ?.scrollIntoView({ block: "nearest" });
}
function stop() {
  clearSeek();
  remember();
  send("stop");
  loaded = false;
  current = "";
  backdrop("");
  setInfo(false);
  ended = false;
  paused = true;
  pos = dur = 0;
  meta = {};
  if (full) send("full");
  update();
  layout();
  save();
  if (panel && panel !== "folder") render();
}
function openFiles(paths, append = false, separate = false) {
  document.body.classList.remove("drag");
  if (!paths.length) {
    toast("没有找到可播放的视频");
    return;
  }
  const sub = paths.filter((f) => /\.(srt|ass|ssa|sub|vtt|sup|idx)$/i.test(f));
  const list = paths.filter((f) => !sub.includes(f));
  if (list.length) {
    if (["folder", "history"].includes(panel) && !append) show("");
    if (!append) {
      const group = tabs.findIndex(
        (t, i) =>
          (i > 0 || separate) && list.every((path) => t.items.includes(path)),
      );
      selectTab(group > 0 ? group : 0);
      if (!selectedTab && !separate) queue.length = 0;
    }
    const before = queue.length;
    addGroup(tabs[selectedTab].root, list);
    if (append)
      toast(
        queue.length > before
          ? "已添加 " + (queue.length - before) + " 个视频"
          : "视频已在播放列表中",
      );
    if (!append || !current)
      play(queue.find((f) => keyPath(f) === keyPath(list[0])) || list[0]);
    else if (panel && panel !== "folder") render();
    save();
  }
  if (sub.length) {
    if (!current) return toast("请先打开视频");
    sub.forEach((f) => send("subfile", f));
  }
}
const modes = [
  ["order", "顺序播放"],
  ["loop", "列表循环"],
  ["one", "单个循环"],
  ["shuffle", "随机播放"],
];
function mode() {
  const [i, t] = modes[p.mode];
  icon("mode", i);
  button("mode").title = t;
  button("mode").classList.toggle("on", p.mode !== 0);
}
function skip(d, auto = false) {
  const list = playingTab?.items.includes(current) ? playingTab.items : queue;
  if (!list.length) return;
  let i = list.indexOf(current);
  if (auto && i < 0) return;
  if (i < 0) return play(list[d < 0 ? list.length - 1 : 0]);
  if (auto && p.mode === 2) return play(current, 0);
  if (auto && !p.mode && i === list.length - 1) return;
  let next =
    p.mode === 3 && list.length > 1
      ? (i + 1 + Math.floor(Math.random() * (list.length - 1))) % list.length
      : (i + d + list.length) % list.length;
  play(list[next], auto ? 0 : undefined);
}
function speed(s) {
  rate.value = p.speed = +s;
  send("speed", p.speed);
  save("speed");
  toast("播放速度  " + s + "×", 1100);
}
function volume(n) {
  vol.value = p.volume = Math.min(100, Math.max(0, n));
  range(vol);
  send("volume", p.volume);
  later();
}
function action(a) {
  switch (a) {
    case "open":
      return localBrowser("open");
    case "quit":
      remember();
      save();
      return send("quit");
    case "play":
      if (!loaded)
        return historyList.length && queue.includes(historyList[0].path)
          ? play(historyList[0].path)
          : queue.length
            ? play(queue[0])
            : action("open");
      return ended ? play(current, 0) : send("pause");
    case "stop":
      return stop();
    case "next":
      return skip(1);
    case "prev":
      return skip(-1);
    case "mode":
      p.mode = (p.mode + 1) % 4;
      mode();
      save();
      return toast(modes[p.mode][1]);
    case "pin":
      pin = !pin;
      button("pin").classList.toggle("on", pin);
      return send("pin", pin);
    case "theme":
      p.dark = !p.dark;
      look();
      save();
      if (panel === "settings") render();
      return;
    case "dismiss":
      return show("");
    case "info":
      return setInfo(!infoOpen);
    case "full":
      if (!current && !full) return;
      return send("full");
    case "queue":
    case "settings":
    case "history":
    case "tracks":
      return show(panel === a ? "" : a);
    default:
      send(a);
  }
}
$$("[data-a]").forEach((b) => (b.onclick = () => action(b.dataset.a)));
$("header").onmousedown = (e) => {
  if (!e.button && !e.target.closest("button") && e.detail === 1) send("drag");
};
$("header").ondblclick = (e) => {
  if (!e.target.closest("button")) action("max");
};
// Both the native video child and the WebView use the same gesture.
// Toggle on release. A second toggle restores the original state before fullscreen.
function videoClick(right = false) {
  if (closePop() || !loaded) return;
  if (right) {
    lastClick = 0;
    return action("queue");
  }
  const now = performance.now();
  const twice = lastClick && now - lastClick <= doubleClick;
  lastClick = twice ? 0 : now;
  action("play");
  if (twice) action("full");
}
stage.onclick = (e) => {
  if (!e.target.closest("button")) videoClick();
};
stage.ondblclick = (e) => {
  if (!current && !e.target.closest("button")) action("open");
};
stage.oncontextmenu = (e) => {
  e.preventDefault();
  action("queue");
};
stage.onwheel = (e) => {
  volume(p.volume - Math.sign(e.deltaY) * 3);
  toast("音量  " + p.volume + "%", 800);
};
document.onmousemove = (e) => pointer(e.clientY);
rate.onchange = () => {
  speed(rate.value);
  rate.blur();
};
vol.oninput = () => volume(+vol.value);
bar.oninput = () => {
  seeking = true;
  range(bar);
  update();
};
let seekShift = false;
bar.onpointerdown = (e) => {
  seekShift = e.shiftKey;
};
bar.onchange = () => {
  seeking = false;
  requestSeek(+bar.value, (p.seekMode !== "exact") !== seekShift);
  seekShift = false;
};
bar.onmousemove = (e) => {
  let tip = $("#tip");
  tip.hidden = !loaded;
  tip.style.left = e.offsetX + "px";
  tip.textContent = fmt((dur * e.offsetX) / bar.clientWidth);
};
bar.onmouseleave = () => ($("#tip").hidden = true);
function element(tag, text, parent = content, cls = "") {
  const el = document.createElement(tag);
  if (text != null) el.textContent = text;
  el.className = cls;
  parent.append(el);
  return el;
}
const heading = (t) => element("h3", t);
function row(label) {
  let r = element("div", null, content, "row");
  element("span", label, r);
  return r;
}
function btn(label, cb, parent = content, cls = "small") {
  let b = element("button", label, parent, cls);
  b.onclick = cb;
  return b;
}
function select(label, choices, value, change) {
  const s = element("select", null, row(label));
  for (const c of choices) {
    const [k, t] = Array.isArray(c) ? c : [c, c];
    s.add(new Option(t, k));
  }
  s.value = value;
  s.onchange = () => {
    s.blur();
    change(s.value);
  };
  return s;
}
function check(label, k, cb, value = p[k]) {
  let input = element("input", null, row(label));
  input.type = "checkbox";
  input.checked = value;
  input.onchange = () => cb(input.checked);
  return input;
}
function slider(label, k, min = 0, max = 100, apply = look) {
  const r = row(label),
    s = element("input", null, r),
    out = element("output", p[k], r);
  s.type = "range";
  s.setAttribute("aria-label", label);
  s.min = min;
  s.max = max;
  s.value = p[k];
  range(s);
  s.oninput = () => {
    out.textContent = p[k] = +s.value;
    range(s);
    apply();
    later();
  };
}
function show(next) {
  closePop();
  if (panel === "folder" && next !== "folder") ++dirRequest;
  panel = next;
  if (!next) backdrop("");
  binding = "";
  aside.hidden = !next;
  aside.classList.toggle("library", next === "queue");
  watcher.disconnect();
  visibleRows.clear();
  for (const k of ["settings", "queue", "history", "tracks"])
    button(k).classList.toggle("on", panel === k);
  layout();
  if (next) {
    render();
    content.scrollTop = 0;
    if (next === "queue")
      content
        .querySelector(".episode.active, .episode.recent")
        ?.scrollIntoView({ block: "nearest" });
    if (next === "tracks") send("info");
    if (next === "settings") save();
  }
  wake();
}
function change(k, v) {
  p[k] = v;
  if (
    ["hw", "hdr", "vsr", "rtx", "vfg"].includes(k) ||
    (p.vfg && ["fpsLimit", "resLimit", "multiple"].includes(k))
  ) {
    if (current) send("stop");
    send("config", p);
    if (current) play(current, pos, paused);
  } else if (k === "fixedTop") layout();
  else if (["dark", "glass", "font"].includes(k)) {
    look();
    if (k === "glass") setTimeout(() => send("status"), 700);
  }
  save(k);
}
function vfgLabel() {
  if (downloading)
    return vfgPercent >= 100
      ? "正在校验组件…"
      : "正在下载 · " + vfgPercent + "%";
  if (!vfg) return "按需下载 · 179.1 MiB";
  if (!p.vfg) return "已安装 · 支持 8 / 10 位 YUV";
  if (!loaded) return "已开启 · 等待播放";
  return vfgRunning
    ? "正在插帧 · NVIDIA VFG " + vfgStatus + "×"
    : {
        "-1": "已跳过 · 源帧率超出限制",
        "-2": "已跳过 · 分辨率超出限制",
        "-3": "已跳过 · 未知源帧率",
        "-4": "已跳过 · 已接近目标帧率",
      }[vfgStatus] || "等待生成中间帧";
}
function askVfg() {
  vfgPrompt = true;
  vfgError = "";
  render();
  $("#vfgConfirm")?.scrollIntoView({ block: "nearest" });
}
function startVfg() {
  if (downloading) return;
  vfgPrompt = false;
  downloading = true;
  vfgPercent = 0;
  vfgError = "";
  render();
  send("vfgDownload");
}
function vfgSettings() {
  heading("NVIDIA VFG 插帧");
  const sw = check("生成中间帧", "vfg", (v) => {
    if (v && !vfg) {
      sw.checked = false;
      askVfg();
      return;
    }
    vfgRunning = false;
    change("vfg", v);
    render();
  });
  sw.disabled = downloading;
  const info = element("div", null, content, "vfgBox");
  element("span", vfgLabel(), info).id = "vfgLabel";
  if (downloading) {
    btn("取消", () => send("vfgCancel"), info);
    let bar = element("progress", null, content);
    bar.id = "vfgProgress";
    bar.max = 100;
    bar.value = vfgPercent;
  } else if (!vfg && !vfgPrompt) {
    btn(vfgError ? "重试" : "下载", askVfg, info).id = "getVfg";
  }
  if (vfgPrompt) {
    element(
      "p",
      "适用于 RTX 40 / 50 系列。从 NVIDIA 官方源下载，安装约占 204 MiB。继续即表示接受 NVIDIA 软件许可、AI 产品专用条款及开放模型许可。",
    );
    let r = element("div", null, content, "buttonrow");
    btn("许可说明", () => send("terms"), r);
    btn(
      "取消",
      () => {
        vfgPrompt = false;
        render();
      },
      r,
    );
    btn("同意并启用", startVfg, r).id = "vfgConfirm";
  }
  if (vfgError) element("p", vfgError);
  select(
    "帧率条件",
    [
      [-1, "≤ 屏幕刷新率的一半"],
      [24, "≤ 24 fps"],
      [30, "≤ 30 fps"],
      [60, "≤ 60 fps"],
      [0, "不限"],
    ],
    p.fpsLimit,
    (v) => change("fpsLimit", +v),
  );
  select(
    "分辨率条件",
    [
      [720, "≤ 720p"],
      [1080, "≤ 1080p"],
      [1440, "≤ 1440p"],
      [2160, "≤ 4K"],
      [0, "不限"],
    ],
    p.resLimit,
    (v) => change("resLimit", +v),
  );
  select(
    "目标倍率",
    [
      [0, "自动 · 屏幕刷新率"],
      [-1, "自动 · 半刷新率"],
      ...[2, 3, 4, 5, 6, 7, 8].map((x) => [x, x + "×"]),
    ],
    p.multiple,
    (v) => {
      change("multiple", +v);
      render();
    },
  );
  element(
    "p",
    p.multiple > 0
      ? "每两帧之间生成 " + (p.multiple - 1) + " 帧。倍率越高，显卡负载越大。"
      : "选择不超过目标的最大整数倍率，最高 8×。" +
          (p.multiple === -1 ? "屏幕低于 100 Hz 时使用完整刷新率。" : ""),
  );
}
function settings() {
  const sections = element("nav", null, content, "sectionLinks");
  for (const [label, target] of [
    ["外观", "外观"],
    ["跳转", "跳转"],
    ["增强", "NVIDIA RTX"],
    ["倍速", "倍速快捷键"],
    ["系统", "资源管理器"],
  ]) {
    btn(
      label,
      () => {
        const h = $$("#content h3").find((x) =>
          x.textContent.startsWith(target),
        );
        if (h)
          content.scrollTop +=
            h.getBoundingClientRect().top -
            sections.getBoundingClientRect().bottom -
            5;
      },
      sections,
      "",
    );
  }
  heading("外观");
  select(
    "启动时显示",
    [
      ["queue", "播放列表"],
      ["history", "播放历史"],
    ],
    p.startupPanel,
    (v) => change("startupPanel", v),
  ).id = "startupPanel";
  select(
    "顶部工具栏",
    [
      ["auto", "悬浮隐藏"],
      ["fixed", "固定显示"],
    ],
    p.fixedTop ? "fixed" : "auto",
    (v) => change("fixedTop", v === "fixed"),
  );
  check("深色模式", "dark", (v) => change("dark", v));
  select("界面字体", fonts, p.font, (v) => change("font", v));
  slider("文字大小", "size", 12, 20);
  heading("玻璃效果");
  check("rf-glass", "glass", (v) => change("glass", v));
  slider("磨砂度", "frost");
  slider("折射度", "refraction");
  slider("饱和度", "saturation");
  slider("色调浓度", "tint");
  slider("信息卡浓度", "cardTint", 0, 100, refreshCard);
  element("p", "", content).id = "glassState";
  send("status");
  heading("播放与输出");
  check("记住播放进度", "resume", (v) => change("resume", v));
  select(
    "硬件解码",
    [
      ["auto", "自动 · D3D11 优先"],
      ["copy", "D3D11 回读"],
      ["no", "软件解码"],
    ],
    p.hw,
    (v) => change("hw", v),
  );
  select(
    "HDR",
    [
      ["auto", "适配显示器"],
      ["native", "原生 HDR 输出"],
      ["sdr", "映射到 SDR"],
    ],
    p.hdr,
    (v) => change("hdr", v),
  );
  seekOptions();
  heading("NVIDIA RTX 视频增强");
  check("视频超分辨率 · VSR", "vsr", (v) => change("vsr", v));
  check("RTX 视频 HDR", "rtx", (v) => change("rtx", v));
  element(
    "p",
    "RTX HDR 仅转换 SDR 片源。VSR 最高放大至 4K，已达 4K 时自动跳过。",
  );
  vfgSettings();
  if (warning) element("p", warning);
  heading("倍速快捷键");
  const binds = [
    ["down", "降低倍速"],
    ["up", "提高倍速"],
    ["normal", "恢复原速"],
    ["toggle", "切换倍速"],
  ];
  for (const [k, t] of binds) captureButton(row(t), k, p[k]);
  select(
    "切换目标",
    speeds.filter((n) => n !== 1).map((n) => [n, n + "×"]),
    p.fast,
    (v) => change("fast", +v),
  );
  fixedSpeeds();
  heading("资源管理器");
  select(
    "外部视频打开方式",
    [
      ["new", "新窗口"],
      ["current", "当前窗口"],
    ],
    p.externalOpen,
    (v) => change("externalOpen", v),
  ).id = "externalOpen";
  check("在 GlassPlayer 中打开", "menu", (v) => send("menu", v), menu);
  btn("注册并设置默认应用", () => send("defaults"));
  element(
    "p",
    "在 Windows 默认应用中选择视频格式。Windows 11 的右键菜单入口位于「显示更多选项」。",
  );
  check("视频缩略图", "thumb", (v) => send("thumb", v), thumb);
  element("p", "仅为当前用户注册。关闭后恢复原处理器，移动文件夹前请先关闭。");
  heading("GlassPlayer  " + version);
  check("启动时自动检查更新", "autoUpdate", (v) => {
    change("autoUpdate", v);
    if (v) checkUpdates();
  });
  element("p", updateText || "检查 GitHub 上的最新正式版。", content).id =
    "updateStatus";
  const links = element("div", null, content, "buttonrow");
  btn(checking ? "检查中…" : "检查更新", checkUpdates, links).id =
    "checkUpdates";
  btn("项目主页", () => send("link", "home"), links);
  btn("发布页", () => send("link", "releases"), links).id = "releaseLink";
  btn("重置播放器设置", () => {
    p = structuredClone(defaults);
    refreshRates();
    send("speed", p.speed);
    look();
    mode();
    volume(p.volume);
    change("hw", p.hw);
    save("reset");
    render();
  });
}
function localBrowser(mode) {
  folderMode = mode;
  folder = { items: [], path: "", parent: "" };
  show("folder");
  const path = current || historyList[0]?.path || "";
  browseFolder(path.slice(0, path.lastIndexOf("\\") + 1));
}
function browseFolder(path, add = false) {
  const note = $("#folderNote");
  if (note) note.textContent = add ? "正在扫描文件夹和子目录…" : "正在读取…";
  send(add ? "addFolder" : "directories", path, {
    request: ++dirRequest,
    subtitle: folderMode === "sub",
    file: folderMode !== "folder",
  });
}
function renderFolder() {
  const nav = element("div", null, content, "buttonrow");
  btn(
    "返回",
    () =>
      show(
        folderMode === "open" ? "" : folderMode === "sub" ? "tracks" : "queue",
      ),
    nav,
  );
  btn("此电脑", () => browseFolder(""), nav);
  if (folder.path) btn("上一级", () => browseFolder(folder.parent), nav);
  const path = element("input", null, content);
  path.id = "folderPath";
  path.placeholder =
    folderMode === "folder"
      ? "粘贴文件夹路径，按回车浏览"
      : "粘贴文件或文件夹路径";
  path.value = folder.path;
  path.onfocus = () => path.select();
  path.onkeydown = (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      browseFolder(path.value);
    }
    if (e.key === "Escape") show("queue");
    e.stopPropagation();
  };
  const buttons = element("div", null, content, "buttonrow");
  btn("浏览", () => browseFolder(path.value), buttons);
  if (folderMode === "folder")
    btn("添加此文件夹", () => browseFolder(path.value, true), buttons).id =
      "addFolder";
  element(
    "p",
    folder.path
      ? folderMode === "folder"
        ? "此层有 " +
          folder.count +
          " 个视频。添加后会建立独立标签，子文件夹可展开。"
        : "选择文件 · " + folder.count + " 项"
      : "选择磁盘或输入文件夹路径。",
    content,
  ).id = "folderNote";
  if (folderMode !== "folder") {
    const selected = new Set(),
      mode = folderMode;
    btn(
      "系统选择",
      () => {
        const input = document.createElement("input");
        input.type = "file";
        input.multiple = mode !== "sub";
        if (mode === "sub") input.accept = ".srt,.ass,.ssa,.sub,.vtt,.sup,.idx";
        input.onchange = () => {
          if (!input.files.length) return;
          show(mode === "append" ? "queue" : "");
          window.chrome.webview.postMessageWithAdditionalObjects(
            mode,
            Array.from(input.files),
          );
        };
        input.click();
      },
      buttons,
    );
    const add = btn(
      "确定",
      () => {
        show(mode === "append" ? "queue" : "");
        openFiles([...selected], mode === "append");
      },
      buttons,
    );
    add.hidden = true;
    for (const f of folder.videos || []) {
      const line = element("div", null, content, "fileLine");
      if (mode !== "sub") {
        const check = element("input", null, line);
        check.type = "checkbox";
        check.title = "多选";
        check.onchange = () => {
          if (check.checked) selected.add(f);
          else selected.delete(f);
          add.hidden = !selected.size;
          add.textContent = "确定 · " + selected.size;
        };
      }
      const b = btn(
        "",
        () => {
          show(folderMode === "append" ? "queue" : "");
          openFiles([f], folderMode === "append");
        },
        line,
        "dir",
      );
      b.title = f;
      b.innerHTML = svg(folderMode === "sub" ? "cc" : "play");
      element("span", basename(f), b);
    }
  }
  for (const f of folder.items) {
    const b = btn("", () => browseFolder(f), content, "dir");
    b.title = f;
    b.innerHTML = svg("folder");
    element("span", basename(f) || f, b);
  }
}
function render() {
  closePop();
  const old = content.scrollTop;
  watcher.disconnect();
  visibleRows.clear();
  content.replaceChildren();
  $("h2").textContent = {
    folder: {
      folder: "添加文件夹",
      open: "打开视频",
      append: "添加视频",
      sub: "加载字幕",
    }[folderMode],
    history: "播放历史",
    queue: "播放列表",
    settings: "设置",
    tracks: "音轨和字幕",
    info: "视频信息",
  }[panel];
  if (panel === "settings") settings();
  if (panel === "folder") renderFolder();
  if (panel === "queue") {
    element("span", queue.length, $("h2"), "count");
    renderQueue();
  }
  if (panel === "history") {
    let r = element("div", null, content, "buttonrow");
    btn(
      "清空",
      () => {
        historyList = [];
        render();
        save();
      },
      r,
    );
    const items = historyList.map((x) => x.path);
    if (!items.length) element("p", "播放过的视频会显示在这里。");
    items.forEach((file, i) => {
      const li = element(
          "div",
          null,
          content,
          "item" + (current === file ? " active" : ""),
        ),
        entry = historyList.find((x) => x.path === file);
      li.title = file;
      let d = element("div", null, li);
      element("b", basename(file), d);
      element(
        "small",
        entry?.finished
          ? "已看完 · " + fmt(entry.duration)
          : entry?.duration
            ? fmt(entry.pos) + " / " + fmt(entry.duration)
            : file,
        d,
      );
      li.onclick = () => {
        if (!queue.includes(file)) {
          const i = tabs.findIndex((t) => t.items.includes(file));
          selectTab(Math.max(0, i));
          if (i < 0) queue.push(file);
        }
        play(file);
        save();
      };
      const b = btn(
        "",
        (e) => {
          e.stopPropagation();
          historyList.splice(i, 1);
          render();
          save();
        },
        li,
        "",
      );
      b.innerHTML = svg("close");
      b.title = "移除";
    });
  }
  if (panel === "tracks") {
    for (const [k, label] of [
      ["audio", "音轨"],
      ["sub", "字幕"],
    ]) {
      let tracks = (meta.tracks || [])
        .filter((t) => t.type === k)
        .map((t) => [
          t.id,
          [t.id, t.lang, t.title, t.codec].filter(Boolean).join(" · "),
        ]);
      select(
        label,
        [["no", "关闭"], ...tracks],
        meta[k === "sub" ? "sid" : "aid"] || "no",
        (v) => send(k, v),
      );
    }
    btn("加载本地字幕", () => localBrowser("sub"));
  }
  content.scrollTop = old;
  $(".libraryHead")?.classList.toggle("scrolled", content.scrollTop > 1);
}
function checkUpdates() {
  if (checking) return;
  checking = true;
  if ($("#checkUpdates")) $("#checkUpdates").textContent = "检查中…";
  send("update");
}
function setInfo(on) {
  if (on && !current) return toast("请先打开视频");
  infoOpen = on;
  button("info").classList.toggle("on", on);
  if (on) send("info");
  layout();
  refreshCard();
}
function refreshCard() {
  if (!infoOpen || !loaded) return send("card", null);
  const m = meta,
    rows = [];
  const add = (k, v, id) => {
    if (v || id) rows.push([k, v, id]);
  };
  const fps = (n) => (+n).toFixed(3) + " fps";
  const size = m.width && m.width + " × " + m.height;
  const hw = m["hwdec-current"];
  const output = [
    m["video-target-params/primaries"],
    m["video-target-params/gamma"],
  ]
    .filter(Boolean)
    .join(" · ");
  const color = [m["video-params/primaries"], m["video-params/gamma"]]
    .filter(Boolean)
    .join(" · ");
  const sub = [
    m["audio-codec-name"],
    m["audio-params/hr-channels"],
    +m["audio-params/samplerate"]
      ? +m["audio-params/samplerate"] / 1000 + " kHz"
      : "",
  ]
    .filter(Boolean)
    .join(" · ");
  const filters = [
    vfgRunning ? "VFG " + vfgStatus + "×" : "",
    m.vf?.includes("scaling-mode=nvidia") ? "VSR" : "",
    m.vf?.includes("true-hdr=yes") &&
    !["pq", "hlg", "st2084"].includes(m["video-params/gamma"])
      ? "RTX HDR"
      : "",
  ]
    .filter(Boolean)
    .join(" · ");
  add("源帧率", +m["container-fps"] ? fps(m["container-fps"]) : "—");
  add("当前帧率", "", "fps");
  add("增强", filters);
  add("显示输出", output);
  add("解码器", hw === "no" ? "软件解码" : hw);
  add("视频编码", m["video-format"]?.toUpperCase());
  add("丢帧", "", "drops");
  add("时长", fmt(dur));
  add("视频格式", m["video-codec"]);
  add("像素格式", m["video-params/pixelformat"]?.toUpperCase());
  add(
    "视频码率",
    +m["video-bitrate"] ? Math.round(m["video-bitrate"] / 1000) + " kbps" : "",
  );
  add(
    "输出尺寸",
    m["video-out-params/w"] &&
      m["video-out-params/w"] + " × " + m["video-out-params/h"],
  );
  add("显示器", +m["display-fps"] ? +m["display-fps"] + " Hz" : "");
  add("色彩矩阵", m["video-params/colormatrix"]);
  add(
    "杜比视界",
    m["video-params/dovi-profile"] || m["video-params/dolbyvision"],
  );
  add("音频", sub);
  add("渲染器", m["current-vo"]);
  add("容器", m["file-format"]);
  add("引擎", m["mpv-version"]);
  add("FFmpeg", m["ffmpeg-version"]);
  const list = playingTab?.items || queue;
  const i = list.indexOf(current);
  send("card", {
    glass: p.glass,
    frost: p.frost,
    saturation: p.saturation,
    cardTint: p.cardTint,
    refraction: p.refraction,
    font: p.font,
    dark: p.dark,
    size: p.size,
    name: basename(current),
    path: current,
    summary: [
      size,
      basename(current).split(".").pop().toUpperCase(),
      +m["file-size"] ? (m["file-size"] / 1048576).toFixed(1) + " MiB" : "",
    ]
      .filter(Boolean)
      .join("　·　"),
    index: i < 0 ? "" : i + 1 + " / " + list.length,
    badge: color || "读取中…",
    rows,
    fps: paused ? "已暂停" : frameRate ? fps(frameRate) : "采样中…",
    drops: String(drops),
  });
}
function receive(v) {
  switch (v.event) {
    case "preview":
      onPreview(v);
      break;
    case "groups":
      importGroups(v.groups, v.append);
      break;
    case "menu":
      menu = v.on;
      if (v.error) toast(v.error);
      if (panel === "settings") render();
      break;
    case "seekReady":
      finishSeek(v.ticket);
      break;
    case "update":
      checking = false;
      newer = v.newer;
      updateText = v.text;
      button("settings").classList.toggle("hasUpdate", newer);
      if ($("#updateStatus")) {
        $("#updateStatus").textContent = updateText;
        $("#checkUpdates").textContent = "检查更新";
      }
      if (newer && !full) toast(updateText + "，请在设置中查看发布页", 5500);
      break;
    case "cardHeight":
      ({ height: cardHeight, folded } = v.value);
      layout();
      break;
    case "cardResize":
      if (infoOpen) resizePanel("info", v.value);
      break;
    case "cardAction":
      if (v.value === "close") setInfo(false);
      if (v.value === "reveal") send("reveal", current);
      break;
    case "cardKey":
      document.dispatchEvent(new KeyboardEvent("keydown", v.value));
      break;
    case "topHover":
      overTop = v.over;
      if (!p.fixedTop && !full) layout();
      break;
    case "focused":
      if (version) save();
      break;
    case "sessionSync":
      if (v.revision !== revision) break;
      for (const key of ["externalOpen", "startupPanel"]) {
        if (typeof v[key] !== "string") continue;
        p[key] = v[key];
        const input = $("#" + key);
        if (input) input.value = p[key];
      }
      if (!Array.isArray(v.history)) break;
      historyList = v.history;
      if (panel === "history") render();
      if (panel === "queue") refreshProgress();
      break;
    case "pointer":
      pointer(v.y);
      break;
    case "videoClick":
      videoClick(v.right);
      break;
    case "init":
      version = v.version;
      doubleClick = v.doubleClick || 500;
      p = { ...structuredClone(defaults), ...v.session?.prefs };
      p.panelSizes ??= {};
      document.body.classList.toggle("max", v.max);
      historyList = v.session?.history || [];
      secondary = !!v.secondary;
      if (!(p.speed >= 0.25 && p.speed <= 4)) p.speed = 1;
      restoreTabs(v.session);
      menu = v.menu;
      refreshRates();
      fonts = v.fonts;
      thumb = v.thumb;
      vfg = v.vfg;
      if (!vfg) p.vfg = false;
      send("speed", p.speed);
      mode();
      look();
      volume(p.volume);
      send("config", p);
      update();
      if (v.paths.length) openFiles(v.paths, false, secondary);
      else show(p.startupPanel === "history" ? "history" : "queue");
      icon("max", v.max ? "restore" : "max");
      setTimeout(() => send("status"), 1200);
      if (p.autoUpdate && !secondary)
        setTimeout(() => {
          if (p.autoUpdate) checkUpdates();
        }, 1500);
      // Wait for the restored theme and the first composed WebView frame.
      let fallback = setTimeout(() => send("painted"), 700);
      requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          clearTimeout(fallback);
          setTimeout(() => send("painted"), 55);
        }),
      );
      break;
    case "directories":
      if (v.request !== dirRequest || panel !== "folder") return;
      if (v.error) {
        $("#folderNote").textContent = v.error;
        return;
      }
      if (v.file) {
        show(folderMode === "append" ? "queue" : "");
        openFiles([v.file], folderMode === "append");
        return;
      }
      folder = v.data;
      render();
      content.scrollTop = 0;
      break;
    case "open":
      if (v.folder) {
        if (v.request !== dirRequest) return;
        importGroups([{ root: v.root, paths: v.paths }], true);
        return;
      }
      openFiles(v.paths, v.append);
      break;
    case "drag":
      document.body.classList.toggle("drag", v.on);
      break;
    case "size":
      if (v.full && !full) {
        show("");
        setInfo(false);
        $("#toast").hidden = true;
        document.body.classList.add("hide");
      }
      full = v.full;
      document.body.classList.toggle("full", full);
      document.body.classList.toggle("max", v.max);
      icon("max", v.max ? "restore" : "max");
      icon("full", full ? "exit" : "full");
      wake();
      layout();
      break;
    case "loaded":
      if (
        !current ||
        v.path.replaceAll("/", "\\").toLowerCase() !==
          current.replaceAll("/", "\\").toLowerCase()
      )
        return;
      loaded = true;
      openedAt = Date.now();
      historyList = [
        { path: current, pos, duration: dur, opened: openedAt },
        ...historyList.filter((x) => keyPath(x.path) !== keyPath(current)),
      ];
      update();
      layout();
      save();
      wake();
      if (panel === "queue") refreshProgress();
      else if (panel && panel !== "folder") render();
      break;
    case "tick":
      if (!loaded) return;
      vfgRunning = !!v.vfgActive;
      vfgStatus = v.vfgStatus;
      drops = +v["frame-drop-count"] || 0;
      frameRate =
        v.seeking === "yes"
          ? 0
          : (+v["estimated-vf-fps"] || 0) * (+v.speed || 1);
      if ($("#vfgLabel")) $("#vfgLabel").textContent = vfgLabel();
      if (pendingSeek) return;
      if (v["time-pos"] !== "") pos = +v["time-pos"];
      if (+v.duration) dur = +v.duration;
      const wasPaused = paused;
      paused = v.pause === "yes";
      if (infoOpen) refreshCard();
      if (wasPaused !== paused) {
        wake();
        if (paused) later();
      }
      icon("mute", v.mute === "yes" || !+v.volume ? "mute" : "volume");
      if (document.activeElement !== vol) {
        vol.value = +v.volume;
        range(vol);
      }
      if (document.activeElement !== rate && +v.speed > 0)
        rate.value = +v.speed;
      update();
      const eof = v["eof-reached"] === "yes";
      if (!ended && eof) {
        ended = true;
        remember();
        save();
        skip(1, true);
      } else {
        ended = eof;
        remember();
        if (Date.now() - lastSave > 2500 && !paused) save();
      }
      break;
    case "info":
      meta = v.data;
      if (infoOpen) refreshCard();
      if (panel === "tracks") render();
      break;
    case "status":
      if ($("#glassState"))
        $("#glassState").textContent = {
          running: "正在渲染",
          starting: "正在启动",
          off: "已关闭",
          failed: "初始化失败，已切换为纯色",
        }[v.data.state];
      if (v.data.state === "failed")
        document.documentElement.classList.add("solid");
      break;
    case "vfgProgress":
      vfgPercent = Math.floor((100 * v.done) / v.total);
      if ($("#vfgLabel")) $("#vfgLabel").textContent = vfgLabel();
      if ($("#vfgProgress")) $("#vfgProgress").value = vfgPercent;
      break;
    case "vfgDone":
      downloading = false;
      vfg = v.ok;
      vfgError = v.ok || v.text === "已取消" ? "" : v.text;
      if (v.ok) {
        change("vfg", true);
        toast("VFG 已安装并开启");
      } else toast(v.text || "下载失败", 3300);
      if (panel === "settings") render();
      break;
    case "thumb":
      thumb = v.on;
      toast(thumb ? "已启用视频缩略图" : "已恢复原缩略图处理器");
      break;
    case "fatal":
      failed = v.text;
      toast(failed, 60000);
      break;
    case "vfgFailed":
      if (p.vfg) {
        vfgRunning = false;
        change("vfg", false);
        warning =
          "插帧初始化失败，已关闭 VFG。请检查显卡、驱动或片源格式。 " + v.text;
        if (panel === "settings") render();
        toast("VFG 未能启动，已恢复普通播放", 3500);
      }
      break;
    case "warning":
      if (warning !== v.text) {
        warning = v.text;
        toast(warning, 3400);
      }
      break;
    case "error":
      if (["jump", "seek"].includes(v.op)) clearSeek();
      if (v.op === "config" && p.vfg) {
        vfgRunning = false;
        vfg = false;
        vfgError = v.text;
        change("vfg", false);
        if (panel === "settings") render();
      }
      if (v.op === "play") stop();
      toast(v.text, 4500);
      break;
  }
}
function combo(e) {
  const key = e.key.length === 1 ? e.key.toUpperCase() : e.key;
  return [
    e.ctrlKey ? "Ctrl" : "",
    e.altKey ? "Alt" : "",
    e.shiftKey ? "Shift" : "",
    key,
  ]
    .filter(Boolean)
    .join("+");
}
const keys = {
  "Ctrl+O": "open",
  "Ctrl+,": "settings",
  " ": "play",
  F: "full",
  F11: "full",
  M: "mute",
  S: "stop",
  T: "tracks",
  L: "queue",
  H: "history",
  I: "info",
  PageDown: "next",
  PageUp: "prev",
  ",": "prevFrame",
  ".": "nextFrame",
};
document.addEventListener("keydown", (e) => {
  let k = combo(e);
  if (k === "Escape" && closePop()) {
    e.preventDefault();
    return;
  }
  if (binding) {
    e.preventDefault();
    if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return;
    bindKey(k);
    return;
  }
  const fixed = p.presets.find((x) => x.key && x.key === k);
  if (
    e.target.tagName === "SELECT" &&
    ["ArrowDown", "ArrowUp", " ", "Enter"].includes(k)
  )
    return;
  if (k === "Escape") {
    if (panel) show("");
    else if (infoOpen) setInfo(false);
    else if (full) send("full");
  } else if (fixed) speed(fixed.speed);
  else if (k === p.down || k === p.up)
    speed(
      speeds[
        Math.max(
          0,
          Math.min(
            speeds.length - 1,
            speeds.indexOf(+rate.value) + (k === p.up ? 1 : -1),
          ),
        )
      ],
    );
  else if (k === p.normal) speed(1);
  else if (k === p.toggle) speed(+rate.value === p.fast ? 1 : p.fast);
  else if (
    ["ArrowRight", "ArrowLeft", "Shift+ArrowRight", "Shift+ArrowLeft"].includes(
      k,
    )
  )
    jumpBy(e.key === "ArrowRight" ? 1 : -1, !!e.shiftKey);
  else if (k === "ArrowUp" || k === "ArrowDown")
    volume(p.volume + (k === "ArrowUp" ? 5 : -5));
  else if (keys[k]) action(keys[k]);
  else return;
  e.preventDefault();
  wake();
});
send("ready");
