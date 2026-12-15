# 🐿️ Squirrel PDF — 0.8.1 预览版

**小巧的软件，无限的可能。**

🌐 **选择语言：** [English](en.md) · [فارسی](fa.md) · [简体中文](zh.md) · [हिन्दी](hi.md) · [العربية](ar.md)

[![Download](https://img.shields.io/badge/Download-Windows_x64-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe)

![Rust](https://img.shields.io/badge/Powered_by-Rust-black?logo=rust)
![License](https://img.shields.io/badge/License-MIT-green)
![Version](https://img.shields.io/badge/Version-0.8.1-orange)

---

## 👋 欢迎使用 Squirrel PDF

Squirrel PDF 是一款由 **Squirrel-Ware** 使用 Rust 开发的轻量级、免费且开源的 Windows PDF 阅读和编辑软件。

我们的目标是在一个便捷的应用程序中整合 PDF 阅读、编辑、转换和文档管理功能。

## ✨ 主要功能

| 功能 | 说明 |
| --- | --- |
| 📖 PDF 阅读 | 阅读和浏览 PDF 文档。 |
| 📝 PDF 编辑 | 处理和修改 PDF 文档。 |
| 🛠️ 文档工具 | 提供 39 种文档工具。 |
| 🔍 离线 OCR | 无需联网即可识别英语和波斯语文本。 |
| 🎨 Studio | 可选的高级文档工具。 |
| 🔄 文件转换 | 支持多种文档格式的转换。 |
| 🌍 多语言 | 支持多语言用户界面。 |
| 💬 在线翻译 | 使用用户自有凭据的可选在线翻译。 |
| 🔓 开源 | 原始源代码采用 MIT 许可证。 |

## 📥 下载

| 文件 | 说明 |
| --- | --- |
| 💻 [Windows x64 安装程序](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe) | 主安装程序 — 40.66 MiB |
| 🔐 [SHA256SUMS.txt](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/SHA256SUMS.txt) | 文件完整性校验值 |
| 📦 [Python-bidi 源代码包](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/python-bidi-0.6.12-source-bundle.zip) | 补充依赖项源代码 |

## 🚀 安装指南

1. 下载 Windows x64 安装程序。
2. 验证文件的 SHA-256 校验值。
3. 运行安装程序。
4. 根据需要选择安装可选的 Studio 组件。
5. 启动 Squirrel PDF。

⚠️ 此预览版未进行数字签名，Windows 可能显示未知发布者警告。运行前请验证文件完整性。

## 🛡️ 安全性与改进

- 🔧 QPDF 从 12.4.2 更新至 12.4.3。
- 🐍 Studio 内置 Python 3.13.17。
- 📦 自定义 pikepdf 10.18.4 Windows wheel。
- 🔐 自定义 wheel 的 SHA-256 验证。
- 🧹 升级时删除过时的运行库 DLL。
- 🧪 自动化安装、升级和卸载测试。
- 🔍 CodeQL 静态代码分析。
- 🤖 Dependabot 依赖项监控。
- ⚙️ Windows CI 自动构建。

Windows CI 和功能测试均已通过。修复浏览器资源允许列表后，CodeQL 没有未解决的警报。发布时 Dependabot 没有未解决的警报；两项非 Windows 依赖项警报已被关闭。

自定义 pikepdf wheel 由 Squirrel-Ware 构建，并非上游官方 wheel。尚未确认其逐字节可复现性。

这些结果并不保证软件不存在安全漏洞。原生依赖项的安全性和许可证审查尚不全面。

## ⚙️ 构建信息

| 项目 | 信息 |
| --- | --- |
| 🏷️ 版本 | 0.8.1 Preview |
| 📅 发布日期 | 2026 年 12 月 15 日 |
| 💻 平台 | Windows x64 |
| 🦀 开发语言 | Rust |
| 📦 安装包大小 | 40.66 MiB |
| 🔨 构建编号 | GitHub Actions #76 |
| 🔗 源代码提交 | `a60a3ab` |
| 🐍 Python | 3.13.17 |
| 📚 pikepdf | 10.18.4 — 自定义 wheel |
| 📄 QPDF | 12.4.3 |
| 🔏 数字签名 | 未签名 |
| 📜 原始代码许可证 | MIT |

🔗 [查看构建 #76](https://github.com/Squirrel-Ware/squirrel-pdf/actions/runs/49630359206)

## 🔐 文件完整性

**安装程序 SHA-256：**

`f926fee1a34a4494506ec9839c7122908811ee898278a84c3a2e3228e4eca458`

**补充源代码包 SHA-256：**

`90d107e96a193d2b659687103f1fa368757d7847d159e795752a5228c21c2504`

使用 PowerShell 验证安装程序：

`Get-FileHash .\Squirrel-PDF-0.8.1-Setup-x64.exe -Algorithm SHA256`

## 📜 开源与许可证

Squirrel PDF 的原始源代码采用 MIT 许可证。第三方组件保留各自的许可证。

- 📄 [MIT 许可证](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/LICENSE)
- 📚 [第三方许可证声明](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/THIRD-PARTY-NOTICES.txt)
- 📦 [第三方源代码](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/sources)
- ⚖️ [许可证信息](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/third_party/README.md)
- 🔧 [自定义 wheel 来源信息](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/wheels)

Python-bidi 补充源代码包包含上游源代码、锁定版本的 Rust 依赖项及其许可证文件。尚未独立确认其与所分发的上游 wheel 完全对应。

用户可以根据相应许可证，将单独安装的库替换为兼容的修改版本。

## ⚠️ 预览版说明

这是早期预览版本，部分功能可能存在错误。软件的安全性和稳定性无法得到完全保证。请备份重要文档。

## 💬 反馈与贡献

- 🐛 [报告问题](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 💡 [提出功能建议](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 🛡️ [报告安全漏洞](https://github.com/Squirrel-Ware/squirrel-pdf/security)
- 💻 [查看源代码](https://github.com/Squirrel-Ware/squirrel-pdf)
- ⭐ 如果您喜欢本项目，欢迎为仓库点亮 Star！

---

## 🐿️ Squirrel-Ware

**小巧的软件，无限的可能。**

使用 Rust 构建，用心开发。

[🏠 官方主页](https://github.com/Squirrel-Ware) · [📦 发布版本](https://github.com/Squirrel-Ware/squirrel-pdf/releases) · [↩️ 返回发布页面](https://github.com/Squirrel-Ware/squirrel-pdf/releases/tag/v0.8.1)

© 2026 Squirrel-Ware
