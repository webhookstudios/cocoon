package io.github.webhookstudios.cocoon.core

/** Cocoon's shared Rust code (rust/src/lib.rs): one door, JSON in and out. May block. */
object Native {
    init {
        System.loadLibrary("cocoon_mobile")
    }

    @JvmStatic
    external fun call(method: String, args: String): String
}
