// Exercise the same native layout code without requiring GDI in the test runner.
use serde_json::{json, Value};
use squirrel_pdf::session::Session;
use std::{cell::RefCell, collections::HashMap, path::PathBuf};
#[path = "../src/reader/art.rs"]
mod art;
#[path = "../src/reader/chrome.rs"]
mod chrome;
mod actions {
    #![allow(dead_code)]
    use super::*;
    include!("../src/reader/actions.rs");
    pub(super) type Action = Act;
}
use actions::Action as Act;
type Box2 = (i32, i32, i32, i32);
fn inside((x, y, w, h): Box2, (a, b): (i32, i32)) -> bool {
    a >= x && a < x + w && b >= y && b < y + h
}
#[derive(Default)]
struct App {
    state: Session,
    shelf: usize,
    offset: usize,
    hits: Vec<(Box2, Act)>,
    cursor: (i32, i32),
    search: Option<()>,
    entry: Option<String>,
    counts: HashMap<PathBuf, u32>,
}
impl App {
    fn t<'a>(&self, en: &'a str, fa: &'a str) -> &'a str {
        squirrel_pdf::locale::get(self.state.lang(), en, fa)
    }
    fn count(&self) -> u32 {
        125
    }
    fn btn(&mut self, c: &Canvas, b: Box2, txt: &str, act: Act, _: bool) {
        c.text(b, txt, 14, self.palette()[2], true, true);
        self.hits.push((b, act));
    }
}
struct Canvas {
    w: i32,
    h: i32,
    shapes: RefCell<Vec<Value>>,
    capture: bool,
}
impl Canvas {
    fn record(&self, b: Box2, cmd: impl FnOnce() -> Value) {
        assert!(
            b.0 >= 0
                && b.1 >= 0
                && b.2 > 0
                && b.3 > 0
                && b.0 + b.2 <= self.w
                && b.1 + b.3 <= self.h,
            "{}x{} -> {:?}",
            self.w,
            self.h,
            b
        );
        if self.capture {
            self.shapes.borrow_mut().push(cmd())
        }
    }
    fn panel(&self, b: Box2, col: u32, rad: i32) {
        self.record(b, || json!(["panel", b, col, rad]));
    }
    fn fill(&self, b: Box2, col: u32, round: bool) {
        self.panel(b, col, if round { 8 } else { 0 });
    }
    fn text(&self, b: Box2, txt: &str, sz: i32, col: u32, center: bool, bold: bool) {
        self.record(b, || {
            json!([
                "text",
                b,
                txt,
                sz,
                col,
                if center { "center" } else { "left" },
                bold
            ])
        });
    }
    fn label(&self, b: Box2, txt: &str, sz: i32, col: u32, bold: bool, rtl: bool) {
        self.record(b, || {
            json!([
                "text",
                b,
                txt,
                sz,
                col,
                if rtl { "right" } else { "left" },
                bold
            ])
        });
    }
    fn icon(&self, b: Box2, key: &str, fg: u32, bg: u32) {
        assert!(
            key == "logo"
                || include_str!("../design/icons.txt")
                    .lines()
                    .any(|name| name == key)
        );
        self.record(b, || json!(["icon", b, key, fg, bg]));
    }
    fn harbor(&self, b: Box2, fa: bool) {
        self.record(b, || json!(["harbor", b, fa]));
    }
}
#[test]
fn artwork_decodes() {
    let normal = art::landscape(false);
    let mirrored = art::landscape(true);
    assert_eq!(normal.len(), 1920 * 472 * 4);
    for (a, b) in normal
        .chunks_exact(1920 * 4)
        .zip(mirrored.chunks_exact(1920 * 4))
    {
        assert!(a.chunks_exact(4).eq(b.chunks_exact(4).rev()));
    }
    for key in include_str!("../design/icons.txt").lines().chain(["logo"]) {
        let (data, size) = art::symbol(key, 0xffffff, 0);
        assert_eq!(data.len(), (size * size * 4) as usize);
        assert!(data.chunks_exact(4).any(|p| p[1] > 75), "{key}");
    }
}
#[test]
fn hit_targets_and_layout() {
    let folder = std::env::var("SQUIRREL_LAYOUT").ok();
    for (w, h) in [
        (860, 570),
        (912, 620),
        (999, 679),
        (1000, 680),
        (1049, 768),
        (1050, 700),
        (1150, 810),
        (1580, 910),
        (1920, 1080),
    ] {
        for (code, _) in squirrel_pdf::locale::LANGUAGES {
            let fa = code == "fa";
            for theme in 0..=2 {
                for mode in 0..=5 {
                    let mut app = App::default();
                    app.state.fa = fa;
                    app.state.language = code.to_owned();
                    app.state.theme = theme;
                    app.state.compact = mode == 2;
                    if mode > 0 {
                        for i in 1..=12 {
                            app.state.open(format!("Document {i:02}.pdf").into());
                        }
                        for (n, title) in [
                            "Design handbook",
                            "Project notes",
                            "Reading journal",
                            "Study guide",
                            "Collection",
                        ]
                        .iter()
                        .enumerate()
                        {
                            let name = PathBuf::from(format!("{title}.pdf"));
                            app.state.open(name.clone());
                            app.state.tabs.last_mut().unwrap().page = (n * 12 + 4) as u32;
                            if n % 2 == 0 {
                                app.state.favorites.push(name.clone());
                            }
                            app.counts.insert(name, 125);
                        }
                        app.state.remember();
                    }
                    app.shelf = match mode {
                        3 => 1,
                        4 => 2,
                        _ => 0,
                    };
                    let c = Canvas {
                        w,
                        h,
                        capture: folder.is_some()
                            && matches!(code, "en" | "fa")
                            && (w == 1150 || w == 860),
                        shapes: Default::default(),
                    };
                    c.fill((0, 0, w, h), app.palette()[0], false);
                    if mode == 5 {
                        app.reader_top(&c);
                        app.status(&c, "Collection.pdf");
                    } else {
                        app.desk(&c);
                        assert!(app.hits.iter().any(|p| p.1 == Act::Tools && p.0 .1 < 40));
                        if mode != 0 {
                            assert!(app
                                .hits
                                .iter()
                                .any(|p| p.1 == Act::Select(app.state.active) && p.0 .1 < 340));
                        }
                        for key in ["merge", "images", "ocr", "board"] {
                            assert!(app.hits.iter().any(|p| p.1 == Act::Quick(key)))
                        }
                    }
                    for (i, (b, a)) in app.hits.iter().enumerate() {
                        assert!(b.0 >= 0 && b.1 >= 0 && b.0 + b.2 <= w && b.1 + b.3 <= h);
                        let center = (b.0 + b.2 / 2, b.1 + b.3 / 2);
                        assert!(
                            app.hits
                                .iter()
                                .skip(i + 1)
                                .all(|p| !inside(p.0, center) || p.1 == *a),
                            "covered at {w} {h} {mode} {b:?}"
                        );
                    }
                    if c.capture {
                        if let Some(ref directory) = folder {
                            let data = json!([w, h, c.shapes.into_inner()]);
                            std::fs::write(
                                format!("{directory}/{w}-{fa}-{theme}-{mode}.json"),
                                data.to_string(),
                            )
                            .unwrap();
                        }
                    }
                }
            }
        }
    }
}
