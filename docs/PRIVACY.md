# Data and privacy

The native reader keeps session state, paths, bookmarks, preferences and recent items in the current Windows profile under %LOCALAPPDATA%/AvanPDF. The editor uses a WebView2 profile for preferences and draft recovery. Drafts can contain document content. Close private files and remove unneeded drafts and history before sharing a device. Uninstalling the program leaves profile data behind.

PDF rendering and English/Persian OCR use local assets. The seven new interface translations are static text. They do not download a model and do not send page text to a translation service.

The optional online page translation command sends the selected text to Microsoft Azure when the user explicitly chooses it and supplies credentials. Never submit sensitive documents without permission. Keep API keys, certificate passwords, recovery files and browser session URLs out of issues and logs.

Optional Studio runs local worker processes. Its browser editor uses a temporary loopback web server and the user's browser. Other software, Windows services and browser extensions can have their own network or storage behavior. The browser editor and embedded editor use separate storage.
