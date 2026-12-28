package io.github.webhookstudios.cocoon.ui

import android.graphics.Bitmap
import android.media.MediaMetadataRetriever
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RangeSlider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.github.webhookstudios.cocoon.convert.Converter
import io.github.webhookstudios.cocoon.convert.Item
import io.github.webhookstudios.cocoon.convert.Media
import io.github.webhookstudios.cocoon.core.Kind
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

/** Pick the part of a video or sound file to keep. */
@Composable
fun TrimDialog(item: Item, onClose: () -> Unit) {
    val total = item.durationMs.toFloat().coerceAtLeast(1000f)
    var range by remember { mutableStateOf((item.clip?.startMs?.toFloat() ?: 0f)..(item.clip?.endMs?.toFloat() ?: total)) }
    var frame by remember { mutableStateOf<Bitmap?>(item.thumb) }
    val video = item.kind == Kind.Video
    // The picture at the start of the part kept, a moment after the handle stops.
    if (video) LaunchedEffect(range.start) {
        delay(250)
        frame = withContext(Dispatchers.IO) {
            val r = MediaMetadataRetriever()
            try {
                r.setDataSource(Media.ctx, item.source)
                r.getScaledFrameAtTime(range.start.toLong() * 1000, MediaMetadataRetriever.OPTION_CLOSEST_SYNC, 640, 640)
            } catch (_: Exception) {
                null
            } finally {
                r.release()
            }
        } ?: frame
    }
    val length = (range.endInclusive - range.start).toLong()
    AlertDialog(
        onDismissRequest = onClose,
        containerColor = sedge.card,
        title = { Text("Trim ${item.name}", style = MaterialTheme.typography.titleLarge, maxLines = 2) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                if (video) {
                    Box(
                        Modifier.fillMaxWidth().aspectRatio(16f / 9f).clip(RoundedCornerShape(12.dp)).background(sedge.soft),
                        contentAlignment = Alignment.Center,
                    ) {
                        frame?.let { Image(it.asImageBitmap(), "Picture at the start of the part kept", Modifier.fillMaxWidth(), contentScale = ContentScale.Fit) }
                    }
                }
                RangeSlider(
                    value = range,
                    onValueChange = { r ->
                        // At least one second, always.
                        range = if (r.endInclusive - r.start >= 1000f) r else range
                    },
                    valueRange = 0f..total,
                    colors = SliderDefaults.colors(thumbColor = sedge.accentBg, activeTrackColor = sedge.accentBg, inactiveTrackColor = sedge.soft),
                )
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    Text("From ${Media.clock(range.start.toLong())}", style = MaterialTheme.typography.labelLarge)
                    Text("To ${Media.clock(range.endInclusive.toLong())}", style = MaterialTheme.typography.labelLarge)
                }
                Text(
                    "Keeps ${Media.clock(length)} of ${Media.clock(item.durationMs)}",
                    style = MaterialTheme.typography.bodyMedium, color = sedge.muted,
                    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                )
            }
        },
        confirmButton = {
            TextButton(onClick = {
                val all = range.start < 500f && range.endInclusive > total - 500f
                Converter.trim(item.id, if (all) null else Media.Clip(range.start.toLong(), range.endInclusive.toLong()))
                onClose()
            }) { Text("Trim", color = sedge.accent) }
        },
        dismissButton = {
            Row {
                if (item.clip != null) TextButton(onClick = { Converter.trim(item.id, null); onClose() }) { Text("Keep all", color = sedge.accent) }
                TextButton(onClick = onClose) { Text("Cancel", color = sedge.accent) }
            }
        },
    )
}
