# Squirrel PDF

A Windows PDF reader with a native Rust library, an integrated editor and offline Persian and English OCR. The app starts in English with a dark theme. The native reading surface opens without starting WebView2.

[Published builds](https://github.com/Squirrel-Ware/squirrel-pdf/releases) · [0.9.0 Preview notes](docs/RELEASE-0.9.0.md) · [Verification](VERIFICATION.md) · [Report an issue](https://github.com/Squirrel-Ware/squirrel-pdf/issues)

[فارسی](docs/readme/fa.md) · [简体中文](docs/readme/zh.md) · [हिन्दी](docs/readme/hi.md) · [العربية](docs/readme/ar.md)

## Pick a build for Windows 10 or 11 x64

| Build | Includes | How to run |
| --- | --- | --- |
| Setup | Core and optional Studio | Install for the current account. Choose the PDF association in Windows settings when prompted. |
| Portable | Core and Studio | Extract the archive before starting SquirrelPDF.exe. Preferences stay in the Windows profile. |
| Core | One EXE with the native reader, embedded web UI and OCR assets | Run directly. Studio operations are unavailable. |

Continuous view, editing and printing use Microsoft Edge WebView2. This preview is unsigned. Keep originals and review saved copies, especially form values, signatures and OCR. Handwriting and mathematical notation can produce incorrect text.

## One window, two reading modes

Open a document. Use **Ctrl+D** for continuous reading, selection or spreads. **Ctrl+E** switches from native reading to editing. Return with **Reader** or **Ctrl+E**. Use **Ctrl+K** to search tools and **Ctrl+S** to activate a newly saved copy. The native tabs remain behind the single-document workspace. Right-click a tab to pin it, change split behavior or open a separate window.

![Settings and utilities in the 0.9 workspace](docs/settings-0.9.png)

Search across PDFs, check duplicate page previews, extract images or paste a picture in Settings. Use the page organizer to move, rotate and extract pages. For a mixed PDF, text export can run OCR on only the pages without selectable text. Check the merged text before exporting.

## Project resources

[Privacy and local data](docs/PRIVACY.md) · [Build signing](docs/SIGNING.md) · [Contribution guide](CONTRIBUTING.md) · [Security reports](SECURITY.md) · [History](CHANGELOG.md) · [Third-party licenses](THIRD-PARTY-NOTICES.txt) · [MIT license](LICENSE)

## Building

Use Rust 1.91.1 or later, the MSVC Rust target, Visual Studio C++ Build Tools, a Windows SDK, Python 3.11+ with pip, and NSIS 3.11 with its standard language files. Run these commands from the project root in Developer PowerShell. Use a clean staging directory. The source archive includes pinned dependency lists. The build downloads external dependencies.

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
rustup target add x86_64-pc-windows-msvc
python scripts/check_sources.py
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-msvc
python installer/runtime.py
python installer/manifest.py
makensis installer/setup.nsi
python scripts/package.py dist
```

The installer is written one directory above the checkout. The packaging script writes Core, Portable and a CycloneDX inventory to dist. The manual Windows workflow also copies the installer there before computing SHA-256. Windows CI tests a per-user install and removal when started manually. Run the integrated user-interface checks on Linux as described in [verification](VERIFICATION.md).
