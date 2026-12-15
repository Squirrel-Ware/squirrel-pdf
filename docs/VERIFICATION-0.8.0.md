# Avan PDF 0.8.0 verification

The Windows reader was cross-compiled on Linux with Rust 1.91.1, the Windows x64 MSVC target and a statically linked C runtime. The setup program is the standard NSIS 3.11 Unicode x86 bootstrapper containing the x64 application. Neither binary has an Authenticode signature.

## Checks completed

- TEST_LANGUAGES switched the editor through all nine locales, reloaded each, checked reading direction, verified the presence of all 39 commands, found compression by its localized title, opened Help, loaded a sample PDF and checked the toolbars at 820 and 1200 pixels and the OCR options. These checks do not certify every translation, Windows font or assistive technology.
- The release build and installation archive were checked on Linux. No certificate was created. SignTool, publisher scripts and GitHub-hosted CI still require a real Windows environment. The bundled source distributions were checked against their PyPI SHA-256 values.

- TEST_GUIDE exercises the editor in English and Persian with light and dark themes. It checked the empty Starred list, adding and removing tools, restoring starred commands and large text after reload, changing the task selector on a narrow screen, keyboard focus after removing favorites, F1, all four lesson headings and launching page arrangement directly from its guide. The large-text layout was checked at 620, 820, 1024 and 1200 pixels wide.
- The native layout recorder checked the search launcher and the active-tab Resume target. The desktop preview was rendered from the drawing commands with sample documents. It is a simulated view.

- Both localizations displayed 39 distinct tool descriptions. Tests covered purpose-based search with Arabic and Persian letter variants, filtering by task, the empty state, reset, keyboard focus, arrow navigation, Escape, toolbar guidance and the home page shortcuts. TXT and editable DOCX export on an image-only document both opened the optional Batch OCR dialog with the whole document selected.

- Two additional Rust integration tests decoded and mirrored the bundled landscape, decoded the symbol atlas, and exercised the native drawing commands and pointer targets using an offscreen layout recorder. The layout matrix covered 9 viewport sizes from 860×570 to 1920×1080, the three reader themes, nine languages, empty and populated libraries, favorites, open tabs, list and card displays and the reader controls. This validates geometry and routing without a running Windows desktop.
- The TEST_DESK editor run checked four viewport sizes, dark and light, both languages, 39 tool entries, 19 Studio entries, and all four quick actions via the startup bridge. An additional TEST_BARS run checked a long bilingual filename across six sizes and two languages and themes (24 combinations). The integration environment used Chromium on Linux. The desktop design preview uses example filenames and a portable renderer, so text metrics can differ from Segoe UI on Windows.
- Formatting, Windows-target Clippy with warnings treated as errors and 12 Rust unit tests passed. These include previous profile loading, BGRA rotation, raster limits, Persian text search and output collision prevention.
- The release PE checks confirmed x64, GUI subsystem, product metadata and imports. All 384 UI files were found in the executable. The compressed notice archive matched the source.
- Python round-trip tests opened transformed PDFs in PyMuPDF and checked page order, rotations, encryption, PNG/JPEG outputs, page sizes, numbering, metadata, compression, watermarks and crop dimensions. ZIP contents and DOCX XML were inspected independently.
- Chromium integration used local assets and a simulated WebView bridge with the Rust transform engine and Studio worker on Linux. It covered both UI languages, dark/light settings, draft restoration after reload, search, form filling, pen and signature annotations, exports, drag-and-drop ordering, visual difference output, masks and OCR. The viewer reported a fallback font for Helv in an annotation test.
- The suite read an English searchable PDF derived from raster-only input in page order 3, 1. A Persian scan was converted and searched successfully. A separate 101-page English fixture produced a 101-page searchable PDF with expected text on the first, hundredth and last pages.
- Studio round trips checked text, font and image replacement, three field types, attachments, basic recovery of truncated input, comparison, XLSX, PPTX, DOCX and HTML conversion, batch ZIP and PDF/A. The optional profile-specific PDF/X test and external PDF/A validation were not repeated during this interface release.
- A temporary test certificate produced an intact signature. The inspector reported that certificate as untrusted and detected modified signed content. Refusal to transmit translation data without consent was tested. No live Azure request or real identity credential was used.
- Local browser mode was tested with Chromium and Linux equivalents of the helper processes. Requests with missing headers or the wrong session were rejected. A separate WebGL 2 comparison test used SwiftShader software rendering.
- NSIS compiled nine setup languages, the optional components and uninstall code. 7-Zip passed integrity and extraction checks. tests/check_installer.py checked the setup CRC, compiled registration and default settings strings, embedded uninstaller header and explicit uninstall file list. All 2,794 application payload files matched the staging files byte-for-byte, including 2,789 optional Studio files. Archive extraction does not exercise NSIS execution.

## Outstanding Windows validation

The actual Windows installation, upgrades, shortcuts, Settings selection and removal were not executed here. The native window, Windows PDF engine, embedded Windows Python distribution, WebView2, real printing, local voices, physical GPU, Windows Sandbox, publisher signing and performance on a Windows machine remain unverified.

For a Windows test, use a fresh test account. Install the full build, check the Start menu and default application dialog, and confirm the association in Settings. Double-click a PDF whose path includes spaces and Persian characters. Try Ctrl+F, R, Ctrl+K and opening the browser editor. Save a copy and reopen it. Close browser tabs and allow up to three minutes for the helper to exit. Verify that uninstall removes registration and program files while retaining an unrelated user file. Repeat with the optional component disabled.

The read-only installed runtime and registration test can be run from the source directory in PowerShell after full installation.

```powershell
& "$env:LOCALAPPDATA\Programs\Avan PDF\Studio\python.exe" -I -B -X utf8 tests/installed_windows.py
```

## Release checksums

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| Avan-0.8.0-Setup-x64.exe | 42200524 | 9eab24c4cd4b1050aa2ac3b3d66f9c91eb028c563bfe8d18d47865b926818b55 |
| Avan.exe | 18338304 | c29438bea2cca5f4751ee36b6ad7198c077f44ee66997cea7569d6904b1d4fb8 |
