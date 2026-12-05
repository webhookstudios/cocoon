# Cocoon

*Part of the Sedge family of webhookstudios apps.*

A file converter for Linux, Windows and Mac. Drop in videos, music, pictures, documents, slides, spreadsheets or PDFs, in any mix, pick what each kind should become, and Cocoon converts them all together on your computer. Nothing is uploaded.

Cocoon 2 is a rebuild in Rust of [Cocoon 1.x](https://github.com/webhookstudios/cocoon/tree/v1.0.0) (Python and GTK, Linux only). It reads the same settings file, so your last formats and options carry over.

## Download

| System | File |
| --- | --- |
| Windows 10 and 11 (64-bit) | `Cocoon-<version>-windows-setup.exe`, or the portable `.zip` |
| macOS (Apple and Intel) | `Cocoon-<version>-macos-universal.dmg` |
| Linux (Ubuntu 22.04 or newer, and others using .deb) | `cocoon_<version>_amd64.deb` |

The Windows and Mac downloads include FFmpeg, so video and sound work straight away. On Linux the package brings in your system's FFmpeg. The Mac app isn't notarized yet, so the first time, right-click it and choose **Open**.

## What it converts

| From | To |
| --- | --- |
| **Videos** (MP4, MKV, WebM, MOV, AVI, WMV, FLV, MPEG, TS, 3GP, OGV…) | MP4, WebM, MKV, MOV, animated GIF, or just the sound as MP3, M4A, OGG, Opus, FLAC or WAV |
| **Music and audio** (MP3, M4A, AAC, FLAC, OGG, Opus, WAV, WMA, AIFF, APE…) | MP3, M4A, OGG, Opus, FLAC, WAV |
| **Pictures** (PNG, JPEG, WebP, HEIC, AVIF, JPEG XL, GIF, BMP, TIFF, ICO, SVG, TGA, QOI…) | PNG, JPEG, WebP, AVIF, GIF, BMP, TIFF, ICO, PDF |
| **Documents** (DOCX, DOC, ODT, RTF, TXT, HTML, EPUB, Markdown…) | PDF, DOCX, ODT, RTF, plain text, HTML, EPUB |
| **Slides** (PPTX, PPT, ODP…) | PDF, PPTX, ODP, or one PNG or JPEG per slide |
| **Spreadsheets** (XLSX, XLS, ODS, CSV…) | XLSX, ODS, CSV, PDF, HTML |
| **PDFs** | One PNG or JPEG per page, plain text, DOCX, ODT, HTML, a smaller PDF, or one PDF from several |

## How it works

- **Drop or pick files.** Folders work too (the files directly inside). Files Cocoon can't convert are left out, and it tells you which.
- **One format per kind.** Each kind of file gets its own group with a format menu. Cocoon remembers your last choice.
- **Options** (the sliders button beside the format): quality, picture size, removing the sound from a video, GIF width and frame rate, page ranges like `1-3, 5`, and how detailed page pictures are.
- **Combine into one PDF.** Pictures, documents, slides or spreadsheets going to PDF can be joined into one file.
- **Convert** (Ctrl+Enter, ⌘Enter on a Mac) runs two at a time, with progress on each file. Stop (Esc) cancels what's left and removes anything half-written.
- **Results** go next to the originals, or into a folder you choose. An existing file is never overwritten: the new one gets a number, like `Logo (2).png`.
- **From your file manager.** Linux: **Convert To** in the right-click menu of Files (needs `python3-nautilus`). Windows: **Convert with Cocoon** in the right-click menu (an installer option). Mac: **Open With › Cocoon**, or drop files on its Dock icon. Cocoon keeps to one window: files opened later join the list.
- **From a terminal:** `cocoon --to mp3 --now *.mkv`, or `cocoon FILE...` to open them.

## What does the work

- **Video and sound:** FFmpeg. It comes inside the Windows and Mac downloads; on Linux it is the system's (`ffmpeg`, installed with the package). HEIC and AVIF pictures are read through FFmpeg too.
- **Pictures:** Rust libraries: `image`, libwebp, rav1e (AVIF), resvg (SVG), jxl-oxide (JPEG XL). Saved pictures don't keep camera details such as location.
- **PDFs:** Rust libraries: hayro draws pages, lopdf reads text, joins files and makes smaller PDFs (by recompressing the pictures inside).
- **Documents, slides and spreadsheets:** LibreOffice, if it is installed, run in the background with its own settings. Without it, Cocoon still turns spreadsheets into CSV, XLSX and web pages, and documents (DOCX, ODT, Markdown, HTML, text) into plain text and web pages; the rest says it needs LibreOffice, with a link to get it.

## Build

Needs Rust (stable). On Linux also `libxkbcommon-dev` and `libwayland-dev`.

```sh
cargo run -p cocoon                  # run it
./build-deb.sh                       # dist/cocoon_<version>_<arch>.deb
```

Windows and Mac installers are made by `.github/workflows/installers.yml` (`gh workflow run installers.yml`); a `v*` tag also publishes a release when every system passes. `packaging/macos/build.sh` makes the Mac app by hand.

## Tests

```sh
cargo test                                        # everything
cargo test -p cocoon-core --test engines -- --nocapture
COCOON_KEEP=/tmp/out cargo test -p cocoon-core --test engines   # keep the files
cocoon --self-check                               # an installed copy can convert
```

The engine test makes one small file of every kind and converts it to every format, checking each result by its real file type. Parts needing FFmpeg or LibreOffice are skipped when those aren't installed.

For screenshots: `COCOON_PROFILE_DIR=/tmp/p COCOON_SHOT=shot.png cocoon FILES...` saves a picture of the window and quits (`COCOON_SHOT_DIALOG=about|legal|shortcuts` opens one first).

## Layout

- `crates/cocoon-core` — formats, settings, the job runner, the engines (`engines/`), one-window handover. No window code.
- `crates/sedge-kit` — the shared Sedge look for egui apps (themes, fonts, icons, the theme picker), the same as Finch's.
- `app` — the window (`app.rs`), Legal & privacy (`legal.rs`), `--self-check` (`check.rs`), Finder opens (`mac_open.rs`).
- `packaging` — icons, Linux desktop file and Files extension, Windows installer, Mac app script.

## License

GPL-2.0-or-later. The built-in Young Serif and Public Sans fonts are under the SIL Open Font License (see `crates/sedge-kit/assets`). FFmpeg, bundled on Windows and Mac, is GPL; see the licenses folder beside the program.
