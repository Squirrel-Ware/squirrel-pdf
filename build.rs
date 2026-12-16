fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("squirrel.ico")
            .set("OriginalFilename", "SquirrelPDF.exe")
            .set("CompanyName", "Squirrel-Ware")
            .set("ProductName", "Squirrel PDF")
            .set("FileDescription", "Squirrel PDF Reader")
            .compile()
            .unwrap();
    }
    #[cfg(not(windows))]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if let Ok(path) = std::env::var("SQUIRREL_RESOURCE") {
            println!("cargo:rerun-if-changed=ui");
            println!("cargo:rerun-if-changed={path}");
            println!("cargo:rustc-link-arg={path}");
            return;
        }
        let out = std::env::var("OUT_DIR").unwrap();
        let res = format!("{out}/squirrel.o");

        assert!(std::process::Command::new("x86_64-w64-mingw32-windres")
            .args(["--preprocessor=cpp", "-i", "squirrel.rc", "-o", &res])
            .status()
            .unwrap()
            .success());
        println!("cargo:rustc-link-arg={res}");
    }
    println!("cargo:rerun-if-changed=squirrel.ico");
    println!("cargo:rerun-if-changed=squirrel.rc");
    println!("cargo:rerun-if-changed=ui");
}
