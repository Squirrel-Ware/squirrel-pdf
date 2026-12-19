<div align="center">

# 🐿️ Squirrel PDF

### Small software. Big possibilities.

**Free and open-source PDF reader and editor for Windows**

<p align="center">
<img src="https://img.shields.io/badge/Version-0.9.1_Preview-orange?style=flat-square" alt="Version"> <img src="https://img.shields.io/badge/Windows-10%2F11_x64-0078D4?style=flat-square" alt="Windows"> <img src="https://img.shields.io/badge/Powered_by-Rust-black?style=flat-square&logo=rust" alt="Rust"> <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="MIT"> <img src="https://img.shields.io/badge/Price-Free-brightgreen?style=flat-square" alt="Free">
</p>

<p align="center">
<img src="https://img.shields.io/github/stars/Squirrel-Ware/squirrel-pdf?style=flat-square&logo=github" alt="Stars"> <img src="https://img.shields.io/github/forks/Squirrel-Ware/squirrel-pdf?style=flat-square&logo=github" alt="Forks"> <img src="https://img.shields.io/github/downloads/Squirrel-Ware/squirrel-pdf/total?style=flat-square" alt="Downloads">
</p>

---

## 🌐 Choose your language

<p align="center">
<a href="README.md"><img src="https://flagcdn.com/w40/gb.png" width="25" alt="English"> <b>English</b></a> &nbsp; | &nbsp; <a href="docs/readme/fa.md"><img src="https://flagcdn.com/w40/ir.png" width="25" alt="Persian"> <b>فارسی</b></a> &nbsp; | &nbsp; <a href="docs/readme/zh.md"><img src="https://flagcdn.com/w40/cn.png" width="25" alt="Chinese"> <b>简体中文</b></a> &nbsp; | &nbsp; <a href="docs/readme/hi.md"><img src="https://flagcdn.com/w40/in.png" width="25" alt="Hindi"> <b>हिन्दी</b></a> &nbsp; | &nbsp; <a href="docs/readme/ar.md"><img src="https://flagcdn.com/w40/sa.png" width="25" alt="Arabic"> <b>العربية</b></a>
</p>

---

## 📥 Download Squirrel PDF

<a href="https://github.com/Squirrel-Ware/squirrel-pdf/releases"><img src="https://img.shields.io/badge/Download-Windows_x64-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Download"></a>

**[0.9.1 Preview](docs/RELEASE-0.9.1.md) · Windows 10/11 x64**

[📦 Releases](https://github.com/Squirrel-Ware/squirrel-pdf/releases) · [🔐 SHA-256](https://github.com/Squirrel-Ware/squirrel-pdf/releases)

</div>


## About Squirrel PDF

Squirrel PDF is a free, open-source Windows PDF application
developed by **Squirrel-Ware** with a native Rust core.

## Features

- Native PDF reading without starting WebView2.
- Integrated editor and continuous text-selection view.
- Offline English and Persian OCR.
- Selective OCR for mixed text and scanned documents.
- Page organization, annotations and document conversion.
- Persistent bookmarks, pinned tabs and reading history.
- Optional Studio tools for advanced document operations.
- Nine interface languages.
- Core executable and Setup installer.
- Original application code licensed under MIT.

## Screenshots

![Reader layout from the previous preview](docs/reader-preview.png)

*Reader layout from an earlier preview.*

![Editor layout from the previous preview](docs/editor-preview.png)

*Editor layout from an earlier preview.*

## Languages

English, Persian, Simplified Chinese, Russian, Hindi,
German, French, Spanish and Arabic.

Interface language and OCR language are independent.
Some translations may use English fallback text.

## Pick a build for Windows 10 or 11 x64

| Build | Includes | How to run |
| --- | --- | --- |
| Setup | Core and optional Studio | Install for the current account. Choose the PDF association in Windows settings when prompted. |
| Core | One EXE with the native reader, embedded web UI and OCR assets | Run directly. Studio operations are unavailable. |

Continuous view, editing and printing use Microsoft Edge WebView2. This preview is unsigned. Keep originals and review saved copies, especially form values, signatures and OCR. Handwriting and mathematical notation can produce incorrect text.

## One window, two reading modes

Open a document. Use **Ctrl+D** for continuous reading, selection or spreads. **Ctrl+E** switches from native reading to editing. Return with **Reader** or **Ctrl+E**. Use **Ctrl+K** to search tools and **Ctrl+S** to activate a newly saved copy. The native tabs remain behind the single-document workspace. Right-click a tab to pin it, change split behavior or open a separate window.

![Settings and utilities in the 0.9 workspace](docs/settings-0.9.png)

Search across PDFs, check duplicate page previews, extract images or paste a picture in Settings. Use the page organizer to move, rotate and extract pages. For a mixed PDF, text export can run OCR on only the pages without selectable text. Check the merged text before exporting.

## Profile and upgrades

Version 0.9.0 uses a new SquirrelPDF profile and editor origin.
Automatic migration of older preferences, bookmarks and recovery
drafts is not provided. Export important work before upgrading.

Core uses the current Windows profile for settings and recovery data.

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

The installer is written one directory above the checkout. The packaging script writes Core and a CycloneDX inventory to dist. The manual Windows workflow also copies the installer there before computing SHA-256. Windows CI tests a per-user install and removal when started manually. Run the integrated user-interface checks on Linux as described in [verification](VERIFICATION.md).

---

<div align="center">

## Squirrel-Ware

**Small software. Big possibilities.**

[GitHub](https://github.com/Squirrel-Ware) |
[Source code](https://github.com/Squirrel-Ware/squirrel-pdf) |
[Releases](https://github.com/Squirrel-Ware/squirrel-pdf/releases)

</div>
