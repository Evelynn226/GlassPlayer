#![windows_subsystem = "windows"]
mod backdrop;
mod instance;
mod look;
mod mpv;
mod overlays;
mod placement;
mod player;
mod preview;
mod render;
mod session;
mod shell;
mod update;
mod vfg;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};
use tao::{
    event::{ElementState, Event, MouseButton, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows, WindowExtWindows},
    window::{Fullscreen, Icon, ResizeDirection, WindowBuilder},
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

enum Msg {
    Call(Value),
    Send(Value),
    Backdrop(backdrop::Samples),
    Closed,
    FlushDrop,
    Open(Vec<PathBuf>),
}
fn field<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
const VIDEO: &[&str] = &[
    "mp4", "mvp", "webm", "mkv", "avi", "mov", "m4v", "flv", "f4v", "wmv", "asf", "mpeg", "mpg",
    "mpe", "ts", "mts", "m2ts", "m2t", "vob", "ogv", "mxf", "rm", "rmvb", "3gp", "3g2", "divx",
    "hevc", "h264", "h265", "av1", "ivf", "y4m", "dv", "mka", "mpv", "m2v", "m4s",
];
const SUB: &[&str] = &["srt", "ass", "ssa", "sub", "vtt", "sup", "idx"];
fn files(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    use std::os::windows::fs::MetadataExt;
    let mut out = vec![];
    for path in paths {
        let Ok(p) = std::path::absolute(path) else {
            continue;
        };
        if !p.is_dir() {
            out.push(p);
            continue;
        }
        let mut dirs = vec![p];
        let mut videos = vec![];
        while let Some(dir) = dirs.pop() {
            for f in fs::read_dir(dir).into_iter().flatten().flatten() {
                let Ok(m) = f.metadata() else { continue };
                if m.is_dir() {
                    if m.file_attributes()
                        & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
                        == 0
                    {
                        dirs.push(f.path())
                    }
                } else if m.is_file()
                    && f.path().extension().is_some_and(|s| {
                        VIDEO.contains(&s.to_string_lossy().to_ascii_lowercase().as_str())
                    })
                {
                    videos.push(f.path())
                }
            }
        }
        videos.sort();
        out.extend(videos)
    }
    out
}
fn directories(path: &str, subtitles: bool) -> Result<Value> {
    if path.is_empty() {
        let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
        let drives: Vec<_> = (0..26)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| format!("{}:\\", (b'A' + i) as char))
            .collect();
        return Ok(json!({"items":drives,"path":"","parent":""}));
    }
    let path = Path::new(path);
    anyhow::ensure!(path.is_absolute(), "请输入完整的文件夹路径");
    let mut items = Vec::new();
    let mut videos = vec![];
    for entry in fs::read_dir(path)?.flatten() {
        if let Ok(ty) = entry.file_type() {
            if ty.is_dir() {
                items.push(entry.path())
            } else if ty.is_file()
                && entry.path().extension().is_some_and(|s| {
                    (if subtitles { SUB } else { VIDEO })
                        .contains(&s.to_string_lossy().to_ascii_lowercase().as_str())
                })
            {
                videos.push(entry.path())
            }
        }
    }
    items.sort();
    videos.sort();
    Ok(
        json!({"items":items,"path":path,"parent":path.parent().unwrap_or(Path::new("")),"count":videos.len(),"videos":videos}),
    )
}
fn scan(proxy: tao::event_loop::EventLoopProxy<Msg>, paths: Vec<PathBuf>, append: bool) {
    thread::spawn(move || {
        let (dirs, loose): (Vec<_>, Vec<_>) = paths.into_iter().partition(|p| p.is_dir());
        let msg = if dirs.is_empty() {
            json!({"event":"open","paths":files(loose),"append":append})
        } else {
            let mut groups = vec![];
            if !loose.is_empty() {
                groups.push(json!({"root":"","paths":files(loose)}));
            }
            for path in dirs {
                groups.push(json!({"root":path,"paths":files(vec![path.clone()])}));
            }
            json!({"event":"groups","groups":groups,"append":append})
        };
        let _ = proxy.send_event(Msg::Send(msg));
    });
}
// Let WebView2 own its OLE targets. Re-registering them on transient
// browser child HWNDs can lose drops when the renderer replaces a child.
fn listen_files(web: &wry::WebView, proxy: tao::event_loop::EventLoopProxy<Msg>) -> Result<()> {
    use webview2_com::{
        Microsoft::Web::WebView2::Win32::{
            ICoreWebView2File, ICoreWebView2WebMessageReceivedEventArgs2,
        },
        WebMessageReceivedEventHandler, take_pwstr,
    };
    use windows_core::{Interface, PWSTR};
    unsafe {
        let mut token = 0;
        web.webview().add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let Ok(ext) = args.cast::<ICoreWebView2WebMessageReceivedEventArgs2>() else {
                    return Ok(());
                };
                let Ok(items) = ext.AdditionalObjects() else {
                    return Ok(());
                };
                let mut count = 0;
                items.Count(&mut count)?;
                if count == 0 {
                    return Ok(());
                }
                let mut files = Vec::new();
                for i in 0..count {
                    let Ok(file) = items.GetValueAtIndex(i)?.cast::<ICoreWebView2File>() else {
                        continue;
                    };
                    let mut path = PWSTR::null();
                    file.Path(&mut path)?;
                    let path = PathBuf::from(take_pwstr(path));
                    if path.is_absolute() {
                        files.push(path)
                    }
                }
                let mut kind = PWSTR::null();
                args.TryGetWebMessageAsString(&mut kind)?;
                scan(proxy.clone(), files, take_pwstr(kind) == "append");
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(())
}
fn save(path: &Path, data: &Value) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(&serde_json::to_vec_pretty(data)?)?;
    tmp.persist(path)?;
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        rfd::MessageDialog::new()
            .set_title("GlassPlayer")
            .set_description(format!("{e:#}"))
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}
fn run() -> Result<()> {
    let dir = env::current_exe()?.parent().unwrap().to_owned();
    let script = dir.join("GlassVFG.dll");
    if env::args_os()
        .nth(1)
        .is_some_and(|v| v == "--uninstall-components")
    {
        shell::unregister_owned(&dir)?;
        vfg::uninstall(&dir);
        return Ok(());
    }
    if env::args_os()
        .nth(1)
        .is_some_and(|v| v == "--register-player")
    {
        return shell::install(&dir);
    }
    let vfg = vfg::installed(&dir);
    let mut download: Option<vfg::Download> = None;
    unsafe {
        env::set_var("VSSCRIPT_PATH", script);
    }
    let test = env::var_os("GLASSPLAYER_TEST").map(PathBuf::from);
    let data = test.clone().unwrap_or(
        PathBuf::from(env::var_os("LOCALAPPDATA").context("LOCALAPPDATA")?).join("GlassPlayer"),
    );
    fs::create_dir_all(&data)?;
    let path = data.join("settings.json");
    let mut state: Value = fs::read(&path)
        .ok()
        .and_then(|s| serde_json::from_slice(&s).ok())
        .filter(Value::is_object)
        .unwrap_or(json!({}));
    let force_new = env::args_os().nth(1).is_some_and(|a| a == "--new-window");
    let initial: Vec<_> = env::args_os()
        .skip(if force_new { 2 } else { 1 })
        .filter_map(|p| std::path::absolute(p).ok())
        .collect();
    let external_video = initial.iter().any(|f| {
        f.extension()
            .is_some_and(|ext| VIDEO.contains(&ext.to_string_lossy().to_ascii_lowercase().as_str()))
    });
    let new_window =
        force_new || (external_video && state["session"]["prefs"]["externalOpen"] != "current");
    let Some(lock) = instance::acquire(&data, &initial, new_window)? else {
        return Ok(());
    };
    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let display = events
        .available_monitors()
        .find(|m| m.name().as_deref() == state["window"]["monitor"].as_str())
        .or_else(|| events.primary_monitor());
    let builder = WindowBuilder::new()
        .with_title("GlassPlayer")
        .with_decorations(false)
        .with_visible(false)
        .with_transparent(true)
        .with_no_redirection_bitmap(true)
        .with_drag_and_drop(true)
        .with_window_icon(Icon::from_resource(1, None).ok());
    let win = placement::restore(builder, display, &state["window"]).build(&events)?;
    let h = win.hwnd();
    let secondary = lock.secondary;
    let cloaked = look::cloak(h, true);
    rf_glass::set_opening(h, true);
    if cloaked {
        win.set_visible(true);
    }
    if state["window"]["maximized"] == true {
        win.set_maximized(true)
    }
    let mut prefs = state["session"]["prefs"].clone();
    if !prefs.is_object() {
        prefs = json!({"dark":true,"tint":74,"frost":65})
    }
    let mut acrylic = win.is_maximized();
    look::look(h, &prefs, acrylic);
    let mut context = WebContext::new(Some(data.join("WebView2")));
    let proxy = events.create_proxy();
    instance::listen(data.clone(), proxy.clone());
    overlays::watch_top(h, proxy.clone());
    let initial = if initial.iter().any(|p| p.is_dir()) {
        scan(proxy.clone(), initial, false);
        vec![]
    } else {
        initial
    };
    let ipc = proxy.clone();
    let html = include_str!("../ui/index.html")
        .replace("/*css*/", include_str!("../ui/style.css"))
        .replace("<!--icon-->", include_str!("../assets/player.svg"))
        .replace("/*js*/", include_str!("../ui/app.js"))
        .replace("/*library*/", include_str!("../ui/library.js"))
        .replace("/*controls*/", include_str!("../ui/controls.js"))
        .replace("/*panels*/", include_str!("../ui/panels.js"))
        .replace("/*grips*/", include_str!("../ui/grips.css"));
    let first = std::cell::Cell::new(true);
    let web = WebViewBuilder::new_with_web_context(&mut context)
        .with_transparent(true)
        .with_additional_browser_args(
            "--disable-features=CalculateNativeWinOcclusion,msWebOOUI,msPdfOOUI",
        )
        .with_html(html)
        .with_navigation_handler(move |url| {
            url == "about:blank" || url.starts_with("data:text/html") && first.replace(false)
        })
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(false)
        .with_hotkeys_zoom(false)
        .with_initialization_script(include_str!("../ui/drop.js"))
        .with_ipc_handler(move |req| {
            if let Ok(v) = serde_json::from_str(req.body()) {
                let _ = ipc.send_event(Msg::Call(v));
            }
        })
        .build(&win)?;
    // The child occupies only the video rectangle. mpv owns its DXGI swap chain.
    let video = unsafe {
        CreateWindowExW(
            0,
            windows_sys::w!("STATIC"),
            std::ptr::null(),
            WS_CHILD | WS_DISABLED | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | 4, /* SS_BLACKRECT */
            0,
            0,
            1,
            1,
            h as _,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        )
    } as isize;
    anyhow::ensure!(video != 0, "无法创建视频窗口");
    // A sibling WebView keeps the card above the D3D11 swap chain without
    // resizing the video or drawing text into the HDR video itself.
    let card_proxy = proxy.clone();
    let card = WebViewBuilder::new()
        .with_environment(web.environment())
        .with_html(
            include_str!("../ui/card.html")
                .replace("/*panels*/", include_str!("../ui/panels.js"))
                .replace("/*grips*/", include_str!("../ui/grips.css")),
        )
        .with_focused(false)
        .with_visible(false)
        .with_transparent(true)
        .with_default_context_menus(false)
        .with_browser_accelerator_keys(false)
        .with_hotkeys_zoom(false)
        .with_initialization_script(include_str!("../ui/drop.js"))
        .with_ipc_handler(move |req| {
            if let Ok(v) = serde_json::from_str::<Value>(req.body())
                && matches!(
                    field(&v, "op"),
                    "cardReady" | "cardHeight" | "cardResize" | "cardAction" | "cardKey"
                )
            {
                let _ = card_proxy.send_event(Msg::Call(v));
            }
        })
        .build_as_child(&win)?;
    listen_files(&web, proxy.clone())?;
    listen_files(&card, proxy.clone())?;
    let mut card_ready = false;
    let mut card_data = Value::Null;
    let mut overlays = overlays::Overlays::default();
    let mut drops = vec![];
    let mut revealed = false;
    let mut glass_wait = false;
    let mut unmasked = false;
    let mut checking = false;
    let (tx, rx) = mpsc::channel();
    let worker = proxy.clone();
    let runtime = dir.clone();
    thread::spawn(move || {
        if let Err(e) = player::run(video, runtime, rx, worker.clone()) {
            let _ = worker.send_event(Msg::Send(json!({"event":"fatal","text":e.to_string()})));
        }
        let _ = worker.send_event(Msg::Closed);
    });
    let previews = preview::worker(dir.clone(), proxy.clone());
    let mut closing = false;
    let mut stopped = false;
    let mut full = false;
    let mut ready = false;
    let mut pending = vec![];
    let trace = test.as_ref().and_then(|p| {
        fs::File::create(p.join(if secondary {
            format!("trace-{}.jsonl", std::process::id())
        } else {
            "trace.jsonl".into()
        }))
        .ok()
    });
    let handler = move |e: Event<Msg>,
                        _: &tao::event_loop::EventLoopWindowTarget<Msg>,
                        flow: &mut ControlFlow| {
        let _ = (&context, &lock);
        *flow = ControlFlow::Wait;
        let send = |v: &Value| {
            if let Some(mut f) = trace.as_ref() {
                let _ = writeln!(f, "{v}");
            }
            let _ = web.evaluate_script(&format!("window.receive?.({v})"));
        };
        let mut sync_frame = |full: bool, ready: bool| {
            let max = win.is_maximized();
            if acrylic != (max && !full) {
                acrylic = max && !full;
                look::frame(h, acrylic);
            }
            if ready {
                send(&json!({"event":"size","max":max,"full":full}))
            }
        };
        let v = match e {
            Event::WindowEvent {
                event: WindowEvent::DroppedFile(path),
                ..
            } => {
                drops.push(path);
                if drops.len() == 1 {
                    let p = proxy.clone();
                    thread::spawn(move || {
                        thread::sleep(std::time::Duration::from_millis(45));
                        let _ = p.send_event(Msg::FlushDrop);
                    });
                }
                return;
            }
            Event::UserEvent(Msg::FlushDrop) => {
                scan(proxy.clone(), std::mem::take(&mut drops), false);
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::HoveredFile(_),
                ..
            } => {
                send(&json!({"event":"drag","on":true}));
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::HoveredFileCancelled,
                ..
            } => {
                send(&json!({"event":"drag","on":false}));
                return;
            }
            Event::WindowEvent {
                event:
                    WindowEvent::MouseInput {
                        state: ElementState::Released,
                        button,
                        ..
                    },
                ..
            } if overlays.stage[2] > 0 => {
                let _ = web.focus();
                if matches!(button, MouseButton::Left | MouseButton::Right) {
                    send(&json!({"event":"videoClick","right":button==MouseButton::Right}))
                }
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::CursorMoved { position, .. },
                ..
            } if full => {
                send(&json!({"event":"pointer","y":position.y/win.scale_factor()}));
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                lock.focused();
                if ready && revealed {
                    send(&json!({"event":"focused"}));
                }
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => json!({"op":"quit"}),
            Event::WindowEvent {
                event: WindowEvent::Moved(_) | WindowEvent::Resized(_),
                ..
            } => {
                if !full && !closing {
                    placement::capture(&win, &mut state["window"])
                }
                sync_frame(full, ready);
                return;
            }
            Event::UserEvent(Msg::Backdrop(samples)) => {
                for (index, sample) in samples.iter().enumerate() {
                    if let Some(rgb) = sample
                        && overlays.regions[index].is_some()
                    {
                        let view = if index == 0 { &card } else { &web };
                        let _ = view.evaluate_script(&format!("backdrop('{rgb}')"));
                        if let Some(mut f) = trace.as_ref() {
                            let _ = writeln!(f, "{}", json!({"event":"backdrop","index":index}));
                        }
                    }
                }
                return;
            }
            Event::UserEvent(Msg::Send(v)) => {
                if v["event"] == "update" {
                    checking = false;
                }
                if v["event"] == "vfgDone" {
                    download.take();
                }
                if ready {
                    send(&v)
                } else {
                    pending.push(v)
                }
                return;
            }
            Event::UserEvent(Msg::Open(paths)) => {
                if win.is_minimized() {
                    win.set_minimized(false);
                }
                win.set_focus();
                if !paths.is_empty() {
                    scan(proxy.clone(), paths, false);
                }
                return;
            }
            Event::UserEvent(Msg::Call(v)) => v,
            Event::UserEvent(Msg::Closed) => {
                stopped = true;
                if closing {
                    *flow = ControlFlow::Exit
                }
                return;
            }
            _ => return,
        };
        if closing {
            return;
        }
        let val = &v["value"];
        match field(&v, "op") {
            "ready" => {
                ready = true;
                send(
                    &json!({"event":"init","version":env!("CARGO_PKG_VERSION"),"doubleClick":unsafe{windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime()},"session":state["session"],"secondary":secondary,"paths":initial,"fonts":look::fonts(),"max":win.is_maximized(),"menu":shell::has_menu(&dir),"thumb":shell::enabled(),"vfg":vfg}),
                );
                for msg in pending.drain(..) {
                    send(&msg)
                }
            }
            "painted"
                if !revealed
                    && !glass_wait
                    && cloaked
                    && rf_glass::present_seq(h) == 0
                    && matches!(
                        rf_glass::state(h),
                        rf_glass::GlassState::Starting | rf_glass::GlassState::Running
                    ) =>
            {
                glass_wait = true;
                let wake = proxy.clone();
                thread::spawn(move || {
                    for _ in 0..28 {
                        if rf_glass::present_seq(h) > 0 {
                            break;
                        }
                        thread::sleep(std::time::Duration::from_millis(10));
                    }
                    let _ = wake.send_event(Msg::Call(json!({"op":"painted"})));
                });
            }
            "painted" if !revealed => {
                revealed = true;
                // WebView2 may suspend presentation under a DWM cloak. Let it
                // compose in a clipped HWND before revealing the full surface.
                unsafe {
                    use windows_sys::Win32::Graphics::Gdi::*;
                    let region = CreateRectRgn(0, 0, 1, 1);
                    if SetWindowRgn(h as _, region, 0) == 0 {
                        DeleteObject(region);
                    }
                }
                if !cloaked {
                    win.set_visible(true);
                }
                rf_glass::set_opening(h, false);
                unsafe {
                    windows_sys::Win32::Graphics::Dwm::DwmFlush();
                }
                look::cloak(h, false);
                rf_glass::shown(h);
                let wake = proxy.clone();
                thread::spawn(move || {
                    thread::sleep(std::time::Duration::from_millis(350));
                    let _ = wake.send_event(Msg::Call(json!({"op":"unmask"})));
                });
                let _=web.evaluate_script("requestAnimationFrame(()=>requestAnimationFrame(()=>setTimeout(()=>send('unmask'),75)))");
            }
            "unmask" if revealed && !unmasked => {
                unmasked = true;
                let _=web.evaluate_script("setTimeout(()=>{let c=document.documentElement.classList;c.add('reveal');c.remove('opening');setTimeout(()=>c.remove('reveal'),300)},180)");
                unsafe {
                    windows_sys::Win32::Graphics::Gdi::SetWindowRgn(
                        h as _,
                        std::ptr::null_mut(),
                        1,
                    );
                }
                win.set_focus();
                let _ = web.focus();
                if let Some(d) = &test
                    && let Ok(script) = fs::read_to_string(d.join(if secondary {
                        "secondary.js"
                    } else {
                        "test.js"
                    }))
                {
                    let _ = web.evaluate_script(&script);
                }
            }
            "preview" => {
                let _ = previews.send(v);
            }
            "save" => {
                match session::commit(&path, &mut state, val, !secondary, field(&v, "edited")) {
                    Ok(saved) => {
                        let mut sync = json!({"event":"sessionSync","revision":v["revision"]});
                        for k in session::SHARED {
                            if saved["prefs"][k] != val["prefs"][k] {
                                sync[k] = saved["prefs"][k].clone();
                            }
                        }
                        if saved["history"] != val["history"] {
                            sync["history"] = saved["history"].clone();
                        }
                        if sync.as_object().unwrap().len() > 2 {
                            send(&sync)
                        }
                    }
                    Err(err) => send(&json!({"event":"error","text":err.to_string()})),
                }
            }
            "newWindow" => {
                let file = Path::new(field(&v, "value"));
                if file.is_absolute() && file.is_file() {
                    if let Err(err) = std::process::Command::new(dir.join("GlassPlayer.exe"))
                        .arg("--new-window")
                        .arg(file)
                        .spawn()
                    {
                        send(&json!({"event":"error","text":err.to_string()}))
                    }
                } else {
                    send(&json!({"event":"error","text":"找不到视频文件"}))
                }
            }
            "stage" => {
                let old_stage = overlays.stage;
                overlays.layout(&win, video, &web, &card, &v);
                let regions = if v["glass"] == true {
                    overlays.regions
                } else {
                    [None; 2]
                };
                let _ = tx.send(
                    json!({"op":"backdrop","value":regions,"moved":old_stage != overlays.stage}),
                );
                if let Some(mut f) = trace.as_ref() {
                    let _ = writeln!(
                        f,
                        "{}",
                        json!({"event":"layout","bar":overlays.bar,"stage":overlays.stage,"regions":overlays.regions})
                    );
                }
            }
            "cardReady" | "card" => {
                if field(&v, "op") == "cardReady" {
                    card_ready = true
                } else {
                    card_data = val.clone()
                }
                if card_ready && !card_data.is_null() {
                    let _ = card.evaluate_script(&format!("draw({card_data})"));
                }
            }
            "cardHeight" | "cardResize" => send(&json!({"event":v["op"],"value":val})),
            "cardKey" | "cardAction" => {
                let _ = web.focus();
                send(&json!({"event":v["op"],"value":val}))
            }
            "reveal" => {
                let file = Path::new(field(&v, "value"));
                if file.is_absolute() && file.is_file() {
                    let _ = std::process::Command::new("explorer.exe")
                        .arg(format!("/select,{}", file.display()))
                        .spawn();
                }
            }
            "update" if !checking => {
                checking = true;
                update::check(proxy.clone())
            }
            "link" => {
                if let Err(err) = update::browse(val == "releases") {
                    send(&json!({"event":"error","text":err.to_string()}))
                }
            }
            "look" => look::look(h, val, acrylic),
            "status" => send(
                &json!({"event":"status","data":look::status(h),"seq":rf_glass::present_seq(h)}),
            ),
            "terms" => {
                let file = dir.join("licenses/NVIDIA-VFG.txt");
                if file.is_file() {
                    let _ = std::process::Command::new("notepad.exe").arg(file).spawn();
                }
            }
            "vfgDownload" => {
                if download.is_none() {
                    download = Some(vfg::Download::start(dir.clone(), proxy.clone()));
                }
            }
            "vfgCancel" => {
                if let Some(d) = &download {
                    d.cancel()
                }
            }
            "menu" | "defaults" => {
                let defaults = v["op"] == "defaults";
                let result = shell::player(
                    &dir,
                    if defaults {
                        shell::has_menu(&dir)
                    } else {
                        val == true
                    },
                )
                .and_then(|_| {
                    if defaults {
                        shell::default_apps()
                    } else {
                        Ok(())
                    }
                });
                send(
                    &json!({"event":"menu","on":shell::has_menu(&dir),"error":result.err().map(|e| e.to_string())}),
                );
            }
            "thumb" => match shell::register(&dir, val == true) {
                Ok(()) => send(&json!({"event":"thumb","on":shell::enabled()})),
                Err(e) => send(&json!({"event":"error","text":e.to_string()})),
            },
            "title" => win.set_title(&format!("{}GlassPlayer", field(&v, "value"))),
            "pin" => win.set_always_on_top(val == true),
            "min" => win.set_minimized(true),
            "max" => {
                if !full {
                    win.set_maximized(!win.is_maximized())
                }
            }
            "full" => {
                if !full {
                    placement::capture(&win, &mut state["window"])
                }
                full = !full;
                win.set_fullscreen(full.then_some(Fullscreen::Borderless(None)));
                let corner = if full { 1i32 } else { 2 };
                unsafe {
                    windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                        h as _,
                        33,
                        (&corner as *const i32).cast(),
                        4,
                    );
                }
                sync_frame(full, ready);
            }
            "drag" => {
                if !full {
                    let _ = win.drag_window();
                }
            }
            "resize" => {
                if !full && !win.is_maximized() {
                    use ResizeDirection::*;
                    let dir = match field(&v, "value") {
                        "n" => North,
                        "s" => South,
                        "w" => West,
                        "e" => East,
                        "nw" => NorthWest,
                        "ne" => NorthEast,
                        "sw" => SouthWest,
                        _ => SouthEast,
                    };
                    let _ = win.drag_resize_window(dir);
                }
            }
            "directories" | "addFolder" => {
                let path = field(&v, "value").trim().trim_matches('"').to_owned();
                let callback = proxy.clone();
                let add = field(&v, "op") == "addFolder";
                thread::spawn(move || {
                    let result = if add {
                        if Path::new(&path).is_absolute() && Path::new(&path).is_dir() {
                            let list = files(vec![PathBuf::from(&path)]);
                            if list.is_empty() {
                                Err(anyhow::anyhow!("此目录和子目录中没有可播放的视频"))
                            } else {
                                Ok(
                                    json!({"event":"open","paths":list,"append":true,"folder":true,"root":path}),
                                )
                            }
                        } else {
                            Err(anyhow::anyhow!("请检查文件夹路径"))
                        }
                    } else if v["file"] == true
                        && Path::new(&path).is_absolute()
                        && Path::new(&path).is_file()
                    {
                        Ok(json!({"event":"directories","file":path}))
                    } else {
                        directories(&path, v["subtitle"] == true)
                            .map(|d| json!({"event":"directories","data":d}))
                    };
                    let mut msg = result
                        .unwrap_or_else(|e| json!({"event":"directories","error":e.to_string()}));
                    msg["request"] = v["request"].clone();
                    let _ = callback.send_event(Msg::Send(msg));
                });
            }
            "quit" => {
                closing = true;
                download.take();
                if !full {
                    placement::capture(&win, &mut state["window"])
                }
                let session = state["session"].clone();
                let _ = session::commit(&path, &mut state, &session, !secondary, "");
                look::cloak(h, true);
                win.set_visible(false);
                rf_glass::detach(h);
                if stopped || tx.send(v).is_err() {
                    *flow = ControlFlow::Exit
                }
            }
            _ => {
                let _ = tx.send(v);
            }
        }
    };
    events.run(handler)
}
#[cfg(test)]
mod folder_tests {
    #[test]
    fn recursive_and_filtered() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("视频 子目录");
        std::fs::create_dir(&dir).unwrap();
        for f in ["b.MKV", "a.webm", "cover.png", "c.srt"] {
            std::fs::write(dir.join(f), []).unwrap()
        }
        assert_eq!(
            super::files(vec![root.path().to_owned()]),
            [dir.join("a.webm"), dir.join("b.MKV")]
        );
    }
}
