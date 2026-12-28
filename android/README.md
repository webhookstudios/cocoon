# Cocoon for Android

Cocoon's file converter on a phone: videos, music, pictures and PDFs, converted on the phone itself. Nothing is uploaded.

Version 1.0.0. Released on GitHub as `android-v1.0.0` in the cocoon repository, whose `android/` folder holds this source.

## What it does

- Pick files in the app, or send them from any app's **Share** menu (one or many). Cocoon also shows up under **Open with** for videos, sound, pictures and PDFs.
- Files are grouped by kind (Videos, Music and audio, Pictures, PDFs, Documents, Spreadsheets). Each group gets a **Change to** list and its own options, remembered for next time.
- **Presets** on each group: Smaller file, For sharing, Best quality. They set quality, picture size and the size limit in one tap. Detailed settings fold away under **More settings**, and "Your own settings" shows when they no longer match a preset. A first-time video starts at For sharing (720p, under 25 MB).
- **Trim** videos and sound: the scissors on a file open a two-handle slider with a picture from the start point. Works for every video and sound format (MP4, M4A, MP3, FLAC, WAV, GIF).
- Videos and sound are read where they are, not copied first, so a big video is ready at once and needs no spare room for a copy. Conversions keep going if Cocoon is swiped away.
- **HDR videos** (as many phones record) are turned into standard colors for MP4: on the graphics chip first, then by the phone's decoder, and if neither works the picture is read as standard video, with a note that colors may look flat. The emulator can only do that last step; the first two need a real phone.
- The phone stays awake while files convert (a partial wake lock, released when the round ends, at most 6 hours).
- **Policies** in Settings: privacy, terms, credits and the GPL 2.0, GPL 3.0 and LGPL 3.0 texts (in `app/src/main/assets/`), plus a Source code link.
- `tools/export-source.sh <checkout>` copies this folder into a checkout of the cocoon repository as `android/`, with paths rewritten to the repository's `crates/`.
- **Keep under** for MP4: 10, 25, 50 or 100 MB. The bitrate comes from the video's length, the picture shrinks when it would turn blocky, and there's one smaller second try if the phone's encoder overshoots.
- Each result shows the name it was saved under, its size against the original ("175 MB → 25 MB · 86% smaller"), and opens with a tap (Cocoon leaves itself off that list).
- Pictures are turned the right way up, and location and camera details are left out. PDFs get a first-page thumbnail. A file too big for the free space is refused with a clear message.
- Quality is a three-stop slider: Smallest file, Balanced, Best quality. Videos and pictures can be made smaller (480p, 720p, 1080p and so on). Videos can drop their sound.
- Progress for each file and overall, a notification while Cocoon is out of sight, and **Stop**.
- Results go to **Download › Cocoon**, or a folder you pick in Settings. **Share** (or **Share back** when Cocoon was opened from another app) sends them on. **Open** opens a single result.
- Suite themes from Sedge's `themes.json`, light and dark, screen-reader names and live progress.

### On the phone

| From | To |
|---|---|
| Videos | MP4 (H.264 + AAC, smaller sizes, remove sound), animated GIF (first 30 s), MP3, M4A, FLAC, WAV |
| Music and audio | MP3, M4A, FLAC, WAV |
| Pictures (also HEIC, HEIF, AVIF) | PNG, JPEG, WebP, AVIF, GIF, BMP, TIFF, ICO, PDF (also all in one PDF) |
| PDFs | PNG or JPEG pages, plain text, web page, smaller PDF, one PDF from several |
| Documents (DOCX, ODT, Markdown, text, web) | Plain text, web page |
| Spreadsheets (XLSX, XLS, ODS, CSV) | CSV, XLSX, web page |

### Only in Cocoon on a computer, for now

WebM, MKV and MOV video; OGG and Opus sound; anything to or from presentations; documents and spreadsheets to PDF, DOCX, ODT or ODS; PDF to DOCX or ODT. The app shows these greyed out with that reason, and **What works on a phone** lists them.

## How it is built

- Kotlin + Jetpack Compose (Material 3), compileSdk/targetSdk 36, minSdk 29. Gradle setup copied from `finch-android/`.
- `rust/` is the bridge (`cocoon-mobile`, cdylib). It uses `cocoon-core` from the desktop app's `crates/` folder by path for pictures, PDFs, documents and spreadsheets, so results match the desktop app. Its own code adds MP3 (LAME through `mp3lame-encoder`), FLAC (`flacenc`) and GIF encoding. JNI: `Native.call(method, json)` returns `{"ok":…}` or `{"err":…}`, as in Finch.
- Video and sound use the phone's own decoders and encoders: Media3 Transformer for MP4/M4A, MediaCodec for decoding to PCM, MediaMetadataRetriever for GIF frames. **No FFmpeg is bundled**, so there is no GPL-3.0 or unaligned-library problem. HEIC/HEIF/AVIF pictures are decoded with Android's ImageDecoder before the shared code sees them.
- Licence: GPL-2.0-or-later, the same as cocoon-core. The bundled LAME is LGPL.
- `libcocoon_mobile.so` is linked with `-z max-page-size=16384` (16 KB pages). `zipalign -c -P 16` passes.
- One APK per ABI: arm64 for phones (about 26 MB) and x86_64 for the emulator.

## Building

```bash
./gradlew :app:assembleRelease        # also builds rust/ through rust/build.sh
cd rust && cargo test                 # bridge tests (pictures, PDF, MP3/FLAC, GIF, phone lists)
```

APKs land in `app/build/outputs/apk/release/`.

- Published versions are signed with the webhookstudios Android key, read from `~/.config/webhookstudios/android-release.properties`
  (or the file `ANDROID_RELEASE_KEY` names). It isn't in the project. Android only installs an update signed with the same key, so
  it has to be kept. Without it, a build is signed for trying out, and can't replace a published one.
- Releases are tagged `android-vX.Y.Z` (the desktop app uses `vX.Y.Z`), with version codes 100, 101 and so on for 1.0.0, 1.0.1.
