use super::{Act, App, Canvas, Message};
use squirrel_pdf::search::{find, Matches};
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicU64, Ordering::Relaxed},
    mpsc::{channel, Sender},
    Arc,
};
use tao::event_loop::EventLoopProxy;

#[derive(Default)]
pub(super) struct Search {
    pub query: String,
    pub result: Option<Option<Matches>>,
    pub running: bool,
    pub index: usize,
}

pub(super) struct Worker {
    generation: Arc<AtomicU64>,
    tx: Sender<(u64, PathBuf, String)>,
}
impl Worker {
    pub fn new(proxy: EventLoopProxy<Message>) -> Self {
        let (tx, rx) = channel::<(u64, PathBuf, String)>();
        let generation = Arc::new(AtomicU64::default());
        let current = generation.clone();
        std::thread::spawn(move || {
            while let Ok((id, path, text)) = rx.recv() {
                let cancelled = || current.load(Relaxed) != id;
                if cancelled() {
                    continue;
                }
                let result = std::panic::catch_unwind(|| find(&path, &text, cancelled).ok())
                    .ok()
                    .flatten();
                if !cancelled() && proxy.send_event(Message::Found(id, result)).is_err() {
                    break;
                }
            }
        });
        Self { generation, tx }
    }
    pub fn cancel(&self) {
        self.generation.fetch_add(1, Relaxed);
    }
    pub fn current(&self, id: u64) -> bool {
        self.generation.load(Relaxed) == id
    }
}
impl App {
    pub(super) fn dismiss_search(&mut self) {
        self.worker.cancel();
        self.search = None;
    }
    pub(super) fn navigate_match(&mut self, step: i32) {
        let Some(tab) = self.state.tabs.get_mut(self.state.active) else {
            return;
        };
        let Some(s) = self.search.as_mut() else {
            return;
        };
        if s.running || s.query.trim().is_empty() {
            return;
        }
        if let Some(Some(m)) = &s.result {
            if m.pages.is_empty() {
                return;
            }
            let len = m.pages.len();
            s.index = match step {
                0 => m.pages.partition_point(|p| *p < tab.page) % len,
                1 => (s.index + 1) % len,
                _ => (s.index + len - 1) % len,
            };
            tab.page = m.pages[s.index];
            self.pan = (0, 0);
            self.persist();
        } else if s.result.is_none() {
            self.worker.cancel();
            let id = self.worker.generation.load(Relaxed);
            s.running = self
                .worker
                .tx
                .send((id, tab.path.clone(), s.query.clone()))
                .is_ok();
            if !s.running {
                s.result = Some(None)
            }
        }
    }
    pub(super) fn find_bar(&mut self, c: &Canvas) {
        let Some(s) = &self.search else { return };
        let [_, surface, fg, muted, _, accent] = self.palette();
        let tip = match &s.result {
            _ if s.running => self.t("Searching…", "در حال جست‌وجو…").to_string(),
            None => self
                .t(
                    "Enter to search • Esc to close",
                    "جست‌وجو با Enter و بستن با Esc",
                )
                .to_string(),
            Some(None) => self
                .t(
                    "Try search in Editor & OCR",
                    "جست‌وجو را در ویرایشگر امتحان کنید",
                )
                .to_string(),
            Some(Some(m)) if !m.has_text => self
                .t(
                    "No readable text • Try OCR",
                    "متنی پیدا نشد • OCR را امتحان کنید",
                )
                .to_string(),
            Some(Some(m)) if m.pages.is_empty() => if m.partial {
                self.t("Incomplete • Try Editor", "ناقص • ویرایشگر را امتحان کنید")
            } else {
                self.t("No matching pages", "صفحه‌ای یافت نشد")
            }
            .to_string(),
            Some(Some(m)) => format!(
                "{} / {}   {} {}",
                s.index + 1,
                m.pages.len(),
                self.t("matching pages", "صفحهٔ منطبق"),
                if m.partial {
                    self.t("(partial)", "(ناقص)")
                } else {
                    ""
                }
            ),
        };
        let w = c.w;
        let y = 146;
        c.fill((12, y, w - 608, 35), surface, true);
        c.text(
            (22, y, w - 628, 35),
            &if s.query.is_empty() {
                self.t("Find text in this PDF…", "جست‌وجوی متن در سند…")
                    .to_owned()
            } else {
                format!("{}|", s.query)
            },
            15,
            if s.query.is_empty() { muted } else { fg },
            false,
            false,
        );
        c.text((w - 360, y, 304, 35), &tip, 14, accent, true, false);
        self.btn(
            c,
            (w - 588, y, 100, 35),
            self.t("Find next", "بعدی"),
            Act::Match(1),
            true,
        );
        self.btn(
            c,
            (w - 482, y, 112, 35),
            self.t("Previous", "قبلی"),
            Act::Match(-1),
            false,
        );
        self.btn(c, (w - 50, y, 38, 35), "×", Act::Find, false);
    }
}

/// Only called on Ctrl+V while the native search field is active.
pub(super) fn pasted_query() -> Option<String> {
    use windows_sys::Win32::System::{
        DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard},
        Memory::{GlobalLock, GlobalSize, GlobalUnlock},
    };
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let h = GetClipboardData(13); // CF_UNICODETEXT
        let mut pasted = None;
        if !h.is_null() {
            let size = (GlobalSize(h) / 2).min(256);
            let ptr = GlobalLock(h).cast::<u16>();
            if !ptr.is_null() {
                let buf = std::slice::from_raw_parts(ptr, size);
                let end = buf.iter().position(|&x| x == 0).unwrap_or(size);
                pasted = Some(
                    String::from_utf16_lossy(&buf[..end])
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" "),
                );
                GlobalUnlock(h);
            }
        }
        CloseClipboard();
        pasted
    }
}
