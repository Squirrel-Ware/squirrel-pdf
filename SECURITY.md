# Security reports

Use **Security → Report a vulnerability** in this repository for private reports. If the private form is unavailable, ask the maintainer to enable private reporting in a public issue without describing the vulnerability. Do not post private documents, credentials, signing keys or full crash dumps.

Include the version, Windows build, component, potential impact and minimal steps using an artificial document. Current development targets the newest preview. Older previews do not have a guaranteed support window.

## Scope

The reader, WebView2 bridge, local browser session, document conversion workers and installer are in scope. A PDF may be untrusted. Keep Windows and WebView2 updated. A visual mask or crop alone does not establish that sensitive content is irrecoverable. Treat drafts, history, browser session URLs and exported text as sensitive.

A release checksum can detect differences from the published bytes. Verify the source of the checksum separately. The preview installer has no verified Authenticode publisher.
