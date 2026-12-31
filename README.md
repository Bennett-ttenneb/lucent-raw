<p align="center">
  <img src="docs/img/hero.png" alt="Lucent Raw: shape light, define vision. The Develop screen with a landscape open." width="100%">
</p>

<p align="center">
  <a href="https://github.com/Bennett-ttenneb/lucent-raw/releases"><img src="https://img.shields.io/github/v/release/Bennett-ttenneb/lucent-raw?include_prereleases&label=release&color=8496FF&labelColor=080D12" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-8496FF?labelColor=080D12" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Linux-AppImage%20%7C%20deb-8496FF?labelColor=080D12" alt="Linux: AppImage and deb">
  <img src="https://img.shields.io/badge/price-free-8496FF?labelColor=080D12" alt="Free">
</p>

<p align="center">
  A free RAW photo organiser and editor that works offline.<br>
  No account, no cloud, no subscription. Your original files are never changed.
</p>

<h3 align="center">
  <a href="https://github.com/Bennett-ttenneb/lucent-raw/releases">Download</a> &nbsp;·&nbsp;
  <a href="https://bennett-ttenneb.github.io/lucent-raw/">Website</a> &nbsp;·&nbsp;
  <a href="docs/user-guide.md">User guide</a> &nbsp;·&nbsp;
  <a href="https://github.com/Bennett-ttenneb/lucent-raw/issues">Report a problem</a>
</h3>

> [!NOTE]
> **This is a beta.** Keep a backup of anything you cannot replace. The Windows installer is not code-signed yet, so Windows will show a warning: choose **More info**, then **Run anyway**. The Linux builds have been tested far less than the Windows one.

## A look round

<table>
  <tr>
    <td width="50%"><img src="docs/img/library.png" alt="The Library: a grid of landscapes with ratings, folders and keywords"></td>
    <td width="50%"><img src="docs/img/develop.png" alt="Develop: a landscape with tone sliders, presets and the histogram"></td>
  </tr>
  <tr>
    <td><b>Library.</b> Import, rate, flag, label and find your photos. Cull blurry shots and near-identical ones.</td>
    <td><b>Develop.</b> Tone, colour, curves, crop and presets. Every edit can be undone.</td>
  </tr>
  <tr>
    <td><img src="docs/img/masks.png" alt="A mask shown in red over part of a landscape"></td>
    <td><img src="docs/img/relight.png" alt="Relight: a virtual light placed in a landscape"></td>
  </tr>
  <tr>
    <td><b>Masks.</b> Change one part of the picture: subject, sky, brush, gradients and more.</td>
    <td><b>Relight.</b> Add lights after the shot, and set how far back they sit.</td>
  </tr>
</table>

<sub>The landscapes in these screenshots are computer-drawn, not photographs.</sub>

## What it does

| | |
| --- | --- |
| **Organise** | Stars, flags, colour labels, keywords, collections, smart collections, several catalogs, backups |
| **Edit** | RAW and other photos, masks, spot removal, painting distractions away, `.cube` looks, Lightroom presets |
| **Retouch** | Skin, teeth and eyes, with faces found for you |
| **Light** | Relight with depth, and lens blur |
| **Merge** | HDR, panorama and focus stacking |
| **Finish** | Export to JPEG, PNG and 16-bit TIFF, print, and lay out photo books as PDF |

The subject, sky, depth and face tools use small models that run on your own computer. The full list, including what is not built yet, is in the [user guide](docs/user-guide.md).

## What computer you need

| | Minimum (an estimate, not tried) | Recommended | Big files and AI tools |
| --- | --- | --- | --- |
| **Processor** | 4 cores | 6 cores | 8 cores or more |
| **Memory** | 8 GB | 16 GB | 32 GB |
| **Disk** | SSD | SSD | Fast SSD (NVMe) |

It has only been timed on one machine, a 2015 laptop (Core i7-6700HQ, 4 cores, 32 GB), and it runs well there. The AI tools use the processor, so a graphics card makes no difference. The measured times are in the [user guide](docs/user-guide.md#what-computer-you-need).

## For developers

Tauri 2, a Rust core (`app/src-tauri/src`), React and TypeScript for the window, and a SQLite catalog. See the [developer guide](docs/developer-guide.md) and the [testing notes](docs/TESTING.md).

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
