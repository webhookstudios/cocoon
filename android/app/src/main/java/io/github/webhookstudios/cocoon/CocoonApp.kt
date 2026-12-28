package io.github.webhookstudios.cocoon

import android.app.Application
import io.github.webhookstudios.cocoon.convert.Converter
import io.github.webhookstudios.cocoon.core.Settings

class CocoonApp : Application() {
    override fun onCreate() {
        super.onCreate()
        settings = Settings(this)
        Converter.init(this)
    }

    companion object {
        lateinit var settings: Settings
            private set
    }
}
