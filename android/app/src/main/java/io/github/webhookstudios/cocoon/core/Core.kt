package io.github.webhookstudios.cocoon.core

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

class CoreError(message: String) : Exception(message)

/** Calls into the Rust side. Everything here may block: call it off the main thread. */
object Core {
    val json = Json { ignoreUnknownKeys = true; explicitNulls = false }

    fun ask(method: String, args: JsonObject = JsonObject(emptyMap())): JsonElement {
        val out = json.parseToJsonElement(Native.call(method, args.toString())).jsonObject
        out["err"]?.let { throw CoreError(it.jsonPrimitive.content) }
        return out["ok"] ?: JsonNull
    }

    inline fun <reified T> get(method: String, args: JsonObject = JsonObject(emptyMap())): T = json.decodeFromJsonElement(ask(method, args))

    fun args(vararg pairs: Pair<String, Any?>): JsonObject = buildJsonObject {
        for ((k, v) in pairs) put(k, toJson(v))
    }

    fun toJson(v: Any?): JsonElement = when (v) {
        null -> JsonNull
        is JsonElement -> v
        is String -> JsonPrimitive(v)
        is Number -> JsonPrimitive(v)
        is Boolean -> JsonPrimitive(v)
        is Map<*, *> -> JsonObject(v.entries.associate { (k, x) -> k.toString() to toJson(x) })
        is List<*> -> kotlinx.serialization.json.JsonArray(v.map { toJson(it) })
        else -> JsonPrimitive(v.toString())
    }
}

@Serializable
data class OptDef(
    val key: String,
    val label: String,
    /** "list", "text" or "switch". */
    val form: String,
    val choices: List<List<String>> = emptyList(),
    val default: JsonElement = JsonNull,
)

@Serializable
data class TargetDef(
    val key: String,
    val label: String,
    val ext: String,
    val many: Boolean = false,
    val options: List<OptDef> = emptyList(),
    /** False when only Cocoon on a computer can make it for now. */
    val phone: Boolean = true,
    val why: String = "",
)

@Serializable
data class TargetList(val title: String, val targets: List<TargetDef>, val default: String)

@Serializable
data class KindInfo(val kind: String, val title: String, val phone: List<String>, val desktop: List<String>)

@Serializable
data class Inspected(val kind: String? = null, val describe: String = "")

@Serializable
data class JobStatus(
    val state: String,
    val progress: Float? = null,
    val outputs: List<String> = emptyList(),
    val extras: List<String> = emptyList(),
    val error: String = "",
    val note: String = "",
)

@Serializable
data class Poll(val finished: Boolean, val jobs: Map<String, JobStatus>, val combines: List<JsonElement?> = emptyList())

@Serializable
data class TaskStatus(val done: Boolean, val progress: Float = 0f, val stopped: Boolean = false, val error: String? = null)

/** The kinds, in the order Cocoon shows them. */
enum class Kind(val key: String) {
    Video("video"), Audio("audio"), Image("image"), Document("document"), Presentation("presentation"), Spreadsheet("spreadsheet"), Pdf("pdf");

    val isMedia get() = this == Video || this == Audio

    companion object {
        fun of(key: String?) = entries.firstOrNull { it.key == key }
    }
}
