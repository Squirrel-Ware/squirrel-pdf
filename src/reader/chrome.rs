use super::{inside, Act, App, Box2, Canvas};
use std::path::PathBuf;

fn mirror(w: i32, rtl: bool) -> impl Fn(i32, i32, i32, i32) -> Box2 {
    move |x, y, b, h| (if rtl { w - x - b } else { x }, y, b, h)
}
impl App {
    pub(super) fn palette(&self) -> [u32; 6] {
        match self.state.theme {
            1 => [0xf2f5fc, 0xffffff, 0x18223d, 0x465877, 0xe7ebff, 0x5049cc],
            2 => [0x000000, 0x10111a, 0xf5f6ff, 0xacb5ca, 0x242344, 0xb7baff],
            _ => [0x0d1220, 0x161e30, 0xf4f6ff, 0xb4c1dc, 0x282f56, 0xa8b5ff],
        }
    }
    fn line(&self) -> u32 {
        match self.state.theme {
            1 => 0xdde3f0,
            2 => 0x262739,
            _ => 0x283349,
        }
    }
    fn tile(&self, n: usize) -> (u32, u32) {
        if self.state.theme == 1 {
            [
                (0xeeeaff, 0x6948d4),
                (0xe1f6f3, 0x077969),
                (0xffeddc, 0xaf551b),
                (0xe4f0ff, 0x275db6),
                (0xffe6eb, 0xb23450),
            ][n]
        } else {
            [
                (0x342b55, 0xc0a3ff),
                (0x163c40, 0x64ded1),
                (0x47312c, 0xffb77d),
                (0x1b3556, 0x8bc3ff),
                (0x43283b, 0xff93ad),
            ][n]
        }
    }
    fn theme_label(&self) -> &'static str {
        match self.state.theme {
            1 => self.t("Light", "روشن"),
            2 => "AMOLED",
            _ => self.t("Dark", "تاریک"),
        }
    }
    fn brand(&self, c: &Canvas, x: i32, y: i32, bg: u32, large: bool) {
        let size = if large { 37 } else { 31 };
        c.icon((x, y, size, size), "logo", 0, bg);
        c.text(
            (x + size + 8, y - 1, 70, size),
            "Squirrel",
            if large { 18 } else { 16 },
            self.palette()[2],
            false,
            true,
        );
        if large {
            c.text(
                (x + 112, y + 2, 32, size),
                "PDF",
                12,
                self.palette()[5],
                true,
                true,
            );
        }
    }
    fn command(&mut self, c: &Canvas, b: Box2, key: &str, label: &str, act: Act, on: bool) {
        let [_, surface, fg, _, tint, accent] = self.palette();
        let hover = inside(b, self.cursor);
        let (bg, ink) = if on || hover {
            (tint, accent)
        } else {
            (surface, fg)
        };
        c.panel(b, bg, 8);
        let (x, y, w, h) = b;
        let rtl = self.state.rtl();
        let pad = if label.is_empty() {
            (w - 18) / 2
        } else if rtl {
            w - 29
        } else {
            11
        };
        c.icon((x + pad, y + (h - 18) / 2, 18, 18), key, ink, bg);
        if !label.is_empty() {
            c.text(
                (if rtl { x + 3 } else { x + 30 }, y, w - 33, h),
                label,
                14,
                ink,
                true,
                true,
            );
        }
        self.hits.push((b, act));
    }
    fn nav(&mut self, c: &Canvas, b: Box2, key: &str, label: &str, act: Act, selected: bool) {
        let [_, surface, fg, muted, tint, accent] = self.palette();
        let (x, y, w, h) = b;
        let hovered = inside(b, self.cursor);
        let fill = if selected {
            tint
        } else if hovered {
            self.line()
        } else {
            surface
        };
        c.panel(b, fill, 9);
        let fa = self.state.rtl();
        c.icon(
            (
                if fa { x + w - 33 } else { x + 14 },
                y + (h - 19) / 2,
                19,
                19,
            ),
            key,
            if selected { accent } else { muted },
            fill,
        );
        c.label(
            (if fa { x + 8 } else { x + 45 }, y, w - 53, h),
            label,
            14,
            if selected { accent } else { fg },
            true,
            fa,
        );
        self.hits.push((b, act));
    }
    pub(super) fn desk(&mut self, c: &Canvas) {
        let [bg, surface, fg, muted, tint, accent] = self.palette();
        let (w, h) = (c.w, c.h);
        let fa = self.state.rtl();
        let r = mirror(w, fa);
        let small = h < 680;
        let rail = 206;
        let pad = if w < 1000 { 20 } else { 34 };
        let m = (w - rail - pad * 2).min(1180);
        let x = rail + (w - rail - m) / 2;
        c.fill(r(0, 0, rail, h), surface, false);
        c.fill(r(rail - 1, 0, 1, h), self.line(), false);
        self.brand(c, r((rail - 146) / 2, 0, 146, 0).0, 18, surface, true);
        let item_h = if small { 38 } else { 44 };
        let y0 = if small { 75 } else { 96 };
        c.label(
            r(26, y0 - 20, rail - 44, 19),
            self.t("LIBRARY", "کتابخانه"),
            12,
            muted,
            true,
            fa,
        );
        for (i, (key, label)) in [
            ("history", self.t("Recent files", "فایل‌های اخیر")),
            ("star", self.t("Favorites", "علاقه‌مندی‌ها")),
            ("tabs", self.t("Open tabs", "تب‌های باز")),
        ]
        .iter()
        .enumerate()
        {
            self.nav(
                c,
                r(12, y0 + 7 + item_h * i as i32, rail - 24, item_h - 4),
                key,
                label,
                Act::Shelf(i),
                self.shelf == i,
            );
        }
        let y1 = y0 + item_h * 3 + if small { 36 } else { 56 };
        c.label(
            r(26, y1 - 20, rail - 44, 19),
            self.t("WORKSPACE", "فضای کار"),
            12,
            muted,
            true,
            fa,
        );
        for (i, (key, label, act)) in [
            (
                "pencil",
                self.t("Editor & OCR", "ویرایش و OCR"),
                Act::Editor,
            ),
            (
                "layout-grid",
                self.t("All tools", "همهٔ ابزارها"),
                Act::Tools,
            ),
            (
                "globe",
                self.t("Browser editor", "ویرایشگر مرورگر"),
                Act::Browser,
            ),
            (
                "shield-check",
                self.t("Sandbox", "محیط ایزوله"),
                Act::Sandbox,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            self.nav(
                c,
                r(12, y1 + item_h * i as i32 + 6, rail - 24, item_h - 4),
                key,
                label,
                act,
                false,
            );
        }
        let y2 = h - item_h * 2 - 48;
        c.fill(r(21, y2 - 12, rail - 42, 1), self.line(), false);
        self.nav(
            c,
            r(12, y2, rail - 24, item_h - 4),
            "monitor",
            self.t("PDF defaults", "برنامهٔ پیش‌فرض"),
            Act::Defaults,
            false,
        );
        self.nav(
            c,
            r(12, y2 + item_h, rail - 24, item_h - 4),
            "circle-help",
            self.t("Help & shortcuts", "راهنما و میان‌برها"),
            Act::Help,
            false,
        );
        c.text(
            r(16, h - 39, rail - 32, 26),
            "SQUIRREL PDF   /   0.9.0",
            11,
            muted,
            true,
            true,
        );

        let top = if small { 58 } else { 76 };
        let head = (top - 36) / 2;
        let find_w = (m - 410).clamp(194, 356);
        let find_x = x + m - 232 - find_w;
        c.label(
            r(x, head, find_x - x - 10, 36),
            self.t("My library", "کتابخانهٔ من"),
            if m < 700 { 20 } else { 23 },
            fg,
            true,
            fa,
        );
        let finder = r(find_x, head, find_w, 36);
        let over = inside(finder, self.cursor);
        let fill = if over { tint } else { surface };
        c.panel(finder, if over { accent } else { self.line() }, 10);
        c.panel(r(find_x + 1, head + 1, find_w - 2, 34), fill, 9);
        c.icon(r(find_x + 12, head + 9, 18, 18), "search", accent, fill);
        c.label(
            r(find_x + 38, head, find_w - 103, 36),
            self.t("Find tools", "یافتن ابزار"),
            14,
            fg,
            true,
            fa,
        );
        c.panel(r(find_x + find_w - 60, head + 6, 52, 24), tint, 6);
        c.text(
            r(find_x + find_w - 60, head + 6, 52, 24),
            "Ctrl+K",
            12,
            accent,
            true,
            true,
        );
        self.hits.push((finder, Act::Tools));
        self.command(
            c,
            r(x + m - 216, head, 96, 36),
            "language",
            self.state.language_name(),
            Act::Lang,
            false,
        );
        self.command(
            c,
            r(x + m - 110, head, 110, 36),
            if self.state.theme == 1 { "sun" } else { "moon" },
            self.theme_label(),
            Act::Theme,
            false,
        );
        let bh = (m * 245 / 1000)
            .min((h * 28 / 100).clamp(150, 264))
            .max(150);
        c.harbor(r(x, top, m, bh), fa);
        let inset = if m < 700 { 22 } else { 34 };
        let hx = x + inset;
        let hy = top + (bh - 126) / 2;
        let active = self.state.tabs.get(self.state.active);
        let last = active.or_else(|| self.state.recent.first());
        let heading = if last.is_some() {
            self.t("Continue reading", "ادامهٔ مطالعه")
        } else {
            self.t("Reading desk", "میز مطالعه")
        };
        let subtitle = last.map_or_else(
            || {
                self.t(
                    "Drop PDFs here to open them in tabs.",
                    "برای باز کردن فایل‌ها، آن‌ها را اینجا رها کنید.",
                )
                .to_owned()
            },
            |tab| {
                format!(
                    "{} {}   ·   {}",
                    self.t("Page", "صفحه"),
                    tab.page,
                    tab.name()
                )
            },
        );
        c.label(
            r(hx, hy, m * 55 / 100, 44),
            heading,
            if m < 740 { 27 } else { 34 },
            0xffffff,
            true,
            fa,
        );
        c.label(
            r(hx, hy + 45, m * 52 / 100, 27),
            &subtitle,
            if m < 700 { 14 } else { 16 },
            0xe2eaff,
            false,
            fa,
        );
        let open = r(hx, hy + 86, 192, 42);
        let fill = if inside(open, self.cursor) {
            0xffcca2
        } else {
            0xffb886
        };
        c.panel(open, fill, 10);
        c.icon(r(hx + 14, hy + 97, 20, 20), "folder-open", 0x271e33, fill);
        c.text(
            r(hx + 38, hy + 86, 85, 42),
            self.t("Open PDF", "باز کردن"),
            15,
            0x271e33,
            true,
            true,
        );
        c.panel(r(hx + 130, hy + 95, 50, 24), 0xffd5b6, 6);
        c.text(
            r(hx + 130, hy + 95, 50, 24),
            "Ctrl+O",
            12,
            0x51384b,
            true,
            true,
        );
        self.hits.push((open, Act::Open));
        if let Some(tab) = last {
            let action = if active.is_some() {
                Act::Select(self.state.active)
            } else {
                Act::File(tab.path.clone())
            };
            let resume = r(hx + 202, hy + 86, 122, 42);
            let color = if inside(resume, self.cursor) {
                0x474b91
            } else {
                0x252c60
            };
            c.panel(resume, 0x99a8e4, 10);
            c.panel(r(hx + 203, hy + 87, 120, 40), color, 9);
            c.icon(r(hx + 215, hy + 98, 18, 18), "book-open", 0xffffff, color);
            c.text(
                r(hx + 236, hy + 86, 80, 42),
                self.t("Resume", "ادامه"),
                15,
                0xffffff,
                true,
                true,
            );
            self.hits.push((resume, action));
        }
        let ty = top + bh + if small { 10 } else { 20 };
        c.label(
            r(x, ty, m / 2, 34),
            self.t("Quick tools", "دسترسی سریع"),
            18,
            fg,
            true,
            fa,
        );
        let tools = r(x + m - 172, ty, 172, 34);
        if inside(tools, self.cursor) {
            c.panel(tools, tint, 8)
        }
        c.label(
            r(x + m - 164, ty, 164, 34),
            self.t("Browse all tools", "همهٔ ابزارها"),
            14,
            accent,
            true,
            !fa,
        );
        self.hits.push((tools, Act::Tools));
        let cardh = if small { 89 } else { 116 };
        let gap = if m < 700 { 9 } else { 14 };
        let tw = (m - 3 * gap) / 4;
        for (k, (key, name, id)) in [
            ("file-stack", self.t("Merge PDFs", "ادغام فایل‌ها"), "merge"),
            (
                "layout-grid",
                self.t("Organize pages", "چیدمان صفحات"),
                "board",
            ),
            ("scan-text", self.t("Recognize text", "تشخیص متن"), "ocr"),
            ("images", self.t("Images to PDF", "تصویر به PDF"), "images"),
        ]
        .into_iter()
        .enumerate()
        {
            let tx = x + (tw + gap) * k as i32;
            let y = ty + if small { 39 } else { 44 };
            let b = r(tx, y, if k == 3 { x + m - tx } else { tw }, cardh);
            let over = inside(b, self.cursor);
            let (tile, ink) = self.tile(k);
            c.panel(b, if over { ink } else { self.line() }, 13);
            let fill = if over { tint } else { surface };
            c.panel((b.0 + 1, y + 1, b.2 - 2, cardh - 2), fill, 12);
            let z = if small { 28 } else { 38 };
            let ix = tx + if small { 11 } else { 15 };
            let iy = y + if small { 7 } else { 12 };
            c.panel(r(ix, iy, z, z), tile, 10);
            c.icon(r(ix + z / 2 - 10, iy + z / 2 - 10, 20, 20), key, ink, tile);
            c.icon(
                r(tx + tw - 29, iy + 4, 16, 16),
                if fa { "left" } else { "right" },
                if over { ink } else { muted },
                fill,
            );
            c.label(
                r(ix, y + cardh - if small { 53 } else { 62 }, tw - 20, 28),
                name,
                if m < 700 { 14 } else { 15 },
                fg,
                true,
                fa,
            );
            let hints = [
                self.t("Combine documents", "ترکیب چند سند"),
                self.t("Move, rotate or delete", "ترتیب، چرخش و حذف"),
                self.t("Read printed scans", "خواندن اسکن چاپی"),
                self.t("Use JPG or PNG", "ساخت سند از عکس"),
            ];
            c.label(
                r(ix, y + cardh - if small { 30 } else { 36 }, tw - 20, 23),
                hints[k],
                if m < 740 { 12 } else { 14 },
                muted,
                false,
                fa,
            );
            self.hits.push((b, Act::Quick(id)));
        }
        let ly = ty + cardh + if small { 49 } else { 65 };
        let paths: Vec<PathBuf> = match self.shelf {
            1 => self.state.favorites.clone(),
            2 => self.state.tabs.iter().map(|t| t.path.clone()).collect(),
            _ => self.state.recent.iter().map(|t| t.path.clone()).collect(),
        };
        let title = match self.shelf {
            1 => self.t("Favorites", "علاقه‌مندی‌ها"),
            2 => self.t("Open tabs", "تب‌های باز"),
            _ => self.t("Recent files", "فایل‌های اخیر"),
        };
        c.label(
            r(x, ly, m / 2, 34),
            &format!("{}   ({})", title, paths.len()),
            18,
            fg,
            true,
            fa,
        );
        let start = ly + 42;
        if paths.is_empty() {
            let bh = (h - start - 12).clamp(68, 138);
            let b = r(x, start, m, bh);
            c.panel(b, surface, 14);
            let cy = start + bh / 2;
            c.panel(r(x + 18, cy - 22, 44, 44), tint, 13);
            c.icon(
                r(x + 28, cy - 12, 24, 24),
                ["book-open", "star", "tabs"][self.shelf],
                accent,
                tint,
            );
            let (main, sub) = match self.shelf {
                1 => (
                    self.t("No favorites yet", "هنوز علاقه‌مندی ندارید"),
                    self.t(
                        "Use the star beside a PDF to keep it here.",
                        "برای افزودن فایل روی ستارهٔ کنار آن بزنید.",
                    ),
                ),
                2 => (
                    self.t("No open tabs", "تبی باز نیست"),
                    self.t("Open a PDF to start reading.", "برای شروع یک سند باز کنید."),
                ),
                _ => (
                    self.t("Pick up where you left off", "ادامهٔ مطالعه از آخرین صفحه"),
                    self.t(
                        "Recent PDFs and your last page will appear here.",
                        "سندهای اخیر و آخرین صفحه را اینجا می‌بینید.",
                    ),
                ),
            };
            c.label(r(x + 78, cy - 26, m - 247, 26), main, 16, fg, true, fa);
            c.label(r(x + 78, cy + 1, m - 247, 26), sub, 14, muted, false, fa);
            let action = if self.shelf == 1 {
                Act::Shelf(0)
            } else {
                Act::Open
            };
            self.command(
                c,
                r(x + m - 155, cy - 18, 136, 36),
                if self.shelf == 1 {
                    "history"
                } else {
                    "folder-open"
                },
                if self.shelf == 1 {
                    self.t("Recent files", "فایل‌های اخیر")
                } else {
                    self.t("Open files", "انتخاب فایل")
                },
                action,
                true,
            );
            if h - start - bh >= 67 {
                let ky = start + bh + 12;
                for (idx, (key, title, act)) in [
                    ("Ctrl+E", self.t("Editor", "ویرایشگر"), Act::Editor),
                    ("Ctrl+K", self.t("Tools", "ابزارها"), Act::Tools),
                    ("F1", self.t("Shortcuts", "میان‌برها"), Act::Help),
                ]
                .into_iter()
                .enumerate()
                {
                    let cell = m / 3;
                    let kx = x + cell * idx as i32;
                    let b = r(kx, ky, cell - 4, 38);
                    if inside(b, self.cursor) {
                        c.panel(b, surface, 8)
                    }
                    c.panel(r(kx + 8, ky + 7, 53, 24), self.line(), 6);
                    c.text(r(kx + 8, ky + 7, 53, 24), key, 12, fg, true, true);
                    c.label(r(kx + 71, ky, cell - 78, 38), title, 14, muted, false, fa);
                    self.hits.push((b, act));
                }
            }
            return;
        }
        if self.shelf == 0 {
            let clear = r(x + m - 204, ly, 108, 33);
            if inside(clear, self.cursor) {
                c.panel(clear, tint, 8)
            }
            c.text(
                clear,
                self.t("Clear recent", "پاک کردن اخیر"),
                13,
                muted,
                true,
                false,
            );
            self.hits.push((clear, Act::Clear));
        }
        let grid = self.state.compact;
        self.command(
            c,
            r(x + m - 82, ly, 38, 33),
            "list",
            "",
            Act::Cards(false),
            !grid,
        );
        self.command(
            c,
            r(x + m - 38, ly, 38, 33),
            "layout-grid",
            "",
            Act::Cards(true),
            grid,
        );
        let rowh = if grid {
            if small {
                99
            } else {
                112
            }
        } else if small {
            49
        } else {
            61
        };
        let cols = if grid {
            if m < 740 {
                2
            } else {
                3
            }
        } else {
            1
        };
        let rows = ((h - start - 6) / rowh).max(1) as usize;
        let step = (m + 10) / cols as i32;
        let total = paths.len().div_ceil(cols);
        self.offset = self.offset.min(total.saturating_sub(rows));
        if total > rows {
            let track = rows as i32 * rowh - 6;
            let grip = (track * rows as i32 / total as i32).max(15);
            let pos = (track - grip) * self.offset as i32 / (total - rows) as i32;
            c.panel(r(x + m + 5, start + pos, 4, grip), accent, 2);
        }
        for (k, path) in paths
            .into_iter()
            .skip(self.offset * cols)
            .take(cols * rows)
            .enumerate()
        {
            let tx = x + (k % cols) as i32 * step;
            let y = start + (k / cols) as i32 * rowh;
            let bw = step - 10;
            let bh = rowh - 7;
            let b = r(tx, y, bw, bh);
            let fill = if inside(b, self.cursor) {
                tint
            } else {
                surface
            };
            c.panel(b, fill, 11);
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let star = self.state.favorites.contains(&path);
            let (pdf, pink) = self.tile(4);
            let iy = if grid { y + 9 } else { y + (bh - 32) / 2 };
            c.panel(r(tx + 13, iy, 34, 32), pdf, 8);
            c.icon(r(tx + 20, iy + 6, 20, 20), "file-text", pink, pdf);
            let tab = self
                .state
                .tabs
                .iter()
                .chain(&self.state.recent)
                .find(|t| t.path == path);
            let progress = tab.map_or_else(
                || "PDF".to_owned(),
                |t| format!("{} {}   ·   {}%", self.t("Page", "صفحه"), t.page, t.zoom),
            );
            if grid {
                c.label(
                    r(tx + 13, y + bh - 45, bw - 25, 23),
                    &name,
                    14,
                    fg,
                    true,
                    fa,
                );
                c.label(
                    r(tx + 13, y + bh - 24, bw - 25, 20),
                    &progress,
                    12,
                    muted,
                    false,
                    fa,
                );
            } else {
                c.label(r(tx + 59, y, bw - 331, bh), &name, 15, fg, true, fa);
                c.label(
                    r(tx + bw - 243, y, 145, bh),
                    &progress,
                    13,
                    muted,
                    false,
                    fa,
                );
            }
            let ay = if grid { y + 8 } else { y + (bh - 34) / 2 };
            let target = if self.shelf == 2 {
                Act::Select(k + self.offset * cols)
            } else {
                Act::File(path.clone())
            };
            self.hits.push((b, target));
            for (dx, key, ink, action) in [
                (
                    84,
                    "star",
                    if star { self.tile(2).1 } else { muted },
                    Act::Pin(path.clone()),
                ),
                (
                    43,
                    "x",
                    muted,
                    if self.shelf == 2 {
                        Act::Close(k + self.offset * cols)
                    } else {
                        Act::Forget(path.clone())
                    },
                ),
            ] {
                let b = r(tx + bw - dx, ay, 34, 34);
                let paint = if inside(b, self.cursor) {
                    bg
                } else if key == "star" && star {
                    self.tile(2).0
                } else {
                    fill
                };
                c.panel(b, paint, 9);
                c.icon((b.0 + 8, b.1 + 8, 18, 18), key, ink, paint);
                self.hits.push((b, action));
            }
        }
    }
    pub(super) fn reader_top(&mut self, c: &Canvas) {
        let [bg, surface, fg, muted, tint, accent] = self.palette();
        let w = c.w;
        let n = self.state.tabs.len();
        let i = self.state.active;
        let compact = w < 1150;
        c.fill((0, 0, w, 54), surface, false);
        self.brand(c, 15, 11, surface, false);
        self.hits.push(((8, 6, 101, 41), Act::Home));
        c.fill((112, 12, 1, 29), self.line(), false);
        let mut x = 122;
        for (k, (key, label, act, len)) in [
            ("folder-open", self.t("Open", "باز کردن"), Act::Open, 85),
            ("book-open", self.t("Read", "مطالعه"), Act::Read, 80),
            ("pencil", self.t("Edit", "ویرایش"), Act::Editor, 78),
            ("search", self.t("Find", "جست‌وجو"), Act::Find, 88),
            ("rotate-cw", self.t("Rotate", "چرخش"), Act::Rotate, 89),
            ("printer", self.t("Print", "چاپ"), Act::Print, 82),
            ("layout-grid", self.t("Tools", "ابزارها"), Act::Tools, 87),
        ]
        .into_iter()
        .enumerate()
        {
            let short = compact && (matches!(k, 3..=5) || w < 900 && k != 2);
            let bw = if short {
                38
            } else if self.state.rtl() && k == 0 {
                95
            } else if self.state.rtl() && k == 2 {
                103
            } else {
                len
            };
            self.command(
                c,
                (x, 9, bw, 36),
                key,
                if short { "" } else { label },
                act,
                k == 0
                    || k == 3 && self.search.is_some()
                    || k == 4 && self.state.tabs[i].turns != 0,
            );
            x += bw + 3;
        }
        let library = if compact { 42 } else { 100 };
        let theme = if compact { 40 } else { 106 };
        self.command(
            c,
            (w - 155 - theme - library, 9, library, 36),
            "home",
            if compact {
                ""
            } else {
                self.t("Library", "کتابخانه")
            },
            Act::Home,
            false,
        );
        self.command(
            c,
            (w - 149 - theme, 9, 94, 36),
            "language",
            self.state.language_name(),
            Act::Lang,
            false,
        );
        self.command(
            c,
            (w - 51 - theme, 9, theme, 36),
            if self.state.theme == 1 { "sun" } else { "moon" },
            if compact { "" } else { self.theme_label() },
            Act::Theme,
            false,
        );
        self.command(c, (w - 47, 9, 37, 36), "circle-help", "", Act::Help, false);
        let visible = n.min(((w - 97) / 168).max(1) as usize);
        let first = (i + 1).saturating_sub(visible);
        let tw = ((w - 97) / visible as i32).min(262);
        for k in first..first + visible {
            let x = 12 + (k - first) as i32 * tw;
            let bar = (x, 60, tw - 5, 35);
            let tab = &self.state.tabs[k];
            let fill = if k == i {
                tint
            } else if inside(bar, self.cursor) {
                self.line()
            } else {
                bg
            };
            c.panel(bar, fill, 9);
            let color = if k == i { accent } else { muted };
            c.icon(
                (x + 10, 69, 17, 17),
                if self.state.pinned.contains(&tab.path) {
                    "bookmark"
                } else {
                    "file-text"
                },
                color,
                fill,
            );
            c.label(
                (x + 34, 60, tw - 72, 35),
                &tab.name(),
                13,
                if k == i { fg } else { muted },
                true,
                self.state.rtl(),
            );
            if k == i {
                c.panel((x + 10, 93, tw - 25, 2), accent, 1)
            }
            self.hits.push((bar, Act::Select(k)));
            let close = (x + tw - 35, 65, 24, 24);
            let fill = if inside(close, self.cursor) {
                surface
            } else {
                fill
            };
            c.panel(close, fill, 6);
            c.icon((close.0 + 5, 70, 14, 14), "x", color, fill);
            self.hits.push((close, Act::Close(k)));
        }
        self.command(
            c,
            (w - 82, 61, 33, 32),
            "left",
            "",
            Act::Select((i + n - 1) % n),
            false,
        );
        self.command(
            c,
            (w - 44, 61, 33, 32),
            "right",
            "",
            Act::Select((i + 1) % n),
            false,
        );
        let y = 104;
        let tab = self.state.tabs[i].clone();
        let split = self.state.split && n > 1;
        let page = self
            .entry
            .as_ref()
            .map(|x| format!("{x}|"))
            .unwrap_or_else(|| format!("{}  /  {}", tab.page, self.count()));
        c.panel((12, y, 178, 34), surface, 9);
        self.command(c, (12, y, 35, 34), "left", "", Act::Step(-1), false);
        self.btn(
            c,
            (48, y + 2, 106, 30),
            &page,
            Act::Go,
            self.entry.is_some(),
        );
        self.command(c, (155, y, 35, 34), "right", "", Act::Step(1), false);
        c.panel((200, y, 182, 34), surface, 9);
        self.command(c, (200, y, 35, 34), "minus", "", Act::Zoom(-20), false);
        let mode = if tab.width {
            self.t("Width", "عرض")
        } else {
            self.t("Fit", "کامل")
        };
        self.btn(
            c,
            (236, y + 2, 110, 30),
            &format!("{}  {}%", mode, tab.zoom),
            Act::Fit,
            false,
        );
        self.command(c, (347, y, 35, 34), "plus", "", Act::Zoom(20), false);
        self.command(
            c,
            (392, y, 40, 34),
            "star",
            "",
            Act::Favorite,
            self.state.favorites.contains(&tab.path),
        );
        let bw = ((w - 600) / 3).clamp(82, 108);
        self.command(
            c,
            (442, y, bw, 34),
            "split",
            self.t("Split", "دو سند"),
            Act::Split,
            split,
        );
        self.command(
            c,
            (448 + bw, y, bw, 34),
            "expand",
            self.t("Focus", "تمرکز"),
            Act::Focus,
            false,
        );
        self.command(
            c,
            (454 + bw * 2, y, bw, 34),
            "moon",
            self.t("Night", "شب"),
            Act::Night,
            self.state.night,
        );
        self.command(
            c,
            (w - 137, y, 125, 34),
            "bookmark",
            self.t("Bookmark", "نشانک"),
            Act::Mark,
            tab.marks.contains(&tab.page),
        );
    }
    pub(super) fn status(&mut self, c: &Canvas, status: &str) {
        let [_, surface, _, muted, _, accent] = self.palette();
        let (w, h) = (c.w, c.h);
        let tab = &self.state.tabs[self.state.active];
        let count = self.count().max(1);
        let progress = (w as f64 * tab.page.min(count) as f64 / count as f64).round() as i32;
        c.fill((0, h - 42, w, 42), surface, false);
        c.fill((0, h - 42, w, 3), self.line(), false);
        if self.counts.contains_key(&tab.path) {
            c.fill(
                (
                    if self.state.rtl() { w - progress } else { 0 },
                    h - 42,
                    progress.max(2),
                    3,
                ),
                accent,
                false,
            );
        }
        c.icon((16, h - 29, 17, 17), "book-open", accent, surface);
        c.label(
            (42, h - 39, w - 388, 36),
            &format!(
                "{}%   ·   {}",
                tab.page.min(count) as u64 * 100 / count as u64,
                status
            ),
            13,
            muted,
            false,
            self.state.rtl(),
        );
        self.command(
            c,
            (w - 327, h - 36, 173, 32),
            "bookmark-plus",
            self.t("Next bookmark", "نشانک بعدی"),
            Act::NextMark,
            false,
        );
        self.command(
            c,
            (w - 150, h - 36, 136, 32),
            "rotate-cw",
            self.t("Reload PDF", "بازخوانی سند"),
            Act::Reload,
            false,
        );
    }
}
