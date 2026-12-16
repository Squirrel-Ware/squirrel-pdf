use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Tab {
    pub path: PathBuf,
    pub page: u32,
    pub zoom: i32,
    pub width: bool,
    #[serde(default)]
    pub turns: u8,
    pub marks: Vec<u32>,
}
impl Tab {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            page: 1,
            zoom: 100,
            width: false,
            marks: vec![],
            turns: 0,
        }
    }
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    }
    pub fn step(&mut self, delta: i32, count: u32) {
        self.page = self
            .page
            .saturating_add_signed(delta)
            .clamp(1, count.max(1))
    }
}
#[derive(Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Session {
    pub tabs: Vec<Tab>,
    pub active: usize,
    pub recent: Vec<Tab>,
    pub favorites: Vec<PathBuf>,
    pub theme: u8,
    pub fa: bool,
    pub language: String,
    pub split: bool,
    pub independent: bool,
    pub compact: bool,
    pub night: bool,
    pub pinned: Vec<PathBuf>,
    pub restore: bool,
    pub separate: bool,
    pub always_home: bool,
    pub continuous: bool,
    pub last_tabs: Vec<Tab>,
    pub last_active: usize,
}
impl Session {
    pub fn lang(&self) -> &'static str {
        if self.language.is_empty() && self.fa {
            "fa"
        } else {
            crate::locale::valid(&self.language)
        }
    }
    pub fn rtl(&self) -> bool {
        matches!(self.lang(), "fa" | "ar")
    }
    pub fn language_name(&self) -> &'static str {
        crate::locale::LANGUAGES[crate::locale::index(self.lang())].1
    }

    pub fn load(file: &Path) -> Self {
        let mut s: Self = fs::read(file)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        for t in s.tabs.iter_mut().chain(s.recent.iter_mut()) {
            t.page = t.page.max(1);
            t.turns %= 4;
            t.zoom = t.zoom.clamp(40, 400)
        }
        s.active = s.active.min(s.tabs.len().saturating_sub(1));
        s.theme %= 3;
        s
    }
    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        let mut f = tempfile::NamedTempFile::new_in(file.parent().unwrap())?;
        f.write_all(&serde_json::to_vec(self)?)?;
        f.flush()?;
        f.persist(file)?;
        Ok(())
    }
    pub fn remember(&mut self) {
        if let Some(t) = self.tabs.get(self.active) {
            self.recent.retain(|a| a.path != t.path);
            self.recent.insert(0, t.clone());
            self.recent.truncate(20)
        }
    }
    pub fn open(&mut self, path: PathBuf) {
        self.remember();
        if let Some(i) = self.tabs.iter().position(|t| t.path == path) {
            self.active = i;
            return;
        }
        self.tabs.push(
            self.recent
                .iter()
                .find(|t| t.path == path)
                .cloned()
                .unwrap_or_else(|| Tab::new(path)),
        );
        self.active = self.tabs.len() - 1;
        self.remember()
    }
    pub fn close(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        self.remember();
        self.tabs.remove(i);
        if self.active > i || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1)
        }
    }
    pub fn sort_pinned(&mut self) {
        if let Some(active) = self.tabs.get(self.active).map(|t| t.path.clone()) {
            self.tabs.sort_by_key(|t| !self.pinned.contains(&t.path));
            self.active = self.tabs.iter().position(|t| t.path == active).unwrap_or(0);
        }
    }
    pub fn reorder(&mut self, from: usize, to: usize) {
        if from >= self.tabs.len() || to >= self.tabs.len() {
            return;
        }
        let t = self.tabs.remove(from);
        self.tabs.insert(to, t);
        self.active = to;
        self.sort_pinned();
    }
}
pub fn raster(width: f64, height: f64, requested: f64) -> (u32, u32) {
    let factor = (requested / width)
        .min((4800000.0 / (width * height)).sqrt())
        .min(6000. / width.max(height));
    (
        (width * factor).floor().max(1.) as u32,
        (height * factor).floor().max(1.) as u32,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tabs() {
        let mut s = Session::default();
        s.open("one.pdf".into());
        s.tabs[0].page = 5;
        s.open("two.pdf".into());
        s.open("one.pdf".into());
        assert_eq!(s.tabs.len(), 2);
        s.reorder(0, 1);
        assert_eq!(s.active, 1);
        s.close(1);
        s.open("one.pdf".into());
        assert_eq!(s.tabs[1].page, 5);
        s.tabs[1].step(-10, 7);
        assert_eq!(s.tabs[1].page, 1);
        s.tabs[1].step(20, 7);
        assert_eq!(s.tabs[1].page, 7)
    }
    #[test]
    fn crash() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("session.json");
        let mut s = Session::default();
        s.open("صفحه.pdf".into());
        s.tabs[0].page = 7;
        s.save(&file).unwrap();
        assert_eq!(Session::load(&file).tabs, s.tabs);
        s.tabs.clear();
        s.save(&file).unwrap();
        assert!(Session::load(&file).tabs.is_empty())
    }
    #[test]
    fn limits() {
        for (w, h) in [(600., 800.), (50000., 2.), (3., 50000.), (800., 800.)] {
            let (x, y) = raster(w, h, 9500.);
            assert!(x * y <= 4800000 && x <= 6000 && y <= 6000 && x * y > 0)
        }
    }
}

/// Clockwise rotation of packed BGRA rows, after scaling to the raster budget.
pub fn turn_pixels(data: Vec<u8>, w: u32, h: u32, turns: u8) -> Vec<u8> {
    if turns == 0 {
        return data;
    }
    let (w, h) = (w as usize, h as usize);
    let mut out = vec![0; data.len()];
    for (i, p) in data.chunks_exact(4).enumerate() {
        let (x, y) = (i % w, i / w);
        let to = 4 * match turns {
            1 => x * h + (h - 1 - y),
            2 => w * h - 1 - i,
            _ => (w - 1 - x) * h + y,
        };
        out[to..to + 4].copy_from_slice(p);
    }
    out
}
#[test]
fn rotations() {
    let input: Vec<_> = (1..=6).flat_map(|i| [i; 4]).collect();
    for (n, order) in [
        [1, 2, 3, 4, 5, 6],
        [4, 1, 5, 2, 6, 3],
        [6, 5, 4, 3, 2, 1],
        [3, 6, 2, 5, 1, 4],
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(
            turn_pixels(input.clone(), 3, 2, n as u8),
            order.iter().flat_map(|&x| [x; 4]).collect::<Vec<_>>()
        );
    }
}

#[test]
fn upgrade_existing_profiles() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("reader.json");
    std::fs::write(&file,br#"{"fa":true,"theme":1,"tabs":[{"path":"old.pdf","zoom":120,"width":true,"page":8,"marks":[3,7]}]}"#).unwrap();
    let mut s = Session::load(&file);
    assert_eq!(s.tabs[0].turns, 0);
    assert!(s.fa && s.tabs[0].width);
    assert_eq!(s.tabs[0].marks, vec![3, 7]);
    s.tabs[0].turns = 1;
    s.close(0);
    s.save(&file).unwrap();
    let mut saved = Session::load(&file);
    saved.open("old.pdf".into());
    assert_eq!((saved.tabs[0].page, saved.tabs[0].turns), (8, 1));
    let defaults = Session::load(&dir.path().join("new.json"));
    assert!(!defaults.fa && defaults.theme == 0);
}

#[test]
fn pin_preserves_selection() {
    let mut s = Session::default();
    s.open("one.pdf".into());
    s.open("two.pdf".into());
    s.pinned.push("two.pdf".into());
    s.sort_pinned();
    assert_eq!(s.active, 0);
    s.reorder(1, 0);
    assert_eq!(s.active, 1);
    assert_eq!(s.tabs[0].name(), "two.pdf");
}
