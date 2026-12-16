// Forward Explorer launches to the active window. The watcher sleeps until a
// directory change. Only locally selected PDF paths are accepted by the reader.
use super::Message;
use std::{
    fs,
    io::Write,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    time::Duration,
};
use tao::event_loop::EventLoopProxy;

#[link(name = "kernel32")]
extern "system" {
    fn FindFirstChangeNotificationW(path: *const u16, subtree: i32, filter: u32) -> isize;
    fn FindNextChangeNotification(handle: isize) -> i32;
    fn FindCloseChangeNotification(handle: isize) -> i32;
    fn WaitForSingleObject(handle: isize, milliseconds: u32) -> u32;
}
pub fn forward(base: &Path, paths: &[PathBuf]) -> bool {
    let send = || -> std::io::Result<bool> {
        let address = fs::read_to_string(base.join("active-window"))?;
        if address.is_empty() || !address.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(false);
        }
        let folder = base.join(format!("inbox-{address}"));
        let mut tmp = tempfile::NamedTempFile::new_in(&folder)?;
        let request = tmp.path().with_extension("request");
        tmp.write_all(&serde_json::to_vec(paths)?)?;
        tmp.persist_noclobber(&request)?;
        for _ in 0..80 {
            if !request.exists() {
                return Ok(true);
            }
            std::thread::sleep(Duration::from_millis(25))
        }
        Ok(fs::remove_file(request).is_err())
    };
    send().unwrap_or(false)
}

pub fn listen(base: &Path, proxy: EventLoopProxy<Message>) -> std::io::Result<()> {
    let id = rand::random::<u64>().to_string();
    let folder = base.join(format!("inbox-{id}"));
    fs::create_dir(&folder)?;
    let wide: Vec<_> = folder.as_os_str().encode_wide().chain([0]).collect();
    // FILE_NOTIFY_CHANGE_FILE_NAME, current user's private AppData directory.
    let handle = unsafe { FindFirstChangeNotificationW(wide.as_ptr(), 0, 1) };
    if handle == -1 {
        return Err(std::io::Error::last_os_error());
    }
    fs::write(base.join("active-window"), id)?;
    std::thread::spawn(move || {
        while unsafe {
            WaitForSingleObject(handle, u32::MAX) == 0 && FindNextChangeNotification(handle) != 0
        } {
            let Ok(entries) = fs::read_dir(&folder) else {
                break;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_none_or(|x| x != "request") {
                    continue;
                }
                let Ok(bytes) = fs::read(&path) else { continue };
                if let Ok(paths) = serde_json::from_slice::<Vec<PathBuf>>(&bytes) {
                    if proxy.send_event(Message::Open(paths)).is_err() {
                        break;
                    }
                }
                let _ = fs::remove_file(path);
            }
        }
        unsafe { FindCloseChangeNotification(handle) };
    });
    Ok(())
}
pub fn close(base: &Path) {
    let address = base.join("active-window");
    if let Ok(id) = fs::read_to_string(&address) {
        if id.bytes().all(|b| b.is_ascii_digit()) {
            let _ = fs::remove_file(address);
            let _ = fs::remove_dir(base.join(format!("inbox-{id}")));
        }
    }
}
