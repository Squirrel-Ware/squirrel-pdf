# 0.9.1 Preview verification

The Windows x64 build uses Rust 1.91.1, the MSVC target and Tao 0.36.0. The host was Linux. The Windows focus integration test was cross-compiled. Its execution, real Alt+Tab switching and installer execution on Windows remain pending. See [focus checks](docs/RELEASE-0.9.1.md).

Linux checks cover shortcut filtering and modifier resets including 10,000 synthetic focus cycles, document operations, layout, bookmarks and search. These checks do not exercise the native Windows message pump. To run the Windows-only case on a Windows machine, use cargo test --locked --test focus. The Windows workflow includes this test through cargo test.

---

# 0.9.0 Preview verification

Base commit 6a107ea261012a6a4bb44e8e251b35f4eb588a00. Prepared on Linux for Windows x64 with Rust 1.91.1 and the MSVC target. This is a cross-build. The installed Windows application has not been exercised in this environment.

## Checks that passed

- Rust formatting, Windows-target Clippy with warnings denied, 14 unit tests and two native drawing/layout tests. SQLite state survives clearing recent items and restarting. Pinned ordering retains the active tab.
- Round trips checked by PyMuPDF, with page manipulation, text and Word export, rotation, ZIP, metadata, password protection and malformed input tests.
- Headless Chromium with a simulated desktop transport and real Rust transform engine. Opening at page 2 passed the bookmark through the workspace. Filling a form, saving it and inspecting the input of the signing operation confirmed the new value. A separate Studio test used a temporary self-signed certificate, checked integrity and detected mutation.
- A selectable first page and an image-only second page were exported in order with their respective text. A synthetic 101-page searchable export retained 101 pages, with text checked on pages 1, 100 and 101. English and Persian printed samples were exercised. These are functional checks. No handwriting accuracy or general performance score is claimed.
- Image extraction, page preview analysis, multi-file search, browser fallback, the existing editor suite, nine language selections, home launches, help and 24 English/Persian toolbar layouts.
- Windows x64 GUI headers and imports, version, 385 embedded assets, compressed notices, setup CRC, nine installer languages, default association registration and uninstall manifest. 2,794 payload files matched staged bytes. The portable ZIP passed CRC checks. Its executable matches Core.

## Reproduce the document tests

Install Rust 1.91.1, Python 3.12, libsqlite3-dev, a C toolchain and Chromium prerequisites. From a clean Linux checkout, run the workspace job in .github/workflows/ci.yml. Extra modes TEST_DESK, TEST_GUIDE and TEST_LONG_OCR each accept 1 with tests/ui.py.

## Required before a stable Windows release

1. Run Windows checks manually in Actions on the candidate commit. Check the installation, registration and removal results. The local build has no GitHub provenance or publisher signature.
2. In clean Windows 10 and 11 x64 test accounts, use 100%, 125%, 150% and 200% scaling. Resize while editing. Test a cross-monitor move, keyboard focus, Ctrl+E, Ctrl+D, returning to tabs, close with unsaved work, double-click from Explorer, separate windows, browser fallback and default apps.
3. Try a protected form, signed PDF, mixed-language scans, a rotated page and a large book. Compare print preview at 1 and 100 pages, test cancellation and check no source file changes.
4. With default startup settings and all Squirrel windows closed, run scripts/Measure-Reader.ps1 -Application .\SquirrelPDF.exe -Document .\sample.pdf for a non-sensitive, unencrypted sample. Report window creation time separately from first-page paint. Private memory is sampled at six seconds and covers observable descendants. Record OS, DPI and PDF size. Repeat on the prior build with a fresh output name.
5. Verify code signing, test the final signed assets and regenerate checksums after signing. Review the inventory against notices. The inventory includes packages resolved in Cargo.lock, including build and target-specific dependencies, the locked Python runtime and packages, selected JS packages and UI/Studio file hashes. It does not claim a complete transitive list for every binary.
