package io.github.webhookstudios.cocoon.convert

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.net.Uri
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import io.github.webhookstudios.cocoon.CocoonApp
import io.github.webhookstudios.cocoon.core.Core
import io.github.webhookstudios.cocoon.core.CoreError
import io.github.webhookstudios.cocoon.core.Inspected
import io.github.webhookstudios.cocoon.core.Kind
import io.github.webhookstudios.cocoon.core.OptDef
import io.github.webhookstudios.cocoon.core.Poll
import io.github.webhookstudios.cocoon.core.TargetDef
import io.github.webhookstudios.cocoon.core.TargetList
import io.github.webhookstudios.cocoon.core.TaskStatus
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.joinAll
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.File
import java.util.concurrent.atomic.AtomicInteger

sealed interface Status {
    data object Ready : Status
    data class Working(val progress: Float?) : Status
    data class Done(val results: List<String>, val note: String = "") : Status
    data class Failed(val message: String) : Status
    data object Stopped : Status
}

data class Item(
    val id: String,
    val name: String,
    /** Where it is read from: Cocoon's own copy, or (video and sound) the other app's file itself. */
    val source: Uri,
    /** Cocoon's own copy, for the shared code; null for video and sound read in place. */
    val file: File?,
    val kind: Kind,
    val size: Long,
    val describe: String,
    val thumb: Bitmap?,
    val status: Status = Status.Ready,
    /** Length, for trimming; 0 when not known. */
    val durationMs: Long = 0,
    /** Only this part, for video and sound. */
    val clip: Media.Clip? = null,
) {
    val ext get() = (file?.name ?: name).substringAfterLast('.', "").lowercase()
}

data class Group(
    val kind: Kind,
    val title: String,
    val targets: List<TargetDef>,
    val target: String,
    val opts: Map<String, JsonElement>,
    val items: List<Item>,
) {
    val chosen: TargetDef? get() = targets.firstOrNull { it.key == target }
    fun text(key: String): String = (opts[key] as? JsonPrimitive)?.contentOrNull ?: chosen?.options?.firstOrNull { it.key == key }?.default?.let { (it as? JsonPrimitive)?.contentOrNull }.orEmpty()
    fun on(key: String): Boolean = (opts[key] as? JsonPrimitive)?.booleanOrNull ?: false
}

enum class Phase { Idle, Running, Finished }

data class QueueState(
    val groups: List<Group> = emptyList(),
    val phase: Phase = Phase.Idle,
    /** Files still being copied in. */
    val adding: Int = 0,
    val saved: List<Files.Saved> = emptyList(),
    /** Where results went, in words. */
    val savedTo: String = "",
    /** A short line for a snackbar; cleared once shown. */
    val message: String? = null,
    /** Cocoon was opened from another app's Share menu: offer to share the results back. */
    val fromShare: Boolean = false,
) {
    val items get() = groups.flatMap { it.items }
    val count get() = items.size
    val progress: Float?
        get() {
            val all = items
            if (all.isEmpty()) return null
            return all.sumOf { s ->
                when (val st = s.status) {
                    is Status.Working -> (st.progress ?: 0f).toDouble()
                    is Status.Ready -> 0.0
                    else -> 1.0
                }
            }.toFloat() / all.size
        }
}

/** The list of files, what each group becomes, and the conversions themselves. */
object Converter {
    private lateinit var app: Context
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private val _state = MutableStateFlow(QueueState())
    val state: StateFlow<QueueState> = _state
    private val ids = AtomicInteger(1)
    private var run: Job? = null
    private var batch: String? = null
    private val inbox get() = File(app.cacheDir, "in")
    private val outbox get() = File(app.cacheDir, "out")

    fun init(ctx: Context) {
        app = ctx.applicationContext
        Media.ctx = app
        // Whatever an earlier run left behind.
        scope.launch(Dispatchers.IO) {
            inbox.deleteRecursively()
            outbox.deleteRecursively()
            File(app.cacheDir, "work").deleteRecursively()
        }
    }

    fun shown() = _state.update { it.copy(message = null) }
    private fun say(m: String) = _state.update { it.copy(message = m) }

    fun add(uris: List<Uri>, fromShare: Boolean = false) {
        if (uris.isEmpty()) return
        if (_state.value.phase == Phase.Running) {
            say("Wait for this round to finish, then add more")
            return
        }
        if (_state.value.phase == Phase.Finished) clear()
        _state.update { it.copy(adding = it.adding + uris.size, fromShare = it.fromShare || fromShare) }
        scope.launch {
            val skipped = mutableListOf<String>()
            for (uri in uris) {
                val item = runCatching { withContext(Dispatchers.IO) { bringIn(uri) } }
                    .onFailure { skipped += (it.message ?: "A file couldn't be opened") }
                    .getOrNull()
                _state.update { s -> (if (item != null) place(s, item) else s).copy(adding = (s.adding - 1).coerceAtLeast(0)) }
            }
            if (skipped.isNotEmpty()) say(if (skipped.size == 1) skipped[0] else "${skipped.size} files couldn't be added")
        }
    }

    private fun bringIn(uri: Uri): Item {
        val cr = app.contentResolver
        val about = Files.about(cr, uri)
        val id = "f${ids.getAndIncrement()}"
        // Video and sound are read where they are: no waiting for a copy, no doubled space.
        val guess = Kind.of(Core.get<Inspected>("inspect", Core.args("path" to File(inbox, about.name).path)).kind) ?: kindFromMime(about.mime)
        if (guess?.isMedia == true || about.mime?.let { it.startsWith("video/") || it.startsWith("audio/") } == true) {
            val info = Media.info(uri)
            if (info.hasVideo || info.hasAudio) {
                if (about.size > 0 && about.size + 200_000_000L > app.cacheDir.usableSpace) {
                    throw CoreError("Not enough free space on this phone to convert ${about.name}")
                }
                val kind = if (info.hasVideo) Kind.Video else Kind.Audio
                return Item(id, about.name, uri, null, kind, about.size.coerceAtLeast(0), Media.describe(info), Media.thumbnail(uri, info.hasVideo), durationMs = info.durationMs)
            }
        }
        // Room for the copy and for what comes out, with some left over for the phone.
        if (about.size > 0 && about.size * 2 + 200_000_000L > app.cacheDir.usableSpace) {
            throw CoreError("Not enough free space on this phone for ${about.name}")
        }
        var file = Files.copyIn(cr, uri, File(inbox, id), about.name)
        val info = Core.get<Inspected>("inspect", Core.args("path" to file.path))
        val kind = Kind.of(info.kind) ?: kindFromMime(about.mime) ?: throw CoreError("Cocoon can't convert ${about.name}")
        if (kind == Kind.Image) file = Files.readable(file)
        val media = if (kind.isMedia) Media.info(Uri.fromFile(file)) else null
        val describe = when {
            media != null -> Media.describe(media)
            kind == Kind.Image && file.name != about.name -> Core.get<Inspected>("inspect", Core.args("path" to file.path)).describe
            else -> info.describe
        }
        val thumb = Files.thumbnail(file, kind)
        return Item(id, about.name, Uri.fromFile(file), file, kind, if (about.size >= 0) about.size else file.length(), describe, thumb, durationMs = media?.durationMs ?: 0)
    }

    private fun kindFromMime(mime: String?): Kind? = when {
        mime == null -> null
        mime.startsWith("video/") -> Kind.Video
        mime.startsWith("audio/") -> Kind.Audio
        mime.startsWith("image/") -> Kind.Image
        mime == "application/pdf" -> Kind.Pdf
        else -> null
    }

    private fun place(s: QueueState, item: Item): QueueState {
        val existing = s.groups.firstOrNull { it.kind == item.kind }
        if (existing != null) return s.copy(groups = s.groups.map { if (it === existing) it.copy(items = it.items + item) else it })
        val list = withPhoneOptions(item.kind, Core.get<TargetList>("targets", Core.args("kind" to item.kind.key, "ext" to item.ext)))
        val settings = CocoonApp.settings
        val remembered = settings.target(item.kind)?.takeIf { k -> list.targets.any { it.key == k && it.phone } }
        var g = Group(item.kind, list.title, list.targets, remembered ?: list.default, settings.options(item.kind), listOf(item))
        // Nothing picked yet: start from "For sharing", the usual reason to convert on a phone.
        if (g.opts.isEmpty()) g = g.copy(opts = Presets.values(g, Preset.Share))
        val order = Kind.entries
        return s.copy(groups = (s.groups + g).sortedBy { order.indexOf(it.kind) })
    }

    /** Options only the phone has: a size limit for MP4s, for email and messages. */
    private fun withPhoneOptions(kind: Kind, list: TargetList): TargetList {
        if (kind != Kind.Video) return list
        val fit = OptDef(
            "fit", "Keep under", "list",
            listOf(listOf("none", "No size limit"), listOf("10", "10 MB"), listOf("25", "25 MB (most email)"), listOf("50", "50 MB"), listOf("100", "100 MB")),
            JsonPrimitive("none"),
        )
        return list.copy(targets = list.targets.map { if (it.key == "mp4") it.copy(options = it.options + fit) else it })
    }

    fun preset(kind: Kind, p: Preset) = edit(kind) { g -> g.copy(opts = g.opts + Presets.values(g, p)) }

    /** Keep only part of a video or sound file; null keeps all of it. */
    fun trim(id: String, clip: Media.Clip?) {
        if (_state.value.phase == Phase.Running) return
        _state.update { s ->
            val groups = s.groups.map { g -> g.copy(items = g.items.map { if (it.id == id) it.copy(clip = clip, status = Status.Ready) else it }) }
            if (s.phase == Phase.Finished) s.copy(groups = groups.map { g -> g.copy(items = g.items.map { it.copy(status = Status.Ready) }) }, phase = Phase.Idle, saved = emptyList())
            else s.copy(groups = groups)
        }
    }

    fun remove(id: String) = _state.update { s ->
        s.copy(groups = s.groups.map { g -> g.copy(items = g.items.filter { it.id != id }) }.filter { it.items.isNotEmpty() })
    }

    fun choose(kind: Kind, target: String) = edit(kind) { it.copy(target = target) }

    fun setOption(kind: Kind, key: String, value: JsonElement) = edit(kind) { it.copy(opts = it.opts + (key to value)) }

    private fun edit(kind: Kind, f: (Group) -> Group) {
        if (_state.value.phase == Phase.Running) return
        _state.update { s ->
            // Changing a setting after a round means "convert these again".
            val groups = s.groups.map { g -> if (g.kind == kind) f(g).also { CocoonApp.settings.remember(kind, it.target, it.opts) } else g }
            if (s.phase == Phase.Finished) s.copy(groups = groups.map { g -> g.copy(items = g.items.map { it.copy(status = Status.Ready) }) }, phase = Phase.Idle, saved = emptyList())
            else s.copy(groups = groups)
        }
    }

    fun clear() {
        run?.cancel()
        _state.value = QueueState()
        scope.launch(Dispatchers.IO) {
            inbox.deleteRecursively()
            outbox.deleteRecursively()
        }
    }

    private fun setStatus(id: String, st: Status) = _state.update { s ->
        s.copy(groups = s.groups.map { g -> g.copy(items = g.items.map { if (it.id == id) it.copy(status = st) else it }) })
    }

    // ---- converting ----

    fun start() {
        val s = _state.value
        if (s.phase == Phase.Running || s.count == 0 || s.adding > 0) return
        val blocked = s.groups.firstOrNull { it.chosen?.phone != true }
        if (blocked != null) {
            say("${blocked.chosen?.label ?: "That format"} needs Cocoon on a computer for now. Pick another format.")
            return
        }
        val outdir = File(outbox, "r${System.currentTimeMillis()}")
        _state.update { st ->
            st.copy(phase = Phase.Running, saved = emptyList(), groups = st.groups.map { g -> g.copy(items = g.items.map { it.copy(status = Status.Working(0f)) }) })
        }
        ContextCompat.startForegroundService(app, Intent(app, ConvertService::class.java))
        run = scope.launch {
            val groups = _state.value.groups
            val shared = groups.filter { !it.kind.isMedia }
            val media = groups.filter { it.kind.isMedia }
            try {
                val jobs = listOf(launch { runShared(shared, outdir) }, launch { runMedia(media, outdir) })
                jobs.joinAll()
                finish()
            } catch (e: CancellationException) {
                batch?.let { b -> withContext(Dispatchers.IO) { runCatching { Core.ask("cancel", Core.args("batch" to b)) } } }
                _state.update { st ->
                    st.copy(phase = Phase.Finished, groups = st.groups.map { g -> g.copy(items = g.items.map { if (it.status is Status.Working) it.copy(status = Status.Stopped) else it }) })
                }
                say("Stopped")
                throw e
            } finally {
                batch?.let { b -> withContext(Dispatchers.IO + kotlinx.coroutines.NonCancellable) { runCatching { Core.ask("forget", Core.args("batch" to b)) } } }
                batch = null
            }
        }
    }

    /** Back to ready after a stop or a failure, so the same files can go again. */
    fun again() {
        if (_state.value.phase != Phase.Finished) return
        _state.update { s -> s.copy(phase = Phase.Idle, saved = emptyList(), groups = s.groups.map { g -> g.copy(items = g.items.map { it.copy(status = Status.Ready) }) }) }
    }

    fun stop() {
        run?.cancel()
    }

    /** Pictures, PDFs and documents: the same engines as Cocoon on a computer. */
    private suspend fun runShared(groups: List<Group>, outdir: File) {
        if (groups.isEmpty()) return
        val spec = groups.map { g ->
            mapOf(
                "kind" to g.kind.key, "target" to g.target,
                "opts" to (defaults(g) + g.opts),
                "files" to g.items.map { mapOf("id" to it.id, "path" to it.file!!.path) },
            )
        }
        val b = withContext(Dispatchers.IO) {
            Core.ask("start", Core.args("groups" to spec, "outdir" to outdir.path, "cache" to app.cacheDir.path)).jsonPrimitive.content
        }
        batch = b
        while (true) {
            val p = withContext(Dispatchers.IO) { Core.get<Poll>("poll", Core.args("batch" to b)) }
            for ((id, js) in p.jobs) {
                setStatus(id, when (js.state) {
                    "done" -> Status.Done(js.outputs, phoneNote(js.note))
                    "failed" -> Status.Failed(friendly(js.error))
                    "cancelled" -> Status.Stopped
                    else -> Status.Working(js.progress)
                })
            }
            if (p.finished) {
                p.combines.filterNotNull().forEach { c -> c.jsonObject["err"]?.jsonPrimitive?.contentOrNull?.let { say("Couldn't join them into one PDF: $it") } }
                return
            }
            delay(150)
        }
    }

    /** The shared code's notes speak to a computer; on a phone, point there instead. */
    private fun phoneNote(n: String) = if (n.contains("LibreOffice")) "Text only. Cocoon on a computer keeps the layout." else n

    private fun friendly(e: String) = if (e.contains("LibreOffice")) "This kind of file needs Cocoon on a computer for now." else e

    private fun defaults(g: Group): Map<String, JsonElement> =
        g.chosen?.options.orEmpty().associate { it.key to it.default }

    /** Video and sound: the phone's own decoders and encoders, one file at a time. */
    private suspend fun runMedia(groups: List<Group>, outdir: File) {
        for (g in groups) for (item in g.items) {
            val opts = (defaults(g) + g.opts).mapValues { (it.value as? JsonPrimitive)?.contentOrNull.orEmpty() }
            try {
                var note = ""
                val out = convertMedia(item, g.target, opts, outdir, { note = it }) { p -> setStatus(item.id, Status.Working(p)) }
                if (g.target == "gif" && (item.clip?.lengthMs ?: item.durationMs) > Media.GIF_LIMIT_MS) note = "Made from the first ${Media.GIF_LIMIT_MS / 1000} seconds"
                setStatus(item.id, Status.Done(listOf(out.path), note))
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                setStatus(item.id, Status.Failed(e.message ?: "The conversion stopped."))
            }
        }
    }

    private suspend fun convertMedia(item: Item, target: String, opts: Map<String, String>, outdir: File, note: (String) -> Unit, progress: (Float?) -> Unit): File {
        val stem = item.name.substringBeforeLast('.').ifEmpty { "Converted" }
        val work = File(app.cacheDir, "work/${item.id}").apply { deleteRecursively(); mkdirs() }
        try {
            return when (target) {
                "mp4", "m4a" -> {
                    val dest = Files.uniqueFile(outdir, stem, target)
                    note(Media.transform(app, item.source, dest, audioOnly = target == "m4a", opts = opts, clip = item.clip, progress = progress))
                    dest
                }
                "wav" -> Files.uniqueFile(outdir, stem, "wav").also { Media.toWav(item.source, it, item.clip, progress) }
                "mp3", "flac" -> {
                    val wav = File(work, "sound.wav")
                    Media.toWav(item.source, wav, item.clip) { p -> progress(p?.times(0.5f)) }
                    val dest = Files.uniqueFile(outdir, stem, target)
                    encode(item.id, target, wav, dest, opts, progress, 0.5f)
                    dest
                }
                "gif" -> {
                    val frames = File(work, "frames")
                    val fps = opts["fps"]?.toIntOrNull() ?: 12
                    Media.gifFrames(item.source, frames, opts["gif_size"]?.toIntOrNull() ?: 480, fps, item.clip) { p -> progress(p?.times(0.6f)) }
                    val dest = Files.uniqueFile(outdir, stem, "gif")
                    encode(item.id, "gif", frames, dest, opts + ("fps" to fps.toString()), progress, 0.6f)
                    dest
                }
                else -> throw CoreError("Only in Cocoon on a computer for now")
            }
        } finally {
            withContext(Dispatchers.IO + kotlinx.coroutines.NonCancellable) { work.deleteRecursively() }
        }
    }

    /** MP3, FLAC and GIF encoding in the shared Rust code, with its progress after `from`. */
    private suspend fun encode(id: String, what: String, src: File, dest: File, opts: Map<String, String>, progress: (Float?) -> Unit, from: Float) {
        val task = "$id-$what"
        withContext(Dispatchers.IO) {
            Core.ask("encode", Core.args("id" to task, "what" to what, "src" to src.path, "out" to dest.path, "quality" to (opts["quality"] ?: "balanced"), "fps" to (opts["fps"]?.toIntOrNull() ?: 12)))
        }
        try {
            while (true) {
                val t = withContext(Dispatchers.IO) { Core.get<TaskStatus>("task", Core.args("id" to task)) }
                if (t.done) {
                    t.error?.let { throw CoreError(it) }
                    if (t.stopped) throw CancellationException("Stopped")
                    return
                }
                progress(from + (1 - from) * t.progress)
                delay(120)
            }
        } catch (e: CancellationException) {
            withContext(Dispatchers.IO + kotlinx.coroutines.NonCancellable) { runCatching { Core.ask("task_cancel", Core.args("id" to task)) } }
            throw e
        } finally {
            withContext(Dispatchers.IO + kotlinx.coroutines.NonCancellable) { runCatching { Core.ask("task_forget", Core.args("id" to task)) } }
        }
    }

    /** Copies everything made into its place and says where. */
    private suspend fun finish() {
        val settings = CocoonApp.settings
        val tree = settings.saveTree
        val made = _state.value.items.mapNotNull { (it.status as? Status.Done)?.results }.flatten().distinct().map(::File).filter { it.exists() }
        val saved = mutableListOf<Files.Saved>()
        var problem: String? = null
        withContext(Dispatchers.IO) {
            for (f in made) {
                runCatching { saved += Files.save(app, f, tree) }.onFailure { problem = it.message }
            }
        }
        val s = _state.value
        val failed = s.items.count { it.status is Status.Failed }
        val done = s.items.count { it.status is Status.Done }
        val where = Files.placeLabel(tree, settings.saveLabel)
        _state.update { it.copy(phase = Phase.Finished, saved = saved, savedTo = where) }
        say(when {
            problem != null -> problem!!
            done == 0 -> if (failed == 1) "That one couldn't be converted" else "None of them could be converted"
            failed > 0 -> "$done done, $failed couldn't be converted. Results are in $where"
            else -> "Saved in $where"
        })
    }

    // ---- results ----

    fun shareIntent(): Intent? {
        val saved = _state.value.saved
        if (saved.isEmpty()) return null
        val uris = ArrayList(saved.map { FileProvider.getUriForFile(app, "${app.packageName}.files", it.local) })
        val mime = saved.map { it.mime }.distinct().let { m -> if (m.size == 1) m[0] else m.map { it.substringBefore('/') }.distinct().singleOrNull()?.let { "$it/*" } ?: "*/*" }
        val send = if (uris.size == 1) {
            Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, uris[0])
        } else {
            Intent(Intent.ACTION_SEND_MULTIPLE).putParcelableArrayListExtra(Intent.EXTRA_STREAM, uris)
        }
        send.type = mime
        send.clipData = android.content.ClipData.newRawUri(null, uris[0]).apply { uris.drop(1).forEach { addItem(android.content.ClipData.Item(it)) } }
        send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        return Intent.createChooser(send, null)
    }

    /** Where a result was saved, for opening it: the first saved file made from this output. */
    fun savedFor(output: String): Files.Saved? = _state.value.saved.firstOrNull { it.local.path == output || it.local.path.startsWith("$output/") }

    fun open(ctx: Context, output: String): Boolean {
        val saved = savedFor(output) ?: return false
        return runCatching { ctx.startActivity(openIntent(saved)) }.isSuccess
    }

    /** Opens a result in another app; Cocoon itself is left off the list. */
    fun openIntent(saved: Files.Saved): Intent {
        val view = Intent(Intent.ACTION_VIEW).setDataAndType(saved.uri, saved.mime).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        return Intent.createChooser(view, null)
            .putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(android.content.ComponentName(app, "io.github.webhookstudios.cocoon.ui.MainActivity")))
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }
}
