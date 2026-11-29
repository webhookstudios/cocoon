# Cocoon

*Part of the Sedge family of webhookstudios apps.*

A file converter for Linux. Drop in videos, music, pictures, documents, slides, spreadsheets or PDFs, in any mix, pick what each kind should become, and Cocoon converts them all together on your computer. Nothing is uploaded.

![Files of every kind, each kind with its own format](docs/screenshots/list.png)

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
- **One format per kind.** Each kind of file gets its own group with a format menu. Cocoon remembers your last choice for next time.
- **Options** (the button beside the format): quality, picture size, removing the sound from a video, GIF width and frame rate, page ranges like `1-3, 5`, and how detailed page pictures are.
- **Combine into one PDF.** Pictures, documents, slides or spreadsheets going to PDF can be joined into one file.
- **Convert** (Ctrl+Enter) runs in the background, two at a time, with progress on each file. Stop (Esc) cancels what's left and removes anything half-written.
- **Results** go next to the originals, or into a folder you choose (the folder button). An existing file is never overwritten: the new one gets a number, like `Logo (2).png`. Each finished file has buttons to open it or show it in its folder.
- **Right-click in Files.** Select files and choose **Convert To** for the usual formats, which converts straight away, or **Other Formats and Options…** to open them in Cocoon.
- **Open with.** Cocoon shows up in the Open With list for the file types it reads.
- **From a terminal:** `cocoon --to mp3 --now *.mkv`, or just `cocoon FILE...` to open them.

![Options for a format](docs/screenshots/options.png)

![Finished, with buttons to open each result](docs/screenshots/done.png)

## What does the work

Cocoon uses tools that come with Ubuntu, so nothing is downloaded while it runs:

- **Video and audio:** GStreamer. H.264 video (MP4, MOV, MKV) needs `gstreamer1.0-plugins-ugly` (or `-bad` for OpenH264), and AAC sound (MP4, MOV, M4A) needs `gstreamer1.0-libav` or `-bad`. WebM, OGG, Opus, FLAC, WAV and MP3 work with the base and good plugins.
- **Pictures:** Pillow, plus GdkPixbuf for HEIC, AVIF, JPEG XL and SVG. Saving AVIF needs `heif-gdk-pixbuf` and `libheif-plugin-aomenc`.
- **Documents, slides and spreadsheets:** LibreOffice, run in the background with its own settings so it never disturbs a LibreOffice window you have open. Without LibreOffice these files can't be converted; Cocoon says so in the file's row and in About.
- **PDFs:** poppler's tools (`poppler-utils`), and Ghostscript for smaller PDFs.

Pictures are saved without their camera details (location, camera model). A PDF turned into DOCX or ODT keeps the text and layout as LibreOffice reads it, which is good for text but not always for complex pages.

## Install

**The package** needs GNOME 49 or newer (libadwaita 1.8), such as Ubuntu 25.10 or 26.04. It has been tested on Ubuntu 26.04 with GNOME 50.

```sh
sudo apt install ./cocoon_1.0.0_all.deb
nautilus -q   # once, so Files shows Convert To
```

Its recommended packages (LibreOffice, Ghostscript, the GStreamer plugins and the picture loaders) are installed with it unless you turn recommends off.

**From this folder, for you only:** `./install.sh` adds the `cocoon` command, an apps-menu entry and the Files menu, running straight from here. `./uninstall.sh` removes them.

**Build the package:** `./build-deb.sh` writes `dist/cocoon_<version>_all.deb`.

## Tests

```sh
python3 tests/make_samples.py /tmp/samples   # one small file of every kind
python3 tests/engines.py /tmp/samples        # every format for every sample, checked by real file type
python3 tests/ui.py /tmp/samples [shots]     # drives the real window
```

Both test scripts work in throwaway folders and never touch the samples or your settings.

## License

GPL-2.0-or-later. The bundled Young Serif and Public Sans fonts are under the SIL Open Font License (see `cocoon/sedge/fonts`).
