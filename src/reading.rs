// Keep document state outside the bounded recent-files list. Use the SQLite
// shipped with Windows, and the system SQLite for the Linux test harness.
use crate::{session::Tab, Result};
use std::{
    ffi::{c_char, c_int, c_void, CStr, CString},
    path::Path,
    ptr,
};
type Callback =
    unsafe extern "C" fn(*mut c_void, c_int, *mut *mut c_char, *mut *mut c_char) -> c_int;
#[cfg_attr(windows, link(name = "winsqlite3"))]
#[cfg_attr(not(windows), link(name = "sqlite3"))]
extern "C" {
    fn sqlite3_open(filename: *const c_char, db: *mut *mut c_void) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_busy_timeout(db: *mut c_void, ms: c_int) -> c_int;
    fn sqlite3_exec(
        db: *mut c_void,
        sql: *const c_char,
        callback: Option<Callback>,
        data: *mut c_void,
        err: *mut *mut c_char,
    ) -> c_int;
}
pub struct Library(*mut c_void);
impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { sqlite3_close(self.0) };
        }
    }
}
unsafe extern "C" fn read_value(
    out: *mut c_void,
    n: c_int,
    values: *mut *mut c_char,
    _: *mut *mut c_char,
) -> c_int {
    if n == 1 && !values.is_null() && !(*values).is_null() {
        // sqlite3_exec invokes this synchronously, before query returns.
        let result = &mut *out.cast::<Option<Vec<u8>>>();
        *result = Some(CStr::from_ptr(*values).to_bytes().to_vec());
    }
    0
}
fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}
impl Library {
    pub fn open(file: &Path) -> Result<Self> {
        let name = CString::new(file.to_str().ok_or("Unsupported path")?)?;
        let mut db = Self(ptr::null_mut());
        if unsafe { sqlite3_open(name.as_ptr(), &mut db.0) } != 0 {
            return Err("Could not open reading database".into());
        }
        unsafe { sqlite3_busy_timeout(db.0, 1000) };
        db.query("CREATE TABLE IF NOT EXISTS reading(path TEXT PRIMARY KEY, state TEXT NOT NULL)")?;
        Ok(db)
    }
    fn query(&self, sql: &str) -> Result<Option<Vec<u8>>> {
        let sql = CString::new(sql)?;
        let mut result: Option<Vec<u8>> = None;
        let status = unsafe {
            sqlite3_exec(
                self.0,
                sql.as_ptr(),
                Some(read_value),
                ptr::addr_of_mut!(result).cast(),
                ptr::null_mut(),
            )
        };
        if status != 0 {
            return Err(format!("Reading database error {status}").into());
        }
        Ok(result)
    }
    pub fn get(&self, path: &Path) -> Result<Option<Tab>> {
        let key = quote(path.to_str().ok_or("Unsupported path")?);
        let row = self.query(&format!("SELECT state FROM reading WHERE path={key}"))?;
        if let Some(data) = row {
            let mut tab: Tab = serde_json::from_slice(&data)?;
            tab.path = path.to_owned();
            tab.zoom = tab.zoom.clamp(40, 400);
            tab.page = tab.page.max(1);
            tab.turns %= 4;
            return Ok(Some(tab));
        }
        Ok(None)
    }
    pub fn save(&self, tab: &Tab) -> Result<()> {
        let key = quote(tab.path.to_str().ok_or("Unsupported path")?);
        let state = quote(&serde_json::to_string(tab)?);
        self.query(&format!(
            "INSERT OR REPLACE INTO reading(path,state) VALUES({key},{state})"
        ))?;
        Ok(())
    }
}
#[test]
fn marks_survive_history_eviction_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("reading.sqlite");
    let mut session = crate::session::Session::default();
    let mut tab = Tab::new("درس O'Brien.pdf".into());
    tab.marks = vec![3, 6];
    tab.page = 8;
    Library::open(&file).unwrap().save(&tab).unwrap();
    session.tabs.push(tab.clone());
    for i in 0..24 {
        session.open(format!("{i}.pdf").into());
    }
    session.recent.clear();
    session.tabs.clear();
    assert_eq!(
        Library::open(&file).unwrap().get(&tab.path).unwrap(),
        Some(tab)
    );
}
