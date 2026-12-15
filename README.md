
<div align="center">

# 🐿️ Squirrel PDF

### Small software. Big possibilities.

**Free, lightweight and open-source PDF reader and editor for Windows.**

<p align="center">
<img src="https://img.shields.io/badge/Version-0.8.1_Preview-orange?style=flat-square" alt="Version"> <img src="https://img.shields.io/badge/Windows-10%2F11_x64-0078D4?style=flat-square" alt="Windows"> <img src="https://img.shields.io/badge/Powered_by-Rust-black?style=flat-square&logo=rust" alt="Rust"> <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="MIT"> <img src="https://img.shields.io/badge/Price-Free-brightgreen?style=flat-square" alt="Free">
</p>

<p align="center">
<img src="https://img.shields.io/github/stars/Squirrel-Ware/squirrel-pdf?style=flat-square&logo=github" alt="Stars"> <img src="https://img.shields.io/github/forks/Squirrel-Ware/squirrel-pdf?style=flat-square&logo=github" alt="Forks"> <img src="https://img.shields.io/github/downloads/Squirrel-Ware/squirrel-pdf/total?style=flat-square" alt="Downloads">
</p>

---

## 🌐 Choose Your Language

<p align="center">
<a href="README.md"><img src="https://flagcdn.com/w40/gb.png" width="25" alt="English"> <b>English</b></a> &nbsp; | &nbsp; <a href="docs/readme/fa.md"><img src="https://flagcdn.com/w40/ir.png" width="25" alt="Persian"> <b>فارسی</b></a> &nbsp; | &nbsp; <a href="docs/readme/zh.md"><img src="https://flagcdn.com/w40/cn.png" width="25" alt="Chinese"> <b>简体中文</b></a> &nbsp; | &nbsp; <a href="docs/readme/hi.md"><img src="https://flagcdn.com/w40/in.png" width="25" alt="Hindi"> <b>हिन्दी</b></a> &nbsp; | &nbsp; <a href="docs/readme/ar.md"><img src="https://flagcdn.com/w40/sa.png" width="25" alt="Arabic"> <b>العربية</b></a>
</p>

---

## 📥 Download

<a href="https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe"><img src="https://img.shields.io/badge/Download-Windows_x64-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Download"></a>

**0.8.1 Preview · 40.66 MiB · Windows 10/11 x64**

[📦 Releases](https://github.com/Squirrel-Ware/squirrel-pdf/releases) · [🔐 SHA-256](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/SHA256SUMS.txt) · [📋 Release Notes](https://github.com/Squirrel-Ware/squirrel-pdf/releases/tag/v0.8.1)

[🛠️ Build](#building) · [🔒 Privacy](docs/PRIVACY.md) · [🤝 Contributing](CONTRIBUTING.md) · [🛡️ Security](SECURITY.md) · [📜 License](LICENSE)

</div>

---

## 👋 About Squirrel PDF

Squirrel PDF is a free and open-source Windows PDF application developed by **Squirrel-Ware**, with a native Rust core, local OCR, page organization, an advanced editor and optional Studio document processing tools.

Our goal is to create practical, lightweight and accessible software without unnecessary complexity.

## ✨ Key Features

| Feature | Description |
| :--- | :--- |
| 📖 Native PDF Reader | Read, search and navigate PDF documents. |
| 📝 Advanced Editor | Annotations, forms, signatures and document editing. |
| 🛠️ Document Tools | 39 tools for working with PDF documents. |
| 🔍 Offline OCR | Local English and Persian text recognition. |
| 📑 Page Organization | Reorder, rotate, extract and remove pages. |
| 🔄 Document Conversion | Supported Word, Excel, PowerPoint, image and text exports. |
| 🎨 Themes | Dark, Light and AMOLED reader themes. |
| 🌍 Multilingual | Nine application interface languages. |
| 📚 Library | Recent files, favorites, bookmarks and open tabs. |
| 🧩 Studio | Optional advanced document processing. |
| 🔒 Local Processing | Local document tools and offline OCR. |
| 💬 Online Translation | Optional Microsoft Azure translation with user-provided credentials. |
| 🦀 Rust Core | Native Windows reader powered by Rust. |
| 🔓 Open Source | Original application code licensed under MIT. |

## 📸 Screenshots

### 📖 Native PDF Reader

<p align="center">
<img src="docs/reader-preview.png" width="900" alt="Squirrel PDF Reader">
</p>

*Native reader layout rendered with sample filenames.*

### 📝 Advanced PDF Editor

<p align="center">
<img src="docs/editor-preview.png" width="900" alt="Squirrel PDF Editor">
</p>

## 💻 System Requirements

| Component | Requirement |
| :--- | :--- |
| Operating system | Windows 10 or Windows 11 |
| Architecture | x64 |
| Advanced editor | Microsoft Edge WebView2 Runtime |
| Studio | Optional, bundled Python runtime |
| Microsoft Office | Not required for Studio |
| System Python | Not required for Studio |
| Internet | Not required for offline OCR and local document tools |

## 🚀 Getting Started

1. Download the Windows x64 installer from the Releases page.
2. Verify its SHA-256 checksum.
3. Run the installer.
4. Choose whether to install the optional Studio component.
5. Launch Squirrel PDF.

> [!IMPORTANT]
> This is an unsigned preview release. Windows may display an unknown publisher warning. Security and stability are not guaranteed. Keep original documents and verify all exported copies.

> [!NOTE]
> Some advanced operations require Studio. Document conversions may not preserve the original layout. Offline OCR currently supports English and Persian.


## Language and tools

Use the language button in the reader or editor. Press Ctrl+K to search, then select a tool. F1 opens help. The installer language is independent of the app language.

| UI option | Code | Direction |
| --- | --- | --- |
| English | en | LTR |
| فارسی | fa | RTL |
| 简体中文 | zh | LTR |
| Русский | ru | LTR |
| हिन्दी | hi | LTR |
| Deutsch | de | LTR |
| Français | fr | LTR |
| Español | es | LTR |
| العربية | ar | RTL |

## Install or remove

Run Squirrel-PDF-0.8.1-Setup-x64.exe on 64-bit Windows 10 or 11. Close Squirrel PDF first. A single installer contains the native reader, guides, editor and optional Studio. Studio is selected by default and includes an isolated Python distribution, libraries and fonts. It requires no system Python or Microsoft Office installation. This preview and its setup program are unsigned.

Setup installs in %LOCALAPPDATA%/Programs/Squirrel PDF for the current account, adds Start menu shortcuts and offers a desktop shortcut. To request the default file association, check “Choose Squirrel PDF as my default PDF reader in Windows Settings” and click Finish. Select Squirrel PDF for .pdf and confirm in Windows Settings. The home screen also has PDF defaults. Setup registers file associations under HKCU and leaves UserChoice alone. Selecting the installer language is independent of the reader language. New reader profiles start in English with dark mode.

Close the reader, editor and any browser editor tabs before upgrading or uninstalling. A browser session can stay active for three minutes after closing a tab. Use Installed apps or Apps & features to uninstall Squirrel PDF. Local preferences and recovery snapshots under %LOCALAPPDATA%/AvanPDF remain. Clear sensitive drafts in the editor first. Previously downloaded portable builds remain separate.

## Migrating from Avan PDF

Close the old reader and save any edits before installing. Squirrel PDF registers separately under Installed apps and PDF defaults. It retains the existing Avan profile and editor origin so bookmarks, preferences and local recovery remain accessible. Choose Squirrel PDF for .pdf in Windows Settings. You may then remove Avan from Installed apps.

## New in 0.8.0

Added seven UI translations, language menus, localized command search, Arabic layout support and translated installer pages. English and dark mode remain the defaults. New translations include machine-assisted drafts made with Argos translation packages during development. Review and corrections are welcome. Translation models are not bundled. Some system dialogs, help text and worker errors can remain in English. The language picker does not change the PDF text or expand the offline OCR models.

## New in 0.7.0

From the library, Resume returns to the active tab or reopens the most recent PDF at its saved page. Find tools opens the same search as Ctrl+K. On wide screens the editor shows task categories and match counts alongside the results. Smaller windows use a dropdown. Click a star beside a command to add a shortcut to the editor home page. The Starred filter shows all your favorites. Stars and menu text size are saved in local editor storage. Browser editor sessions use a separate origin and may have different settings.

In the editor press F1 or open Step-by-step help. Expand instructions and launch the matching tool for scans, page arrangement, merging or editable Word export. Larger menu text increases the size of descriptions, form labels and guidance without changing document zoom. The native reader has a separate F1 keyboard reference.

## New in 0.6.1

Each of the 39 tools has a short English and Persian description. Press Ctrl+K and search by name or purpose in either language, for example “reduce size” or “کاهش حجم”. Filter by task or tool group. Arrow keys move between results, Enter opens the first match from search, and Reset clears all filters. Hover over the editor toolbar or use Tab for help with icon buttons.

When TXT or editable Word export finds no selectable text, you can open Batch OCR for the entire document. Confirm the page range, language and output before running it. The offline OCR engine is unchanged. Check handwriting and equations manually.

## New in 0.6

- Redesigned reader, editor and installer with an original dusk landscape, a new icon, and a consistent palette. The landscape, icons and native layout use bundled resources. The native reader still opens without starting the browser, Studio worker or WebView2.
- Recent files, Favorites and Open tabs have separate views. Use the star to pin or unpin a file directly. The cross in Recent files and Favorites removes the file from both lists. In Open tabs the cross closes that tab. List and card view preferences persist. Use the mouse wheel, arrow keys, Page Up, Page Down, Home and End to navigate the shelf. Esc returns to an active document.
- Four shortcuts from the native home page open the corresponding editor task. Ctrl+K opens tools from the library or reader. The reader shows contextual hints and page progress in the status bar. The editor adds grouped Studio shortcuts, visual drag feedback, redesigned dialogs and progress. The editor respects reduced motion.
- English and dark remain the initial defaults. The Arabic-script layout mirrors the library rail and banner. Existing profile settings are kept. Close all Squirrel PDF windows and browser editor tabs before upgrading over a previous installed version.

## Studio features introduced in 0.5

Open a saved PDF and use Ctrl+K, then Studio. Most document operations need readable, unencrypted input. Keep your original and reopen a saved copy to apply the next change. Studio accepts up to 256 MiB in total per request and 256 MiB per result. Processing can require much more RAM.

- Replace a supported top-level text object with the original typeface or one of three bundled fonts. Check glyphs, overlaps and spacing. There is no paragraph reflow. Replace a top-level image with PNG or JPEG. Layer order, shaping and formatting may change. Scans may have no text objects.
- Draw a text, multiline or checkbox field on an unrotated page. Reopen the output to add another field.
- Excel estimates text rows and columns per page. PowerPoint makes a page image per slide with extracted text in notes. Word page layout places page images in a DOCX. The separate text export produces editable text. Import of DOCX includes paragraph and table text and common inline images. Local UTF-8 HTML import uses text and ignores external assets, layout styles and scripts.
- Sign a copy with your own PKCS#12 certificate (.pfx or .p12). This creates an invisible SHA-256 signature. Offline inspection reports integrity, trust from available system roots, coverage and changes separately. It does not fully establish revocation status, timestamp validity or legal validity. A certificate used for a PDF is separate from application publisher signing.
- Compare all pages by number for word, size and image changes. Insertions can shift subsequent matches. The existing two-page image comparison uses WebGL 2 when supported with a CPU fallback. The PDF.js editor can request hardware acceleration. Availability depends on the host.
- Entire document in Batch OCR bypasses the 100-page custom selection cap. Searchable PDF creation joins groups of up to 100 pages. Memory and export limits still apply. Mask areas now verifies output structure and samples black pixels inside the marked regions. These checks do not certify confidential redaction.
- Create a PDF collection with a cover and embedded PDFs, inspect and extract PDF attachments, or attempt structural repair on a damaged file. Batch files can process up to 500 PDFs into one numbered ZIP. One invalid input can stop the job.
- PDF/A-2b (sRGB) and experimental PDF/X-1a:2001 (user-supplied CMYK ICC) produce flattened raster copies. Text, links, forms and signatures lose their original functionality. Check each result with independent preflight software.
- Read aloud uses available local speech voices. Translation is optional. Clicking Translate online submits the displayed text to Microsoft Azure with your own key, region as applicable and selected language. Charges may apply. Squirrel PDF does not save that key. Avoid sending confidential material.
- Browser editor in Studio opens a local 127.0.0.1 session with a random URL in your default browser. Keep the address private. The service expires about 180 seconds after its last request or heartbeat. Open the file in that tab and save your work before closing. Browser mode has no automatic draft recovery.
- Open in Sandbox requires Windows Sandbox to be available and enabled. Squirrel PDF maps temporary read-only copies of the reader and one PDF with networking and clipboard redirection disabled. Keep the host reader open until Sandbox closes. Other windows run normally.

## Reading and editing features from 0.4

- Search locally in the reader with Ctrl+F, type or paste, and press Enter. F3 and Shift+F3 cycle through matching pages. Esc cancels the search. The worker normalizes Persian/Arabic digits and common letter variants. It tries a visual-order fallback on pages with shaped Arabic characters. Encodings, scanned pages and mixed-direction text can cause missing or inaccurate matches. For highlights, encrypted documents, files above 96 MiB or more than 2,000 pages, use the editor.
- R rotates the current view. Middle-click closes a tab. Ctrl+Shift+T reopens up to 15 recently closed paths in this session. Ctrl+Shift+Tab goes back one tab. The reading desk shows last page and zoom. Removing a row clears its recent and favorite entry. Open tabs can repopulate history. Existing profiles keep their saved language and theme.
- Ctrl+K opens searchable tools for the current PDF, Ctrl+E opens the editor and Ctrl+P opens the print range dialog. Thumbnails outside the visible region are released.
- Page organizer supports drag and drop, multi-selection, rotation per page, removal, extraction and 30 undo steps. It supports up to 2,000 pages. Organize pages still accepts numeric ranges. Page assembly can discard outlines, links or form features.
- Compare PDFs uses two page numbers, a shared top-left origin and adjustable tolerance. It reports changed pixels and exports a PNG. It can flag minor shifts and does not infer meaning. Use an unencrypted second document.
- A custom Batch OCR range accepts up to 100 pages and can produce editable text, text-only DOCX or a searchable PDF of rendered pages with an OCR layer. Check names, numbers and RTL text. Different readers can extract Persian in different orders. PNG ZIP exports selected pages. For ranges use 1,3-5 or 5-2. Repeated page numbers are ignored in these two batch tools. Cancellation takes effect at a processing checkpoint.
- Image-only PDF and Mask areas create a flattened copy of up to 100 pages. The mask is painted before JPEG encoding. The copy loses text, live fields, links and digital signatures. Always inspect the entire output. No certified redaction or forensic assurance is provided. Originals, previously exported copies and local recovery drafts are unaffected. The image operation may lose detail and is limited to 256 MiB of encoded input.
- For page tools, use a saved copy of your document if you need to include edits in progress. Temporary reader rotations are view settings. Use a page tool to save a rotation into a PDF.

## Native reader

The default window uses Rust, Tao, Win32 GDI and Windows.Data.Pdf. Open multiple PDFs with Ctrl+O or drop them into the window. Drag a tab label onto another to reorder. Ctrl+Tab switches tabs and Ctrl+W closes the current tab. The star adds a favorite. The home screen lists favorites and recent files. Scroll the list with the wheel.

Use the arrow keys to turn pages, G to enter a page number, + or − to zoom, and the zoom label to toggle fit page / fit width. Drag to pan. B toggles a bookmark, N advances to the next bookmark, and F11 toggles focus mode. Split shows the same page number in the next tab. Night inverts the page view, including images. Choose Dark, Light or AMOLED independently of the page colors. English and dark are the defaults.

The reader renders only the visible page or pair. A worker limits each raster to 4.8 million pixels and 6000 pixels per edge. These are image limits, not process memory guarantees. Large pages may appear less sharp under high zoom. Other tabs hold paths and view state. The primary reader records session details, including paths and bookmarks, under %LOCALAPPDATA%/AvanPDF. If it exits unexpectedly, the next start offers to restore tabs from disk. Files must still be available. Other simultaneous reader processes have independent sessions. The Clear recent button clears the history list. Favorites and open tabs are separate.

## Advanced editor

Editor & OCR launches another instance of this EXE with --editor. This mode requires the Microsoft Edge WebView2 Runtime. It handles password prompts, text selection and search, print, annotations, basic forms, drawn signatures, organization, image import/export, conversion, OCR and password protection. A user can also invoke SquirrelPDF.exe --editor [file.pdf]. Outputs are new files. To read changes, open the saved copy. Text-only Word export does not reconstruct the page layout. OCR also offers a searchable PDF output. Review OCR, especially digits. Page cropping is reversible and does not redact data. Images of signatures do not authenticate signers. Changes can invalidate existing digital signatures. Always retain originals.

The editor queues a local draft after a PDF.js modification signal with a three-second delay for unencrypted files up to 64 MiB. Drafts are stored in the user's WebView2 profile via IndexedDB. They can contain sensitive material. Use the recovery button in the header to turn off automatic drafts or remove snapshots. Open the editor from the home screen to see previous drafts. A restored draft must be saved as a copy. Edits in progress, unsupported fields, edits just before a crash, or changes made when storage is unavailable may not be recovered. The editor limits ordinary input to 256 MiB.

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
```

The staging directory runtime and the installer are siblings of the source directory. Studio libraries are pinned to Windows x64 wheels and sha256 digests in installer/requirements-win.lock. The script checks the embedded Python archive hash. Regenerate the uninstall list after any payload changes. The WebView2 loader is statically linked. Web assets, notices and OCR models are embedded. A Linux cross-build needs the MSVC Rust target, rust-lld, Windows SDK and CRT library search paths and x86_64-w64-mingw32-windres with cpp, or an equivalent resource COFF file specified by AVAN_RESOURCE. Cross-builds use squirrel.rc for version and icon information.

## Design resources

The source includes ready-to-build PNGs in design and the SVG assets in ui. Regeneration is optional. From the project root, run python design/harbor.py and then python design/assets.py with CairoSVG and Pillow installed. This rebuilds the native icon atlas, panorama, application icon and installer artwork. The design preview script reads native layout test fixtures, using Open Sans and DejaVu Sans on Linux. It illustrates the layout using example filenames. Windows font rendering will vary.

## Verification

See VERIFICATION.md for coverage and outstanding Windows checks. Keep Guide-FA.pdf next to Cargo.toml for the Persian search test. For Linux tests use cargo build --locked and cargo test --locked, then Python with PyMuPDF, Playwright, Chromium and the Linux equivalents of the Studio libraries. Set CHROMIUM to the browser executable. TEST_CMYK may point to a CMYK profile. Run tests/roundtrip.py, tests/studio_test.py, tests/browser_test.py, tests/gl.py and tests/ui.py separately. Set TEST_DESK=1 to check home layouts and quick actions, TEST_BARS=1 to check the editor toolbars with a long mixed-language filename, or TEST_LONG_OCR=1 for the extended OCR case. After cross-compilation, run tests/check_release.py with GNU objdump on PATH. The installer check uses 7-Zip and the staging directory.

Complete Acrobat feature parity, certified redaction, full fidelity conversions, universal font support and unlimited resources are outside this preview. See THIRD-PARTY-NOTICES.txt and the Studio license files for software notices.

## Optional publisher build

A Windows publisher with an existing code-signing certificate and access to its private key can run installer/publish.py after staging. Pass --thumbprint with the certificate's Current User store identifier and --timestamp with the publisher's approved HTTPS RFC 3161 endpoint. This workflow requires NSIS and Windows SDK SignTool. It signs a copy of the reader, asks NSIS to sign its generated uninstaller, then signs and verifies a separately named installer. No publisher credentials are included. This optional signing path was not exercised in the preview.


## License and releases

Original Squirrel PDF code is distributed under the [MIT license](LICENSE). Third-party licenses, notices and corresponding source packages are described in [third_party](third_party/README.md). Preserve these files when redistributing. See the [Code signing policy](docs/SIGNING.md), [راهنمای انتشار در گیت‌هاب](docs/PUBLISH-FA.md), [changelog](CHANGELOG.md) and [verification record](VERIFICATION.md).
