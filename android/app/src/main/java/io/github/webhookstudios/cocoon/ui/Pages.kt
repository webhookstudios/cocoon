package io.github.webhookstudios.cocoon.ui

import android.content.Intent
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.webhookstudios.cocoon.BuildConfig
import io.github.webhookstudios.cocoon.CocoonApp
import io.github.webhookstudios.cocoon.R
import io.github.webhookstudios.cocoon.convert.Files
import io.github.webhookstudios.cocoon.core.Core
import io.github.webhookstudios.cocoon.core.Kind
import io.github.webhookstudios.cocoon.core.KindInfo
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
fun HomePage(onPick: () -> Unit, onPhone: () -> Unit) {
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp, 8.dp, 20.dp, 24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        // On a short screen (a phone on its side) the button matters more than the picture.
        if (androidx.compose.ui.platform.LocalConfiguration.current.screenHeightDp >= 520) {
            Gap(24.dp)
            Box(Modifier.size(96.dp).clip(RoundedCornerShape(28.dp)).background(sedge.tint), contentAlignment = Alignment.Center) {
                Glyph(R.drawable.ic_cocoon, null, tint = sedge.accent, size = 56.dp)
            }
            Gap(20.dp)
        } else Gap(8.dp)
        Text("Turn a file into the one you need", style = MaterialTheme.typography.headlineMedium, textAlign = TextAlign.Center, modifier = Modifier.semantics { heading() })
        Gap(8.dp)
        Text(
            "Videos, music, pictures and PDFs, converted right here on your phone. Nothing is uploaded.",
            style = MaterialTheme.typography.bodyLarge, color = sedge.muted, textAlign = TextAlign.Center,
        )
        Gap(24.dp)
        Button(
            onClick = onPick,
            modifier = Modifier.fillMaxWidth(),
            colors = ButtonDefaults.buttonColors(containerColor = sedge.accentBg, contentColor = sedge.accentFg),
        ) {
            Glyph(R.drawable.ph_file_arrow_up, null, tint = sedge.accentFg, size = 20.dp)
            HGap(8.dp)
            Text("Choose files", style = MaterialTheme.typography.labelLarge)
        }
        Gap(10.dp)
        Text(
            "Or open another app, tap Share, and pick Cocoon.",
            style = MaterialTheme.typography.bodyMedium, color = sedge.muted, textAlign = TextAlign.Center,
        )
        Gap(28.dp)
        Card {
            Text("Ideas", style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
            Gap(8.dp)
            for ((icon, text) in listOf(
                R.drawable.ph_file_video to "Shrink a long video so it sends in a message",
                R.drawable.ph_image to "Turn HEIC and AVIF photos into JPEGs",
                R.drawable.ph_file_audio to "Take the sound out of a video as MP3",
                R.drawable.ph_file_pdf to "Join pictures or PDFs into one PDF",
            )) {
                Row(Modifier.padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                    Glyph(icon, null, tint = sedge.accent, size = 20.dp)
                    HGap(10.dp)
                    Text(text, style = MaterialTheme.typography.bodyMedium)
                }
            }
        }
        Gap(12.dp)
        TextButton(onClick = onPhone) {
            Glyph(R.drawable.ph_device_mobile, null, tint = sedge.accent, size = 18.dp)
            HGap(6.dp)
            Text("What works on a phone", color = sedge.accent)
        }
    }
}

/** Which conversions this phone does, and which still need Cocoon on a computer. */
@Composable
fun PhonePage() {
    val kinds by produceState<List<KindInfo>>(emptyList()) { value = withContext(Dispatchers.IO) { Core.get("kinds") } }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp, 4.dp, 16.dp, 24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(
            "Cocoon on a phone uses the phone's own video and sound encoders and the same picture and PDF engines as Cocoon on a computer. " +
                "Some formats need tools only a computer has; they show here so you know where to find them.",
            style = MaterialTheme.typography.bodyMedium, color = sedge.muted,
        )
        for (k in kinds) {
            val kind = Kind.of(k.kind) ?: continue
            Card {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Glyph(kindIcon(kind), null, tint = sedge.accent)
                    HGap(10.dp)
                    Text(k.title, style = MaterialTheme.typography.titleLarge, modifier = Modifier.semantics { heading() })
                }
                if (k.phone.isNotEmpty()) {
                    Gap(10.dp)
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Glyph(R.drawable.ph_device_mobile, null, tint = sedge.accent, size = 16.dp)
                        HGap(6.dp)
                        Text("On this phone", style = MaterialTheme.typography.labelLarge)
                    }
                    Gap(6.dp)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) { k.phone.forEach { Tag(it, sedge.ink) } }
                }
                if (k.desktop.isNotEmpty()) {
                    Gap(10.dp)
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Glyph(R.drawable.ph_desktop, null, tint = sedge.muted, size = 16.dp)
                        HGap(6.dp)
                        Text("On a computer only, for now", style = MaterialTheme.typography.labelLarge, color = sedge.muted)
                    }
                    Gap(6.dp)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) { k.desktop.forEach { Tag(it) } }
                }
                if (kind == Kind.Document || kind == Kind.Spreadsheet) {
                    Gap(8.dp)
                    Text(
                        if (kind == Kind.Document) "Plain text and web pages come from DOCX, ODT, Markdown, text and web files." else "CSV, XLSX and web pages come from XLSX, XLS, ODS and CSV files.",
                        style = MaterialTheme.typography.bodySmall, color = sedge.muted,
                    )
                }
            }
        }
        if (kinds.isNotEmpty()) {
            Text(
                "Cocoon for Windows, Mac and Linux is free at webhookstudioapps.netlify.app.",
                style = MaterialTheme.typography.bodySmall, color = sedge.muted,
            )
        }
    }
}

@Composable
fun SettingsPage(onPhone: () -> Unit, onPolicies: () -> Unit) {
    val ctx = LocalContext.current
    val settings = CocoonApp.settings
    val look by settings.look.collectAsStateWithLifecycle()
    var tree by remember { mutableStateOf(settings.saveTree) }
    var label by remember { mutableStateOf(settings.saveLabel) }
    val pickFolder = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) {
            runCatching { ctx.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION) }
            val name = Files.treeLabel(ctx, uri)
            settings.saveTree = uri.toString(); settings.saveLabel = name
            tree = settings.saveTree; label = name
        }
    }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp, 4.dp, 16.dp, 24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Card {
            Text("Save results in", style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
            Gap(8.dp)
            Choice("Download › Cocoon", "Where your files app finds downloads", tree.isEmpty()) {
                settings.saveTree = ""; settings.saveLabel = ""; tree = ""; label = ""
            }
            Choice(if (tree.isEmpty()) "A folder you choose" else label, if (tree.isEmpty()) "Pick any folder on the phone or a memory card" else "Tap to pick another folder", tree.isNotEmpty()) {
                pickFolder.launch(null)
            }
        }
        Card {
            Text("Look", style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
            Gap(10.dp)
            SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
                val opts = listOf("system" to "System", "light" to "Light", "dark" to "Dark")
                opts.forEachIndexed { i, (key, text) ->
                    SegmentedButton(
                        selected = look.scheme == key,
                        onClick = { settings.setLook(look.copy(scheme = key)) },
                        shape = SegmentedButtonDefaults.itemShape(i, opts.size),
                        colors = SegmentedButtonDefaults.colors(activeContainerColor = sedge.tint, activeContentColor = sedge.ink),
                    ) { Text(text) }
                }
            }
            Gap(14.dp)
            Text("Theme", style = MaterialTheme.typography.labelLarge)
            Gap(8.dp)
            val systemDark = androidx.compose.foundation.isSystemInDarkTheme()
            FlowRow(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                for ((key, def) in Themes.all) {
                    val p = remember(key, look.scheme, systemDark) { palette(key, look.scheme, "", systemDark) }
                    val chosen = look.theme == key
                    Box(
                        Modifier
                            .size(44.dp)
                            .clip(CircleShape)
                            .background(p.page)
                            .border(if (chosen) 3.dp else 1.dp, if (chosen) sedge.accentBg else sedge.line, CircleShape)
                            .selectable(chosen, role = Role.RadioButton) { settings.setLook(look.copy(theme = key)) }
                            .semantics { contentDescription = def.label },
                        contentAlignment = Alignment.Center,
                    ) {
                        Box(Modifier.size(20.dp).clip(CircleShape).background(p.accentBg))
                    }
                }
            }
            Gap(8.dp)
            Text(Themes.all[look.theme]?.label ?: "", style = MaterialTheme.typography.bodySmall, color = sedge.muted)
        }
        Card {
            Text("About", style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
            Gap(6.dp)
            Text("Cocoon ${BuildConfig.VERSION_NAME} for Android, by Webhook Studios.", style = MaterialTheme.typography.bodyMedium)
            Text("Free software under the GNU GPL, version 2 or later. Everything is converted on this phone; nothing is sent anywhere.", style = MaterialTheme.typography.bodySmall, color = sedge.muted)
            Gap(8.dp)
            androidx.compose.foundation.layout.FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = onPhone) { Text("What works on a phone") }
                OutlinedButton(onClick = onPolicies) { Text("Privacy and licenses") }
            }
        }
    }
}

@Composable
private fun Choice(title: String, detail: String, chosen: Boolean, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).selectable(chosen, role = Role.RadioButton, onClick = onClick).padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.size(20.dp).clip(CircleShape).border(2.dp, if (chosen) sedge.accentBg else sedge.muted, CircleShape),
            contentAlignment = Alignment.Center,
        ) { if (chosen) Box(Modifier.size(10.dp).clip(CircleShape).background(sedge.accentBg)) }
        HGap()
        Column(Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.bodyLarge)
            Text(detail, style = MaterialTheme.typography.bodySmall, color = sedge.muted)
        }
    }
}
