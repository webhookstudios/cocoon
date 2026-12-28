package io.github.webhookstudios.cocoon.ui

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

private const val SITE = "https://webhookstudioapps.netlify.app"
private const val SOURCE = "https://github.com/webhookstudios/cocoon/tree/main/android"
private const val UPDATED = "December 28, 2026"

private val PRIVACY = listOf(
    "The short version" to listOf("Cocoon has no accounts, no ads, no analytics and no tracking. It never goes online: every file is converted on your phone, and nothing is sent to webhookstudios or anyone else."),
    "What Cocoon reads" to listOf(
        "Only the files you pick in Cocoon or share to it. Videos and sound are read where they are; other files are copied into Cocoon's private storage while they convert, and those copies are deleted the next time Cocoon starts.",
        "Pictures lose their location and camera details when converted, because Cocoon writes a fresh file.",
    ),
    "What Cocoon keeps" to listOf(
        "• What you convert, in Download › Cocoon or the folder you choose. Those files are yours; removing Cocoon doesn't delete them.",
        "• Your settings: the look, the save folder, and the format and options you last chose for each kind of file. If your phone's own backup is turned on, Android includes these settings in it. You control that in your phone's settings.",
    ),
    "Sharing" to listOf("When you tap Share, Android hands the converted files to the app you pick. That app's own policy applies."),
    "Children" to listOf("Cocoon is not directed at children under 13 and does not collect information from anyone."),
    "Changes" to listOf("If this changes, the date at the top changes too, and the update ships with a new version of Cocoon."),
)

private val TERMS = listOf(
    "Free software" to listOf("Cocoon is free software released under the GNU General Public License, version 2 or later (GPL-2.0-or-later). You may use, study, share and change it under that license. Because it includes the LAME MP3 encoder (LGPL), copies of this app as a whole are shared under version 3 of the GPL."),
    "No warranty" to listOf("As the license says, Cocoon is provided “as is”, without warranty of any kind, express or implied, including fitness for a particular purpose. To the extent the law allows, webhookstudios is not liable for any loss or damage from using it. Keep your originals until you've checked what Cocoon made."),
    "Your files" to listOf("Only convert files you have the right to use. What you make with Cocoon is yours; Cocoon claims nothing in it."),
    "Trademarks and affiliation" to listOf("Android is a trademark of Google LLC. Other names belong to their owners. webhookstudios is an independent project and is not affiliated with or endorsed by Google."),
)

private val CREDITS = listOf(
    "Cocoon" to listOf("© webhookstudios. Licensed under GPL-2.0-or-later."),
    "Fonts and icons" to listOf(
        "• Young Serif, by Bastien Sozeau, under the SIL Open Font License 1.1.",
        "• Public Sans, by the U.S. Web Design System, under the SIL Open Font License 1.1.",
        "• Phosphor Icons, under the MIT License.",
    ),
    "Open-source libraries" to listOf(
        "Cocoon is built with these projects, among others. Thank you to everyone who works on them.",
        "• AndroidX, including Jetpack Compose and Media3 (Apache-2.0): the app, and video and sound conversion.",
        "• Kotlin and its coroutines and serialization libraries (Apache-2.0).",
        "• LAME, through mp3lame-encoder (LGPL): MP3 files.",
        "• flacenc (Apache-2.0): FLAC files.",
        "• image, with zune-jpeg, png, tiff, gif, webp, ravif and rav1e (MIT, Apache-2.0, BSD): pictures.",
        "• libwebp (BSD-3-Clause), resvg and usvg (MIT or Apache-2.0), tiny-skia (BSD-3-Clause): WebP and SVG.",
        "• lopdf (MIT), hayro (MIT or Apache-2.0): PDFs.",
        "• calamine (MIT), quick-xml (MIT), pulldown-cmark (MIT), csv (MIT or Unlicense): documents and sheets.",
        "• jni (MIT or Apache-2.0): joins the app to its shared Rust code.",
        "• option-ext (MPL-2.0), and many small libraries under MIT, Apache-2.0, BSD, Zlib and Unicode licenses.",
    ),
)

private val LICENSES = listOf(
    "GPL 2.0" to "gpl-2.0.txt",
    "GPL 3.0" to "gpl-3.0.txt",
    "LGPL 3.0" to "lgpl-3.0.txt",
)

private fun open(ctx: Context, url: String) {
    runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }
}

@Composable
private fun Chip(label: String, chosen: Boolean, onClick: () -> Unit) = FilterChip(
    selected = chosen, onClick = onClick, label = { Text(label) },
    colors = FilterChipDefaults.filterChipColors(selectedContainerColor = sedge.tint, selectedLabelColor = sedge.ink, labelColor = sedge.ink),
)

@Composable
private fun Head(text: String) = Text(text, Modifier.padding(top = 18.dp, bottom = 4.dp).semantics { heading() }, style = MaterialTheme.typography.titleMedium)

@Composable
private fun Para(text: String) = Text(text, Modifier.padding(vertical = 3.dp), style = MaterialTheme.typography.bodyMedium)

/** Privacy, terms, credits and the licenses that must come with the app. */
@Composable
fun PoliciesPage() {
    var tab by rememberSaveable { mutableIntStateOf(0) }
    var which by rememberSaveable { mutableIntStateOf(0) }
    val ctx = LocalContext.current
    val license = remember(which) {
        ctx.assets.open(LICENSES[which].second).bufferedReader().use { it.readText() }
            .split(Regex("\\n\\s*\\n")).map { it.trim().replace(Regex("\\s+"), " ") }.filter { it.isNotEmpty() }
    }
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("Privacy", "Terms", "Credits", "Licenses").forEachIndexed { i, name -> Chip(name, tab == i) { tab = i } }
        }
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp).padding(bottom = 32.dp)) {
            if (tab == 3) {
                Para("Cocoon is shared under GPL 2.0 or later. It includes the LAME MP3 encoder, which is under the LGPL, a license that builds on GPL 3.0. All three are here, as they require.")
                Row(Modifier.horizontalScroll(rememberScrollState()).padding(vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    LICENSES.forEachIndexed { i, (name, _) -> Chip(name, which == i) { which = i } }
                }
                license.forEach { Para(it) }
                TextButton(onClick = { open(ctx, SOURCE) }) { Text("Source code", color = sedge.accent) }
                return@Column
            }
            Text("Last updated $UPDATED", Modifier.padding(top = 8.dp), style = MaterialTheme.typography.bodySmall, color = sedge.muted)
            listOf(PRIVACY, TERMS, CREDITS)[tab].forEach { (title, body) ->
                Head(title)
                body.forEach { Para(it) }
            }
            FlowRow(Modifier.padding(top = 16.dp)) {
                TextButton(onClick = { open(ctx, "$SITE/privacy.html") }) { Text("Website privacy", color = sedge.accent) }
                TextButton(onClick = { open(ctx, "$SITE/terms.html") }) { Text("Website terms", color = sedge.accent) }
                TextButton(onClick = { open(ctx, SOURCE) }) { Text("Source code", color = sedge.accent) }
            }
        }
    }
}
