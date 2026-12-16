use squirrel_pdf::Result;
use std::{
    io::Write,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
};
pub fn studio(script: &str) -> Result<Command> {
    let base = std::env::current_exe()?
        .parent()
        .ok_or("Missing application directory")?
        .join("Studio");
    let exe = base.join("python.exe");
    if !exe.is_file() || !base.join(script).is_file() {
        return Err("Install the Studio component from Squirrel PDF Setup.".into());
    }
    let mut cmd = Command::new(exe);
    cmd.current_dir(&base)
        .creation_flags(0x08000000)
        .args(["-I", "-B", "-X", "utf8", script]);
    Ok(cmd)
}
pub fn run(body: &[u8]) -> Result<Vec<u8>> {
    if body.len() > 257 * 1024 * 1024 + 4 {
        return Err("Input exceeds the size limit.".into());
    }
    let mut child = studio("worker.py")?
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let result = child
        .stdin
        .take()
        .ok_or("Cannot pass document to Studio.")?
        .write_all(body);
    let output = child.wait_with_output()?;
    if !output.status.success() {
        let msg = String::from_utf8_lossy(&output.stderr);
        return Err(msg
            .lines()
            .rev()
            .find(|x| x.starts_with("Squirrel PDF: "))
            .unwrap_or("Studio could not process the file. Check its format and available memory.")
            .to_owned()
            .into());
    }
    result?;
    Ok(output.stdout)
}
pub fn browser(language: &str, light: bool) -> Result<()> {
    studio("browser.py")?
        .env("SQUIRREL_LANG", squirrel_pdf::locale::valid(language))
        .env("SQUIRREL_THEME", if light { "light" } else { "dark" })
        .spawn()?;
    Ok(())
}
pub fn defaults() -> Result<()> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let uri: Vec<u16> = "ms-settings:defaultapps?registeredAppUser=Squirrel%20PDF\0"
        .encode_utf16()
        .collect();
    let null = std::ptr::null();
    let code = unsafe { ShellExecuteW(std::ptr::null_mut(), null, uri.as_ptr(), null, null, 1) };
    if code as isize <= 32 {
        return Err("Choose Squirrel PDF for .pdf under Settings > Apps > Default apps.".into());
    }
    Ok(())
}
pub fn sandbox(input: PathBuf) -> Result<()> {
    let launcher = PathBuf::from(std::env::var_os("SystemRoot").ok_or("Missing Windows path")?)
        .join("System32")
        .join("WindowsSandbox.exe");
    if !launcher.is_file() {
        return Err("Windows Sandbox is not installed or available on this PC.".into());
    }
    if !input
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("pdf"))
    {
        return Err("Choose a PDF.".into());
    }
    let temp = tempfile::Builder::new()
        .prefix("SquirrelReview-")
        .tempdir()?;
    let share = temp.path().join("Reader");
    std::fs::create_dir(&share)?;
    std::fs::copy(std::env::current_exe()?, share.join("SquirrelPDF.exe"))?;
    std::fs::copy(input, share.join("Review.pdf"))?;
    let path = share
        .to_str()
        .ok_or("Unsupported temp path")?
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let file = temp.path().join("Squirrel PDF.wsb");
    std::fs::write(
        &file,
        format!(
            r#"<Configuration><Networking>Disable</Networking><VGpu>Disable</VGpu><ClipboardRedirection>Disable</ClipboardRedirection><AudioInput>Disable</AudioInput><MappedFolders><MappedFolder><HostFolder>{path}</HostFolder><SandboxFolder>C:\SquirrelPDF</SandboxFolder><ReadOnly>true</ReadOnly></MappedFolder></MappedFolders><LogonCommand><Command>C:\SquirrelPDF\SquirrelPDF.exe C:\SquirrelPDF\Review.pdf</Command></LogonCommand></Configuration>"#
        ),
    )?;
    let mut child = Command::new(launcher).arg(file).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
        drop(temp);
    });
    Ok(())
}

pub fn releases() {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let url: Vec<u16> = "https://github.com/Squirrel-Ware/squirrel-pdf/releases"
        .encode_utf16()
        .chain([0])
        .collect();
    unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            std::ptr::null(),
            url.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        );
    }
}
