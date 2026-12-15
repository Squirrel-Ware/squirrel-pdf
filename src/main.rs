#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod platform;
#[cfg(windows)]
mod reader;
#[cfg(windows)]
fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|x| x == "--transform")
    {
        if let Err(e) = transform() {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    if std::env::args_os().nth(1).is_some_and(|x| x == "--browser") {
        if let Err(e) = platform::browser("en", false) {
            rfd::MessageDialog::new()
                .set_title("Squirrel PDF")
                .set_description(e.to_string())
                .show();
        }
        return;
    }
    let editor = std::env::args_os().nth(1).is_some_and(|x| x == "--editor");
    if let Err(e) = if editor {
        desktop::start()
    } else {
        reader::start()
    } {
        rfd::MessageDialog::new()
            .set_title("Squirrel PDF")
            .set_description(if editor {
                if std::env::var("AVAN_LANG").as_deref()==Ok("fa"){
                    format!("ویرایشگر باز نشد. نصب و به‌روز بودن Microsoft Edge WebView2 Runtime را بررسی کنید. مطالعه در پنجرهٔ اصلی به آن نیاز ندارد.\n{e}")
                }else{format!("Editor could not open. Check that Microsoft Edge WebView2 Runtime is installed and current. The native reader works independently.\n{e}")}
            }else{format!("Squirrel PDF could not start.\n{e}")})
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}
// Binary pipe for platform-independent integration testing.
#[cfg(not(windows))]
fn main() -> avan::Result<()> {
    transform()
}
fn transform() -> avan::Result<()> {
    use std::io::{Read, Write};
    let mut data = vec![];
    std::io::stdin()
        .take(258 * 1024 * 1024)
        .read_to_end(&mut data)?;
    std::io::stdout().write_all(&avan::process(&data)?)?;
    Ok(())
}
