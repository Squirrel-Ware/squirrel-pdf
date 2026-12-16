use crate::reader::Message;
use include_dir::{include_dir, Dir};
use rfd::FileDialog;
use squirrel_pdf::Result;
use std::{
    borrow::Cow,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};
use tao::{event_loop::EventLoopProxy, window::Window};
use wry::{
    http::{Request, Response},
    NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows,
};
static ASSETS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/ui");
type Reply = Response<Cow<'static, [u8]>>;
fn reply(status: u16, kind: &str, data: impl Into<Cow<'static, [u8]>>) -> Reply {
    Response::builder()
        .status(status)
        .header("Content-Type", kind)
        .header("Cache-Control", "no-store")
        .header("X-Content-Type-Options", "nosniff")
        .body(data.into())
        .unwrap()
}
fn asset(path: &str) -> Reply {
    let file = if path == "/" {
        "index.html"
    } else {
        path.trim_start_matches('/')
    };
    let kind = match file.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        "svg" => "image/svg+xml",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "gif" => "image/gif",
        _ => "application/octet-stream",
    };
    match ASSETS.get_file(file) {
        Some(f) => reply(200, kind, f.contents()),
        None => reply(404, "text/plain", b"Not found".as_slice()),
    }
}
#[derive(Default)]
struct Files {
    initial: Option<PathBuf>,
    opened: Vec<PathBuf>,
}
impl Files {
    fn record(&mut self, path: PathBuf) -> usize {
        self.opened.push(path);
        self.opened.len()
    }
}
fn api(req: Request<Vec<u8>>, files: &Mutex<Files>) -> Result<Reply> {
    if req.method() != "POST"
        || req
            .headers()
            .get("X-Squirrel")
            .and_then(|v| v.to_str().ok())
            != Some("1")
    {
        return Err("Invalid request".into());
    }
    let language = squirrel_pdf::locale::valid(
        req.headers()
            .get("X-Squirrel-PDF-Lang")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("en"),
    );
    let body = req.body();
    let data = match req.uri().path() {
        "/api/studio" => crate::platform::run(body)?,
        "/api/process" => squirrel_pdf::process(body)?,
        "/api/initial" | "/api/pick" => {
            let path = if req.uri().path() == "/api/initial" {
                files.lock().unwrap().initial.clone()
            } else {
                FileDialog::new().add_filter("PDF", &["pdf"]).pick_file()
            };
            if let Some(p) = path {
                if !p.is_file()
                    || !p.extension().is_some_and(|s| s.eq_ignore_ascii_case("pdf"))
                    || p.metadata()?.len() > 256 * 1024 * 1024
                {
                    return Err("فایل PDF معتبر تا ۲۵۶ مگابایت انتخاب کنید".into());
                }
                let mut buffer = p
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .as_bytes()
                    .to_vec();
                buffer.push(0);
                buffer.extend(std::fs::read(&p)?);
                let id = files.lock().unwrap().record(p);
                return Ok(Response::builder()
                    .header("Content-Type", "application/octet-stream")
                    .header("Cache-Control", "no-store")
                    .header("X-Document", id.to_string())
                    .body(buffer.into())?);
            } else {
                vec![0]
            }
        }
        path if path.starts_with("/api/save/") => {
            let (ext, label) = match &path[10..] {
                "pdf" if body.windows(5).take(1024).any(|s| s == b"%PDF-") => ("pdf", "PDF"),
                "png" if body.starts_with(b"\x89PNG\r\n\x1a\n") => ("png", "PNG"),
                "pptx" if body.starts_with(b"PK") => ("pptx", "PowerPoint"),
                "xlsx" if body.starts_with(b"PK") => ("xlsx", "Excel"),
                "zip" if body.starts_with(b"PK") => ("zip", "ZIP"),
                "docx" if body.starts_with(b"PK") => ("docx", "Word"),
                "json" if serde_json::from_slice::<serde_json::Value>(body).is_ok() => {
                    ("json", "Settings")
                }
                "txt" if std::str::from_utf8(body).is_ok() => ("txt", "Text"),
                _ => return Err("نوع فایل معتبر نیست".into()),
            };
            let target = FileDialog::new()
                .set_title(squirrel_pdf::locale::get(
                    language,
                    "Save as a new file",
                    "ذخیره در فایل جدید",
                ))
                .set_file_name(format!("Squirrel-PDF-copy.{ext}"))
                .add_filter(label, &[ext])
                .save_file();
            if let Some(mut p) = target {
                if p.extension().is_none() {
                    p.set_extension(ext);
                }
                squirrel_pdf::save_new(&p, body, ext)?;
                let mut result = vec![1];
                if ext == "pdf" {
                    let name = p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    let id = files.lock().unwrap().record(p);
                    result.extend(serde_json::to_vec(&(id, name))?);
                }
                result
            } else {
                vec![0]
            }
        }
        _ => return Err("Unknown request".into()),
    };
    Ok(reply(200, "application/octet-stream", data))
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub struct ReturnState {
    pub id: usize,
    pub page: u32,
    pub marks: Vec<u32>,
    pub lang: String,
    pub theme: String,
    pub action: String,
}
pub struct Editor {
    pub view: WebView,
    files: Arc<Mutex<Files>>,
    _context: WebContext,
}
impl Editor {
    pub fn path(&self, id: usize) -> Option<PathBuf> {
        self.files
            .lock()
            .unwrap()
            .opened
            .get(id.checked_sub(1)?)
            .cloned()
    }
}
pub fn bounds(window: &Window) -> wry::Rect {
    let size = window.inner_size();
    wry::Rect {
        position: wry::dpi::PhysicalPosition::new(0, 0).into(),
        size: wry::dpi::PhysicalSize::new(size.width.max(1), size.height.max(1)).into(),
    }
}
pub fn attach(
    window: &Window,
    proxy: EventLoopProxy<Message>,
    path: Option<PathBuf>,
    init: &str,
) -> Result<Editor> {
    let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Missing LocalAppData")?)
        .join("SquirrelPDF")
        .join("WebView");
    std::fs::create_dir_all(&folder)?;
    let mut ctx = WebContext::new(Some(folder));
    let files = Arc::new(Mutex::new(Files {
        initial: path,
        opened: vec![],
    }));
    let requests = files.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_initialization_script(init)
        .with_bounds(bounds(window))
        .with_asynchronous_custom_protocol("squirrel".into(), move |_, req, responder| {
            if req.uri().path().starts_with("/api/") {
                let files = requests.clone();
                thread::spawn(move || {
                    let response =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            api(req, &files)
                        })) {
                            Ok(Ok(reply)) => reply,
                            Ok(Err(err)) => reply(
                                400,
                                "text/plain; charset=utf-8",
                                err.to_string().into_bytes(),
                            ),
                            Err(_) => reply(500, "text/plain", b"Invalid document".as_slice()),
                        };
                    responder.respond(response);
                });
            } else {
                responder.respond(asset(req.uri().path()));
            }
        })
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(Message::Editor(req.body().clone()));
        })
        .with_navigation_handler(|s| {
            matches!(
                s.as_str(),
                "http://squirrel.localhost/"
                    | "squirrel://localhost/"
                    | "http://squirrel.localhost"
                    | "squirrel://localhost"
            )
        })
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_background_color((22, 35, 43, 255))
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(false)
        .with_devtools(false)
        .with_url("squirrel://localhost/")
        .build_as_child(window)?;
    let _ = webview.focus();
    Ok(Editor {
        view: webview,
        files,
        _context: ctx,
    })
}
