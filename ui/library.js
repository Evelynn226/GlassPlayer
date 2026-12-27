// Keep the playing tab independent from the tab being browsed.
let tabs = [],
  selectedTab = 0,
  playingTab = null;
function restoreTabs(session) {
  tabs = (session?.tabs || []).filter(
    (t) => Array.isArray(t.items) && typeof t.root === "string",
  );
  if (!tabs.length) tabs.push({ root: "", items: session?.queue || [] });
  for (const tab of tabs) organize(tab);
  let i = tabs[session?.selectedTab] ? session.selectedTab : 0;
  if (!tabs[i].items.length) {
    const last = tabs.findIndex((t) => t.items.includes(historyList[0]?.path));
    i =
      last >= 0
        ? last
        : Math.max(
            0,
            tabs.findIndex((t) => t.items.length),
          );
  }
  selectTab(i);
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
  organize(tabs[i]);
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
      first = queue[0];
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
  selectTab(
    !tabs.includes(active)
      ? Math.min(i, tabs.length - 1)
      : tabs.indexOf(active),
  );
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
    const path = el.dataset.path;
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

// Build the tree from existing paths. The flat playback sequence never depends
// on which branches are currently visible.
const natural = new Intl.Collator("zh-CN", {
  numeric: true,
  sensitivity: "base",
});
function branches(tab, file) {
  if (!tab.root || !keyPath(file).startsWith(keyPath(tab.root) + "\\"))
    return [];
  return file
    .replaceAll("/", "\\")
    .slice(keyPath(tab.root).length + 1)
    .split("\\")
    .slice(0, -1);
}
function revealBranch(tab, file) {
  if (!tab?.root || !file) return;
  const expanded = new Set(tab.expanded);
  let path = "";
  for (const part of branches(tab, file)) {
    path += "\\" + part.toLowerCase();
    expanded.add(path);
  }
  tab.expanded = [...expanded];
}
function treeFor(tab) {
  const node = (key, name) => ({
    key,
    name,
    dirs: new Map(),
    files: [],
    count: 0,
  });
  const root = node("", "");
  for (const file of tab.items) {
    let dir = root;
    for (const part of branches(tab, file)) {
      const key = dir.key + "\\" + part.toLowerCase();
      if (!dir.dirs.has(key)) dir.dirs.set(key, node(key, part));
      dir = dir.dirs.get(key);
      dir.count++;
    }
    dir.files.push(file);
  }
  return root;
}
function organize(tab) {
  if (!tab.root) return;
  const sorted = [];
  function visit(dir) {
    dir.files.sort((a, b) => natural.compare(basename(a), basename(b)));
    for (const file of dir.files) sorted.push(file);
    for (const child of [...dir.dirs.values()].sort((a, b) =>
      natural.compare(a.name, b.name),
    ))
      visit(child);
  }
  visit(treeFor(tab));
  tab.items.length = 0;
  for (const file of sorted) tab.items.push(file);
  if (!Array.isArray(tab.expanded)) {
    tab.expanded = [];
    const set = new Set(tab.items.map(keyPath));
    revealBranch(
      tab,
      historyList.find((h) => set.has(keyPath(h.path)))?.path || sorted[0],
    );
  }
}

function closePop() {
  const menu = $(".queueMenu");
  menu?.remove();
  return !!menu;
}
document.addEventListener(
  "pointerdown",
  (e) => {
    if (!e.target.closest(".queueMenu")) closePop();
  },
  true,
);
content.addEventListener("scroll", closePop);
window.addEventListener("blur", closePop);
function popup(e, actions) {
  e.preventDefault();
  e.stopPropagation();
  closePop();
  const menu = element("div", null, aside, "queueMenu");
  menu.setAttribute("role", "menu");
  const area = aside.getBoundingClientRect();
  const anchor = e.currentTarget.getBoundingClientRect();
  for (const [label, icon, run] of actions) {
    const b = btn(
      label,
      () => {
        closePop();
        run();
      },
      menu,
      "",
    );
    b.insertAdjacentHTML("afterbegin", svg(icon));
    b.setAttribute("role", "menuitem");
  }
  const x = e.clientX || anchor.right,
    y = e.clientY || anchor.bottom;
  menu.style.left =
    clampSize(x - area.left, 6, area.width - menu.offsetWidth - 6) + "px";
  menu.style.top =
    clampSize(y - area.top, 6, area.height - menu.offsetHeight - 6) + "px";
  if (!e.clientX && !e.clientY) menu.firstChild.focus({ preventScroll: true });
}
function paintProgress(el, entry) {
  if (!el || !entry) return;
  const fraction = entry.finished
    ? 1
    : entry.duration
      ? Math.min(1, Math.max(0, entry.pos / entry.duration))
      : 0;
  const track = el.querySelector(".watched");
  track.hidden = false;
  track.style.setProperty("--progress", (fraction * 100).toFixed(1) + "%");
  const text = entry.finished
    ? "已看完"
    : "已播放 " +
      fmt(entry.pos) +
      (entry.duration ? " / " + fmt(entry.duration) : "");
  track.setAttribute("aria-label", text);
  el.title = el.dataset.path + "\n" + text;
}
function refreshProgress() {
  for (const el of $$(".recent")) el.classList.remove("recent");
  for (const el of $$(".recentTag")) el.remove();
  const history = new Map(historyList.map((x) => [keyPath(x.path), x]));
  for (const el of $$(".episode")) {
    const item = history.get(keyPath(el.dataset.path));
    if (item) {
      paintProgress(el, item);
      if (item === historyList[0] && !el.classList.contains("active"))
        markRecent(el);
    } else {
      el.querySelector(".watched").hidden = true;
      el.title = el.dataset.path;
    }
  }
  for (const row of $$('.branch[aria-expanded="false"]')) markBranch(row);
}
function markBranch(row) {
  const prefix = keyPath(tabs[selectedTab].root) + row.dataset.key + "\\";
  const contains = (file) => file && keyPath(file).startsWith(prefix);
  if (contains(current) || contains(historyList[0]?.path)) {
    const tag = element(
      "small",
      contains(current) ? "当前" : "上次",
      row,
      "recentTag",
    );
    row.insertBefore(tag, tag.previousSibling);
  }
}
function markRecent(el) {
  el.classList.add("recent");
  const name = el.querySelector(".episodeLines b");
  const tag = element("span", "上次", name, "recentTag");
  name.prepend(tag);
  tag.title = "上次播放";
}
function episode(file, depth, old) {
  const playing = current && keyPath(current) === keyPath(file);
  const el = element(
    "div",
    null,
    content,
    "episode" + (playing ? " active" : ""),
  );
  el.dataset.path = el.title = file;
  el.style.setProperty("--depth", Math.min(depth, 4));
  el.tabIndex = 0;
  if (p.thumbnails) element("canvas", null, el);
  const lines = element("div", null, el, "episodeLines");
  const name = element("b", null, lines);
  const last = old && old === historyList[0];
  if (last && !playing) markRecent(el);
  element("span", basename(file), name, "filename");
  element("time", old?.duration ? fmt(old.duration) : "—", lines);
  element("small", file.split(".").pop().toUpperCase(), lines);
  element("small", "", lines);
  element("div", null, el, "watched").hidden = true;
  paintProgress(el, old);
  el.onclick = () => play(file);
  const actions = (e) =>
    popup(e, [
      ["在当前窗口播放", "play", () => play(file)],
      [
        "在新窗口打开",
        "newWindow",
        () => {
          remember();
          save();
          send("newWindow", file);
        },
      ],
      ["在文件夹中显示", "folder", () => send("reveal", file)],
      [
        "从列表移除",
        "close",
        () => {
          const i = queue.indexOf(file);
          if (i >= 0) queue.splice(i, 1);
          render();
          refreshCard();
          save();
        },
      ],
    ]);
  el.oncontextmenu = actions;
  el.onkeydown = (e) => {
    if (e.target === el && e.key === "Enter") el.click();
    if (e.key === "ContextMenu" || (e.shiftKey && e.key === "F10")) actions(e);
  };
  const more = btn("", actions, el, "more");
  more.innerHTML = svg("more");
  more.title = "更多操作 · 右键";
  watcher.observe(el);
}
function confirmRemoval(tab, i) {
  const existing = $(".removePrompt");
  if (existing) return existing.remove();
  const box = element("div", null, $(".libraryHead"), "removePrompt");
  element("span", "仅移除列表记录，保留文件", box);
  btn("取消", () => box.remove(), box, "");
  btn(
    "确定",
    () => {
      if (tab.root) closeTab(i);
      else {
        queue.length = 0;
        render();
        refreshCard();
        save();
      }
    },
    box,
    "confirm",
  );
}
function renderQueue() {
  const tab = tabs[selectedTab],
    head = element("div", null, content, "libraryHead");
  const strip = element("div", null, head, "tabs");
  strip.onwheel = (e) => {
    if (strip.scrollWidth > strip.clientWidth) {
      e.preventDefault();
      strip.scrollLeft += e.deltaY;
    }
  };
  tabs.forEach((t, i) => {
    const cell = element(
      "div",
      null,
      strip,
      "tab" + (i === selectedTab ? " chosen" : ""),
    );
    const name = t.root
      ? basename(t.root.replace(/[\\/]+$/, "")) || t.root
      : "临时列表";
    const b = btn(
      name,
      () => {
        selectTab(i);
        render();
        content.scrollTop = 0;
        save();
      },
      cell,
      "tabName",
    );
    b.title = (t.root || "直接打开的视频") + " · " + t.items.length + " 个视频";
    b.setAttribute("aria-pressed", i === selectedTab);
    if (i === selectedTab && t.root)
      btn("×", () => confirmRemoval(t, i), cell, "tabClose").title =
        "移除此文件夹列表";
  });
  const ops = element("div", null, head, "buttonrow");
  const add = btn("添加视频", () => localBrowser("append"), ops);
  add.title = "添加到当前列表";
  add.insertAdjacentHTML("afterbegin", svg("plus"));
  const folder = btn("添加文件夹", () => localBrowser("folder"), ops);
  folder.title = "新建标签，包含所有子文件夹";
  folder.insertAdjacentHTML("afterbegin", svg("folder"));
  const toggle = btn(
    "缩略图",
    () => {
      p.thumbnails = !p.thumbnails;
      render();
      save();
    },
    ops,
  );
  toggle.insertAdjacentHTML("afterbegin", svg("grid"));
  toggle.classList.toggle("on", p.thumbnails);
  toggle.setAttribute("aria-pressed", p.thumbnails);
  const tree = treeFor(tab);
  const expanded = new Set(tab.expanded);
  if (tree.dirs.size) {
    const collapse = expanded.size > 0;
    const fold = btn(
      collapse ? "全部收起" : "全部展开",
      () => {
        const keys = [];
        function visit(dir) {
          for (const child of dir.dirs.values()) {
            keys.push(child.key);
            visit(child);
          }
        }
        if (!collapse) visit(tree);
        tab.expanded = keys;
        render();
        content.scrollTop = 0;
        save();
      },
      ops,
    );
    fold.title = "只改变列表显示，不影响连播";
  } else if (!tab.root && queue.length) {
    btn("清空", () => confirmRemoval(tab, selectedTab), ops);
  }
  if (!queue.length) {
    const note = element("div", null, content, "emptyQueue");
    note.insertAdjacentHTML("afterbegin", svg("folder"));
    element("b", "把视频或文件夹拖到窗口", note);
    element("p", "每个文件夹单独建一个标签，子文件夹可折叠。", note);
  }
  const history = new Map(historyList.map((x) => [keyPath(x.path), x]));
  function renderDir(dir, depth) {
    for (const file of dir.files)
      episode(file, depth, history.get(keyPath(file)));
    for (const child of dir.dirs.values()) {
      const open = expanded.has(child.key);
      const row = btn(
        "",
        () => {
          if (open) expanded.delete(child.key);
          else expanded.add(child.key);
          tab.expanded = [...expanded];
          const y = row.offsetTop - content.scrollTop;
          render();
          const replacement = $$(".branch").find(
            (el) => el.dataset.key === child.key,
          );
          if (replacement) {
            content.scrollTop = replacement.offsetTop - y;
            replacement.focus({ preventScroll: true });
          }
          save();
        },
        content,
        "branch",
      );
      row.dataset.key = child.key;
      row.style.setProperty("--depth", Math.min(depth, 4));
      row.setAttribute("aria-expanded", open);
      row.innerHTML = svg("arrow") + svg("folder");
      element("span", child.name, row);
      element("small", child.count + " 个视频", row);
      if (!open) markBranch(row);
      if (open) renderDir(child, depth + 1);
    }
  }
  renderDir(tree, 0);
  const chosen = strip.querySelector(".chosen");
  strip.scrollLeft = Math.max(
    0,
    chosen.offsetLeft + chosen.offsetWidth - strip.clientWidth + 8,
  );
}
