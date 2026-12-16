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
    if let Err(e) = reader::start() {
        rfd::MessageDialog::new()
            .set_title("Squirrel PDF")
            .set_description(format!("Squirrel PDF could not start.\n{e}"))
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}
// Binary pipe for platform-independent integration testing.
#[cfg(not(windows))]
fn main() -> squirrel_pdf::Result<()> {
    transform()
}
fn transform() -> squirrel_pdf::Result<()> {
    use std::io::{Read, Write};
    let mut data = vec![];
    std::io::stdin()
        .take(258 * 1024 * 1024)
        .read_to_end(&mut data)?;
    std::io::stdout().write_all(&squirrel_pdf::process(&data)?)?;
    Ok(())
}
