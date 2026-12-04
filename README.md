<p align="center">
  <img src="crates/app/icons/128x128@2x.png" width="128" height="128" alt="Lapsewright icon">
</p>

<h1 align="center">Lapsewright</h1>

<p align="center">
  Turn a folder of photos into a timelapse video. No ffmpeg commands to type.
</p>

<p align="center">
  <a href="https://github.com/diopterme/lapsewright/releases/latest"><img src="https://img.shields.io/github/v/release/diopterme/lapsewright" alt="Latest release"></a>
  <a href="https://github.com/diopterme/lapsewright/releases"><img src="https://img.shields.io/github/downloads/diopterme/lapsewright/total" alt="Downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/diopterme/lapsewright" alt="License: GPL-3.0"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows-lightgrey" alt="Platform: macOS | Windows">
</p>

<p align="center">
  English | <a href="README.ko.md">한국어</a>
</p>

<p align="center">
  <a href="https://github.com/diopterme/lapsewright/releases/latest"><img src="https://img.shields.io/badge/Download-macOS%20(Apple%20Silicon)-1f2328?style=for-the-badge" alt="Download for macOS (Apple Silicon)"></a>
  <a href="https://github.com/diopterme/lapsewright/releases/latest"><img src="https://img.shields.io/badge/Download-Windows%2010%2F11-0078d4?style=for-the-badge" alt="Download for Windows 10/11"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/readme/en-folder-dark.jpg">
    <img src="docs/readme/en-folder-light.jpg" width="800" alt="The Lapsewright window with a photo folder open: a preview on the left, video settings on the right">
  </picture>
</p>

## How to use

| 1. Drop a folder | 2. Pick the settings | 3. Start |
| :---: | :---: | :---: |
| <img src="docs/readme/en-empty-dark.jpg" alt="Start screen with recent folders"> | <img src="docs/readme/en-folder-dark.jpg" alt="A folder open with its settings"> | <img src="docs/readme/en-queue-dark.jpg" alt="Two videos in the queue"> |
| Drop a folder of photos on the window. | Choose the codec, size and frame rate. Drag the frame in the preview to choose what to crop. | Add more folders to the queue. You get a notification when each one is done. |

## Example

<p align="center">
  <img src="docs/readme/sunrise.gif" width="640" alt="Timelapse of fog rising over a hill at sunrise">
  <br>
  Sunrise fog at Gwanchangri Hill, Bonghwa. 450 photos, 15 seconds.
</p>

## Features

- Reads JPG, PNG, JPEG XL and TIFF photos (16-bit TIFF too). A folder must hold one format.
- Makes H.264, HEVC or ProRes video in SDR, HLG or HDR (PQ).
- Lets you set the size, frame rate, quality and motion blur.
- Can make H.264 and HEVC on the video chip: any Apple silicon Mac, or an NVIDIA graphics card on Windows. 4K HDR HEVC is about 9 times faster on an M1.
- Copies the date, camera, lens, location and copyright from the photos into the video.
- Converts several folders one after another and sends a notification when each one is done (macOS).
- Shows Korean or English, following the system language.

## Installation

Download the latest version from [Releases](https://github.com/diopterme/lapsewright/releases/latest). ffmpeg is built in.

| Platform | File | Notes |
| --- | --- | --- |
| macOS (Apple Silicon) | `Lapsewright_<version>_aarch64.dmg` | Open it and drag Lapsewright to Applications. Apple has signed and notarized it. |
| Windows 10/11 (64-bit) | `Lapsewright_<version>_x64-setup.exe` | It is not signed. If "Windows protected your PC" appears, click **More info**, then **Run anyway**. |

## Privacy

Lapsewright works offline. The only network request is the place search. It sends the place name you type to [OpenStreetMap Nominatim](https://nominatim.openstreetmap.org).

## Support

Lapsewright is free. If it saves you time, you can [sponsor it on GitHub](https://github.com/sponsors/diopterme).

## License

Lapsewright is free software under the [GNU General Public License v3.0 or later](LICENSE).

The apps include [FFmpeg](https://ffmpeg.org) (GPLv3 build) and the libraries it uses, each under its own license.
Their notices are inside the app (`Lapsewright.app/Contents/Resources/licenses` on macOS, the `licenses` folder next to `Lapsewright.exe` on Windows).
Their source code is on the [Releases](https://github.com/diopterme/lapsewright/releases) page next to each version.

<details>
<summary><b>Building from source</b> and the command line</summary>

### Requirements

- [Rust](https://rustup.rs) (edition 2024)
- [Node.js](https://nodejs.org) 22
- Tauri CLI 2: `cargo install tauri-cli --version "^2"`
- ffmpeg 9.0 or newer (on macOS: `brew install ffmpeg-full`)

### Run

```sh
(cd crates/app/ui && npm install)
(cd crates/app && LAPSEWRIGHT_FFMPEG=/opt/homebrew/bin/ffmpeg cargo tauri dev)
```

During development the app uses the ffmpeg given in `LAPSEWRIGHT_FFMPEG`.

### Test

```sh
cargo test --workspace
(cd crates/app/ui && npm run check && node --test src/lib/)
```

### Package

Both platforms build FFmpeg from source with `crates/app/package/ffmpeg.py`. It turns on only the libraries the app uses, which are x264, x265, libjxl and zimg.

On macOS, run `brew install pkgconf x264 x265 jpeg-xl zimg`, then `python3 crates/app/package/mac.py` to build the `.dmg`. The script puts FFmpeg, those Homebrew libraries and their license notices into the app, then signs and notarizes it.
`python3 crates/app/package/licenses.py` collects the source code of those parts for the release page.

On Windows, open an [MSYS2](https://www.msys2.org) UCRT64 shell and run `python crates/app/package/windows.py`. The MSYS2 packages it needs are listed at the top of the file. It copies FFmpeg, its DLLs and license notices into `crates/app/ffmpeg/` and collects their source code.
Then run `cargo tauri build` in `crates/app`.

### Command line

`crates/cli` runs the same engine without the window:

```sh
cargo build -p lapsewright-cli
target/debug/lapsewright --ffmpeg /opt/homebrew/bin/ffmpeg convert <photo folder>
target/debug/lapsewright --help
```

</details>

---

<p align="center">
  Sorting my photos has been on tomorrow's list for three years. So I made this.<br>
  Made after work by <a href="https://www.diopter.me">diopter.me</a><br>
  <a href="https://www.diopter.me">Website</a> · <a href="https://www.youtube.com/@diopterme">YouTube</a> · <a href="https://www.instagram.com/diopter.me">Instagram</a>
</p>
