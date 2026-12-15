use avan::Result;
use include_dir::{include_dir, Dir};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::{
    borrow::Cow,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    thread,
};
use tao::platform::windows::IconExtWindows;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Theme, WindowBuilder},
};
use wry::{
    http::{Request, Response},
    NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtWindows,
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
fn api(req: Request<Vec<u8>>) -> Result<Reply> {
    if req.method() != "POST"
        || req.headers().get("X-Avan").and_then(|v| v.to_str().ok()) != Some("1")
    {
        return Err("Invalid request".into());
    }
    let language = avan::locale::valid(
        req.headers()
            .get("X-Squirrel-PDF-Lang")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("en"),
    );
    let body = req.body();
    let data = match req.uri().path() {
        "/api/studio" => crate::platform::run(body)?,
        "/api/process" => avan::process(body)?,
        "/api/initial" => {
            if let Some(arg) = std::env::args_os().nth(2) {
                let p = PathBuf::from(arg);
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
                buffer.extend(std::fs::read(p)?);
                buffer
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
                "txt" if std::str::from_utf8(body).is_ok() => ("txt", "Text"),
                _ => return Err("نوع فایل معتبر نیست".into()),
            };
            let target = FileDialog::new()
                .set_title(avan::locale::get(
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
                avan::save_new(&p, body, ext)?;
                vec![1]
            } else {
                vec![0]
            }
        }
        _ => return Err("Unknown request".into()),
    };
    Ok(reply(200, "application/octet-stream", data))
}
pub fn start() -> Result<()> {
    let events = EventLoop::new();
    let window = Arc::new(
        WindowBuilder::new()
            .with_theme(Some(Theme::Dark))
            .with_title("Squirrel PDF   •   Editor")
            .with_window_icon(tao::window::Icon::from_resource(1, None).ok())
            .with_inner_size(LogicalSize::new(1220, 820))
            .with_min_inner_size(LogicalSize::new(820, 570))
            .build(&events)?,
    );
    let frame = window.clone();
    let selected = Arc::new(AtomicUsize::new(0));
    let locale = selected.clone();
    let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Missing LocalAppData")?)
        .join("AvanPDF")
        .join("WebView");
    std::fs::create_dir_all(&folder)?;
    let mut ctx = WebContext::new(Some(folder));
    let dirty = Arc::new(AtomicBool::new(false));
    let flag = dirty.clone();
    let page = std::env::var("AVAN_PAGE")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1);
    let lang = avan::locale::valid(&std::env::var("AVAN_LANG").unwrap_or_default());
    let theme = if std::env::var("AVAN_THEME").as_deref() == Ok("light") {
        "0"
    } else {
        "1"
    };
    let print = std::env::var("AVAN_PRINT").as_deref() == Ok("1");
    let tools = std::env::var("AVAN_TOOLS").as_deref() == Ok("1");
    let quick = std::env::var("AVAN_QUICK").unwrap_or_default();
    let quick = match quick.as_str() {
        "merge" | "images" | "ocr" | "board" => quick.as_str(),
        _ => "",
    };
    let init = format!("window.avanQuick='{quick}';window.avanTools={tools};window.avanPrint={print};window.avanPage={page};if(localStorage.getItem('avan.lastReaderLanguage')!=='{lang}'){{localStorage.setItem('avan.language','{lang}');localStorage.setItem('avan.lastReaderLanguage','{lang}');}}localStorage.setItem('avan.theme.v2','{theme}');");
    let webview = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_initialization_script(&init)
        .with_asynchronous_custom_protocol("avan".into(), |_, req, responder| {
            if req.uri().path().starts_with("/api/") {
                thread::spawn(move || {
                    let response =
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| api(req))) {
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
        .with_ipc_handler(move |req| match req.body().as_str() {
            msg if msg.starts_with("language:") => {
                let code = avan::locale::valid(&msg[9..]);
                locale.store(avan::locale::index(code), Ordering::Relaxed);
                frame.set_title("Squirrel PDF");
            }
            "theme:dark" => frame.set_theme(Some(Theme::Dark)),
            "theme:light" => frame.set_theme(Some(Theme::Light)),
            "dirty" => flag.store(true, Ordering::Relaxed),
            "clean" => flag.store(false, Ordering::Relaxed),
            _ => {}
        })
        .with_navigation_handler(|s| {
            matches!(
                s.as_str(),
                "http://avan.localhost/"
                    | "avan://localhost/"
                    | "http://avan.localhost"
                    | "avan://localhost"
            )
        })
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_background_color((22, 35, 43, 255))
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(false)
        .with_devtools(false)
        .with_url("avan://localhost/")
        .build(window.as_ref())?;
    events.run(move |event, _, flow| {
        let _keep_alive = (&webview, &window, &ctx);
        *flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            let code = avan::locale::LANGUAGES[selected.load(Ordering::Relaxed)].0;
            if !dirty.load(Ordering::Relaxed)
                || MessageDialog::new()
                    .set_title("Squirrel PDF")
                    .set_description(avan::locale::get(
                        code,
                        "You have unsaved changes. Close Squirrel PDF anyway?",
                        "تغییرات ذخیره نشده‌اند. برنامه بسته شود؟",
                    ))
                    .set_buttons(MessageButtons::YesNo)
                    .show()
                    == MessageDialogResult::Yes
            {
                *flow = ControlFlow::Exit;
            }
        }
    })
}
