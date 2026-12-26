use crate::{
    Msg, field,
    mpv::{Log, Mpv},
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{
    ffi::CStr,
    path::{Path, PathBuf},
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};
use tao::event_loop::EventLoopProxy;

fn filter(p: &Value, dir: &Path) -> Result<String> {
    let mut chain = Vec::new();
    if p["vfg"] == true {
        crate::vfg::validate(dir)?;
        let n = |k: &str, default, min, max| p[k].as_i64().unwrap_or(default).clamp(min, max);
        let opts = format!(
            "{}_{}_{}_{}",
            n("fpsLimit", -1, -1, 240),
            n("resLimit", 2160, 0, 4320),
            n("multiple", 2, -1, 8),
            n("displayHz", 60, 1, 1000)
        );
        chain.push(format!(
            "vapoursynth=file=GlassVFG:buffered-frames=4:concurrent-frames=1:user-data={opts}"
        ));
    }
    let mut args = vec![];
    if p["vsr"] == true {
        args.push("scale=2:scaling-mode=nvidia")
    }
    if p["rtx"] == true {
        args.push("nvidia-true-hdr=yes")
    }
    if !args.is_empty() {
        chain.push(format!("d3d11vpp={}", args.join(":")))
    }
    Ok(chain.join(","))
}

fn configure(m: &Mpv, p: &Value, vf: &str) -> Result<()> {
    let hw = match field(p, "hw") {
        "no" => "no",
        "copy" => "d3d11va-copy",
        _ => "d3d11va,auto",
    };
    m.set("hwdec", hw)?;
    let mode = field(p, "hdr");
    m.set(
        "target-colorspace-hint",
        match mode {
            "native" => "yes",
            "sdr" => "no",
            _ => "auto",
        },
    )?;
    m.set(
        "target-colorspace-hint-mode",
        if mode == "native" { "source" } else { "target" },
    )?;
    m.set("target-trc", if mode == "sdr" { "srgb" } else { "auto" })?;
    m.set("target-prim", if mode == "sdr" { "bt.709" } else { "auto" })?;
    m.set("vf", vf)
}
fn info(m: &Mpv) -> Value {
    let mut v = json!({});
    for key in [
        "path",
        "file-size",
        "file-format",
        "video-codec",
        "video-format",
        "width",
        "height",
        "container-fps",
        "display-fps",
        "hwdec-current",
        "video-params/pixelformat",
        "video-params/primaries",
        "video-params/gamma",
        "video-params/colormatrix",
        "video-params/sig-peak",
        "video-params/dolbyvision",
        "video-params/dovi-profile",
        "video-out-params/primaries",
        "video-out-params/gamma",
        "video-target-params/primaries",
        "video-target-params/gamma",
        "audio-codec-name",
        "audio-params/hr-channels",
        "audio-params/samplerate",
        "avsync",
        "video-out-params/w",
        "video-out-params/h",
        "audio-pitch-correction",
        "audio-bitrate",
        "video-bitrate",
        "decoder-frame-drop-count",
        "frame-drop-count",
        "current-vo",
        "vf",
        "aid",
        "sid",
        "mpv-version",
        "ffmpeg-version",
    ] {
        v[key] = json!(m.get(key));
    }
    let mut tracks = vec![];
    for i in 0..m
        .get("track-list/count")
        .parse::<usize>()
        .unwrap_or(0)
        .min(256)
    {
        let mut t = json!({});
        for k in ["type", "id", "lang", "title", "codec", "selected"] {
            t[k] = json!(m.get(&format!("track-list/{i}/{k}")))
        }
        tracks.push(t);
    }
    v["tracks"] = json!(tracks);
    v
}

fn handle(m: &Mpv, v: &Value, vf: &str) -> Result<()> {
    let arg = field(v, "value");
    let number = |min: f64, max: f64| {
        v["value"]
            .as_f64()
            .unwrap_or(min)
            .clamp(min, max)
            .to_string()
    };
    match field(v, "op") {
        "play" => {
            ensure!(
                Path::new(arg).is_absolute() && Path::new(arg).is_file(),
                "找不到本地文件"
            );
            let start = v["start"].as_f64().unwrap_or(0.).max(0.);
            m.set("pause", if v["paused"] == true { "yes" } else { "no" })?;
            m.command(&[
                "loadfile",
                arg,
                "replace",
                "0",
                &format!("start={start:.3}"),
            ])
        }
        "pause" => m.command(&["cycle", "pause"]),
        "stop" => m.command(&["stop"]),
        "volume" => m.set("volume", &number(0., 100.)),
        "mute" => m.command(&["cycle", "mute"]),
        "speed" => m.set("speed", &number(0.25, 4.)),
        "seek" => m.command(&[
            "seek",
            &number(0., 1e8),
            if v["mode"] == "fast" {
                "absolute+keyframes"
            } else {
                "absolute+exact"
            },
        ]),
        "jump" => m.command(&[
            "seek",
            &number(-600., 600.),
            if v["mode"] == "fast" {
                "relative+keyframes"
            } else {
                "relative+exact"
            },
        ]),
        "nextFrame" => m.command(&["frame-step"]),
        "prevFrame" => m.command(&["frame-back-step"]),
        "audio" => m.set("aid", arg),
        "sub" => m.set("sid", arg),
        "subfile" => {
            ensure!(Path::new(arg).is_file(), "找不到字幕文件");
            m.command(&["sub-add", arg, "select"])
        }
        "config" => configure(m, &v["value"], vf),
        _ => Ok(()),
    }
}

fn preroll(m: &Mpv, vf: &str, trimmed: &mut bool, target: f64) -> Result<()> {
    let t = target - 0.10;
    if t > 0.
        && vf.contains("vapoursynth")
        && m.set("vf", &format!("lavfi=[trim=start={t:.4}],{vf}"))
            .is_ok()
    {
        *trimmed = true;
    } else if *trimmed {
        m.set("vf", vf)?;
        *trimmed = false;
    }
    Ok(())
}

pub fn run(
    hwnd: isize,
    dir: PathBuf,
    rx: Receiver<Value>,
    proxy: EventLoopProxy<Msg>,
) -> Result<()> {
    let send = |v: Value| {
        let _ = proxy.send_event(Msg::Send(v));
    };
    let m = Mpv::new(&dir)?;
    for (k, v) in [
        ("wid", &*hwnd.to_string()),
        ("config", "no"),
        ("load-scripts", "no"),
        ("ytdl", "no"),
        ("access-references", "no"),
        ("osc", "no"),
        ("osd-level", "0"),
        ("input-default-bindings", "no"),
        ("drag-and-drop", "no"),
        ("input-builtin-drag-and-drop", "no"),
        ("input-vo-keyboard", "no"),
        ("vo", "gpu-next"),
        ("gpu-api", "d3d11"),
        ("gpu-context", "d3d11"),
        ("hwdec-codecs", "all"),
        ("audio-pitch-correction", "yes"),
        ("keep-open", "yes"),
        ("hr-seek-framedrop", "yes"),
        ("demuxer-seekable-cache", "yes"),
        ("demuxer-readahead-secs", "15"),
        ("demuxer-max-bytes", "96MiB"),
        ("demuxer-max-back-bytes", "64MiB"),
        ("audio-buffer", "0.10"),
        ("idle", "yes"),
        ("sub-auto", "exact"),
        ("slang", "zh,chi,zho,chs,eng"),
        ("hdr-compute-peak", "auto"),
    ] {
        m.option(k, v)?;
    }
    m.init()?;
    let mut active = false;
    let mut load_paused = false;
    let mut due = Instant::now();
    let mut metadata = None;
    let mut seek_start = None;
    let mut vf = String::new();
    let mut trimmed = false;
    let mut ticket = Value::Null;
    let mut load_start = None;
    let testing = std::env::var_os("GLASSPLAYER_TEST").is_some();
    loop {
        match rx.recv_timeout(Duration::from_millis(if seek_start.is_some() {
            4
        } else if active {
            16
        } else {
            55
        })) {
            Ok(mut v) => {
                match field(&v, "op") {
                    "quit" => break,
                    "seek" | "jump" => {
                        crate::vfg::seeking(true);
                        seek_start = Some(Instant::now());
                        ticket = v["ticket"].clone();
                        // A long GOP can feed hundreds of invisible frames through VFG
                        // and RTX VPP. Trim in source time before those filters, leaving
                        // headroom for PTS rounding. Never carry the cutoff to another seek.
                        let delta = v["value"].as_f64().unwrap_or_default();
                        let base = if v["op"] == "jump" {
                            m.get("time-pos").parse::<f64>().unwrap_or(0.)
                        } else {
                            0.
                        };
                        let duration = m.get("duration").parse::<f64>().unwrap_or_default();
                        let target = (base + delta).max(0.);
                        // Updating vf while paused can trigger an implicit refresh
                        // seek. Anchor the exact destination before changing vf.
                        if v["op"] == "jump" && v["mode"] != "fast" {
                            v["op"] = json!("seek");
                            v["value"] = json!(target);
                        }
                        let precise = v["mode"] != "fast" && target < duration - 0.4;
                        preroll(&m, &vf, &mut trimmed, if precise { target } else { 0. })?;
                    }
                    "config" => {
                        match filter(&v["value"], &dir) {
                            Ok(chain) => vf = chain,
                            Err(e) => {
                                send(json!({"event":"error","op":"config","text":e.to_string()}));
                                continue;
                            }
                        }
                        trimmed = false;
                        metadata = Some(Instant::now() + Duration::from_millis(240));
                    }
                    "prevFrame" if trimmed => {
                        m.set("vf", &vf)?;
                        trimmed = false;
                    }
                    "info" | "audio" | "sub" | "subfile" => {
                        metadata = Some(Instant::now() + Duration::from_millis(240))
                    }
                    "play" | "stop" => {
                        seek_start = None;
                        load_start = (v["op"] == "play").then(Instant::now);
                        let resume = v["start"].as_f64().unwrap_or_default();
                        crate::vfg::seeking(resume > 0.);
                        preroll(&m, &vf, &mut trimmed, resume)?;
                        load_paused = v["paused"] == true;
                        active = false;
                        metadata = None
                    }
                    _ => (),
                }
                if let Err(e) = handle(&m, &v, &vf) {
                    crate::vfg::seeking(false);
                    send(json!({"event":"error","op":v["op"],"text":e.to_string()}))
                }
                due = Instant::now()
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            _ => (),
        }
        loop {
            let e = m.wait(0.);
            match e.id {
                0 => break,
                2 => unsafe {
                    let l = &*(e.data as *const Log);
                    let msg = CStr::from_ptr(l.text).to_string_lossy();
                    let prefix = CStr::from_ptr(l.prefix).to_string_lossy();
                    let detail = if msg.contains("Tagging image output as HDR") {
                        "RTX HDR 以 1000 尼特标记输出，请核对 NVIDIA 设置。".to_string()
                    } else {
                        format!("{prefix} · {}", msg.trim())
                    };
                    if prefix.contains("vapoursynth")
                        && (msg.contains("Script evaluation failed")
                            || msg.contains("Could not get")
                            || msg.contains("Failed to initialize")
                            || msg.contains("Failed to load"))
                    {
                        send(json!({"event":"vfgFailed","text":detail}));
                    } else if prefix.contains("vpp")
                        || prefix.contains("vapoursynth")
                        || msg.contains("filter failed")
                        || prefix == "vf"
                    {
                        send(json!({"event":"warning","text":detail}))
                    }
                    if testing {
                        send(json!({"event":"log","text":detail}))
                    }
                },
                7 => {
                    let reason = unsafe { *(e.data as *const i32) };
                    if reason == 4 {
                        active = false;
                        send(
                            json!({"event":"error","op":"play","text":"无法播放此文件，请检查文件内容、解码器或视频增强设置。"}),
                        )
                    }
                }
                8 => {
                    active = true;
                    // keep-open can pause the old file again while loadfile is queued.
                    m.set("pause", if load_paused { "yes" } else { "no" })?;
                    send(json!({"event":"loaded","path":m.get("path")}));
                    due = Instant::now();
                    metadata = Some(due + Duration::from_millis(450))
                }
                11 => crate::vfg::release(), // MPV_EVENT_IDLE
                21 => {
                    // MPV_EVENT_PLAYBACK_RESTART
                    crate::vfg::seeking(false);
                    if let Some(t) = load_start.take()
                        && testing
                    {
                        send(json!({"event":"loadReady","ms":t.elapsed().as_millis()}));
                    }
                    if let Some(t) = seek_start.take() {
                        send(
                            json!({"event":"seekReady","ticket":ticket,"ms":t.elapsed().as_millis(),"pos":m.get("time-pos")}),
                        );
                    }
                    due = Instant::now();
                }
                17 | 18 => metadata = Some(Instant::now() + Duration::from_millis(350)),
                _ => (),
            }
        }
        if metadata.is_some_and(|t| Instant::now() >= t) {
            metadata = None;
            send(json!({"event":"info","data":info(&m)}))
        }
        if active && Instant::now() >= due {
            let vfg = crate::vfg::status();
            let mut s = json!({"event":"tick","vfgActive":vfg>1,"vfgStatus":vfg});
            for key in [
                "estimated-vf-fps",
                "frame-drop-count",
                "seeking",
                "time-pos",
                "duration",
                "speed",
                "volume",
                "pause",
                "mute",
                "eof-reached",
            ] {
                s[key] = json!(m.get(key))
            }
            send(s);
            due = Instant::now() + Duration::from_millis(120)
        }
    }
    drop(m);
    crate::vfg::release();
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_filters() {
        let d = Path::new(".");
        assert_eq!(filter(&json!({}), d).unwrap(), "");
        assert_eq!(
            filter(&json!({"rtx":true}), d).unwrap(),
            "d3d11vpp=nvidia-true-hdr=yes"
        );
        assert_eq!(
            filter(&json!({"rtx":true,"vsr":true}), d).unwrap(),
            "d3d11vpp=scale=2:scaling-mode=nvidia:nvidia-true-hdr=yes"
        );
        assert!(!filter(&json!({"vsr":true}), d).unwrap().contains("hdr"));
    }
}
