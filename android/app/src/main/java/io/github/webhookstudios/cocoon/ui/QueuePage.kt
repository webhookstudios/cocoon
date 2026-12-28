package io.github.webhookstudios.cocoon.ui

import android.text.format.Formatter
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.github.webhookstudios.cocoon.R
import io.github.webhookstudios.cocoon.convert.Converter
import io.github.webhookstudios.cocoon.convert.Group
import io.github.webhookstudios.cocoon.convert.Item
import io.github.webhookstudios.cocoon.convert.Phase
import io.github.webhookstudios.cocoon.convert.QueueState
import io.github.webhookstudios.cocoon.convert.Status
import kotlinx.serialization.json.JsonPrimitive
import java.io.File
import io.github.webhookstudios.cocoon.convert.Media
import io.github.webhookstudios.cocoon.core.Kind
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.webhookstudios.cocoon.convert.Preset
import io.github.webhookstudios.cocoon.convert.Presets
import androidx.compose.foundation.clickable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.math.roundToInt

@Composable
fun QueuePage(state: QueueState) {
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(16.dp, 4.dp, 16.dp, 24.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        items(state.groups, key = { it.kind.key }) { g -> GroupCard(g, state.phase != Phase.Running) }
        if (state.adding > 0) item {
            Row(Modifier.fillMaxWidth().padding(8.dp).semantics { liveRegion = LiveRegionMode.Polite }, verticalAlignment = Alignment.CenterVertically) {
                CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp, color = sedge.accentBg)
                HGap()
                Text(if (state.adding == 1) "Adding 1 file…" else "Adding ${state.adding} files…", color = sedge.muted)
            }
        }
    }
}

@Composable
private fun GroupCard(g: Group, editable: Boolean) {
    Card {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Glyph(kindIcon(g.kind), null, tint = sedge.accent)
            HGap(10.dp)
            Text(g.title, style = MaterialTheme.typography.titleLarge, modifier = Modifier.weight(1f).semantics { heading() })
            Tag(if (g.items.size == 1) "1 file" else "${g.items.size} files")
        }
        Gap()
        Picker(
            label = "Change to",
            value = g.target,
            choices = g.targets.map { it.key to it.label },
            onPick = { Converter.choose(g.kind, it) },
            enabled = editable,
            blocked = { k -> g.targets.firstOrNull { it.key == k }?.takeIf { !it.phone }?.why },
        )
        val t = g.chosen
        val presets = Presets.apply(g)
        val covered = if (presets) Presets.values(g, Preset.Share).keys else emptySet()
        val current = Presets.current(g)
        var more by rememberSaveable(g.kind) { mutableStateOf(false) }
        val open = !presets || more || current == null
        if (presets) {
            Gap(12.dp)
            SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
                Preset.entries.forEachIndexed { i, p ->
                    SegmentedButton(
                        selected = current == p,
                        onClick = { Converter.preset(g.kind, p) },
                        enabled = editable,
                        shape = SegmentedButtonDefaults.itemShape(i, Preset.entries.size),
                        colors = SegmentedButtonDefaults.colors(activeContainerColor = sedge.tint, activeContentColor = sedge.ink),
                        icon = {},
                    ) { Text(p.label, style = MaterialTheme.typography.labelMedium, maxLines = 2, textAlign = androidx.compose.ui.text.style.TextAlign.Center) }
                }
            }
            Gap(6.dp)
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    current?.detail ?: "Your own settings",
                    style = MaterialTheme.typography.bodySmall, color = sedge.muted, modifier = Modifier.weight(1f),
                )
                if (current != null) TextButton(onClick = { more = !more }) {
                    Text(if (more) "Fewer settings" else "More settings", color = sedge.accent)
                }
            }
        }
        if (t != null && t.options.isNotEmpty()) {
            for (o in t.options) {
                if (!open && o.key in covered) continue
                Gap(10.dp)
                when {
                    o.key == "quality" -> QualitySlider(g.text("quality").ifEmpty { "balanced" }, { Converter.setOption(g.kind, "quality", JsonPrimitive(it)) }, editable)
                    o.form == "list" -> Picker(o.label, g.text(o.key), o.choices.map { it[0] to it[1] }, { Converter.setOption(g.kind, o.key, JsonPrimitive(it)) }, editable)
                    o.form == "switch" -> SwitchRow(o.label, g.on(o.key), { Converter.setOption(g.kind, o.key, JsonPrimitive(it)) }, editable)
                    else -> OutlinedTextField(
                        value = g.text(o.key),
                        onValueChange = { Converter.setOption(g.kind, o.key, JsonPrimitive(it)) },
                        label = { Text(o.label) },
                        placeholder = { Text("For example 1-3, 5") },
                        supportingText = { Text("Leave empty for all pages") },
                        singleLine = true,
                        enabled = editable,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }
        if (g.kind == Kind.Image) {
            Gap(6.dp)
            Text("Pictures are turned the right way up. Location and camera details are left out.", style = MaterialTheme.typography.bodySmall, color = sedge.muted)
        }
        if (g.target == "gif") {
            Gap(6.dp)
            Text("GIFs are made from the first 30 seconds of a video.", style = MaterialTheme.typography.bodySmall, color = sedge.muted)
        }
        Gap(8.dp)
        for ((i, item) in g.items.withIndex()) {
            if (i > 0) HorizontalDivider(color = sedge.line)
            FileRow(item, editable)
        }
    }
}

@Composable
private fun FileRow(item: Item, editable: Boolean) {
    val ctx = LocalContext.current
    var trimming by remember { mutableStateOf(false) }
    if (trimming) TrimDialog(item) { trimming = false }
    val size = Formatter.formatShortFileSize(ctx, item.size)
    Row(Modifier.fillMaxWidth().padding(vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(48.dp).clip(RoundedCornerShape(10.dp)).background(sedge.soft), contentAlignment = Alignment.Center) {
            if (item.thumb != null) Image(item.thumb.asImageBitmap(), null, Modifier.fillMaxSize(), alignment = Alignment.TopCenter, contentScale = ContentScale.Crop)
            else Glyph(kindIcon(item.kind), null, tint = sedge.muted)
        }
        HGap()
        Column(Modifier.weight(1f)) {
            Text(item.name, style = MaterialTheme.typography.titleSmall, maxLines = 2, overflow = TextOverflow.MiddleEllipsis)
            Text(listOf(size, item.describe).filter { it.isNotEmpty() }.joinToString(" · "), style = MaterialTheme.typography.bodySmall, color = sedge.muted)
            item.clip?.let { c ->
                Text(
                    "Keeps ${Media.clock(c.startMs)} to ${Media.clock(c.endMs)} (${Media.clock(c.lengthMs)})",
                    style = MaterialTheme.typography.bodySmall, color = sedge.accent,
                )
            }
            StatusLine(item.status, item.size)
        }
        if (editable && item.status !is Status.Working && item.kind.isMedia && item.durationMs >= 2000) {
            IconButton(onClick = { trimming = true }) {
                Glyph(R.drawable.ph_scissors, if (item.clip == null) "Trim ${item.name}" else "Change the trim of ${item.name}", tint = if (item.clip == null) sedge.muted else sedge.accent, size = 20.dp)
            }
        }
        if (editable && item.status !is Status.Working) {
            IconButton(onClick = { Converter.remove(item.id) }) { Glyph(R.drawable.ph_x, "Remove ${item.name}", tint = sedge.muted, size = 20.dp) }
        }
    }
}

@Composable
private fun StatusLine(st: Status, before: Long) {
    val live = Modifier.semantics { liveRegion = LiveRegionMode.Polite }
    when (st) {
        is Status.Ready -> {}
        is Status.Working -> {
            Gap(6.dp)
            if (st.progress == null || st.progress <= 0f) LinearProgressIndicator(Modifier.fillMaxWidth(), color = sedge.accentBg, trackColor = sedge.soft)
            else LinearProgressIndicator({ st.progress }, Modifier.fillMaxWidth(), color = sedge.accentBg, trackColor = sedge.soft)
        }
        is Status.Done -> DoneLine(st, before, live)
        is Status.Failed -> Row(live.padding(top = 4.dp), verticalAlignment = Alignment.Top) {
            Glyph(R.drawable.ph_warning_circle, null, tint = MaterialTheme.colorScheme.error, size = 16.dp)
            HGap(6.dp)
            Text(st.message, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error)
        }
        is Status.Stopped -> Text("Stopped", live.padding(top = 4.dp), style = MaterialTheme.typography.bodySmall, color = sedge.muted)
    }
}

/** The bar under the list: Convert, then progress and Stop, then where things went and Share. */
@Composable
fun QueueBar(state: QueueState, onConvert: () -> Unit, onDone: () -> Unit) {
    val ctx = LocalContext.current
    Surface(color = sedge.bar, tonalElevation = 0.dp, shadowElevation = 8.dp) {
      Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        Column(Modifier.widthIn(max = 720.dp).fillMaxWidth().navigationBarsPadding().padding(16.dp, 12.dp)) {
            when (state.phase) {
                Phase.Idle -> Button(
                    onClick = onConvert,
                    enabled = state.adding == 0,
                    modifier = Modifier.fillMaxWidth(),
                    colors = ButtonDefaults.buttonColors(containerColor = sedge.accentBg, contentColor = sedge.accentFg),
                ) { Text(if (state.count == 1) "Convert 1 file" else "Convert ${state.count} files", style = MaterialTheme.typography.labelLarge) }
                Phase.Running -> Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f).semantics { liveRegion = LiveRegionMode.Polite }) {
                        val done = state.items.count { it.status !is Status.Working && it.status !is Status.Ready }
                        Text("Converting… $done of ${state.count} done", style = MaterialTheme.typography.titleSmall)
                        Gap(6.dp)
                        LinearProgressIndicator({ state.progress ?: 0f }, Modifier.fillMaxWidth(), color = sedge.accentBg, trackColor = sedge.soft)
                    }
                    HGap()
                    OutlinedButton(onClick = { Converter.stop() }) { Text("Stop") }
                }
                Phase.Finished -> {
                    if (state.saved.isNotEmpty()) {
                        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite }) {
                            Glyph(R.drawable.ph_folder_simple, null, tint = sedge.accent, size = 18.dp)
                            HGap(8.dp)
                            Text("Saved in ${state.savedTo}", style = MaterialTheme.typography.bodyMedium, color = sedge.muted, modifier = Modifier.weight(1f))
                        }
                        Gap(10.dp)
                    }
                    val unfinished = state.items.any { it.status is Status.Stopped || it.status is Status.Failed }
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        if (state.saved.isEmpty() && unfinished) {
                            Button(
                                onClick = { Converter.again() },
                                modifier = Modifier.weight(1f),
                                colors = ButtonDefaults.buttonColors(containerColor = sedge.accentBg, contentColor = sedge.accentFg),
                            ) { Text("Convert again") }
                        }
                        if (state.saved.isNotEmpty()) {
                            Button(
                                onClick = { Converter.shareIntent()?.let(ctx::startActivity) },
                                modifier = Modifier.weight(1f),
                                colors = ButtonDefaults.buttonColors(containerColor = sedge.accentBg, contentColor = sedge.accentFg),
                            ) {
                                Glyph(R.drawable.ph_share_network, null, tint = sedge.accentFg, size = 18.dp)
                                HGap(8.dp)
                                Text(if (state.fromShare) "Share back" else "Share")
                            }
                        }
                        TextButton(onClick = { if (state.fromShare) { Converter.clear(); onDone() } else Converter.clear() }) {
                            Text(if (state.fromShare) "Done" else "Start over")
                        }
                    }
                }
            }
        }
      }
    }
}

/** What came out: its name (as saved), how big against the original, and a tap to open it. */
@Composable
private fun DoneLine(st: Status.Done, before: Long, live: Modifier) {
    val ctx = LocalContext.current
    val state by Converter.state.collectAsStateWithLifecycle()
    val first = st.results.firstOrNull() ?: return
    val saved = remember(state.saved, first) { Converter.savedFor(first) }
    val (name, after) = remember(st) {
        val f = File(first)
        if (st.results.size == 1 && f.isFile) f.name to f.length()
        else {
            val files = st.results.map(::File).flatMap { if (it.isDirectory) it.listFiles().orEmpty().filter { c -> c.isFile } else listOf(it) }
            (if (f.isDirectory) "${f.name} · ${files.size} files" else "${files.size} files") to files.sumOf { it.length() }
        }
    }
    val shown = if (st.results.size == 1 && File(first).isFile) saved?.name ?: name else name
    val sizes = if (after > 0 && before > 0) {
        val change = ((after - before) * 100.0 / before).roundToInt()
        // Rounded down and never 100%: something is always left.
        val saved = ((before - after) * 100 / before).toInt().coerceAtMost(99)
        val words = when {
            change <= -1 -> "$saved% smaller"
            change >= 1 -> "$change% larger"
            else -> "about the same size"
        }
        "${Formatter.formatShortFileSize(ctx, before)} → ${Formatter.formatShortFileSize(ctx, after)} · $words"
    } else ""
    Row(
        live
            .padding(top = 6.dp)
            .clip(RoundedCornerShape(10.dp))
            .then(if (saved != null) Modifier.clickable(onClickLabel = "Open") { Converter.open(ctx, first) } else Modifier)
            .background(sedge.tint)
            .padding(horizontal = 10.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Glyph(R.drawable.ph_check_circle_fill, null, tint = sedge.accent, size = 18.dp)
        HGap(8.dp)
        Column(Modifier.weight(1f)) {
            Text(shown, style = MaterialTheme.typography.labelLarge, color = sedge.ink, maxLines = 2, overflow = TextOverflow.MiddleEllipsis)
            if (sizes.isNotEmpty()) Text(sizes, style = MaterialTheme.typography.bodySmall, color = sedge.muted)
            if (st.note.isNotEmpty()) Text(st.note, style = MaterialTheme.typography.bodySmall, color = sedge.muted)
        }
        if (saved != null) {
            HGap(6.dp)
            Glyph(R.drawable.ph_arrow_square_out, null, tint = sedge.accent, size = 18.dp)
        }
    }
}
