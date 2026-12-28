package io.github.webhookstudios.cocoon.core

import android.content.Context
import android.content.SharedPreferences
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

/** The look, where results go, and the last format and options picked for each kind of file. */
data class Look(val theme: String = "sedge", val scheme: String = "system", val accent: String = "")

class Settings(ctx: Context) {
    private val prefs: SharedPreferences = ctx.getSharedPreferences("cocoon", Context.MODE_PRIVATE)
    private val _look = MutableStateFlow(readLook())
    val look: StateFlow<Look> = _look

    private fun readLook() = Look(prefs.getString("theme", "sedge")!!, prefs.getString("scheme", "system")!!, prefs.getString("accent", "")!!)

    fun setLook(l: Look) {
        prefs.edit().putString("theme", l.theme).putString("scheme", l.scheme).putString("accent", l.accent).apply()
        _look.value = l
    }

    /** A folder picked with the system's folder picker, or empty for Download › Cocoon. */
    var saveTree: String
        get() = prefs.getString("save_tree", "")!!
        set(v) = prefs.edit().putString("save_tree", v).apply()

    var saveLabel: String
        get() = prefs.getString("save_label", "")!!
        set(v) = prefs.edit().putString("save_label", v).apply()

    fun target(kind: Kind): String? = prefs.getString("target_${kind.key}", null)

    fun options(kind: Kind): Map<String, JsonElement> =
        prefs.getString("opts_${kind.key}", null)?.let { runCatching { Core.json.parseToJsonElement(it) as JsonObject }.getOrNull() } ?: emptyMap()

    fun remember(kind: Kind, target: String, opts: Map<String, JsonElement>) {
        prefs.edit().putString("target_${kind.key}", target).putString("opts_${kind.key}", JsonObject(opts).toString()).apply()
    }
}
