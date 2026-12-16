# Squirrel PDF 0.9.0 Preview

Windows 10/11 x64. Use a copy of important files when trying the preview. Keep the original until the saved copy has been checked. This build is unsigned.

## Choose a package

- **Setup** installs for the current user, offers Studio and opens Windows Default Apps on request. Close previous versions before setup. Windows requires you to select the PDF association.
- **Core** is one executable. The native reader runs without Studio. Continuous reading, editing, forms, OCR and printing require an installed Microsoft Edge WebView2 Runtime. Certificate signing, image object extraction, Office layout tools and browser mode require Studio.

## How to try the update

1. Open two PDFs. Right-click a tab to pin it, toggle a favorite, launch a separate window or change split synchronization. Hover over a tab to see its path. At the library, Ctrl+Z restores the last history removal.
2. Press Ctrl+D to select text or scroll continuously. Use the spread button for two pages. Press Ctrl+E in native view to edit. Use Reader or Ctrl+E in the workspace to return. Native tabs remain in the parent window. The workspace displays one document at a time.
3. Add a bookmark and edit a form. Ctrl+S creates and reopens a new copy. Inspect its name and page before signing. Conversions, exports and signed outputs remain separate files.
4. Open Settings beside Reader. Try restoring tabs, starting at the library, separate Explorer windows, compact controls, sepia pages or the teal accent. Export settings backs up the seven switches only.
5. In a mixed document, choose text or text-only Word export. Choose the OCR language for pages with no selectable text and edit the combined result. All-scan documents offer Batch OCR. Pause works between pages. The time estimate excludes pauses. Formulas and handwriting remain unreliable.
6. In Settings, search local PDFs, paste an image, find possible blank or identical page previews, or export top-level embedded image objects to ZIP. Review suspected duplicate pages yourself. Image-only export has three quality levels and removes live text, forms and signatures.

## Limits

Automated Windows installation, PDF registration, Studio operations and uninstall checks passed. Linux workspace tests, including a 101-page OCR export, also passed. Physical printing and compatibility with every Windows configuration have not been verified. Input and many export operations have a 256 MiB limit. OCR groups searchable pages in batches of eight and still holds intermediate PDFs and the final output in memory. Printing up to 100 pages uses a lower pixel budget for larger jobs. Use smaller ranges for more detail. New labels use English fallback where a translation is unavailable. Clearing recent documents keeps bookmarks by design. See [privacy](../../PRIVACY.md).

## Profile changes

Version 0.9.0 uses a new SquirrelPDF profile and editor origin.
Older settings and recovery drafts are not migrated automatically.

## Security and verification

- Rust formatting, tests, Clippy and Windows release compilation passed.
- CodeQL checks passed for Rust, Python, JavaScript and Actions.
- Third-party source archive checks passed.
- The Windows runtime retains the patched QPDF 12.4.3 build.
- The CycloneDX inventory does not enumerate every embedded native dependency.
- Successful automated checks do not guarantee complete security.


---

[English](en.md) | [فارسی](fa.md) | [简体中文](zh.md) | [हिन्दी](hi.md) | [العربية](ar.md)

[Full technical release notes](../../RELEASE-0.9.0.md)

[Privacy](../../PRIVACY.md)

[Downloads](https://github.com/Squirrel-Ware/squirrel-pdf/releases)
