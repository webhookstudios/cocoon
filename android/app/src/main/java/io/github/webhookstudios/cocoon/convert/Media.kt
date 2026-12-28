package io.github.webhookstudios.cocoon.convert

import android.content.Context
import android.graphics.Bitmap
import android.media.AudioFormat
import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.os.Handler
import android.os.Looper
import androidx.media3.common.Effect
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import androidx.media3.effect.Presentation
import androidx.media3.transformer.AudioEncoderSettings
import androidx.media3.transformer.Composition
import androidx.media3.transformer.DefaultEncoderFactory
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.EditedMediaItemSequence
import androidx.media3.transformer.Effects
import androidx.media3.transformer.ExportException
import androidx.media3.transformer.ExportResult
import androidx.media3.transformer.ProgressHolder
import androidx.media3.transformer.Transformer
import androidx.media3.transformer.VideoEncoderSettings
import io.github.webhookstudios.cocoon.core.CoreError
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import java.io.BufferedOutputStream
import java.io.File
import java.io.FileOutputStream
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException
import kotlin.math.min
import kotlin.math.roundToInt

/** Video and sound, done with the phone's own decoders and encoders. */
object Media {
    data class Info(
        val durationMs: Long, val width: Int, val height: Int, val fps: Float, val hasVideo: Boolean, val hasAudio: Boolean,
        /** HDR picture (HLG or PQ), as many phones record by default. */
        val hdr: Boolean = false,
    )

    /** Part of a video or sound file, in milliseconds. */
    data class Clip(val startMs: Long, val endMs: Long) {
        val lengthMs get() = endMs - startMs
    }

    /** Set once at start: reading content links needs a context. */
    lateinit var ctx: Context

    private fun MediaExtractor.open(src: Uri) = setDataSource(ctx, src, null)
    private fun MediaMetadataRetriever.open(src: Uri) = setDataSource(ctx, src)

    /** A frame from the middle of a video, or a song's cover. */
    fun thumbnail(src: Uri, video: Boolean): Bitmap? {
        val r = MediaMetadataRetriever()
        return try {
            r.open(src)
            if (video) {
                val ms = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull() ?: 0L
                r.getScaledFrameAtTime(ms * 500, MediaMetadataRetriever.OPTION_CLOSEST_SYNC, 160, 160)
            } else {
                r.embeddedPicture?.let { android.graphics.BitmapFactory.decodeByteArray(it, 0, it.size) }
            }
        } catch (_: Exception) {
            null
        } finally {
            r.release()
        }
    }

    /** GIFs are made from this much of a video at most. */
    const val GIF_LIMIT_MS = 30_000L

    fun info(src: Uri): Info {
        var (hasVideo, hasAudio) = false to false
        var fps = 0f
        var hdr = false
        runCatching {
            val ex = MediaExtractor()
            try {
                ex.open(src)
                for (i in 0 until ex.trackCount) {
                    val f = ex.getTrackFormat(i)
                    val mime = f.getString(MediaFormat.KEY_MIME).orEmpty()
                    if (mime.startsWith("video/")) {
                        hasVideo = true
                        if (f.containsKey(MediaFormat.KEY_COLOR_TRANSFER)) {
                            val tf = f.getInteger(MediaFormat.KEY_COLOR_TRANSFER)
                            hdr = tf == MediaFormat.COLOR_TRANSFER_ST2084 || tf == MediaFormat.COLOR_TRANSFER_HLG
                        }
                        if (f.containsKey(MediaFormat.KEY_FRAME_RATE)) fps = runCatching { f.getInteger(MediaFormat.KEY_FRAME_RATE).toFloat() }.getOrElse { f.getFloat(MediaFormat.KEY_FRAME_RATE) }
                    }
                    if (mime.startsWith("audio/")) hasAudio = true
                }
            } finally {
                ex.release()
            }
        }
        val r = MediaMetadataRetriever()
        return try {
            r.open(src)
            fun num(k: Int) = r.extractMetadata(k)?.toLongOrNull() ?: 0L
            var w = num(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH).toInt()
            var h = num(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT).toInt()
            if (num(MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION) % 180 == 90L) w = h.also { h = w }
            Info(num(MediaMetadataRetriever.METADATA_KEY_DURATION), w, h, fps, hasVideo && w > 0, hasAudio, hdr)
        } catch (_: Exception) {
            Info(0, 0, 0, fps, hasVideo, hasAudio, hdr)
        } finally {
            r.release()
        }
    }

    fun clock(ms: Long): String {
        val s = (ms + 500) / 1000
        return if (s >= 3600) "%d:%02d:%02d".format(s / 3600, s / 60 % 60, s % 60) else "%d:%02d".format(s / 60, s % 60)
    }

    fun describe(i: Info): String = listOfNotNull(
        i.durationMs.takeIf { it > 0 }?.let(::clock),
        if (i.hasVideo) "${i.width}×${i.height}" else null,
        if (i.hasVideo && i.hdr) "HDR" else null,
    ).joinToString(" · ")

    private fun quality(opts: Map<String, String>) = opts["quality"] ?: "balanced"

    /**
     * MP4 (H.264 and AAC) from a video, or M4A (AAC) from anything with sound, with Media3's
     * Transformer. Smaller sizes only ever shrink the picture. With a size limit ("fit", in MB)
     * the bitrate comes from the video's length, the picture shrinks when it would look blocky,
     * and one smaller second try follows if the phone's encoder overshoots. Returns a note for
     * the person, or "".
     */
    suspend fun transform(ctx: Context, src: Uri, dest: File, audioOnly: Boolean, opts: Map<String, String>, clip: Clip?, progress: (Float?) -> Unit): String {
        val info = withContext(Dispatchers.IO) { info(src) }
        if (audioOnly && !info.hasAudio) throw CoreError("This has no sound to keep.")
        if (!audioOnly && !info.hasVideo) throw CoreError("This file has no picture to make a video from.")
        val q = quality(opts)
        val removeAudio = !audioOnly && opts["audio"] == "remove"
        val fps = if (info.fps in 1f..121f) info.fps else 30f
        val short = min(info.width, info.height)
        var side = opts["video_size"]?.toIntOrNull()?.takeIf { short > it } ?: short
        fun pixels(s: Int) = info.width.toDouble() * info.height * (s.toDouble() / short) * (s.toDouble() / short)
        val factor = when (q) { "high" -> 0.12; "small" -> 0.04; else -> 0.07 }
        var bitrate = (pixels(side) * fps * factor).toInt().coerceIn(250_000, 60_000_000)
        var kbps = if (audioOnly) when (q) { "high" -> 256; "small" -> 112; else -> 192 } else when (q) { "high" -> 192; "small" -> 96; else -> 128 }
        val limitMb = if (audioOnly) null else opts["fit"]?.toIntOrNull()
        val seconds = (clip?.lengthMs ?: info.durationMs) / 1000.0
        if (limitMb != null && seconds > 0) {
            val budget = limitMb * 8_000_000.0 * 0.92
            if (budget / seconds < 300_000) kbps = min(kbps, 64)
            val sound = if (removeAudio) 0.0 else kbps * 1000.0 * seconds
            val video = (budget - sound) / seconds
            if (video < 80_000) throw CoreError("This video is too long to fit in $limitMb MB. Pick a bigger limit.")
            // Under about 0.03 bits a pixel it turns to blocks: a smaller picture looks better.
            for (s in listOf(1080, 720, 480, 360)) {
                if (side > s && video / (pixels(side) * fps) < 0.03) side = s
            }
            bitrate = min(bitrate, video.toInt())
        }
        val effects = if (!audioOnly && side < short) listOf<Effect>(Presentation.createForShortSide(side)) else listOf()
        // H.264 can't carry HDR, so HDR is tone-mapped: on the graphics chip, else by the
        // phone's decoder, else read as if it were standard (works everywhere, flatter colors).
        val modes = if (!audioOnly && info.hdr) listOf(
            Composition.HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL,
            Composition.HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_MEDIACODEC,
            Composition.HDR_MODE_EXPERIMENTAL_FORCE_INTERPRET_HDR_AS_SDR,
        ) else listOf(Composition.HDR_MODE_KEEP_HDR)
        var mode = modes.first()
        for ((n, m) in modes.withIndex()) {
            mode = m
            try {
                export(ctx, src, dest, audioOnly, removeAudio, effects, bitrate, kbps, clip, mode, progress)
                break
            } catch (e: CoreError) {
                dest.delete()
                if (n == modes.lastIndex) throw e
            }
        }
        val colors = when {
            audioOnly || !info.hdr -> ""
            mode == Composition.HDR_MODE_EXPERIMENTAL_FORCE_INTERPRET_HDR_AS_SDR -> "This phone couldn't adjust the HDR colors, so they may look a little flat"
            else -> "HDR colors adjusted to look right on any screen"
        }
        if (limitMb == null) return colors
        val limit = limitMb * 1_000_000L
        if (dest.length() > limit) {
            val smaller = (bitrate * 0.85 * limit / dest.length()).toInt().coerceAtLeast(80_000)
            export(ctx, src, dest, audioOnly, removeAudio, effects, smaller, min(kbps, 96), clip, mode, progress)
        }
        val over = if (dest.length() > limit) "Came out at ${mb(dest.length())}; this phone couldn't make it smaller" else ""
        return listOf(colors, over).filter { it.isNotEmpty() }.joinToString(". ")
    }

    fun mb(bytes: Long) = if (bytes >= 10_000_000) "${bytes / 1_000_000} MB" else "%.1f MB".format(bytes / 1_000_000.0)

    private suspend fun export(
        ctx: Context, src: Uri, dest: File, audioOnly: Boolean, removeAudio: Boolean,
        effects: List<Effect>, bitrate: Int, kbps: Int, clip: Clip?, hdrMode: Int, progress: (Float?) -> Unit,
    ) {
        val encoders = DefaultEncoderFactory.Builder(ctx)
            .setRequestedVideoEncoderSettings(VideoEncoderSettings.Builder().setBitrate(bitrate).build())
            .setRequestedAudioEncoderSettings(AudioEncoderSettings.Builder().setBitrate(kbps * 1000).build())
            .setEnableFallback(true)
            .build()
        val media = MediaItem.Builder().setUri(src)
        if (clip != null) {
            media.setClippingConfiguration(MediaItem.ClippingConfiguration.Builder().setStartPositionMs(clip.startMs).setEndPositionMs(clip.endMs).build())
        }
        val item = EditedMediaItem.Builder(media.build())
            .setRemoveAudio(removeAudio)
            .setRemoveVideo(audioOnly)
            .setEffects(Effects(listOf(), effects))
            .build()
        withContext(Dispatchers.Main) {
            suspendCancellableCoroutine { cont ->
                val main = Handler(Looper.getMainLooper())
                val holder = ProgressHolder()
                lateinit var tick: Runnable
                val t = Transformer.Builder(ctx)
                    .setVideoMimeType(MimeTypes.VIDEO_H264)
                    .setAudioMimeType(MimeTypes.AUDIO_AAC)
                    .setEncoderFactory(encoders)
                    .addListener(object : Transformer.Listener {
                        override fun onCompleted(composition: Composition, exportResult: ExportResult) {
                            main.removeCallbacks(tick)
                            if (cont.isActive) cont.resume(Unit)
                        }

                        override fun onError(composition: Composition, exportResult: ExportResult, exportException: ExportException) {
                            main.removeCallbacks(tick)
                            if (cont.isActive) cont.resumeWithException(CoreError(words(exportException)))
                        }
                    })
                    .build()
                tick = Runnable {
                    val state = t.getProgress(holder)
                    progress(if (state == Transformer.PROGRESS_STATE_AVAILABLE) holder.progress / 100f else null)
                    main.postDelayed(tick, 250)
                }
                val composition = Composition.Builder(EditedMediaItemSequence.Builder(item).build())
                    .setHdrMode(hdrMode)
                    .build()
                t.start(composition, dest.path)
                main.postDelayed(tick, 250)
                cont.invokeOnCancellation {
                    main.post {
                        main.removeCallbacks(tick)
                        t.cancel()
                        dest.delete()
                    }
                }
            }
        }
    }

    private fun words(e: ExportException): String = when (e.errorCode) {
        ExportException.ERROR_CODE_DECODER_INIT_FAILED, ExportException.ERROR_CODE_DECODING_FORMAT_UNSUPPORTED ->
            "This phone can't read this kind of video. Cocoon on a computer can."
        ExportException.ERROR_CODE_ENCODER_INIT_FAILED, ExportException.ERROR_CODE_ENCODING_FORMAT_UNSUPPORTED ->
            "This phone can't make a video this size. Try a smaller picture size."
        ExportException.ERROR_CODE_IO_FILE_NOT_FOUND, ExportException.ERROR_CODE_IO_UNSPECIFIED -> "Couldn't read or write the file."
        else -> "The conversion stopped: ${e.errorCodeName.lowercase().removePrefix("error_code_").replace('_', ' ')}."
    }

    /** All the sound in a file, decoded to a 16-bit WAV. */
    suspend fun toWav(src: Uri, dest: File, clip: Clip?, progress: (Float?) -> Unit) = withContext(Dispatchers.IO) {
        val ex = MediaExtractor()
        var codec: MediaCodec? = null
        try {
            ex.open(src)
            val track = (0 until ex.trackCount).firstOrNull { ex.getTrackFormat(it).getString(MediaFormat.KEY_MIME).orEmpty().startsWith("audio/") }
                ?: throw CoreError("This has no sound to keep.")
            ex.selectTrack(track)
            val fmt = ex.getTrackFormat(track)
            val whole = if (fmt.containsKey(MediaFormat.KEY_DURATION)) fmt.getLong(MediaFormat.KEY_DURATION) else 0L
            val startUs = (clip?.startMs ?: 0L) * 1000
            val endUs = clip?.endMs?.times(1000) ?: Long.MAX_VALUE
            val duration = if (clip != null) clip.lengthMs * 1000 else whole
            if (startUs > 0) ex.seekTo(startUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
            var rate = fmt.getInteger(MediaFormat.KEY_SAMPLE_RATE)
            var channels = fmt.getInteger(MediaFormat.KEY_CHANNEL_COUNT)
            var encoding = AudioFormat.ENCODING_PCM_16BIT
            val c = runCatching { MediaCodec.createDecoderByType(fmt.getString(MediaFormat.KEY_MIME)!!) }
                .getOrElse { throw CoreError("This phone can't read this kind of sound. Cocoon on a computer can.") }
            codec = c
            c.configure(fmt, null, null, 0)
            c.start()
            val info = MediaCodec.BufferInfo()
            var written = 0L
            BufferedOutputStream(FileOutputStream(dest), 1 shl 16).use { out ->
                out.write(ByteArray(44))
                var inDone = false
                var outDone = false
                var chunk = ByteArray(0)
                while (!outDone) {
                    ensureActive()
                    if (!inDone) {
                        val i = c.dequeueInputBuffer(10_000)
                        if (i >= 0) {
                            val buf = c.getInputBuffer(i)!!
                            val n = ex.readSampleData(buf, 0)
                            if (n < 0 || ex.sampleTime > endUs) {
                                c.queueInputBuffer(i, 0, 0, 0, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
                                inDone = true
                            } else {
                                c.queueInputBuffer(i, 0, n, ex.sampleTime, 0)
                                ex.advance()
                            }
                        }
                    }
                    val o = c.dequeueOutputBuffer(info, 10_000)
                    if (o == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED) {
                        val f = c.outputFormat
                        rate = f.getInteger(MediaFormat.KEY_SAMPLE_RATE)
                        channels = f.getInteger(MediaFormat.KEY_CHANNEL_COUNT)
                        if (f.containsKey(MediaFormat.KEY_PCM_ENCODING)) encoding = f.getInteger(MediaFormat.KEY_PCM_ENCODING)
                    } else if (o >= 0) {
                        val b = c.getOutputBuffer(o)!!.order(ByteOrder.LITTLE_ENDIAN)
                        b.position(info.offset)
                        b.limit(info.offset + info.size)
                        val bytes = pcm16(b, encoding)
                        if (chunk.size < bytes.remaining()) chunk = ByteArray(bytes.remaining())
                        val n = bytes.remaining()
                        bytes.get(chunk, 0, n)
                        // Only the samples inside the clip.
                        val frame = channels * 2
                        val pts = info.presentationTimeUs
                        val from = if (pts < startUs) ((startUs - pts) * rate / 1_000_000L * frame).coerceAtMost(n.toLong()).toInt() else 0
                        val to = if (endUs != Long.MAX_VALUE) ((endUs - pts) * rate / 1_000_000L * frame).coerceIn(0, n.toLong()).toInt() else n
                        if (to > from) {
                            out.write(chunk, from, to - from)
                            written += to - from
                        }
                        c.releaseOutputBuffer(o, false)
                        if (duration > 0) progress(((pts - startUs).toFloat() / duration).coerceIn(0f, 1f))
                        if (pts > endUs) outDone = true
                        if (info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0) outDone = true
                    }
                }
            }
            if (written == 0L) throw CoreError("No sound came out of this file.")
            RandomAccessFile(dest, "rw").use { it.write(wavHeader(rate, channels, written)) }
        } catch (e: Exception) {
            dest.delete()
            throw e
        } finally {
            runCatching { codec?.stop() }
            codec?.release()
            ex.release()
        }
    }

    /** The decoder's samples as 16-bit little-endian. */
    private fun pcm16(b: ByteBuffer, encoding: Int): ByteBuffer = when (encoding) {
        AudioFormat.ENCODING_PCM_FLOAT -> {
            val f = b.asFloatBuffer()
            val out = ByteBuffer.allocate(f.remaining() * 2).order(ByteOrder.LITTLE_ENDIAN)
            while (f.hasRemaining()) out.putShort((f.get().coerceIn(-1f, 1f) * 32767f).toInt().toShort())
            out.flip()
            out
        }
        AudioFormat.ENCODING_PCM_8BIT -> {
            val out = ByteBuffer.allocate(b.remaining() * 2).order(ByteOrder.LITTLE_ENDIAN)
            while (b.hasRemaining()) out.putShort((((b.get().toInt() and 0xFF) - 128) shl 8).toShort())
            out.flip()
            out
        }
        else -> b.slice().order(ByteOrder.LITTLE_ENDIAN)
    }

    private fun wavHeader(rate: Int, channels: Int, dataBytes: Long): ByteArray {
        val b = ByteBuffer.allocate(44).order(ByteOrder.LITTLE_ENDIAN)
        val data = dataBytes.coerceAtMost(0xFFFF_FFDBL).toInt()
        b.put("RIFF".toByteArray()).putInt(36 + data).put("WAVE".toByteArray())
        b.put("fmt ".toByteArray()).putInt(16).putShort(1).putShort(channels.toShort()).putInt(rate)
        b.putInt(rate * channels * 2).putShort((channels * 2).toShort()).putShort(16)
        b.put("data".toByteArray()).putInt(data)
        return b.array()
    }

    /** Still frames for a GIF, as numbered PNGs. Returns how many. */
    suspend fun gifFrames(src: Uri, dir: File, width: Int, fps: Int, clip: Clip?, progress: (Float?) -> Unit): Int = withContext(Dispatchers.IO) {
        val info = info(src)
        if (!info.hasVideo) throw CoreError("This file has no picture to make a GIF from.")
        val tw = min(width, info.width).coerceAtLeast(16)
        val th = (info.height.toFloat() * tw / info.width).roundToInt().coerceAtLeast(16)
        val start = clip?.startMs ?: 0L
        val length = min((clip?.lengthMs ?: info.durationMs).coerceAtLeast(1), GIF_LIMIT_MS)
        val count = (length * fps / 1000).toInt().coerceAtLeast(1)
        dir.mkdirs()
        val r = MediaMetadataRetriever()
        var made = 0
        try {
            r.open(src)
            for (i in 0 until count) {
                ensureActive()
                val us = start * 1000 + i * 1_000_000L / fps
                val frame = r.getScaledFrameAtTime(us, MediaMetadataRetriever.OPTION_CLOSEST, tw, th) ?: continue
                FileOutputStream(File(dir, "%05d.png".format(i))).use { frame.compress(Bitmap.CompressFormat.PNG, 100, it) }
                frame.recycle()
                made++
                progress((i + 1f) / count)
            }
        } finally {
            r.release()
        }
        if (made == 0) throw CoreError("No frames came out of this video.")
        made
    }
}
