mod find;
mod inbox;
pub(crate) enum Message {
    Editor(String),
    Open(Vec<PathBuf>),
    Paint(render::Response),
    Found(u64, Option<squirrel_pdf::search::Matches>),
}
mod draw;
mod render;
use draw::{inside, Box2, Canvas};
use render::{Job, Response};
use squirrel_pdf::{session::Session, Result};
use std::{fs, path::PathBuf, sync::mpsc::Sender};
use tao::{
    dpi::LogicalSize,
    event::{ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    keyboard::KeyCode,
    platform::windows::{IconExtWindows, WindowExtWindows},
    window::{Fullscreen, Theme, Window, WindowBuilder},
};
mod art;
mod chrome;
include!("reader/actions.rs");
struct App {
    state: Session,
    file: PathBuf,
    library: Option<squirrel_pdf::reading::Library>,
    proxy: tao::event_loop::EventLoopProxy<Message>,
    editor: Option<crate::desktop::Editor>,
    editor_dirty: bool,
    forgotten: Option<(Vec<squirrel_pdf::session::Tab>, Vec<PathBuf>)>,
    tx: Sender<Vec<Job>>,
    jobs: Vec<Job>,
    images: Vec<Response>,
    hits: Vec<(Box2, Act)>,
    cursor: (i32, i32),
    down: Option<(Act, (i32, i32))>,
    pan: (i32, i32),
    ctrl: bool,
    shift: bool,
    search: Option<find::Search>,
    worker: find::Worker,
    closed: Vec<PathBuf>,

    focus: bool,
    home: bool,
    entry: Option<String>,
    notice: bool,
    offset: usize,
    shelf: usize,
    counts: std::collections::HashMap<PathBuf, u32>,
}
impl App {
    fn t<'a>(&self, en: &'a str, fa: &'a str) -> &'a str {
        squirrel_pdf::locale::get(self.state.lang(), en, fa)
    }
    fn btn(&mut self, c: &Canvas, b: Box2, txt: &str, act: Act, on: bool) {
        let [_, surface, fg, _, tint, accent] = self.palette();
        let hover = inside(b, self.cursor);
        c.fill(b, if on || hover { tint } else { surface }, true);
        c.text(
            (b.0 + 4, b.1, b.2 - 8, b.3),
            txt,
            14,
            if on || hover { accent } else { fg },
            true,
            true,
        );
        self.hits.push((b, act));
    }
    fn at(&self) -> Option<Act> {
        self.hits
            .iter()
            .rev()
            .find(|h| inside(h.0, self.cursor))
            .map(|h| h.1.clone())
    }
    fn count(&self) -> u32 {
        self.state
            .tabs
            .get(self.state.active)
            .map_or(1, |t| self.counts.get(&t.path).copied().unwrap_or(t.page))
    }
    fn schedule(&mut self, jobs: Vec<Job>) {
        if self.jobs != jobs {
            self.images.retain(|r| jobs.contains(&r.0));
            self.jobs = jobs;
            let _ = self.tx.send(self.jobs.clone());
        }
    }
    fn view(&mut self, c: &Canvas, s: f64) {
        let [bg, _, fg, muted, tint, accent] = self.palette();
        let (w, h) = (c.w, c.h);
        self.hits.clear();
        c.fill((0, 0, w, h), bg, false);
        let n = self.state.tabs.len();
        let i = self.state.active;
        if self.home || n == 0 {
            self.schedule(vec![]);
            self.desk(c);
            return;
        }
        let tab = self.state.tabs[i].clone();
        let split = self.state.split && n > 1;
        if !self.focus {
            self.reader_top(c);
        }
        let y = if self.focus {
            6
        } else if self.search.is_some() {
            self.find_bar(c);
            192
        } else {
            148
        };
        let ph = (h - y - if self.focus { 6 } else { 46 }).max(4);
        let pw = if split { w / 2 } else { w };
        let mut jobs = vec![];
        for k in 0..if split { 2 } else { 1 } {
            let mut t = self.state.tabs[(i + k) % n].clone();
            if split && !self.state.independent {
                t.page = tab.page;
                t.zoom = tab.zoom;
                t.width = tab.width
            }

            jobs.push(Job {
                path: t.path,
                page: t.page,
                area: (((pw - 18) as f64 * s) as i32, (ph as f64 * s) as i32),
                zoom: t.zoom,
                width: t.width,
                turns: t.turns,
            });
        }
        self.schedule(jobs);
        for (k, j) in self.jobs.iter().enumerate() {
            let area = (k as i32 * pw + 9, y, pw - 18, ph);

            match self.images.iter().find(|r| r.0 == *j).map(|r| &r.1) {
                Some(Ok(img)) if k == 1 && img.count < j.page => c.text(
                    area,
                    self.t("No corresponding page", "صفحهٔ متناظر وجود ندارد"),
                    16,
                    muted,
                    true,
                    false,
                ),
                Some(Ok(img)) => c.page(area, img, self.pan, self.state.night),
                Some(Err(_)) => {
                    c.text(
                        (area.0, y + ph / 2 - 46, area.2, 38),
                        self.t(
                            "Cannot render this PDF. Try the editor for protected files.",
                            "نمایش سند ممکن نیست. ویرایشگر را امتحان کنید.",
                        ),
                        15,
                        fg,
                        true,
                        true,
                    );
                    let b = (area.0 + area.2 / 2 - 105, y + ph / 2, 210, 39);
                    c.fill(b, tint, true);
                    c.text(
                        b,
                        if k == 0 {
                            self.t("Open in editor", "باز کردن در ویرایشگر")
                        } else {
                            self.t("Switch to tab", "انتخاب تب")
                        },
                        15,
                        accent,
                        true,
                        true,
                    );
                    self.hits.push((
                        b,
                        if k == 0 {
                            Act::Editor
                        } else {
                            Act::Select((i + 1) % n)
                        },
                    ));
                }
                None => c.text(
                    area,
                    self.t("Rendering…", "در حال نمایش…"),
                    16,
                    muted,
                    true,
                    false,
                ),
            }
        }
        if !self.focus {
            let status = if self.notice {
                self.t("Session unavailable", "ذخیرهٔ نشست ناموفق")
                    .to_string()
            } else if split {
                format!(
                    "{}   |   {}",
                    tab.name(),
                    self.state.tabs[(i + 1) % n].name()
                )
            } else {
                tab.name()
            };
            let status = if let Some(Act::Select(k)) = self.at() {
                self.state.tabs[k].path.display().to_string()
            } else {
                status
            };
            let tip = match self.at() {
                Some(Act::Find) => self.t("Find text   ·   Ctrl+F", "جست‌وجو در متن   ·   Ctrl+F"),
                Some(Act::Home) => self.t("Back to library", "بازگشت به کتابخانه"),
                Some(Act::Rotate) => self.t("Rotate the view   ·   R", "چرخاندن نما   ·   R"),
                Some(Act::Print) => self.t("Print   ·   Ctrl+P", "چاپ   ·   Ctrl+P"),
                Some(Act::Theme) => self.t(
                    "Switch between dark, light and AMOLED",
                    "تغییر پوسته بین تاریک، روشن و AMOLED",
                ),
                Some(Act::Tools) => self.t("All tools   ·   Ctrl+K", "همهٔ ابزارها   ·   Ctrl+K"),
                Some(Act::Editor) => self.t(
                    "Editor & OCR   ·   Ctrl+E",
                    "ویرایش و تشخیص متن   ·   Ctrl+E",
                ),
                Some(Act::Split) => {
                    self.t("Read two PDFs side by side", "نمایش دو فایل کنار یکدیگر")
                }
                Some(Act::Mark) => self.t("Toggle bookmark   ·   B", "افزودن یا حذف نشانک   ·   B"),
                Some(Act::Favorite) => self.t(
                    "Add to or remove from favorites",
                    "افزودن یا حذف از علاقه‌مندی‌ها",
                ),
                Some(Act::Focus) => self.t(
                    "Focus mode   ·   F11    /    Esc to exit",
                    "حالت تمرکز   ·   F11    /    خروج با Esc",
                ),
                Some(Act::Go) => self.t("Go to page   ·   G", "رفتن به صفحه   ·   G"),
                Some(Act::Fit) => self.t(
                    "Toggle fit page and fit width",
                    "تغییر بین عرض صفحه و نمای کامل",
                ),
                Some(Act::Read) => self.t(
                    "Continuous reading and text selection  ·  Ctrl+D",
                    "مطالعهٔ پیوسته و انتخاب متن  ·  Ctrl+D",
                ),
                _ => &status,
            };
            self.status(c, tip);
        }
    }
}
impl App {
    fn persist(&mut self) {
        self.state.remember();
        let saved = self.state.save(&self.file).is_ok();
        self.notice = !saved || self.library.is_none();
        if let (Some(db), Some(tab)) = (&self.library, self.state.tabs.get(self.state.active)) {
            self.notice |= db.save(tab).is_err();
        }
    }
    fn open(&mut self, path: PathBuf) {
        if path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("pdf"))
            && path.is_file()
        {
            self.dismiss_search();
            let path = std::path::absolute(&path).unwrap_or(path);
            let fresh = !self.state.tabs.iter().any(|t| t.path == path);
            let saved = self
                .library
                .as_ref()
                .and_then(|db| db.get(&path).ok().flatten());
            self.state.open(path);
            if fresh {
                if let Some(tab) = saved {
                    self.state.tabs[self.state.active] = tab;
                }
            }
            self.state.sort_pinned();
            self.home = false;
            self.pan = (0, 0)
        } else {
            rfd::MessageDialog::new()
                .set_title("Squirrel PDF")
                .set_description(self.t(
                    "Choose an existing PDF file.",
                    "یک فایل PDF موجود انتخاب کنید.",
                ))
                .show();
        }
    }
    fn apply(&mut self, a: Act, window: &Window) {
        let i = self.state.active;
        let n = self.state.tabs.len();
        let count = self.count();
        self.entry = None;
        if matches!(a,Act::Select(_)|Act::Close(_)|Act::Home|Act::Go|Act::Reload|Act::Focus|Act::Find if self.search.is_some())
        {
            let close = a == Act::Find;
            self.dismiss_search();
            if close {
                return;
            }
        }
        match a {
            Act::Shelf(k) => {
                self.shelf = k;
                self.offset = 0;
                return;
            }
            Act::Cards(grid) => {
                self.state.compact = grid;
                self.offset = 0;
                self.notice = self.state.save(&self.file).is_err();
                return;
            }
            Act::Pin(ref path) => {
                if self.state.favorites.contains(path) {
                    self.state.favorites.retain(|p| p != path)
                } else {
                    self.state.favorites.insert(0, path.clone())
                }
                self.notice = self.state.save(&self.file).is_err();
                return;
            }
            Act::Find if n > 0 && !self.home => {
                if self.focus {
                    self.focus = false;
                    window.set_fullscreen(None)
                }
                self.search = Some(Default::default());
                return;
            }
            Act::Match(step) => {
                self.navigate_match(step);
                return;
            }
            Act::Reopen => {
                if let Some(path) = self.closed.pop() {
                    self.open(path)
                }
            }
            Act::Rotate if n > 0 => {
                let tab = &mut self.state.tabs[i];
                tab.turns = (tab.turns + 1) % 4;
                self.pan = (0, 0);
            }
            Act::Open => {
                if let Some(paths) = rfd::FileDialog::new()
                    .set_parent(window)
                    .add_filter("PDF", &["pdf"])
                    .pick_files()
                {
                    for p in paths {
                        self.open(p)
                    }
                }
            }
            Act::Defaults | Act::Browser | Act::Sandbox => {
                let res = match a {
                    Act::Defaults => crate::platform::defaults(),
                    Act::Browser => {
                        crate::platform::browser(self.state.lang(), self.state.theme == 1)
                    }
                    _ => {
                        if rfd::MessageDialog::new().set_title("Windows Sandbox").set_parent(window).set_description(self.t("Requires Windows Sandbox. Open a temporary copy in a read-only folder with networking disabled? Keep Squirrel PDF open until you close Sandbox.","به Windows Sandbox نیاز دارد. یک کپی موقت فقط‌خواندنی بدون شبکه باز شود؟ Squirrel PDF را تا بستن سندباکس باز نگه دارید.")).set_buttons(rfd::MessageButtons::YesNo).show()!=rfd::MessageDialogResult::Yes{return}
                        if let Some(p) = rfd::FileDialog::new()
                            .set_parent(window)
                            .add_filter("PDF", &["pdf"])
                            .pick_file()
                        {
                            crate::platform::sandbox(p)
                        } else {
                            return;
                        }
                    }
                };
                if let Err(e) = res {
                    rfd::MessageDialog::new()
                        .set_title("Squirrel PDF")
                        .set_parent(window)
                        .set_description(e.to_string())
                        .show();
                }
                return;
            }
            Act::Read | Act::Editor | Act::Print | Act::Tools | Act::Quick(_) => {
                let tab = self.state.tabs.get(i).filter(|_| !self.home);
                let path = tab.map(|t| t.path.clone());
                let options = serde_json::json!({
                    "embedded":true, "page":tab.map_or(1,|t|t.page),
                    "marks":tab.map(|t|&t.marks),
                    "lang":self.state.lang(),"light":self.state.theme==1,
                    "read":a==Act::Read,"tools":a==Act::Tools,"print":a==Act::Print,
                    "quick":if let Act::Quick(name)=a{name}else{""},
                    "studio":std::env::current_exe().ok().and_then(|p|p.parent().map(|d|d.join("Studio/python.exe").is_file())).unwrap_or(false),
                    "separate":self.state.separate,"restore":self.state.restore,"alwaysHome":self.state.always_home,
                    "continuous":self.state.continuous,
                });
                let init = format!("window.squirrel={options};");
                match crate::desktop::attach(window, self.proxy.clone(), path, &init) {
                    Ok(editor) => {
                        self.schedule(vec![]);
                        self.down = None;
                        self.ctrl = false;
                        self.shift = false;
                        self.editor = Some(editor);
                    }
                    Err(e) => {
                        rfd::MessageDialog::new()
                            .set_parent(window)
                            .set_title("Squirrel PDF")
                            .set_description(format!("Check the WebView2 runtime.\n{e}"))
                            .show();
                    }
                }
                return;
            }
            Act::Help => {
                rfd::MessageDialog::new().set_parent(window).set_title("Squirrel PDF   •   0.9.0").set_description(self.t(
 "Library and tabs\nCtrl+O   Open PDFs    ·    Ctrl+Tab   Switch tabs\nCtrl+W   Close tab    ·    Ctrl+Shift+T   Reopen tab\nOn the library screen, use Resume to return to your last page.\n\nReading\nCtrl+F   Find text    ·    F3 / Shift+F3   Next / previous result\n← / →   Turn page    ·    G   Go to page    ·    R   Rotate view\n+ / −   Zoom    ·    0   Fit page    ·    Drag to pan\nF11   Focus    ·    Esc   Exit focus    ·    B / N   Add / next bookmark\nSplit shows the same page in the next tab.\n\nEditing and conversion\nCtrl+D   Continuous reading and selection    ·    Ctrl+Z   Undo history removal at home\nCtrl+K   Find tools    ·    Ctrl+E   Editor    ·    Ctrl+P   Print\nSearch by task or star a tool for quick access. Open Help in the editor for guided steps and licenses. The editor uses WebView2. Reading history is saved in your Windows profile.",
 "کتابخانه و تب‌ها\nباز کردن Ctrl+O   •   تعویض تب Ctrl+Tab\nبستن تب Ctrl+W   •   باز کردن دوبارهٔ تب Ctrl+Shift+T\nدکمهٔ «ادامه» شما را به آخرین صفحهٔ مطالعه برمی‌گرداند.\n\nمطالعه\nجست‌وجو Ctrl+F   •   نتیجهٔ بعدی F3   •   قبلی Shift+F3\nورق زدن با کلیدهای چپ و راست   •   رفتن به صفحه G   •   چرخش نما R\nبزرگ‌نمایی با + و −   •   نمایش کل صفحه با 0\nحالت تمرکز F11   •   خروج Esc   •   افزودن نشانک B   •   نشانک بعدی N\nحالت دو سند صفحهٔ متناظر تب بعدی را نشان می‌دهد.\n\nویرایش و تبدیل\nابزارها Ctrl+K   •   ویرایشگر Ctrl+E   •   چاپ Ctrl+P\nابزار را با نام یا کاربردش بیابید و ستاره‌دار کنید. برای راهنمای گام‌به‌گام و مجوزها، راهنمای ویرایشگر را باز کنید. ویرایشگر از WebView2 استفاده می‌کند. سابقهٔ مطالعه در حساب ویندوز ذخیره می‌شود.")).show();
                return;
            }
            Act::Lang => {
                if let Some(code) = language_menu(window.hwnd(), self.state.lang()) {
                    self.state.language = code.to_owned();
                    self.state.fa = code == "fa";
                }
            }
            Act::Theme => {
                self.state.theme = (self.state.theme + 1) % 3;
                window.set_theme(Some(if self.state.theme == 1 {
                    Theme::Light
                } else {
                    Theme::Dark
                }));
            }
            Act::Select(k) if k < n => {
                self.state.remember();
                self.state.active = k;
                self.home = false
            }
            Act::Close(k) => {
                if let Some(tab) = self.state.tabs.get(k) {
                    self.closed.push(tab.path.clone());
                    if self.closed.len() > 15 {
                        self.closed.remove(0);
                    }
                }
                self.state.close(k);
                self.home = self.state.tabs.is_empty();
                if self.home && self.focus {
                    self.focus = false;
                    window.set_fullscreen(None)
                }
            }
            Act::Step(delta) if n > 0 => self.state.tabs[i].step(delta, count),
            Act::Zoom(delta) if n > 0 => {
                let tab = &mut self.state.tabs[i];
                tab.zoom = if delta == 0 {
                    100
                } else {
                    (tab.zoom + delta).clamp(40, 400)
                }
            }
            Act::Fit if n > 0 => {
                let tab = &mut self.state.tabs[i];
                tab.zoom = 100;
                tab.width = !tab.width
            }
            Act::Split => {
                if n < 2 {
                    self.apply(Act::Open, window);
                    self.state.split = self.state.tabs.len() > 1
                } else {
                    self.state.split = !self.state.split
                }
            }
            Act::Home => {
                self.home = !self.home || n == 0;
                self.offset = 0;
            }
            Act::Focus if n > 0 && !self.home => {
                self.focus = !self.focus;
                window.set_fullscreen(self.focus.then_some(Fullscreen::Borderless(None)))
            }
            Act::Favorite if n > 0 => {
                let path = self.state.tabs[i].path.clone();
                if self.state.favorites.contains(&path) {
                    self.state.favorites.retain(|p| p != &path)
                } else {
                    self.state.favorites.insert(0, path)
                }
            }
            Act::Night => self.state.night = !self.state.night,
            Act::Mark if n > 0 => {
                let tab = &mut self.state.tabs[i];
                let p = tab.page;
                if tab.marks.contains(&p) {
                    tab.marks.retain(|v| *v != p)
                } else {
                    tab.marks.push(p);
                    tab.marks.sort()
                }
            }
            Act::NextMark if n > 0 => {
                let t = &mut self.state.tabs[i];
                if let Some(&v) = t.marks.iter().find(|v| **v > t.page).or(t.marks.first()) {
                    t.page = v.min(count)
                }
            }
            Act::File(ref p) => self.open(p.clone()),
            Act::Forget(ref path) => {
                self.forgotten = Some((self.state.recent.clone(), self.state.favorites.clone()));
                self.state.recent.retain(|t| &t.path != path);
                self.state.favorites.retain(|p| p != path);
                self.closed.retain(|p| p != path);
                self.notice = self.state.save(&self.file).is_err();
                return;
            }
            Act::Clear => {
                self.forgotten = Some((self.state.recent.clone(), self.state.favorites.clone()));
                self.offset = 0;
                self.state.recent.clear();
                self.closed.clear();
                self.notice = self.state.save(&self.file).is_err();
                return;
            }
            Act::Go if n > 0 && !self.focus => {
                self.entry = Some(String::new());
                return;
            }
            Act::Reload => {
                self.schedule(vec![]);
                self.counts.clear()
            }
            _ => return,
        }
        if self.state.continuous
            && !self.home
            && matches!(a, Act::Open | Act::File(_) | Act::Select(_) | Act::Reopen)
        {
            self.apply(Act::Read, window);
        }
        if matches!(
            a,
            Act::Step(_)
                | Act::Zoom(_)
                | Act::Fit
                | Act::Select(_)
                | Act::NextMark
                | Act::Close(_)
                | Act::Split
        ) {
            self.pan = (0, 0)
        }
        self.persist()
    }
    fn key(&mut self, key: KeyCode, text: Option<&str>, w: &Window) {
        use KeyCode::*;
        if self.search.is_some() {
            match key {
                Escape => {
                    self.dismiss_search();
                    return;
                }
                Enter | NumpadEnter | F3 => {
                    self.navigate_match(if self.shift { -1 } else { 1 });
                    return;
                }
                KeyF if self.ctrl => {
                    self.dismiss_search();
                    self.search = Some(Default::default());
                    return;
                }
                KeyV if self.ctrl => {
                    if let Some(t) = find::pasted_query() {
                        let s = self.search.as_mut().unwrap();
                        for c in t.chars() {
                            if s.query.len() + c.len_utf8() > 256 {
                                break;
                            }
                            s.query.push(c)
                        }
                        self.worker.cancel();
                        s.running = false;
                        s.result = None;
                    }
                    return;
                }
                _ if !self.ctrl => {
                    let s = self.search.as_mut().unwrap();
                    if key == Backspace {
                        s.query.pop();
                    } else if let Some(t) =
                        text.filter(|t| !t.is_empty() && !t.chars().any(char::is_control))
                    {
                        if s.query.len() + t.len() <= 256 {
                            s.query.push_str(t)
                        }
                    } else {
                        return;
                    }
                    self.worker.cancel();
                    s.running = false;
                    s.result = None;
                    return;
                }
                _ => {}
            }
        }
        if let Some(input) = &mut self.entry {
            let digit = match key {
                Digit0 | Numpad0 => Some('0'),
                Digit1 | Numpad1 => Some('1'),
                Digit2 | Numpad2 => Some('2'),
                Digit3 | Numpad3 => Some('3'),
                Digit4 | Numpad4 => Some('4'),
                Digit5 | Numpad5 => Some('5'),
                Digit6 | Numpad6 => Some('6'),
                Digit7 | Numpad7 => Some('7'),
                Digit8 | Numpad8 => Some('8'),
                Digit9 | Numpad9 => Some('9'),
                _ => None,
            };
            if let Some(ch) = digit {
                if input.len() < 7 {
                    input.push(ch)
                }
            } else if key == Backspace {
                input.pop();
            } else if key == Escape {
                self.entry = None
            } else if matches!(key, Enter | NumpadEnter) {
                let p = input.parse::<u32>().ok();
                self.entry = None;
                if let Some(p) = p {
                    let max = self.count();
                    self.state.tabs[self.state.active].page = p.clamp(1, max);
                    self.pan = (0, 0);
                    self.persist()
                }
            }
            return;
        }
        let n = self.state.tabs.len();
        let i = self.state.active;
        let a = match key {
            KeyZ if self.ctrl && self.home => {
                if let Some((recent, favorites)) = self.forgotten.take() {
                    self.state.recent = recent;
                    self.state.favorites = favorites;
                    self.notice = self.state.save(&self.file).is_err()
                }
                return;
            }
            KeyD if self.ctrl && !self.home => Act::Read,
            KeyO if self.ctrl => Act::Open,
            KeyW if self.ctrl => Act::Close(i),
            Tab if self.ctrl && n > 0 => Act::Select((i + if self.shift { n - 1 } else { 1 }) % n),
            KeyE if self.ctrl => Act::Editor,
            KeyT if self.ctrl && self.shift => Act::Reopen,
            KeyF if self.ctrl => Act::Find,
            KeyK if self.ctrl => Act::Tools,
            KeyP if self.ctrl && n > 0 && !self.home => Act::Print,
            KeyR if !self.ctrl && n > 0 && !self.home => Act::Rotate,
            F1 => Act::Help,
            ArrowDown | PageDown if self.home => {
                self.offset = self.offset.saturating_add(1);
                return;
            }
            ArrowUp | PageUp if self.home => {
                self.offset = self.offset.saturating_sub(1);
                return;
            }
            Home if self.home => {
                self.offset = 0;
                return;
            }
            End if self.home => {
                self.offset = usize::MAX;
                return;
            }
            Escape if self.home && n > 0 => Act::Select(i),
            _ if n == 0 || self.home => return,
            ArrowLeft | PageUp => Act::Step(-1),
            ArrowRight | PageDown | Space => Act::Step(1),
            Home => Act::Step(-i32::MAX),
            End => Act::Step(i32::MAX),
            Equal | NumpadAdd => Act::Zoom(20),
            Minus | NumpadSubtract => Act::Zoom(-20),
            Digit0 => Act::Zoom(0),
            KeyG => Act::Go,
            KeyB => Act::Mark,
            KeyN => Act::NextMark,
            F11 => Act::Focus,
            Escape if self.focus => Act::Focus,
            _ => return,
        };
        self.apply(a, w)
    }
}
pub fn start() -> Result<()> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Missing LocalAppData")?)
        .join("SquirrelPDF");
    fs::create_dir_all(&base)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(base.join("reader.lock"))?;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let direct = args.first().is_some_and(|x| x == "--editor");
    let separate = args.first().is_some_and(|x| x == "--new-window");
    let paths: Vec<_> = args
        .into_iter()
        .skip(usize::from(direct || separate))
        .filter_map(|p| std::path::absolute(p).ok())
        .collect();
    let primary = lock.try_lock().is_ok();
    let mut state = Session::load(&base.join("reader.json"));
    if !primary && !direct && !separate && !state.separate && inbox::forward(&base, &paths) {
        return Ok(());
    }
    let library = squirrel_pdf::reading::Library::open(&base.join("reading.sqlite")).ok();
    if let Some(db) = &library {
        for t in state.tabs.iter().chain(&state.recent) {
            if let Ok(None) = db.get(&t.path) {
                let _ = db.save(t);
            }
        }
    }
    let file = base.join(if primary {
        "reader.json".to_string()
    } else {
        format!("reader-{}.json", std::process::id())
    });
    if primary && state.restore && state.tabs.is_empty() && !direct {
        state.tabs = std::mem::take(&mut state.last_tabs);
        state.active = state.last_active.min(state.tabs.len().saturating_sub(1));
    }
    if !primary
        || direct
        || (!state.restore
            && !state.tabs.is_empty()
            && rfd::MessageDialog::new()
                .set_title("Squirrel PDF")
                .set_description(squirrel_pdf::locale::get(
                    state.lang(),
                    "Restore the tabs from the interrupted session?",
                    "تب‌های نشست قبلی بازیابی شوند؟",
                ))
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                != rfd::MessageDialogResult::Yes)
    {
        state.tabs.clear();
        state.active = 0;
    }
    let events = EventLoopBuilder::<Message>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Squirrel PDF")
        .with_window_icon(tao::window::Icon::from_resource(1, None).ok())
        .with_theme(Some(if state.theme == 1 {
            Theme::Light
        } else {
            Theme::Dark
        }))
        .with_inner_size(LogicalSize::new(1150, 810))
        .with_min_inner_size(LogicalSize::new(860, 570))
        .build(&events)?;
    let tx = render::worker(events.create_proxy());
    if primary {
        let _ = inbox::listen(&base, events.create_proxy());
    }
    let mut app = App {
        proxy: events.create_proxy(),
        library,
        editor: None,
        editor_dirty: false,
        forgotten: None,
        home: state.tabs.is_empty() || state.always_home,
        state,
        file,
        tx,
        jobs: vec![],
        images: vec![],
        hits: vec![],
        cursor: (-1, -1),
        down: None,
        pan: (0, 0),
        ctrl: false,
        shift: false,
        search: None,
        worker: find::Worker::new(events.create_proxy()),
        closed: vec![],
        focus: false,
        entry: None,
        notice: false,
        offset: 0,
        shelf: 0,
        counts: Default::default(),
    };
    for path in paths {
        app.open(path)
    }
    if direct {
        app.apply(Act::Editor, &window)
    } else if app.state.continuous && !app.home {
        app.apply(Act::Read, &window)
    }
    app.persist();
    let mut drag = None;
    events.run(move |e, _, flow| {
        let _keep = &lock;
        *flow = ControlFlow::Wait;
        let scale = window.scale_factor();
        match e {
            Event::UserEvent(Message::Open(paths)) => {
                window.set_minimized(false);
                window.set_focus();
                let old = app.state.tabs.get(app.state.active).map(|t| t.path.clone());
                for path in paths {
                    if path.is_file()
                        && path
                            .extension()
                            .is_some_and(|x| x.eq_ignore_ascii_case("pdf"))
                    {
                        app.open(path);
                    }
                }
                if app.editor.is_some() {
                    if let Some(index) = app
                        .state
                        .tabs
                        .iter()
                        .position(|t| Some(&t.path) == old.as_ref())
                    {
                        app.state.active = index;
                    }
                    if let Some(editor) = &app.editor {
                        let _ = editor.view.evaluate_script("window.squirrelIncoming?.()");
                    }
                } else if app.state.continuous && !app.home {
                    app.apply(Act::Read, &window)
                }
                app.persist()
            }
            Event::UserEvent(Message::Editor(msg)) => {
                if app.editor.is_none() {
                    return;
                }
                if let Some(body) = msg.strip_prefix("progress:") {
                    if let Ok(state) = serde_json::from_str::<crate::desktop::ReturnState>(body) {
                        if let Some(path) = app.editor.as_ref().and_then(|e| e.path(state.id)) {
                            let mut tab = app
                                .state
                                .tabs
                                .iter()
                                .find(|t| t.path == path)
                                .cloned()
                                .unwrap_or_else(|| squirrel_pdf::session::Tab::new(path));
                            tab.page = state.page.max(1);
                            tab.marks = state.marks;
                            if let Some(t) = app.state.tabs.iter_mut().find(|t| t.path == tab.path)
                            {
                                *t = tab.clone()
                            }
                            if let Some(db) = &app.library {
                                let _ = db.save(&tab);
                            }
                        }
                    }
                    return;
                } else if let Some(lang) = msg.strip_prefix("language:") {
                    app.state.language = squirrel_pdf::locale::valid(lang).to_owned();
                } else if msg == "theme:light" {
                    app.state.theme = 1
                } else if msg == "theme:dark" && app.state.theme == 1 {
                    app.state.theme = 0
                } else if let Some(body) = msg.strip_prefix("return:") {
                    if let Ok(state) = serde_json::from_str::<crate::desktop::ReturnState>(body) {
                        let editor = app.editor.take().unwrap();
                        let target = editor.path(state.id);
                        let _ = editor.view.focus_parent();
                        drop(editor);
                        app.editor_dirty = false;
                        app.state.language = squirrel_pdf::locale::valid(&state.lang).to_owned();
                        if state.theme == "light" {
                            app.state.theme = 1;
                        } else if app.state.theme == 1 {
                            app.state.theme = 0;
                        }
                        window.set_theme(Some(if app.state.theme == 1 {
                            Theme::Light
                        } else {
                            Theme::Dark
                        }));
                        if let Some(path) = target.filter(|p| p.is_file()) {
                            app.open(path);
                            let tab = &mut app.state.tabs[app.state.active];
                            tab.page = state.page.max(1);
                            tab.marks = state.marks;
                            app.persist();
                        }
                        if state.action == "home" {
                            app.home = true;
                        }
                        app.persist();
                        window.set_focus();
                    }
                } else if let Some(body) = msg.strip_prefix("preferences:") {
                    if let Ok([separate, restore, home, continuous]) =
                        serde_json::from_str::<[bool; 4]>(body)
                    {
                        app.state.separate = separate;
                        app.state.restore = restore;
                        app.state.always_home = home;
                        app.state.continuous = continuous;
                        app.persist();
                    }
                } else if msg == "dirty" || msg == "clean" {
                    app.editor_dirty = msg == "dirty";
                } else if msg == "updates" {
                    crate::platform::releases();
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } if app.editor.is_some() => {
                if let Some(editor) = &app.editor {
                    let _ = editor.view.set_bounds(crate::desktop::bounds(&window));
                }
                return;
            }
            Event::WindowEvent { ref event, .. }
                if app.editor.is_some() && !matches!(event, WindowEvent::CloseRequested) =>
            {
                return
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    if app.editor_dirty
                        && rfd::MessageDialog::new()
                            .set_parent(&window)
                            .set_title("Squirrel PDF")
                            .set_description(app.t(
                                "You have unsaved changes. Close Squirrel PDF anyway?",
                                "تغییرات ذخیره نشده‌اند. برنامه بسته شود؟",
                            ))
                            .set_buttons(rfd::MessageButtons::YesNo)
                            .show()
                            != rfd::MessageDialogResult::Yes
                    {
                        return;
                    }
                    app.state.remember();
                    if primary {
                        inbox::close(&base);
                        app.state.last_tabs = if app.state.restore {
                            app.state.tabs.clone()
                        } else {
                            vec![]
                        };
                        app.state.last_active = app.state.active;
                    }
                    app.state.tabs.clear();
                    app.state.active = 0;
                    if primary {
                        let _ = app.state.save(&app.file);
                    } else {
                        let _ = fs::remove_file(&app.file);
                    }
                    *flow = ControlFlow::Exit;
                    return;
                }
                WindowEvent::DroppedFile(p) => {
                    app.entry = None;
                    app.open(p);
                    app.persist()
                }
                WindowEvent::ModifiersChanged(m) => {
                    app.ctrl = m.control_key();
                    app.shift = m.shift_key();
                    return;
                }
                WindowEvent::KeyboardInput { event, .. }
                    if event.state == ElementState::Pressed =>
                {
                    app.key(event.physical_key, event.text, &window)
                }
                WindowEvent::CursorMoved { position, .. } => {
                    let old = app.at();
                    app.cursor = ((position.x / scale) as i32, (position.y / scale) as i32);
                    if let Some((x, y, a, b)) = drag {
                        app.pan = (
                            a + ((app.cursor.0 - x) as f64 * scale) as i32,
                            b - ((app.cursor.1 - y) as f64 * scale) as i32,
                        )
                    } else {
                        let current = app.at();
                        if old == current {
                            return;
                        }
                        window.set_cursor_icon(if current.is_some() {
                            tao::window::CursorIcon::Hand
                        } else {
                            tao::window::CursorIcon::Default
                        });
                    }
                }
                WindowEvent::MouseInput {
                    state: ElementState::Released,
                    button: MouseButton::Right,
                    ..
                } => {
                    if let Some(Act::Select(i) | Act::Close(i)) = app.at() {
                        if let Some(tab) = app.state.tabs.get(i) {
                            let path = tab.path.clone();
                            let pinned = app.state.pinned.contains(&path);
                            let list = [
                                (
                                    "pin",
                                    if pinned {
                                        app.t("Unpin tab", "آزاد کردن زبانه")
                                    } else {
                                        app.t("Pin tab", "سنجاق زبانه")
                                    },
                                ),
                                ("favorite", app.t("Toggle favorite", "تغییر علاقه‌مندی")),
                                (
                                    "window",
                                    app.t("Open in a new window", "باز کردن در پنجرهٔ جدید"),
                                ),
                                (
                                    "split",
                                    if app.state.independent {
                                        app.t("Sync split pages", "هماهنگ کردن دو نما")
                                    } else {
                                        app.t("Independent split pages", "صفحه‌های مستقل در دو نما")
                                    },
                                ),
                                ("close", app.t("Close tab", "بستن زبانه")),
                            ];
                            match popup(window.hwnd(), "", &list) {
                                Some("pin") => {
                                    if pinned {
                                        app.state.pinned.retain(|p| p != &path)
                                    } else {
                                        app.state.pinned.push(path);
                                    }
                                    app.state.sort_pinned();
                                    app.persist()
                                }
                                Some("favorite") => app.apply(Act::Pin(path), &window),
                                Some("window") => {
                                    if let Ok(exe) = std::env::current_exe() {
                                        let _ = std::process::Command::new(exe)
                                            .arg("--new-window")
                                            .arg(path)
                                            .spawn();
                                    }
                                }
                                Some("split") => {
                                    app.state.independent = !app.state.independent;
                                    app.state.split = true;
                                    app.state.active = i;
                                    app.pan = (0, 0);
                                    app.persist()
                                }
                                Some("close") => app.apply(Act::Close(i), &window),
                                _ => {}
                            }
                        }
                    }
                }
                WindowEvent::MouseInput {
                    state: ElementState::Released,
                    button: MouseButton::Middle,
                    ..
                } => {
                    if let Some(Act::Select(i) | Act::Close(i)) = app.at() {
                        app.apply(Act::Close(i), &window)
                    }
                }
                WindowEvent::MouseInput {
                    state,
                    button: MouseButton::Left,
                    ..
                } => {
                    if state == ElementState::Pressed {
                        app.down = app.at().map(|a| (a, app.cursor));
                        if app.down.is_none() && !app.home {
                            drag = Some((app.cursor.0, app.cursor.1, app.pan.0, app.pan.1))
                        }
                    } else {
                        drag = None;
                        if let Some((a, _)) = app.down.take() {
                            if let Some(b) = app.at() {
                                if a == b {
                                    app.apply(a, &window)
                                } else if let (Act::Select(from), Act::Select(to)) = (a, b) {
                                    app.dismiss_search();
                                    app.entry = None;
                                    app.state.reorder(from, to);
                                    app.home = false;
                                    app.pan = (0, 0);
                                    app.persist()
                                }
                            }
                        }
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    let units = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y as f64,
                        MouseScrollDelta::PixelDelta(p) => p.y / 40.,
                        _ => return,
                    };
                    if units == 0. {
                        return;
                    }
                    if app.home {
                        app.offset = if units < 0. {
                            app.offset.saturating_add(1)
                        } else {
                            app.offset.saturating_sub(1)
                        }
                    } else if app.ctrl {
                        app.apply(Act::Zoom(if units > 0. { 20 } else { -20 }), &window)
                    } else if let Some(j) = app.jobs.first() {
                        let max = app
                            .images
                            .iter()
                            .find(|r| &r.0 == j)
                            .and_then(|r| r.1.as_ref().ok())
                            .map_or(0, |im| (im.display.1 - j.area.1).max(0));
                        let old = app.pan.1;
                        app.pan.1 = (old - (units * 45. * scale) as i32).clamp(0, max);
                        if old == app.pan.1 {
                            app.apply(Act::Step(if units < 0. { 1 } else { -1 }), &window)
                        }
                    }
                }
                WindowEvent::CursorLeft { .. } => {
                    app.cursor = (-1, -1);
                    window.set_cursor_icon(tao::window::CursorIcon::Default);
                }
                WindowEvent::Focused(false) => {
                    drag = None;
                    app.down = None;
                    app.ctrl = false;
                    app.shift = false;
                }
                WindowEvent::Resized(size)
                    if size.width == 0 || size.height == 0 || window.is_minimized() =>
                {
                    app.schedule(vec![]);
                    return;
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {}
                _ => return,
            },
            Event::UserEvent(Message::Found(id, result)) => {
                if !app.worker.current(id) {
                    return;
                }
                if let Some(s) = app.search.as_mut() {
                    s.result = Some(result);
                    s.running = false;
                    app.navigate_match(0);
                }
            }
            Event::UserEvent(Message::Paint(r)) => {
                if !app.jobs.contains(&r.0) {
                    return;
                }
                if let Ok(ref im) = r.1 {
                    app.counts.insert(r.0.path.clone(), im.count);
                    if let Some(t) = app.state.tabs.get_mut(app.state.active) {
                        if t.path == r.0.path && t.page == r.0.page {
                            t.page = t.page.min(im.count)
                        }
                    }
                }
                app.images.retain(|v| v.0 != r.0);
                app.images.push(r);
            }
            Event::RedrawRequested(_) => {
                if app.editor.is_some() {
                    return;
                }
                let sz = window.inner_size();
                if window.is_minimized() || sz.width == 0 || sz.height == 0 {
                    app.schedule(vec![]);
                    return;
                }
                if let Some(c) =
                    Canvas::new(window.hwnd(), sz.width as i32, sz.height as i32, scale)
                {
                    app.view(&c, scale)
                }
                return;
            }
            _ => return,
        }
        window.request_redraw()
    })
}

// Build the native popup only while it is being used. Keep the saved code stable.
fn language_menu(hwnd: isize, active: &str) -> Option<&'static str> {
    popup(hwnd, active, &squirrel_pdf::locale::LANGUAGES)
}
fn popup<'a>(hwnd: isize, active: &str, items: &[(&'a str, &str)]) -> Option<&'a str> {
    use windows_sys::Win32::{Foundation::POINT, UI::WindowsAndMessaging::*};
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return None;
        }
        for (i, (code, title)) in items.iter().enumerate() {
            let name: Vec<u16> = title.encode_utf16().chain([0]).collect();
            let flags = MF_STRING
                | if active == *code {
                    MF_CHECKED
                } else {
                    MF_UNCHECKED
                };
            AppendMenuW(menu, flags, i + 1, name.as_ptr());
        }
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd as _,
            std::ptr::null(),
        );
        DestroyMenu(menu);
        items.get((id as usize).checked_sub(1)?).map(|p| p.0)
    }
}
