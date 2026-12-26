let ticket = 0,
  waiting = null,
  seekGuard;
function clearSeek() {
  ++ticket;
  clearTimeout(seekGuard);
  waiting = null;
  pendingSeek = false;
}
function requestSeek(target, fast, delta = 0) {
  if (!loaded || !dur) return;
  pos = Math.max(0, Math.min(dur - 0.05, target));
  ended = false;
  update();
  const request = { target: pos, fast, delta: pendingSeek ? 0 : delta };
  if (pendingSeek) {
    waiting = request;
    return;
  }
  dispatchSeek(request);
}
function dispatchSeek({ target, fast, delta }) {
  pendingSeek = true;
  const id = ++ticket;
  // Relative keyframe seeks preserve the direction on long-GOP media.
  const relative = delta && target > 0 && target < dur - 0.05;
  send(relative ? "jump" : "seek", relative ? delta : target, {
    mode: fast ? "fast" : "exact",
    ticket: id,
  });
  seekGuard = setTimeout(() => finishSeek(id), 2500);
}
function finishSeek(id) {
  if (id !== ticket) return;
  clearTimeout(seekGuard);
  pendingSeek = false;
  if (waiting) {
    const next = waiting;
    waiting = null;
    dispatchSeek(next);
  } else {
    remember();
    later();
    pump();
  }
}
function jumpBy(direction, shift) {
  const delta = direction > 0 ? p.forward : -p.backward;
  requestSeek(pos + delta, (p.seekMode === "fast") !== shift, delta);
}
function numberBox(parent, value, min, max, step, change) {
  const input = element("input", null, parent);
  Object.assign(input, { type: "number", value, min, max, step });
  input.onchange = () => {
    if (input.value === "" || !input.validity.valid) {
      input.value = value;
      toast("请输入 " + min + " 到 " + max + " 之间的数值");
      return;
    }
    value = +input.value;
    change(value);
  };
  input.onkeydown = (e) => {
    if (e.key === "Enter") input.blur();
    if (e.key === "Escape") {
      input.value = value;
      input.blur();
    }
    e.stopPropagation();
  };
  return input;
}
function seekOptions() {
  heading("跳转");
  select(
    "定位方式",
    [
      ["auto", "进度条快 · 按键精确"],
      ["fast", "快速 · 关键帧"],
      ["exact", "精确 · 指定时间"],
    ],
    p.seekMode,
    (v) => change("seekMode", v),
  );
  for (const [k, label] of [
    ["backward", "← 后退（秒）"],
    ["forward", "→ 前进（秒）"],
  ]) {
    numberBox(row(label), p[k], 1, 600, 1, (v) => change(k, v));
  }
  element(
    "p",
    "快速模式按关键帧定位，跳转秒数可能有偏差。按住 Shift 可临时切换定位方式。",
  );
}
function refreshRates() {
  const previous = +rate.value || 1;
  speeds = [
    ...new Set([
      ...baseSpeeds,
      ...p.presets.map((x) => x.speed),
      p.fast,
      previous,
    ]),
  ].sort((a, b) => a - b);
  rate.replaceChildren(...speeds.map((n) => new Option(n + "×", n)));
  rate.value = previous;
}
function captureButton(parent, name, key) {
  const b = btn(
    binding === name ? "按下快捷键…" : key || "设置按键",
    () => {
      binding = name;
      render();
    },
    parent,
    "bind",
  );
  b.classList.toggle("on", binding === name);
}
function fixedSpeeds() {
  heading("固定倍速");
  for (const [i, preset] of p.presets.entries()) {
    const line = element("div", null, content, "preset");
    numberBox(line, preset.speed, 0.25, 4, 0.01, (n) => {
      preset.speed = n;
      refreshRates();
      save();
    });
    element("span", "×", line);
    captureButton(line, "preset" + i, preset.key);
    const del = btn(
      "",
      () => {
        binding = "";
        p.presets.splice(i, 1);
        refreshRates();
        render();
        save();
      },
      line,
      "deletePreset",
    );
    del.innerHTML = svg("close");
    del.title = "移除倍速";
  }
  btn("＋ 添加固定倍速", () => {
    binding = "";
    p.presets.push({ speed: 1.5, key: "" });
    render();
    const input = $$(".preset input").at(-1);
    input.focus();
    input.select();
    save();
  }).id = "addRate";
  element(
    "p",
    "输入 0.25–4 倍，点击右侧录入快捷键。按 Esc 取消，Delete 清除固定倍速的按键。",
  );
}
function bindKey(k) {
  const idx = p.presets.findIndex((_, i) => binding === "preset" + i);
  if (k === "Delete" && idx >= 0) {
    p.presets[idx].key = "";
    save();
  } else if (k !== "Escape") {
    if (
      k in keys ||
      [
        "ArrowRight",
        "ArrowLeft",
        "ArrowDown",
        "ArrowUp",
        "Shift+ArrowRight",
        "Shift+ArrowLeft",
        "Alt+F4",
        "Tab",
      ].includes(k) ||
      ["down", "up", "normal", "toggle"].some(
        (a) => a !== binding && p[a] === k,
      ) ||
      p.presets.some((x, i) => i !== idx && x.key === k)
    )
      toast("快捷键已占用");
    else {
      if (idx >= 0) p.presets[idx].key = k;
      else p[binding] = k;
      save();
    }
  }
  binding = "";
  render();
}
