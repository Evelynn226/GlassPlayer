// Run with: node --test tests/library.cjs
const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const path = require("node:path");

function library(historyList = []) {
  const context = vm.createContext({
    historyList,
    queue: [],
    content: { addEventListener() {} },
    document: { addEventListener() {} },
    window: { addEventListener() {} },
    IntersectionObserver: class {},
    basename: (s) => s.split(/[\\/]/).pop(),
  });
  const source = fs.readFileSync(
    path.join(__dirname, "../ui/library.js"),
    "utf8",
  );
  return vm.runInContext(
    source +
      "\n({restoreTabs, addGroup, treeFor, revealBranch, tab:()=>tabs[selectedTab]})",
    context,
  );
}

const root = "D:\\湖畔旅行记";
const episodes = [
  "第1季\\第2集.mp4",
  "第1季\\第10集.mp4",
  "第2季\\正片\\第1集.mkv",
  "第10季\\第1集.mp4",
].map((p) => root + "\\" + p);

test("an existing folder tab uses natural season/episode order and reveals the latest episode", () => {
  const lib = library([{ path: episodes[2] }]);
  lib.restoreTabs({
    tabs: [
      { root: "", items: [] },
      { root, items: episodes.toReversed() },
    ],
  });
  const tab = lib.tab();
  assert.deepEqual(tab.items, episodes);
  assert.deepEqual([...tab.expanded], ["\\第2季", "\\第2季\\正片"]);
  const tree = lib.treeFor(tab);
  assert.equal(tree.dirs.get("\\第1季").count, 2);
  assert.equal(tree.dirs.get("\\第2季").dirs.get("\\第2季\\正片").count, 1);
});
test("explicitly collapsed folders stay closed after restore and duplicate import", () => {
  const lib = library([{ path: episodes[2] }]);
  lib.restoreTabs({
    tabs: [
      { root: "", items: [] },
      { root, items: episodes.slice(), expanded: [] },
    ],
    selectedTab: 1,
  });
  lib.addGroup(
    root + "\\",
    episodes.map((p) => p.replaceAll("\\", "/").toUpperCase()),
  );
  const tab = lib.tab();
  assert.equal(tab.expanded.length, 0);
  lib.revealBranch(tab, episodes[0]);
  assert.deepEqual([...tab.expanded], ["\\第1季"]);
  assert.deepEqual(tab.items, episodes);
});
test("loose files keep insertion order and sibling paths are not mistaken for subfolders", () => {
  const lib = library();
  lib.restoreTabs({ queue: episodes.toReversed() });
  assert.deepEqual(lib.tab().items, episodes.toReversed());
  const outside = root + "外传\\第2季\\01.mp4";
  lib.addGroup(root, [episodes[0], outside]);
  const tree = lib.treeFor(lib.tab());
  assert.deepEqual([...tree.files], [outside]);
  assert.equal(tree.dirs.size, 1);
});
