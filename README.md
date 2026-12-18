# Lucent Raw

A RAW photo organiser and editor for Windows that works offline: no account, no cloud, no subscription. Your photos and your catalog stay on your own computer, and your original files are never changed.

**Status: in testing.** Tester builds are on the [Releases page](https://github.com/Bennett-ttenneb/lucent-raw/releases). The installer is not code-signed yet, so Windows will show a warning.

![Library: grid of photos with folders, keywords and ratings](docs/img/library.png)

![Develop: presets, masks and tone controls beside the photo](docs/img/develop.png)

<sub>Screenshots use placeholder colour tiles in place of photos.</sub>

## What it does

- **Library**: import, stars, flags, colour labels, keywords, collections
- **Develop**: non-destructive editing of RAW and other photos, with masks and spot removal
- **Retouch**, **Book** and **Export**
- Built-in models for subject, sky, depth and face-aware tools, all running on your computer

The full list is in the [user guide](docs/user-guide.md), including what is not built yet.

## What computer you need

A 2015 laptop (Core i7-6700HQ, 4 cores, 32 GB) runs it well, and that is the only machine it has been timed on. As a guide: **minimum** 4 cores and 8 GB of memory (an estimate, untried), **recommended** 6 cores, 16 GB and an SSD, **for big files** (45 megapixels and up, 16-bit export, the AI tools) 8 or more cores and 32 GB. The AI tools run on the processor, so a graphics card makes no difference. The full table and the measured times are in the [user guide](docs/user-guide.md#what-computer-you-need).

## How it is made

Tauri 2, a Rust core (`app/src-tauri/src`), React and TypeScript for the window, and a SQLite catalog. See the [developer guide](docs/developer-guide.md) and [testing notes](docs/TESTING.md).

## Building

```bash
cd app
npm ci
npx tauri build --bundles nsis
```

Some model files are not in this repository, and the program will not compile without them. See [MODELS-NOT-INCLUDED.md](MODELS-NOT-INCLUDED.md).

## Documents

- [User guide](docs/user-guide.md)
- [Privacy policy](docs/privacy-policy.md) and [terms](docs/terms-and-conditions.md)
- [Security policy](SECURITY.md)
- [Third-party material](THIRD_PARTY.md) and [licences](licences/)

## Licence

Copyright © 2026 BBotnics Industries. All rights reserved. The source is published to be read; no licence to reuse it is granted. Third-party parts keep their own licences.

Adobe, Lightroom, Camera Raw and DNG are trademarks of Adobe Inc., and Capture One is a trademark of Capture One A/S. Camera and lens makers' names belong to their owners. They are used only to say which files and presets Lucent Raw can read. Lucent Raw is not made by, affiliated with or endorsed by any of them.
