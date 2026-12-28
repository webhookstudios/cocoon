package io.github.webhookstudios.cocoon.ui

import androidx.annotation.DrawableRes
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExposedDropdownMenuAnchorType
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.webhookstudios.cocoon.R
import io.github.webhookstudios.cocoon.core.Kind

@Composable
fun Glyph(@DrawableRes id: Int, label: String?, modifier: Modifier = Modifier, tint: Color = sedge.ink, size: Dp = 22.dp) {
    Icon(painterResource(id), label, modifier.size(size), tint = tint)
}

@DrawableRes
fun kindIcon(kind: Kind) = when (kind) {
    Kind.Video -> R.drawable.ph_file_video
    Kind.Audio -> R.drawable.ph_file_audio
    Kind.Image -> R.drawable.ph_image
    Kind.Pdf -> R.drawable.ph_file_pdf
    Kind.Document -> R.drawable.ph_file_text
    Kind.Spreadsheet -> R.drawable.ph_file_xls
    Kind.Presentation -> R.drawable.ph_file_ppt
}

/** A rounded panel on the page, like the desktop app's cards. */
@Composable
fun Card(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val p = sedge
    Column(
        modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .background(p.card)
            .border(1.dp, p.line, RoundedCornerShape(18.dp))
            .padding(16.dp),
        content = content,
    )
}

/** A list to pick one from, with its name above. Choices that can't be picked here say why. */
@Composable
fun Picker(label: String, value: String, choices: List<Pair<String, String>>, onPick: (String) -> Unit, enabled: Boolean = true, blocked: (String) -> String? = { null }) {
    var open by remember { mutableStateOf(false) }
    val shown = choices.firstOrNull { it.first == value }?.second ?: value
    ExposedDropdownMenuBox(expanded = open, onExpandedChange = { if (enabled) open = it }) {
        OutlinedTextField(
            value = shown,
            onValueChange = {},
            readOnly = true,
            enabled = enabled,
            label = { Text(label) },
            trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = open) },
            colors = OutlinedTextFieldDefaults.colors(focusedBorderColor = sedge.accentBg, focusedLabelColor = sedge.accent),
            modifier = Modifier.fillMaxWidth().menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable, enabled),
        )
        ExposedDropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            for ((key, text) in choices) {
                val why = blocked(key)
                DropdownMenuItem(
                    text = {
                        Column {
                            Text(text, style = MaterialTheme.typography.bodyLarge)
                            if (why != null) Text(why, style = MaterialTheme.typography.bodySmall, color = sedge.muted)
                        }
                    },
                    enabled = why == null,
                    trailingIcon = if (key == value) ({ Glyph(R.drawable.ph_check, "Chosen", size = 18.dp, tint = sedge.accent) }) else null,
                    onClick = {
                        open = false
                        onPick(key)
                    },
                )
            }
        }
    }
}

private val QUALITY = listOf("small" to "Smallest file", "balanced" to "Balanced", "high" to "Best quality")

/** Quality as a slider with three stops, named under it. */
@Composable
fun QualitySlider(value: String, onChange: (String) -> Unit, enabled: Boolean) {
    val at = QUALITY.indexOfFirst { it.first == value }.coerceAtLeast(1)
    Column(Modifier.fillMaxWidth()) {
        Text("Quality", style = MaterialTheme.typography.labelLarge)
        Slider(
            value = at.toFloat(),
            onValueChange = { onChange(QUALITY[it.toInt().coerceIn(0, 2)].first) },
            valueRange = 0f..2f,
            steps = 1,
            enabled = enabled,
            colors = SliderDefaults.colors(thumbColor = sedge.accentBg, activeTrackColor = sedge.accentBg, inactiveTrackColor = sedge.soft),
            modifier = Modifier.semantics {
                contentDescription = "Quality"
                stateDescription = QUALITY[at].second
            },
        )
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            QUALITY.forEachIndexed { i, (_, text) ->
                Text(
                    text,
                    style = MaterialTheme.typography.labelSmall,
                    color = if (i == at) sedge.accent else sedge.muted,
                )
            }
        }
    }
}

@Composable
fun SwitchRow(label: String, on: Boolean, onChange: (Boolean) -> Unit, enabled: Boolean) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).toggleable(on, enabled, Role.Switch) { onChange(it) }.padding(vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
        Switch(checked = on, onCheckedChange = null, enabled = enabled)
    }
}

@Composable
fun Tag(text: String, color: Color = sedge.muted) {
    Box(Modifier.clip(RoundedCornerShape(50)).background(sedge.soft).padding(horizontal = 10.dp, vertical = 4.dp)) {
        Text(text, style = MaterialTheme.typography.labelMedium, color = color)
    }
}

@Composable
fun Gap(h: Dp = 12.dp) = Spacer(Modifier.size(h))

@Composable
fun HGap(w: Dp = 12.dp) = Spacer(Modifier.width(w))
