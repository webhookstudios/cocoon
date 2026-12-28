package io.github.webhookstudios.cocoon.convert

import kotlinx.serialization.json.JsonPrimitive

/** One tap for the usual cases. Each sets only the options the chosen format has. */
enum class Preset(val label: String, val detail: String) {
    Small("Smaller file", "As small as it can be while still looking fine"),
    Share("For sharing", "Looks good on any screen and is easy to send"),
    Best("Best quality", "Full size and the highest quality"),
}

object Presets {
    private val table: Map<String, Map<Preset, String>> = mapOf(
        "quality" to mapOf(Preset.Small to "small", Preset.Share to "balanced", Preset.Best to "high"),
        "video_size" to mapOf(Preset.Small to "480", Preset.Share to "720", Preset.Best to "original"),
        "fit" to mapOf(Preset.Small to "none", Preset.Share to "25", Preset.Best to "none"),
        "image_size" to mapOf(Preset.Small to "1280", Preset.Share to "original", Preset.Best to "original"),
        "gif_size" to mapOf(Preset.Small to "320", Preset.Share to "480", Preset.Best to "640"),
        "fps" to mapOf(Preset.Small to "8", Preset.Share to "12", Preset.Best to "15"),
        "dpi" to mapOf(Preset.Small to "96", Preset.Share to "150", Preset.Best to "300"),
    )

    /** What a preset sets for this group's format; empty when presets mean nothing for it. */
    fun values(g: Group, p: Preset): Map<String, JsonPrimitive> =
        g.chosen?.options.orEmpty().mapNotNull { o ->
            val v = table[o.key]?.get(p) ?: return@mapNotNull null
            if (o.choices.none { it.firstOrNull() == v }) return@mapNotNull null
            o.key to JsonPrimitive(v)
        }.toMap()

    /** Presets only show when they would change more than one thing, or quality. */
    fun apply(g: Group): Boolean = values(g, Preset.Share).let { it.size >= 2 || "quality" in it }

    /** The preset the group's settings match now, or null for custom settings. */
    fun current(g: Group): Preset? = Preset.entries.firstOrNull { p ->
        val v = values(g, p)
        v.isNotEmpty() && v.all { (k, value) -> g.text(k) == value.content }
    }
}
