# Third-party materials

The MIT license at the repository root applies to original Squirrel PDF code. Other components retain their own copyright and terms. See [the notices](../THIRD-PARTY-NOTICES.txt), [Studio lock file](../installer/requirements-win.lock), [font notices](../studio/FONT-NOTICES.txt) and the license files within ui/. Some vendor assets are generated or minified. npm names and versions of the rendering and OCR dependencies appear in the notices. The reader also uses Windows APIs and the editor requires WebView2.

The optional Studio package installs separate libraries under Studio/packages. Python package metadata, licenses and bundled dependency notices ship with those files. In particular python-bidi includes LGPLv3 text, while pikepdf and certifi carry MPL 2.0 terms. Preserve the package license files. Users may replace the separate libraries with compatible modified versions. Nothing in Squirrel PDF restricts lawful debugging of those changes. This software is based in part on the work of the Independent JPEG Group.

## Source distributions

The archives in sources/ are unmodified PyPI source distributions corresponding to the three pinned packages below. Verify them with python scripts/check_sources.py. Keep them accessible with the installer and source release. Retain the package versions and hashes for every published binary. A source distribution is not a guarantee of byte-identical third-party wheel reproduction. Audit transitive, native and vendored components before redistributing a changed build.

| Package | Version | Upstream source |
| --- | --- | --- |
| python-bidi | 0.6.12 | [python_bidi-0.6.12.tar.gz](https://files.pythonhosted.org/packages/3d/9d/b7ede7e25102f9e52c6cd5ffcd660eea659c2584001df84a352c76f62d74/python_bidi-0.6.12.tar.gz) |
| certifi | 2026.11.20 | [certifi-2026.11.20.tar.gz](https://files.pythonhosted.org/packages/51/33/4cd27639502f010084bcef7a2036391dd637439901341ce1a530f36f6e51/certifi-2026.11.20.tar.gz) |
| pikepdf | 10.18.4 | [pikepdf-10.18.4.tar.gz](https://files.pythonhosted.org/packages/07/49/7956d9efa9eba169257e507abdaa2822fcc0c81348a52bc06a576eb808b3/pikepdf-10.18.4.tar.gz) |
