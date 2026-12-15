# 🐿️ Squirrel PDF — 0.8.1 Preview

**Small software. Big possibilities.**

🌐 **Languages:** [English](en.md) · [فارسی](fa.md) · [简体中文](zh.md) · [हिन्दी](hi.md) · [العربية](ar.md)

[![Download](https://img.shields.io/badge/Download-Windows_x64-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe)

![Rust](https://img.shields.io/badge/Powered_by-Rust-black?logo=rust)
![License](https://img.shields.io/badge/License-MIT-green)
![Version](https://img.shields.io/badge/Version-0.8.1-orange)

---

## 👋 Welcome to Squirrel PDF

Squirrel PDF is a lightweight, free and open-source PDF reader and editor for Windows, developed by **Squirrel-Ware** using Rust.

Our goal is to bring PDF reading, editing, conversion and document management together in a convenient application.

## ✨ Key Features

| Feature | Description |
| --- | --- |
| 📖 PDF Reader | Read and navigate PDF documents. |
| 📝 PDF Editing | Work with and modify PDF documents. |
| 🛠️ Document Tools | Access 39 document tools. |
| 🔍 Offline OCR | Recognize English and Persian text without an internet connection. |
| 🎨 Studio | Optional advanced document tools. |
| 🔄 Conversion | Convert documents using supported formats. |
| 🌍 Multilingual | Multilingual user interface. |
| 💬 Translation | Optional online translation using your own credentials. |
| 🔓 Open Source | Original source code licensed under MIT. |

## 📥 Downloads

| File | Description |
| --- | --- |
| 💻 [Windows x64 Installer](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe) | Main installer — 40.66 MiB |
| 🔐 [SHA256SUMS.txt](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/SHA256SUMS.txt) | File integrity checksums |
| 📦 [Python-bidi Source Bundle](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/python-bidi-0.6.12-source-bundle.zip) | Supplemental dependency source code |

## 🚀 Installation

1. Download the Windows x64 installer.
2. Verify its SHA-256 checksum.
3. Run the installer.
4. Choose whether to install the optional Studio component.
5. Launch Squirrel PDF.

⚠️ This preview is digitally unsigned. Windows may display an unknown publisher warning. Verify the file before running it.

## 🛡️ Security & Improvements

- 🔧 Updated QPDF from 12.4.2 to 12.4.3.
- 🐍 Embedded Python 3.13.17 for Studio.
- 📦 Custom pikepdf 10.18.4 Windows wheel.
- 🔐 SHA-256 verification of the custom wheel.
- 🧹 Removal of obsolete runtime DLLs during upgrades.
- 🧪 Automated installation, upgrade and uninstall tests.
- 🔍 CodeQL static analysis.
- 🤖 Dependabot dependency monitoring.
- ⚙️ Automated Windows CI builds.

Windows CI and functional tests passed. CodeQL reported no open alerts after the browser asset allowlist fix. Dependabot had no open alerts at release time; two non-Windows dependency alerts were dismissed.

The custom pikepdf wheel is built by Squirrel-Ware, not an official upstream wheel. Byte-for-byte reproducibility has not been established.

These results do not guarantee that the application is free of vulnerabilities. Native dependency security and licensing review is not exhaustive.

## ⚙️ Build Information

| Property | Value |
| --- | --- |
| 🏷️ Version | 0.8.1 Preview |
| 📅 Release date | December 15, 2026 |
| 💻 Platform | Windows x64 |
| 🦀 Language | Rust |
| 📦 Installer size | 40.66 MiB |
| 🔨 Build | GitHub Actions #76 |
| 🔗 Source commit | `a60a3ab` |
| 🐍 Python | 3.13.17 |
| 📚 pikepdf | 10.18.4 — Custom wheel |
| 📄 QPDF | 12.4.3 |
| 🔏 Digital signature | Unsigned |
| 📜 Original code license | MIT |

🔗 [View build #76](https://github.com/Squirrel-Ware/squirrel-pdf/actions/runs/49630359206)

## 🔐 File Integrity

**Installer SHA-256:**

`f926fee1a34a4494506ec9839c7122908811ee898278a84c3a2e3228e4eca458`

**Supplemental source bundle SHA-256:**

`90d107e96a193d2b659687103f1fa368757d7847d159e795752a5228c21c2504`

Verify the installer using PowerShell:

`Get-FileHash .\Squirrel-PDF-0.8.1-Setup-x64.exe -Algorithm SHA256`

## 📜 Licensing & Open Source

The original Squirrel PDF source code is licensed under MIT. Third-party components retain their respective licenses.

- 📄 [MIT License](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/LICENSE)
- 📚 [Third-Party Notices](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/THIRD-PARTY-NOTICES.txt)
- 📦 [Source Archives](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/sources)
- ⚖️ [Licensing Information](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/third_party/README.md)
- 🔧 [Custom Wheel Provenance](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/wheels)

The supplemental Python-bidi bundle contains the upstream source distribution, locked Rust dependencies and their license files. Exact correspondence with the distributed upstream wheel has not been independently established.

Users may replace separately installed libraries with compatible modified versions, subject to their respective licenses.

## ⚠️ Preview Notice

This is an early preview release. Some features may contain bugs. Security and stability are not guaranteed. Keep backups of important documents.

## 💬 Feedback & Contributions

- 🐛 [Report a Bug](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 💡 [Suggest a Feature](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 🛡️ [Report a Security Vulnerability](https://github.com/Squirrel-Ware/squirrel-pdf/security)
- 💻 [Explore the Source Code](https://github.com/Squirrel-Ware/squirrel-pdf)
- ⭐ Star the repository if you find the project useful!

---

## 🐿️ Squirrel-Ware

**Small software. Big possibilities.**

Built with Rust. Developed with care.

[🏠 Organization](https://github.com/Squirrel-Ware) · [📦 Releases](https://github.com/Squirrel-Ware/squirrel-pdf/releases) · [↩️ Back to Release](https://github.com/Squirrel-Ware/squirrel-pdf/releases/tag/v0.8.1)

© 2026 Squirrel-Ware
