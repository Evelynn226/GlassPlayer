use crate::Msg;
use anyhow::Result;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};
use tao::event_loop::EventLoopProxy;
// A second launch hands local paths to the window owning this profile, so two
// processes never overwrite the same history or WebView profile.
pub fn acquire(data: &Path, paths: &[PathBuf]) -> Result<Option<fs::File>> {
    let dir = data.join("incoming");
    fs::create_dir_all(&dir)?;
    let lock = fs::OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .truncate(false)
        .open(data.join("player.lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(std::fs::TryLockError::WouldBlock) => {
            let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
            tmp.write_all(&serde_json::to_vec(paths)?)?;
            tmp.persist(dir.join(format!("{}.json", std::process::id())))?;
            Ok(None)
        }
        Err(e) => Err(e.into()),
    }
}
pub fn listen(data: PathBuf, proxy: EventLoopProxy<Msg>) {
    let dir = data.join("incoming");
    thread::spawn(move || {
        loop {
            for f in fs::read_dir(&dir).into_iter().flatten().flatten() {
                let p = f.path();
                if p.extension().is_some_and(|e| e == "json")
                    && let Ok(bytes) = fs::read(&p)
                    && let Ok(paths) = serde_json::from_slice::<Vec<PathBuf>>(&bytes)
                {
                    if proxy.send_event(Msg::Open(paths)).is_err() {
                        return;
                    }
                    let _ = fs::remove_file(p);
                }
            }
            thread::sleep(Duration::from_millis(90));
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn second_launch_queues_unicode_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let lock = acquire(tmp.path(), &[]).unwrap().unwrap();
        let args = [PathBuf::from(r"C:\看片\夏天 01.webm")];
        assert!(acquire(tmp.path(), &args).unwrap().is_none());
        let file = tmp
            .path()
            .join(format!("incoming/{}.json", std::process::id()));
        assert_eq!(
            serde_json::from_slice::<Vec<PathBuf>>(&fs::read(file).unwrap()).unwrap(),
            args
        );
        drop(lock);
        assert!(acquire(tmp.path(), &[]).unwrap().is_some());
    }
}
