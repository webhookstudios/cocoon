package io.github.webhookstudios.cocoon.ui

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Scaffold
import androidx.compose.ui.unit.dp
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.webhookstudios.cocoon.R
import io.github.webhookstudios.cocoon.convert.Converter
import io.github.webhookstudios.cocoon.convert.Phase

enum class Page { Main, Settings, Phone, Policies }

/** What the file picker offers: everything Cocoon reads on a phone. */
val PICKABLE = arrayOf(
    "video/*", "audio/*", "image/*", "application/pdf", "text/*", "application/ogg",
    "application/msword", "application/vnd.ms-excel",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.oasis.opendocument.text", "application/vnd.oasis.opendocument.spreadsheet",
)

@Composable
fun App(onDone: () -> Unit) {
    val state by Converter.state.collectAsStateWithLifecycle()
    var page by rememberSaveable { mutableStateOf(Page.Main) }
    val snack = remember { SnackbarHostState() }
    val ctx = LocalContext.current
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { Converter.add(it) }
    val askNotes = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { Converter.start() }
    val convert = {
        if (Build.VERSION.SDK_INT >= 33 && ContextCompat.checkSelfPermission(ctx, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            // Only to show progress while Cocoon is out of sight; converting goes ahead either way.
            askNotes.launch(Manifest.permission.POST_NOTIFICATIONS)
        } else {
            Converter.start()
        }
    }

    LaunchedEffect(state.message) {
        state.message?.let {
            Converter.shown()
            snack.showSnackbar(it)
        }
    }
    // Policies opens from Settings, so it goes back there.
    val back = { page = if (page == Page.Policies) Page.Settings else Page.Main }
    BackHandler(page != Page.Main) { back() }

    Scaffold(
        containerColor = sedge.page,
        snackbarHost = { SnackbarHost(snack) },
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        when (page) { Page.Main -> "Cocoon"; Page.Settings -> "Settings"; Page.Phone -> "On this phone"; Page.Policies -> "Policies" },
                        style = MaterialTheme.typography.headlineSmall,
                    )
                },
                navigationIcon = {
                    if (page != Page.Main) IconButton(onClick = { back() }) { Glyph(R.drawable.ph_arrow_left, "Back") }
                },
                actions = {
                    if (page == Page.Main) {
                        if (state.count > 0 && state.phase != Phase.Running) IconButton(onClick = { pick.launch(PICKABLE) }) { Glyph(R.drawable.ph_plus, "Add files") }
                        IconButton(onClick = { page = Page.Settings }) { Glyph(R.drawable.ph_gear_six, "Settings") }
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(containerColor = sedge.page, titleContentColor = sedge.ink),
            )
        },
        bottomBar = {
            if (page == Page.Main && state.count > 0) QueueBar(state, onConvert = convert, onDone = onDone)
        },
    ) { pad ->
        // On wide screens the page stays a comfortable reading width, in the middle.
        Box(Modifier.fillMaxSize().padding(pad), contentAlignment = androidx.compose.ui.Alignment.TopCenter) {
          Box(Modifier.widthIn(max = 720.dp).fillMaxSize()) {
            when (page) {
                Page.Main -> if (state.count == 0 && state.adding == 0) HomePage(onPick = { pick.launch(PICKABLE) }, onPhone = { page = Page.Phone }) else QueuePage(state)
                Page.Settings -> SettingsPage(onPhone = { page = Page.Phone }, onPolicies = { page = Page.Policies })
                Page.Phone -> PhonePage()
                Page.Policies -> PoliciesPage()
            }
          }
        }
    }
}
