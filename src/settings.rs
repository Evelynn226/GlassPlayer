use super::*;
pub fn choices(k: &str, engine: &str) -> Vec<(Value, String)> {
    let items: &[(&str, &str)] = match k {
        "interpolator" => {
            if vfg::preferred() == "vfg" {
                &[
                    ("vfg", "NVIDIA VFG · 推荐"),
                    ("rife", "RIFE · 测试版"),
                    ("mvtools", "CPU · MVTools"),
                ]
            } else {
                &[
                    ("rife", "RIFE · 测试版"),
                    ("mvtools", "CPU · MVTools"),
                    ("vfg", "NVIDIA VFG"),
                ]
            }
        }
        "startupPanel" => &[("queue", "播放列表"), ("history", "播放历史")],
        "fixedTop" => &[("false", "悬浮隐藏"), ("true", "固定显示")],
        "externalOpen" => &[("new", "新窗口"), ("current", "当前窗口")],
        "hw" => &[
            ("auto", "自动 · D3D11 优先"),
            ("copy", "D3D11 回读"),
            ("no", "软件解码"),
        ],
        "hdr" => &[
            ("auto", "适配显示器"),
            ("native", "原生 HDR 输出"),
            ("sdr", "映射到 SDR"),
        ],
        "seekMode" => &[
            ("auto", "进度条快 · 按键精确"),
            ("fast", "快速 · 关键帧"),
            ("exact", "精确 · 指定时间"),
        ],
        "rifeQuality" | "mvtoolsQuality" => &[
            ("960", "性能 · 960 px"),
            ("1280", "均衡 · 1280 px"),
            ("1920", "高质量 · 1920 px"),
        ],
        "fpsLimit" => &[
            ("-1", "≤ 屏幕刷新率的一半"),
            ("24", "≤ 24 fps"),
            ("30", "≤ 30 fps"),
            ("60", "≤ 60 fps"),
            ("0", "不限"),
        ],
        "resLimit" => &[
            ("720", "≤ 720p"),
            ("1080", "≤ 1080p"),
            ("1440", "≤ 1440p"),
            ("2160", "≤ 4K"),
            ("0", "不限"),
        ],
        "multiple" => &[
            ("0", "自动 · 屏幕刷新率"),
            ("-1", "自动 · 半刷新率"),
            ("2", "2×"),
            ("3", "3×"),
            ("4", "4×"),
            ("5", "5×"),
            ("6", "6×"),
            ("7", "7×"),
            ("8", "8×"),
        ],
        _ => &[],
    };
    items
        .iter()
        .filter(|(v, _)| {
            k != "multiple" || v.parse::<i64>().is_ok_and(|n| n <= vfg::max_factor(engine))
        })
        .map(|(v, t)| (serde_json::from_str(v).unwrap_or(json!(v)), t.to_string()))
        .collect()
}
impl Player {
    pub fn rates(&self) -> Vec<f64> {
        let p = &self.lib.prefs;
        let mut v = vec![
            0.25,
            0.5,
            0.75,
            1.,
            1.1,
            1.25,
            1.5,
            1.75,
            2.,
            2.5,
            3.,
            4.,
            num(p, "fast"),
            num(p, "speed"),
        ];
        for r in p["presets"].as_array().into_iter().flatten() {
            v.push(num(r, "speed"))
        }
        v.retain(|s| (0.25..=4.).contains(s));
        v.sort_by(f64::total_cmp);
        v.dedup();
        v
    }
    pub fn settings(&self, b: &mut Paint, x: f32, mut y: f32, w: f32) -> f32 {
        let p = &self.lib.prefs;
        let s = &self.ui;
        let sys = &self.sys;
        let fs = b.fs;
        let row = fs + 25.;
        let mut draw = |kind: &str, label: &str, k: &str| {
            let size = if kind == "title" { 40. } else { row };
            let ctrl = (w * 0.54).min(213.);
            let dx = x + w - ctrl;
            if kind == "engineGuide" {
                let font = fs - 1.;
                let col = font * 5.7;
                let h = font + 9.;
                let narrow = w - col < 19.5 * font;
                for (id, name, first, second) in [
                    ("vfg", "VFG", "NVIDIA RTX", "40 / 50 系列优先"),
                    ("rife", "RIFE", "Vulkan 独显", "如 RTX 20/30、RX、Arc"),
                    ("mvtools", "MVTools", "核显或显卡繁忙", "建议 6 核以上 CPU"),
                ] {
                    let selected = p["interpolator"] == id;
                    b.text(
                        [x, y, col, h],
                        name,
                        font,
                        if selected { b.accent } else { b.fg },
                        -1,
                        true,
                    );
                    let separator = if narrow {
                        "\n"
                    } else if id == "vfg" {
                        " "
                    } else {
                        "，"
                    };
                    for line in format!("{first}{separator}{second}").lines() {
                        b.text([x + col, y, w - col, h], line, font, b.soft, -1, false);
                        y += h;
                    }
                }
                y += 5.;
                return;
            }
            if kind == "note" {
                let max = (w / (fs - 1.)) as usize;
                for line in note_lines(label, max.max(1)) {
                    b.text([x, y, w, fs + 7.], line, fs - 1., b.soft, -1, false);
                    y += fs + 7.;
                }
                y += 6.;
                return;
            }
            if !matches!(kind, "button" | "preset" | "title") {
                let width = if kind == "toggle" {
                    w - 45.
                } else {
                    w - ctrl - 3.
                };
                b.text([x, y, width, size], label, fs, b.fg, -1, false)
            }
            match kind {
                "title" => b.text([x, y, w, size], label, fs, b.accent, -1, true),
                "toggle" => {
                    let enabled = match k {
                        "thumb" => sys.thumb,
                        _ => p[k] == true,
                    };
                    b.bg(
                        [x + w - 38., y + size / 2. - 10., 38., 20.],
                        if enabled {
                            alpha(b.accent, 255)
                        } else {
                            b.rail
                        },
                        10.,
                    );
                    b.bg(
                        [
                            x + w - if enabled { 18. } else { 36. },
                            y + size / 2. - 8.,
                            16.,
                            16.,
                        ],
                        if b.dark && enabled {
                            0x102b22ff
                        } else {
                            0xffffffff
                        },
                        8.,
                    );
                    b.zone([x, y, w, size], &format!("toggle:{k}"), label);
                }
                "slider" => {
                    let value = num(p, k) as f32;
                    b.slider(
                        [dx, y, ctrl - 40., size],
                        &format!("sl:{k}"),
                        if k == "size" {
                            (value - 12.) / 8.
                        } else {
                            value / 100.
                        },
                    );
                    b.text(
                        [x + w - 35., y, 35., size],
                        value.to_string(),
                        fs - 1.,
                        b.soft,
                        1,
                        true,
                    );
                }
                "button" => b.btn([x, y + 4., w, size - 8.], k, label, false),
                "bind" | "edit" | "choice" => {
                    let id = if kind == "choice" { "pick" } else { kind };
                    let active = s.binding == k || s.edit == k;
                    let t = if s.binding == k {
                        "请按快捷键…".into()
                    } else if s.edit == k {
                        format!("{}│", s.input)
                    } else if k == "fast" {
                        format!("{}×", num(p, k))
                    } else {
                        choices(k, field(p, "interpolator"))
                            .into_iter()
                            .find(|(v, _)| *v == p[k])
                            .map(|(_, label)| label)
                            .unwrap_or_else(|| {
                                p[k].as_str()
                                    .map(str::to_string)
                                    .unwrap_or_else(|| p[k].to_string())
                            })
                    };
                    b.btn(
                        [dx, y + 4., ctrl, size - 8.],
                        &format!("{id}:{k}"),
                        if kind == "choice" {
                            format!("{t}   ▾")
                        } else {
                            t
                        },
                        active,
                    );
                }
                "preset" => {
                    let entry = &p["presets"][k.parse::<usize>().unwrap()];
                    let key = format!("preset{k}");
                    let edit = s.edit == key;
                    let bind = s.binding == key;
                    let shortcut = field(entry, "key");
                    b.btn(
                        [x, y + 4., 76., size - 8.],
                        &format!("edit:{key}"),
                        if edit {
                            format!("{}│", s.input)
                        } else {
                            format!("{} ×", num(entry, "speed"))
                        },
                        edit,
                    );
                    b.btn(
                        [x + 86., y + 4., w - 126., size - 8.],
                        &format!("bind:{key}"),
                        if bind {
                            "按下快捷键…"
                        } else if shortcut.is_empty() {
                            "设置按键"
                        } else {
                            shortcut
                        },
                        bind,
                    );
                    b.tool(
                        [x + w - 30., y + 5., 30., 30.],
                        &format!("delete:{k}"),
                        "close",
                        false,
                        "移除倍速",
                    );
                }
                _ => {}
            }
            y += size;
        };
        macro_rules! rows{($(($a:expr,$b:expr,$c:expr)),*$(,)?)=>{$(draw($a,$b,$c);)*}}
        match s.section {
            0 => {
                rows!(
                    ("title", "外观", ""),
                    ("choice", "启动时显示", "startupPanel"),
                    ("choice", "顶部工具栏", "fixedTop"),
                    ("toggle", "无边框模式", "borderless"),
                    (
                        "note",
                        "移出窗口或静止 2 秒后隐藏工具栏。\n移动鼠标即可唤回。",
                        ""
                    ),
                    ("toggle", "深色模式", "dark"),
                    ("choice", "界面字体", "font"),
                    ("slider", "文字大小", "size"),
                    ("title", "玻璃效果", ""),
                    ("toggle", "rf-glass", "glass"),
                    ("slider", "磨砂度", "frost"),
                    ("slider", "折射度", "refraction"),
                    ("slider", "饱和度", "saturation"),
                    ("slider", "色调浓度", "tint"),
                    ("slider", "信息卡浓度", "cardTint")
                );
                draw(
                    "note",
                    match field(&look::status(self.hwnd), "state") {
                        "running" => "rf-glass · 正在渲染",
                        "starting" => "正在启动玻璃渲染",
                        "off" => "已关闭玻璃渲染",
                        _ => "初始化失败，已切换为纯色",
                    },
                    "",
                );
            }
            1 => {
                rows!(
                    ("title", "播放与输出", ""),
                    ("toggle", "自动保存并续看", "resume"),
                    (
                        "note",
                        "默认开启。每 2.5 秒自动保存进度；暂停、跳转和退出时立即保存。关闭后不保存新的进度，也不再自动续看。",
                        ""
                    ),
                    ("choice", "硬件解码", "hw"),
                    ("choice", "HDR", "hdr"),
                    ("title", "跳转", ""),
                    ("choice", "定位方式", "seekMode"),
                    ("edit", "← 后退（秒）", "backward"),
                    ("edit", "→ 前进（秒）", "forward"),
                    ("edit", "Ctrl + ←（秒）", "ctrlBackward"),
                    ("edit", "Ctrl + →（秒）", "ctrlForward"),
                    (
                        "note",
                        "可输入 1 到 600 秒，回车确认。\n按住 Shift 临时切换关键帧和精确定位。",
                        ""
                    )
                );
            }
            2 => {
                rows!(
                    ("title", "NVIDIA RTX 视频增强", ""),
                    ("toggle", "视频超分辨率 · VSR", "vsr"),
                    ("toggle", "RTX 视频 HDR", "rtx"),
                    (
                        "note",
                        "RTX HDR 仅转换 SDR 片源。VSR 最高放大至 4K，已达 4K 时跳过。",
                        ""
                    ),
                    ("title", "帧生成 · 选用建议", ""),
                    ("engineGuide", "", ""),
                    ("choice", "插帧引擎", "interpolator"),
                    ("toggle", "生成中间帧", "vfg"),
                    ("note", &self.vfg_state(), "")
                );
                if p["interpolator"] == "rife" {
                    draw("choice", "RIFE 画质", "rifeQuality");
                    draw(
                        "note",
                        "画质限制补帧计算的长边，原帧保持原分辨率。高质量建议搭配 2×。\nRIFE 测试版需 Vulkan。卡顿时请降低画质或关闭插帧。\n同开 RTX HDR 时，固定 3× 和 4× 的 VSR 放大上限分别为 1620p 和 1440p。",
                        "",
                    )
                } else if p["interpolator"] == "mvtools" {
                    draw("choice", "CPU 画质", "mvtoolsQuality");
                    draw(
                        "note",
                        "只调整补帧计算分辨率，原帧保留原画质。建议从均衡 2× 开始，卡顿时切换到性能档。",
                        "",
                    );
                } else if sys.download.is_some() {
                    draw("button", "取消下载", "cancelDownload")
                } else if !sys.installed {
                    draw("button", "下载组件", "download");
                    draw("button", "查看 NVIDIA 许可说明", "terms")
                }
                rows!(
                    ("choice", "帧率条件", "fpsLimit"),
                    ("choice", "分辨率条件", "resLimit"),
                    ("choice", "目标倍率", "multiple")
                );
                if p["interpolator"] == "vfg" {
                    rows!(
                        ("toggle", "4K 倍速自适应插帧", "adaptiveVfg"),
                        (
                            "note",
                            "加速播放 4K 视频时，按约 75 fps 的输出目标调整补帧数量，优先保留原始帧。",
                            ""
                        )
                    );
                }
                if !sys.warning.is_empty() {
                    draw("note", &sys.warning, "")
                }
            }
            3 => {
                rows!(
                    ("title", "倍速快捷键", ""),
                    ("bind", "降低倍速", "down"),
                    ("bind", "提高倍速", "up"),
                    ("bind", "恢复原速", "normal"),
                    ("bind", "切换倍速", "toggle"),
                    ("choice", "切换目标", "fast"),
                    ("title", "固定倍速", "")
                );
                for i in 0..p["presets"].as_array().map_or(0, Vec::len) {
                    draw("preset", "", &i.to_string())
                }
                rows!(
                    ("button", "＋  添加固定倍速", "addRate"),
                    (
                        "note",
                        "输入 0.25 到 4，回车确认。点击右侧录入快捷键，按 Esc 取消，Delete 清除按键。",
                        ""
                    )
                );
            }
            _ => {
                rows!(
                    ("title", "资源管理器", ""),
                    ("choice", "外部视频打开方式", "externalOpen"),
                    ("button", "选择关联格式…", "assocOpen"),
                    (
                        "note",
                        &format!(
                            "当前已关联 {} 种格式。\n确认后可在右键菜单和「打开方式」中选择 GlassPlayer。",
                            sys.assoc.len()
                        ),
                        ""
                    ),
                    ("button", "打开默认应用设置", "defaults"),
                    ("toggle", "视频缩略图", "thumb"),
                    ("note", "实际默认程序由 Windows 设置选择。", ""),
                    ("button", "撤销系统集成", "unregister"),
                    ("title", "GlassPlayer  1.1.0", ""),
                    ("toggle", "启动时自动检查更新", "autoUpdate"),
                    (
                        "note",
                        if sys.status.is_empty() {
                            "检查 GitHub 上的最新正式版"
                        } else {
                            &sys.status
                        },
                        ""
                    ),
                    (
                        "button",
                        if sys.checking {
                            "检查中…"
                        } else {
                            "检查更新"
                        },
                        "update"
                    ),
                    ("button", "项目主页", "home"),
                    ("button", "发布页", "releases"),
                    ("button", "重置播放器设置", "reset")
                );
            }
        }
        y + 8.
    }
}

// Keep Latin hotkeys and numbers together, including on narrow panels.
fn note_lines(label: &str, limit: usize) -> Vec<String> {
    let mut lines = vec![];
    for part in label.lines() {
        let mut chars = part.chars().collect::<Vec<_>>();
        while !chars.is_empty() {
            let mut end = limit.min(chars.len());
            if end < chars.len() {
                if chars[end].is_ascii_alphanumeric() {
                    while end > 0 && chars[end - 1].is_ascii_alphanumeric() {
                        end -= 1;
                    }
                    if end == 0 {
                        end = limit;
                    }
                } else if end > 1 && "。，、！）".contains(chars[end]) {
                    end -= 1;
                }
            }
            let row = chars.drain(..end).collect::<String>();
            if !row.trim().is_empty() {
                lines.push(row.trim().to_owned())
            }
        }
    }
    lines
}

#[test]
fn quality_choices_and_legacy_default() {
    assert_eq!(
        choices("rifeQuality", "rife"),
        choices("mvtoolsQuality", "mvtools")
    );
    let values: Vec<_> = choices("rifeQuality", "rife")
        .into_iter()
        .map(|(v, _)| v)
        .collect();
    assert_eq!(values, [json!(960), json!(1280), json!(1920)]);
    for value in values {
        assert_eq!(vfg::quality_cap(&value), value.as_i64().unwrap());
    }
    for prefs in [
        library::defaults(),
        json!({}),
        json!({"rifeQuality": 3840}),
        json!({"rifeQuality": "bad"}),
    ] {
        assert_eq!(vfg::quality_cap(&prefs["rifeQuality"]), 1280);
        assert_eq!(vfg::quality_cap(&prefs["mvtoolsQuality"]), 1280);
    }
    let mut prefs = json!({"rifeQuality":960,"mvtoolsQuality":1920,"multiple":4});
    for (engine, cap) in [("mvtools", Some(1920)), ("rife", Some(960)), ("vfg", None)] {
        prefs["interpolator"] = json!(engine);
        assert_eq!(vfg::engine_quality(&prefs), cap);
    }
}
#[test]
fn interpolation_factors_match_engine_and_migrate_saved_values() {
    for (engine, max) in [("mvtools", 4), ("rife", 4), ("vfg", 8)] {
        let list: Vec<i64> = choices("multiple", engine)
            .iter()
            .map(|(v, _)| v.as_i64().unwrap())
            .collect();
        assert_eq!(list, [0, -1].into_iter().chain(2..=max).collect::<Vec<_>>());
        for value in [0, -1, 1, 2, 3, 4, 5, 8] {
            let selected = vfg::factor(&json!({"interpolator":engine,"multiple":value}));
            assert!(list.contains(&selected));
            assert_eq!(selected, if value == 1 { 2 } else { value.min(max) });
        }
    }
}
