//! The four native DLLs are independent, seekable DEFLATE entries in the
//! signed-off NVIDIA distribution. Only fetch the pinned ranges we need.
//! Never execute code from the archive or use its filenames as local paths.
use crate::Msg;
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use tao::event_loop::EventLoopProxy;
#[path = "vfg_parts.rs"]
mod manifest;
use manifest::PARTS;
const URL: &str = "https://pypi.nvidia.com/nvidia-vfx/nvidia_vfx-0.2.1.0-cp312-abi3-win_amd64.whl";
const REL: &str = "Components/VFG-1.3.1";
struct Part {
    name: &'static str,
    start: usize,
    packed: usize,
    size: usize,
    hash: &'static str,
}

fn digest(path: &Path) -> Result<String> {
    let mut f = fs::File::open(path)?;
    let mut sha = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    Ok(format!("{:x}", sha.finalize()))
}
pub fn bridge(dir: &Path) -> bool {
    dir.join("GlassVFG.dll").is_file()
        && [
            (
                "libvapoursynth.dll",
                "7085e291aa73fb60515b22fe87d0b76fa5b076cd069f2e49aebadf8b93bacb63",
            ),
            (
                "libvapoursynthfilters.dll",
                "009f9a4bfa9bb81bae1e6f9a6033731e9296dce71d1ead172a90f9635fb3713f",
            ),
        ]
        .iter()
        .all(|(f, h)| digest(&dir.join(f)).is_ok_and(|v| v == *h))
}
pub fn installed(dir: &Path) -> bool {
    let folder = dir.join(REL);
    PARTS.iter().filter(|p| p.name.ends_with(".dll")).all(|p| {
        fs::metadata(folder.join(p.name)).is_ok_and(|m| m.is_file() && m.len() == p.size as u64)
    })
}
pub fn validate(dir: &Path) -> Result<()> {
    ensure!(bridge(dir), "插帧接口文件缺失或损坏，请重新安装播放器");
    let root = dir.join(REL);
    for p in PARTS.iter().filter(|p| p.name.ends_with(".dll")) {
        ensure!(
            digest(&root.join(p.name)).is_ok_and(|h| h == p.hash),
            "VFG 文件缺失或损坏：{}",
            p.name
        );
    }
    Ok(())
}
fn unpack(part: &Part, bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        bytes.len() == part.packed,
        "下载不完整，请检查网络是否支持分段下载"
    );
    let data = miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, part.size)
        .map_err(|_| anyhow::anyhow!("无法解压 {}", part.name))?;
    ensure!(
        data.len() == part.size && format!("{:x}", Sha256::digest(&data)) == part.hash,
        "{} 校验失败",
        part.name
    );
    Ok(data)
}
fn fetch(dir: &Path, cancel: &AtomicBool, progress: impl Fn(u64, u64)) -> Result<()> {
    ensure!(bridge(dir), "缺少原生接口文件，请修复安装");
    let dest = dir.join(REL);
    let parent = dest.parent().unwrap();
    fs::create_dir_all(parent).context("无法写入程序目录，请选择当前账户可写的安装路径")?;
    let tmp = tempfile::Builder::new()
        .prefix(".vfg-")
        .tempdir_in(parent)?;
    let total = PARTS.iter().map(|p| p.packed as u64).sum();
    let mut done = 0;
    let archive = tmp.path().join("part.bin");
    let curl = PathBuf::from(std::env::var_os("SystemRoot").context("缺少 Windows 系统目录")?)
        .join("System32/curl.exe");
    for part in PARTS {
        if cancel.load(Ordering::Relaxed) {
            bail!("已取消")
        }
        let mut child = Command::new(&curl)
            .args([
                "--disable",
                "--fail",
                "--silent",
                "--location",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--connect-timeout",
                "15",
                "--max-time",
                "900",
                "--retry",
                "2",
                "--speed-time",
                "45",
                "--speed-limit",
                "1024",
                "--max-filesize",
                &part.packed.to_string(),
                "--range",
                &format!("{}-{}", part.start, part.start + part.packed - 1),
                "--output",
            ])
            .arg(&archive)
            .arg(URL)
            .creation_flags(0x08000000)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("无法启动 Windows curl 下载组件")?;
        loop {
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                bail!("已取消")
            }
            if let Some(status) = child.try_wait()? {
                ensure!(
                    status.success(),
                    "NVIDIA 下载失败（curl {}），请检查网络和分段下载支持",
                    status.code().unwrap_or(-1)
                );
                break;
            }
            progress(
                done + fs::metadata(&archive)
                    .map(|m| m.len().min(part.packed as u64))
                    .unwrap_or(0),
                total,
            );
            thread::sleep(Duration::from_millis(180));
        }
        let data = unpack(part, &fs::read(&archive)?)?;
        fs::write(tmp.path().join(part.name), data)?;
        fs::remove_file(&archive)?;
        done += part.packed as u64;
        progress(done, total);
    }
    if cancel.load(Ordering::Relaxed) {
        bail!("已取消")
    }
    if dest.exists() {
        // Repairs are restricted to known files. Preserve any unrelated files.
        for p in PARTS {
            let path = dest.join(p.name);
            if !path.exists() || digest(&path)? != p.hash {
                fs::rename(tmp.path().join(p.name), path)
                    .context("组件正在使用，请重启播放器后修复")?;
            }
        }
    } else {
        fs::rename(tmp.path(), dest)?;
    }
    validate(dir)
}
pub struct Download {
    cancel: Arc<AtomicBool>,
    job: Option<thread::JoinHandle<()>>,
}
impl Download {
    pub fn start(dir: PathBuf, proxy: EventLoopProxy<Msg>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let job = thread::spawn(move || {
            let result = fetch(&dir, &stop, |done, total| {
                let _ = proxy.send_event(Msg::Send(
                    json!({"event":"vfgProgress","done":done,"total":total}),
                ));
            });
            let _=proxy.send_event(Msg::Send(json!({"event":"vfgDone","ok":result.is_ok(),"text":result.err().map(|e|format!("{e:#}"))})));
        });
        Self {
            cancel,
            job: Some(job),
        }
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Drop for Download {
    fn drop(&mut self) {
        self.cancel();
        if let Some(j) = self.job.take() {
            let _ = j.join();
        }
    }
}
pub fn uninstall(dir: &Path) {
    let root = dir.join(REL);
    if root.is_symlink() || root.parent().unwrap().is_symlink() {
        return;
    }
    for p in PARTS {
        let path = root.join(p.name);
        if digest(&path).is_ok_and(|v| v == p.hash) {
            let _ = fs::remove_file(path);
        }
    }
    let _ = fs::remove_dir(&root);
    let _ = fs::remove_dir(root.parent().unwrap());
}
// The mpv bridge remains loaded for the life of the process. Looking up an
// existing module lets the UI report an actual generated frame, not a preference.
fn export(name: &std::ffi::CStr) -> windows_sys::Win32::Foundation::FARPROC {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    unsafe {
        let module = GetModuleHandleW(windows_sys::w!("GlassVFG.dll"));
        if module.is_null() {
            None
        } else {
            GetProcAddress(module, name.as_ptr().cast())
        }
    }
}
pub fn backdrop(buffer: &mut [u8]) -> bool {
    if let Some(f) = export(c"glassVfgBackdrop") {
        let copy: unsafe extern "C" fn(*mut u8, usize) -> i32 = unsafe { std::mem::transmute(f) };
        let ptr = if buffer.is_empty() {
            std::ptr::null_mut()
        } else {
            buffer.as_mut_ptr()
        };
        unsafe { copy(ptr, buffer.len()) != 0 }
    } else {
        false
    }
}
pub fn release() {
    if let Some(f) = export(c"glassVfgRelease") {
        let free: unsafe extern "C" fn() = unsafe { std::mem::transmute(f) };
        unsafe { free() }
    }
}
pub fn seeking(on: bool) {
    if let Some(f) = export(c"glassVfgSeeking") {
        let set: unsafe extern "C" fn(i32) = unsafe { std::mem::transmute(f) };
        unsafe { set(on as i32) }
    }
}
pub fn status() -> i32 {
    if let Some(f) = export(c"glassVfgActive") {
        let status: unsafe extern "C" fn() -> i32 = unsafe { std::mem::transmute(f) };
        unsafe { status() }
    } else {
        0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_corrupt_or_short_components() {
        let p = Part {
            name: "a",
            size: 3,
            packed: 5,
            start: 0,
            hash: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        };
        assert_eq!(unpack(&p, &[75, 76, 74, 6, 0]).unwrap(), b"abc");
        assert!(unpack(&p, &[75, 76, 74, 5, 0]).is_err());
        assert!(unpack(&p, &[1]).is_err());
    }
    #[test]
    fn only_expected_ranges() {
        assert_eq!(PARTS.iter().filter(|p| p.name.ends_with(".dll")).count(), 4);
        for pair in PARTS.windows(2) {
            assert!(pair[0].start + pair[0].packed <= pair[1].start)
        }
        assert!(PARTS.iter().map(|p| p.packed).sum::<usize>() < 180 * 1024 * 1024);
    }
}
