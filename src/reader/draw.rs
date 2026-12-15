use super::render::Image;
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::*,
};
pub type Box2 = (i32, i32, i32, i32);
pub fn inside((x, y, w, h): Box2, (a, b): (i32, i32)) -> bool {
    a >= x && a < x + w && b >= y && b < y + h
}
fn color(n: u32) -> u32 {
    (n >> 16) | (n & 0xff00) | ((n & 255) << 16)
}
pub struct Canvas {
    hwnd: HWND,
    screen: HDC,
    dc: HDC,
    bitmap: HBITMAP,
    prev: HGDIOBJ,
    s: f64,
    pub w: i32,
    pub h: i32,
}
impl Canvas {
    pub fn new(hwnd: isize, w: i32, h: i32, s: f64) -> Option<Self> {
        unsafe {
            let hwnd = hwnd as HWND;
            let screen = GetDC(hwnd);
            if screen.is_null() {
                return None;
            }
            let dc = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, w, h);
            if dc.is_null() || bitmap.is_null() {
                DeleteDC(dc);
                DeleteObject(bitmap);
                ReleaseDC(hwnd, screen);
                return None;
            }
            let prev = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT as _);
            Some(Self {
                hwnd,
                screen,
                dc,
                bitmap,
                prev,
                s,
                w: (w as f64 / s).ceil() as i32,
                h: (h as f64 / s).ceil() as i32,
            })
        }
    }
    fn px(&self, n: i32) -> i32 {
        (n as f64 * self.s).round() as i32
    }
    fn rect(&self, (x, y, w, h): Box2) -> RECT {
        RECT {
            left: self.px(x),
            top: self.px(y),
            right: self.px(x + w),
            bottom: self.px(y + h),
        }
    }
    pub fn fill(&self, b: Box2, c: u32, round: bool) {
        self.panel(b, c, if round { 8 } else { 0 })
    }
    pub fn panel(&self, b: Box2, c: u32, rad: i32) {
        let round = rad > 0;
        unsafe {
            let r = self.rect(b);
            let brush = CreateSolidBrush(color(c));
            if round {
                let old = SelectObject(self.dc, brush);
                let pen = SelectObject(self.dc, GetStockObject(NULL_PEN));
                RoundRect(
                    self.dc,
                    r.left,
                    r.top,
                    r.right,
                    r.bottom,
                    self.px(2 * rad),
                    self.px(2 * rad),
                );
                SelectObject(self.dc, old);
                SelectObject(self.dc, pen);
            } else {
                FillRect(self.dc, &r, brush);
            }
            DeleteObject(brush);
        }
    }
    pub fn text(&self, b: Box2, txt: &str, sz: i32, c: u32, center: bool, bold: bool) {
        self.write(
            b,
            txt,
            sz,
            c,
            bold,
            if center { DT_CENTER } else { DT_LEFT },
        )
    }
    pub fn label(&self, b: Box2, txt: &str, sz: i32, c: u32, bold: bool, rtl: bool) {
        self.write(
            b,
            txt,
            sz,
            c,
            bold,
            if rtl {
                DT_RIGHT
                    | if txt.chars().any(|v| matches!(v, '\u{600}'..='\u{6ff}')) {
                        DT_RTLREADING
                    } else {
                        0
                    }
            } else {
                DT_LEFT
            },
        )
    }
    fn write(&self, b: Box2, txt: &str, sz: i32, c: u32, bold: bool, align: u32) {
        unsafe {
            let face = if txt.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
                "Microsoft YaHei UI"
            } else if txt.chars().any(|c| ('\u{900}'..='\u{97f}').contains(&c)) {
                "Nirmala UI"
            } else {
                "Segoe UI"
            };
            let name: Vec<u16> = face.encode_utf16().chain([0]).collect();
            let font = CreateFontW(
                -self.px(sz),
                0,
                0,
                0,
                if bold && sz > 23 {
                    700
                } else if bold {
                    600
                } else {
                    400
                },
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                name.as_ptr(),
            );
            let old = SelectObject(self.dc, font);
            SetTextColor(self.dc, color(c));
            let text: Vec<_> = txt.encode_utf16().collect();
            DrawTextW(
                self.dc,
                text.as_ptr(),
                text.len() as i32,
                &mut self.rect(b),
                DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX | align,
            );
            SelectObject(self.dc, old);
            DeleteObject(font);
        }
    }
    pub fn page(&self, area: Box2, img: &Image, pan: (i32, i32), night: bool) {
        unsafe {
            let r = self.rect(area);
            let (w, h) = img.display;
            let limit = |a: i32, b: i32| ((a - b).max(0)) / 2;
            let x = (r.left + r.right - w) / 2
                + pan
                    .0
                    .clamp(-limit(w, r.right - r.left), limit(w, r.right - r.left));
            let y = r.top + ((r.bottom - r.top - h).max(0)) / 2
                - pan.1.clamp(0, (h - r.bottom + r.top).max(0));
            let state = SaveDC(self.dc);
            IntersectClipRect(self.dc, r.left, r.top, r.right, r.bottom);
            let mut info: BITMAPINFO = std::mem::zeroed();
            let head = &mut info.bmiHeader;
            head.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            head.biWidth = img.size.0;
            head.biHeight = -img.size.1;
            head.biPlanes = 1;
            head.biBitCount = 32;
            SetStretchBltMode(self.dc, HALFTONE);
            StretchDIBits(
                self.dc,
                x,
                y,
                w,
                h,
                0,
                0,
                img.size.0,
                img.size.1,
                img.pixels.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                if night { NOTSRCCOPY } else { SRCCOPY },
            );
            RestoreDC(self.dc, state);
        }
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            BitBlt(
                self.screen,
                0,
                0,
                self.px(self.w),
                self.px(self.h),
                self.dc,
                0,
                0,
                SRCCOPY,
            );
            SelectObject(self.dc, self.prev);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
            ReleaseDC(self.hwnd, self.screen);
        }
    }
}

impl Canvas {
    fn bitmap(&self, b: Box2, pixels: &[u8], w: i32, h: i32, radius: i32) {
        if pixels.len() != (w * h * 4) as usize {
            return;
        }
        unsafe {
            let r = self.rect(b);
            let state = SaveDC(self.dc);
            if radius > 0 {
                let rad = self.px(2 * radius);
                let region = CreateRoundRectRgn(r.left, r.top, r.right + 1, r.bottom + 1, rad, rad);
                SelectClipRgn(self.dc, region);
                DeleteObject(region);
            }
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            SetStretchBltMode(self.dc, HALFTONE);
            SetBrushOrgEx(self.dc, 0, 0, std::ptr::null_mut());
            StretchDIBits(
                self.dc,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                0,
                0,
                w,
                h,
                pixels.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            RestoreDC(self.dc, state);
        }
    }
    pub fn harbor(&self, b: Box2, fa: bool) {
        self.bitmap(b, super::art::landscape(fa), 1920, 472, 17);
    }
    pub fn icon(&self, b: Box2, key: &str, ink: u32, bg: u32) {
        let (pixels, size) = super::art::symbol(key, ink, bg);
        self.bitmap(b, &pixels, size, size, 0);
    }
}
