# Data and privacy

The native reader keeps session state, paths, bookmarks, preferences and recent items in the current Windows profile under %LOCALAPPDATA%/SquirrelPDF. The editor uses a WebView2 profile for preferences and draft recovery. Drafts can contain document content. Close private files and remove unneeded drafts and history before sharing a device. Uninstalling the program leaves profile data behind.

PDF rendering and English/Persian OCR use local assets. The seven new interface translations are static text. They do not download a model and do not send page text to a translation service.

The optional online page translation command sends the selected text to Microsoft Azure when the user explicitly chooses it and supplies credentials. Never submit sensitive documents without permission. Keep API keys, certificate passwords, recovery files and browser session URLs out of issues and logs.

Optional Studio runs local worker processes. Its browser editor uses a temporary loopback web server and the user's browser. Other software, Windows services and browser extensions can have their own network or storage behavior. The browser editor and embedded editor use separate storage.

## 0.9 storage

All distributions use the current user's %LOCALAPPDATA%\SquirrelPDF directory. Version 0.9.0 uses a new profile and editor origin; automatic migration of older profile data is not provided. reading.sqlite stores paths, pages, marks, zoom, fit and rotation. Clearing the recent list leaves this database intact. reader.json may also include tabs, paths and favorites. Additional windows use a temporary session file. Explorer handoff briefly stores requested paths in a local inbox. An interrupted exit may leave session or inbox records. WebView2 stores its profile and drafts under WebView. Closing all windows and removing the profile deletes settings, bookmarks and any local recovery drafts as well. Export needed copies before doing so.

The Updates button opens the public GitHub releases page through Windows. No background updater is installed. Settings JSON contains seven booleans and a format version. Search across PDFs reads the selected files locally.
