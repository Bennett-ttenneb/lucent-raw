# Security Policy

## Supported versions

Lucent Raw is in testing. Only the newest tester build (0.1.0-betaN) gets fixes; older tester builds do not. Please update to the newest build before reporting.

## Reporting a problem

Email bbotnicsindustries@gmail.com with:

- the build number (Preferences > About, or the installer's file name),
- what you did and what happened,
- a file that shows the problem, if you can share one.

Please do not post security problems in public. Do not send your photos unless asked.

## How the program protects you

- **Nothing is uploaded.** The only network use is the check for a newer version and, when you ask for it, the download of that version, both from GitHub over an encrypted connection. The download is checked for its size and SHA-256 against what GitHub published, and checked again just before it is started.
- **The window can only reach the program's own commands.** There is no file, shell or web access given to the page; it has a strict content security policy (no inline scripts, no outside connections, no plug-ins, no frames).
- **Files from other people are not trusted.** Presets, `.cube` looks, XMP files and camera profiles are size-limited and checked before use. A catalog sent to you is read with its own scripts switched off, and a photo in it whose name or folder would lead outside its own folder, or whose file is not a picture, is left out when you import it. "Open in editor" only opens pictures.
- **The AI assistant connection is off by default**, listens only on your own computer, needs its secret token, and cannot send pictures to a network share.
- **Your original photos are never changed.** Edits live in the catalog; sidecar files are written only when you ask.

## What this cannot do

A program on your own computer cannot be made tamper-proof against you, an administrator, or malware that already runs as you: such a person can replace the installed files. The aim here is that no photo, preset, catalog or web page can make the program do something you did not ask for, and that an update you install is the one that was published. The Windows installer is **not code-signed yet**, so Windows may warn about an unknown publisher. If you want to be sure of a download, compare its SHA-256 with the one GitHub shows on the release page.

## Known open items

- The installer is not code-signed (a certificate costs money and needs a business identity).
- The update check trusts GitHub for the SHA-256; a signature made with a key only the maker holds would be stronger and is planned.
- One third-party maths library used by the licence code (`curve25519-dalek`) has a reported fault in an optional CPU path that this program does not turn on; it needs a major version change that has not been made yet.
