// Keep the playing tab independent from the tab being browsed.
let tabs = [],
  selectedTab = 0,
  playingTab = null;
function restoreTabs(session) {
  tabs = (session?.tabs || []).filter(
    (t) => Array.isArray(t.items) && typeof t.root === "string",
  );
  if (!tabs.length) tabs.push({ root: "", items: session?.queue || [] });
  selectTab(tabs[session?.selectedTab] ? session.selectedTab : 0);
}
function selectTab(i) {
  selectedTab = i;
  queue = tabs[i].items;
}
const keyPath = (s) =>
  s.replaceAll("/", "\\").replace(/\\+$/, "").toLowerCase();
function addGroup(root, paths) {
  let i = tabs.findIndex((t) => keyPath(t.root) === keyPath(root));
  if (i < 0) i = tabs.push({ root, items: [] }) - 1;
  selectTab(i);
  const seen = new Set(queue.map(keyPath));
  for (const path of paths) {
    if (!seen.has(keyPath(path))) {
      seen.add(keyPath(path));
      queue.push(path);
    }
  }
}
function importGroups(groups, append) {
  document.body.classList.remove("drag");
  let first = null,
    firstTab;
  for (const { root, paths } of groups) {
    if (!paths.length) continue;
    if (!root) {
      openFiles(paths, append);
      continue;
    }
    addGroup(root, paths);
    if (!first) {
      first =
        queue.find((file) => keyPath(file) === keyPath(paths[0])) || paths[0];
      firstTab = selectedTab;
    }
  }
  if (first) {
    selectTab(firstTab);
    if (!current || !append) play(first);
    else if (queue.includes(current)) {
      playingTab = tabs[selectedTab];
      refreshCard();
    }
    show("queue");
    save();
  } else if (!groups.some((g) => g.paths.length)) toast("没有找到可播放的视频");
}
function closeTab(i) {
  if (playingTab === tabs[i]) {
    playingTab = null;
    refreshCard();
  }
  const active = tabs[selectedTab];
  tabs.splice(i, 1);
  selectTab(Math.max(0, tabs.indexOf(active)));
  render();
  save();
}
const cache = new Map(),
  visibleRows = new Set();
let busy = false;
const watcher = new IntersectionObserver(
  (entries) => {
    for (const e of entries) {
      if (e.isIntersecting && e.target.isConnected) visibleRows.add(e.target);
      else visibleRows.delete(e.target);
    }
    pump();
  },
  { root: content, rootMargin: "64px" },
);
function pump() {
  if (busy || panel !== "queue" || pendingSeek || seeking) return;
  for (const el of visibleRows) {
    if (!el.isConnected || el.done) continue;
    const path = el.title;
    const data = cache.get(path);
    if (data && (!p.thumbnails || data.thumbnail)) {
      paintItem(el, data);
    } else {
      busy = true;
      send("preview", path, { thumbnail: p.thumbnails });
      return;
    }
  }
}
function onPreview(data) {
  busy = false;
  cache.set(data.path, data);
  if (cache.size > 150) cache.delete(cache.keys().next().value);
  pump();
}
function paintItem(el, d) {
  el.done = true;
  const [time, detail, bytes] = el.querySelectorAll("time,small");
  if (+d.duration) time.textContent = fmt(+d.duration);
  detail.textContent = [
    d.codec?.toUpperCase() || basename(d.path).split(".").pop().toUpperCase(),
    +d.width && +d.height ? d.width + " × " + d.height : "",
    +d.fps ? (+d.fps).toFixed(2).replace(/\.00$/, "") + " fps" : "",
  ]
    .filter(Boolean)
    .join(" · ");
  bytes.textContent =
    d.bytes >= 1073741824
      ? (d.bytes / 1073741824).toFixed(2) + " GB"
      : d.bytes
        ? (d.bytes / 1048576).toFixed(1) + " MB"
        : "";
  const canvas = el.querySelector("canvas");
  if (!canvas || !d.pixels) return;
  canvas.width = d.w;
  canvas.height = d.h;
  const ctx = canvas.getContext("2d"),
    image = ctx.createImageData(d.w, d.h);
  const b = atob(d.pixels);
  for (let i = 0; i < b.length; i += 4) {
    image.data[i] = b.charCodeAt(i + 2);
    image.data[i + 1] = b.charCodeAt(i + 1);
    image.data[i + 2] = b.charCodeAt(i);
    image.data[i + 3] = 255;
  }
  ctx.putImageData(image, 0, 0);
}
function renderQueue() {
  const head = element("div", null, content, "libraryHead");
  const strip = element("div", null, head, "tabs");
  strip.onwheel = (e) => {
    if (strip.scrollWidth > strip.clientWidth) {
      e.preventDefault();
      strip.scrollLeft += e.deltaY;
    }
  };
  tabs.forEach((tab, i) => {
    const cell = element(
      "div",
      null,
      strip,
      "tab" + (i === selectedTab ? " chosen" : ""),
    );
    const name = tab.root
      ? basename(tab.root.replace(/[\\/]+$/, "")) || tab.root
      : "默认";
    btn(
      name,
      () => {
        selectTab(i);
        render();
        content.scrollTop = 0;
        save();
      },
      cell,
      "tabName",
    ).title = tab.root || "默认播放列表";
    if (i)
      btn("×", () => closeTab(i), cell, "tabClose").title =
        "关闭此列表，保留磁盘文件";
  });
  const ops = element("div", null, head, "buttonrow");
  btn("添加视频", () => localBrowser("append"), ops);
  btn("＋ 文件夹", () => localBrowser("folder"), ops).title = "添加为独立列表";
  const toggle = btn(
    "缩略图",
    () => {
      p.thumbnails = !p.thumbnails;
      render();
      save();
    },
    ops,
  );
  toggle.classList.toggle("on", p.thumbnails);
  toggle.setAttribute("aria-pressed", p.thumbnails);
  btn(
    "清空",
    () => {
      queue.length = 0;
      render();
      save();
    },
    ops,
  ).disabled = !queue.length;
  if (!queue.length) element("p", "添加视频，或拖入多个文件夹分别建立列表。");
  const old = new Map(historyList.map((x) => [x.path, x]));
  queue.forEach((file, i) => {
    const el = element(
      "div",
      null,
      content,
      "episode" + (current === file ? " active" : ""),
    );
    el.title = file;
    if (p.thumbnails) element("canvas", null, el);
    const lines = element("div", null, el, "episodeLines");
    element("b", basename(file), lines);
    element(
      "time",
      old.get(file)?.duration ? fmt(old.get(file).duration) : "—",
      lines,
    );
    element("small", file.split(".").pop().toUpperCase(), lines);
    element("small", "", lines);
    el.onclick = () => {
      play(file);
      save();
    };
    const remove = btn(
      "",
      (e) => {
        e.stopPropagation();
        queue.splice(i, 1);
        render();
        save();
      },
      el,
      "remove",
    );
    remove.innerHTML = svg("close");
    remove.title = "从列表移除";
    watcher.observe(el);
  });
  const tab = strip.querySelector(".chosen");
  strip.scrollLeft = tab.offsetLeft - strip.offsetLeft - 8;
}
