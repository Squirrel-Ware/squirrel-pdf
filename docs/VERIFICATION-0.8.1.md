# Squirrel PDF 0.8.1 verification

The Windows x64 GUI executable was cross-compiled using Rust 1.91.1, the MSVC Rust target and a statically linked C runtime. The product and company resources identify Squirrel PDF and Squirrel-Ware. This is an unsigned preview.

## Verified for this revision

- Twelve Rust unit tests and two native layout/artwork integration tests passed on Linux. The Persian guide retained selectable text and the search test found its target on the first page.
- PDF round trips passed for rotation, order, merge, metadata, protection, split, Word XML, compression, watermark, numbering and image ZIP. Optional Studio integrations covered objects, fields, repair, document conversions and signature inspection using an ephemeral PDF test certificate.
- The editor opened in dark mode with English defaults in Chromium. All nine languages opened Help, and the localized command, OCR options and layout tests passed. Browser-mode integration exercised the loopback session and local worker.
- The x64 reader passed PE header, import and metadata checks. All 384 editor assets were embedded. The notices matched their compressed copy and the three included source archives passed SHA-256 checks.

- NSIS 3.11 produced a 42,227,783-byte installer. Its CRC, nine setup languages, uninstall header, registration strings and default-app settings link passed static checks. 7-Zip extracted 2,794 expected payload files that matched the staged input byte for byte.

## Windows release checks

The manually triggered Windows checks workflow stages Studio, builds the installer, installs it on a fresh runner, tests the installed application, checks its registration and removes it. Native Windows installation, upgrades from Avan, choosing the PDF default interactively, screen rendering and end-user signing verification still need a Windows run. The public signing workflow requires an issuer-backed certificate and publisher approval.

The historical Avan report applies to version 0.8.0 only. See [the archived test record](docs/VERIFICATION-0.8.0.md).
