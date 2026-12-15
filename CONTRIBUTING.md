# Contributing to Squirrel PDF

Search existing issues, then describe one problem per issue. For security concerns use [private reporting](SECURITY.md). Use artificial test documents without personal data.

1. Fork the repository, clone your fork and create a topic branch.
2. Follow [the build guide](README.md#building). The reader is in src/reader.rs and src/reader/, the editor under ui/, optional workers under studio/ and packaging under installer/.
3. Run cargo fmt --check, cargo test --locked and cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings. Run python scripts/check_sources.py. Check the user-visible workflow as well.
4. Include what changed, the tests run and any remaining gaps in a pull request. Never commit secrets, signing material or a real user's PDF.

## Translation contributions

The new language tables in ui/locales.js are a JSON object prefixed with export default and followed by a semicolon. Keep English keys, punctuation, shortcuts and file types intact. Edit translated values only. Keep values plain text, without markup. The reader and editor share these tables. The original Persian pairs are in ui/language.js, the UI modules and native code. Installer translations live in installer/setup.nsi. Adding a language also requires updating the supported lists in src/locale.rs, ui/language.js and studio/browser.py, the direction rules and tests.

Test Ctrl+K, localized tool titles, text direction, the language picker, keyboard navigation and a narrow window. Use TEST_LANGUAGES=1 with tests/ui.py in the documented Linux test environment. UI translations do not install OCR data.

Contribute only work you are entitled to share under the project license. Retain the applicable licenses and notices for third-party code and data.
