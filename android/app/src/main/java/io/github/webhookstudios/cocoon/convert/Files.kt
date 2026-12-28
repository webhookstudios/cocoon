package io.github.webhookstudios.cocoon.convert

import android.content.ContentResolver
import android.content.ContentValues
import android.content.Context
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.media.ThumbnailUtils
import android.net.Uri
import android.os.Environment
import android.provider.DocumentsContract
import android.provider.MediaStore
import android.provider.OpenableColumns
import android.util.Size
import android.webkit.MimeTypeMap
import androidx.core.net.toUri
import androidx.documentfile.provider.DocumentFile
import io.github.webhookstudios.cocoon.core.CoreError
import io.github.webhookstudios.cocoon.core.Kind
import java.io.File
import java.io.FileOutputStream

/** Bringing files in from other apps, and putting results where people find them. */
object Files {
    const val DOWNLOAD_FOLDER = "Cocoon"

    data class Incoming(val name: String, val size: Long, val mime: String?)

    fun about(cr: ContentResolver, uri: Uri): Incoming {
        var name: String? = null
        var size = -1L
        if (uri.scheme == ContentResolver.SCHEME_FILE) {
            val f = File(uri.path.orEmpty())
            return Incoming(f.name, f.length(), mimeOf(f.name))
        }
        runCatching {
            cr.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { c ->
                if (c.moveToFirst()) {
                    name = c.getString(0)
                    if (!c.isNull(1)) size = c.getLong(1)
                }
            }
        }
        val mime = cr.getType(uri)
        var n = clean(name ?: uri.lastPathSegment?.substringAfterLast('/') ?: "File")
        // A name without an extension (some apps share "IMG_2041") gets one from its type.
        if (!n.contains('.') && mime != null) MimeTypeMap.getSingleton().getExtensionFromMimeType(mime)?.let { n = "$n.$it" }
        return Incoming(n, size, mime)
    }

    private fun clean(name: String) = name.replace(Regex("[/\\\\:*?\"<>|\\u0000]"), "_").trim().ifEmpty { "File" }.take(120)

    fun mimeOf(name: String): String? = MimeTypeMap.getSingleton().getMimeTypeFromExtension(name.substringAfterLast('.', "").lowercase())

    /** A copy of the shared file in Cocoon's own folder, under its own name. */
    fun copyIn(cr: ContentResolver, uri: Uri, folder: File, name: String): File {
        folder.mkdirs()
        val dest = File(folder, name)
        val input = runCatching { cr.openInputStream(uri) }.getOrNull() ?: throw CoreError("Couldn't open $name.")
        input.use { i -> FileOutputStream(dest).use { o -> i.copyTo(o, 1 shl 16) } }
        return dest
    }

    private val DECODED = setOf("heic", "heif", "avif")

    /** HEIC and AVIF pictures, which only the phone can read, become PNGs before the shared code sees them. */
    fun readable(file: File): File {
        val ext = file.extension.lowercase()
        if (ext !in DECODED) return file
        val bmp = runCatching {
            ImageDecoder.decodeBitmap(ImageDecoder.createSource(file)) { d, _, _ -> d.allocator = ImageDecoder.ALLOCATOR_SOFTWARE }
        }.getOrElse { throw CoreError("This phone can't read this ${ext.uppercase()} picture.") }
        val png = File(file.parentFile, file.nameWithoutExtension + ".png")
        FileOutputStream(png).use { bmp.compress(Bitmap.CompressFormat.PNG, 100, it) }
        bmp.recycle()
        file.delete()
        return png
    }

    fun thumbnail(file: File, kind: Kind): Bitmap? = runCatching {
        val size = Size(160, 160)
        when (kind) {
            Kind.Video -> ThumbnailUtils.createVideoThumbnail(file, size, null)
            Kind.Image -> ThumbnailUtils.createImageThumbnail(file, size, null)
            Kind.Audio -> ThumbnailUtils.createAudioThumbnail(file, size, null)
            Kind.Pdf -> pdfThumbnail(file)
            else -> null
        }
    }.getOrNull()

    /** The first page, white behind it, about 160 pixels wide. */
    private fun pdfThumbnail(file: File): Bitmap? =
        android.os.ParcelFileDescriptor.open(file, android.os.ParcelFileDescriptor.MODE_READ_ONLY).use { fd ->
            android.graphics.pdf.PdfRenderer(fd).use { r ->
                if (r.pageCount == 0) return null
                r.openPage(0).use { page ->
                    val w = 160
                    val h = (w * page.height / page.width.coerceAtLeast(1)).coerceIn(1, 480)
                    val bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
                    bmp.eraseColor(android.graphics.Color.WHITE)
                    page.render(bmp, null, null, android.graphics.pdf.PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                    bmp
                }
            }
        }

    fun uniqueFile(dir: File, stem: String, ext: String): File {
        dir.mkdirs()
        var n = 1
        while (true) {
            val f = File(dir, if (n == 1) "$stem.$ext" else "$stem ($n).$ext")
            if (!f.exists()) return f
            n++
        }
    }

    data class Saved(val name: String, val uri: Uri, val local: File, val mime: String)

    /** Where results go, in words: "Download › Cocoon" or the picked folder's name. */
    fun placeLabel(tree: String, label: String) = if (tree.isEmpty()) "Download › $DOWNLOAD_FOLDER" else label.ifEmpty { "the folder you picked" }

    /**
     * Copies results into Download › Cocoon (no permission needed) or into the folder the person
     * picked. A folder of pages keeps its name as a folder there.
     */
    fun save(ctx: Context, local: File, tree: String): List<Saved> {
        val files = if (local.isDirectory) local.listFiles().orEmpty().filter { it.isFile }.sortedBy { it.name } else listOf(local)
        val sub = if (local.isDirectory) local.name else null
        return if (tree.isNotEmpty()) toTree(ctx, tree.toUri(), files, sub) else files.map { toDownloads(ctx, it, sub) }
    }

    private fun toDownloads(ctx: Context, f: File, sub: String?): Saved {
        val mime = mimeOf(f.name) ?: "application/octet-stream"
        val folder = listOfNotNull(Environment.DIRECTORY_DOWNLOADS, DOWNLOAD_FOLDER, sub).joinToString("/")
        val values = ContentValues().apply {
            put(MediaStore.MediaColumns.DISPLAY_NAME, f.name)
            put(MediaStore.MediaColumns.MIME_TYPE, mime)
            put(MediaStore.MediaColumns.RELATIVE_PATH, folder)
            put(MediaStore.MediaColumns.IS_PENDING, 1)
        }
        val cr = ctx.contentResolver
        val uri = cr.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values) ?: throw CoreError("Couldn't save ${f.name} in Download.")
        try {
            cr.openOutputStream(uri)!!.use { o -> f.inputStream().use { it.copyTo(o, 1 shl 16) } }
            cr.update(uri, ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }, null, null)
        } catch (e: Exception) {
            cr.delete(uri, null, null)
            throw CoreError("Couldn't save ${f.name} in Download.")
        }
        // Android may have renamed it ("name (1).jpg") if the name was taken.
        val shown = runCatching {
            cr.query(uri, arrayOf(MediaStore.MediaColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
        }.getOrNull() ?: f.name
        return Saved(shown, uri, f, mime)
    }

    private fun toTree(ctx: Context, tree: Uri, files: List<File>, sub: String?): List<Saved> {
        var dir = DocumentFile.fromTreeUri(ctx, tree)?.takeIf { it.canWrite() }
            ?: throw CoreError("Cocoon can't use the folder you picked any more. Pick it again in Settings.")
        if (sub != null) dir = dir.findFile(sub)?.takeIf { it.isDirectory } ?: dir.createDirectory(sub) ?: throw CoreError("Couldn't make the folder $sub.")
        return files.map { f ->
            val mime = mimeOf(f.name) ?: "application/octet-stream"
            val doc = dir.createFile(mime, f.name) ?: throw CoreError("Couldn't save ${f.name}.")
            ctx.contentResolver.openOutputStream(doc.uri)!!.use { o -> f.inputStream().use { it.copyTo(o, 1 shl 16) } }
            Saved(doc.name ?: f.name, doc.uri, f, mime)
        }
    }

    fun treeLabel(ctx: Context, tree: Uri): String = runCatching {
        DocumentFile.fromTreeUri(ctx, tree)?.name
    }.getOrNull() ?: DocumentsContract.getTreeDocumentId(tree).substringAfter(':').ifEmpty { "Picked folder" }
}
