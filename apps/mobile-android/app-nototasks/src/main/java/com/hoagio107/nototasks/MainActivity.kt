package com.hoagio107.nototasks

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.core.content.ContextCompat
import com.notoplus.feature.tasks.NotoTasksRootScreen
import com.notoplus.feature.tasks.TasksTab
import com.notoplus.feature.tasks.TasksViewModel
import com.notoplus.feature.widget.QuickNotifManager

class MainActivity : ComponentActivity() {
    private val vm: TasksViewModel by viewModels()

    private val requestNotifPermission = registerForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (!granted) {
            Log.i(TAG, "POST_NOTIFICATIONS denied by user; alarm permission card remains available in Settings")
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        maybeRequestNotifications()

        val launchedFromHistory = (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0
        if (savedInstanceState == null && !launchedFromHistory) {
            consumeDeepLink(intent)
        }

        setContent {
            NotoTasksRootScreen(
                vm = vm,
                embeddedPCloudClientId = BuildConfig.PCLOUD_CLIENT_ID,
                embeddedGoogleClientId = BuildConfig.GOOGLE_TASKS_CLIENT_ID,
                pcloudRedirectUri = BuildConfig.PCLOUD_REDIRECT_URI,
                googleRedirectUri = BuildConfig.GOOGLE_REDIRECT_URI,
                updateHandler = FlavorUpdateHandler,
            )
        }
    }

    override fun onResume() {
        super.onResume()
        vm.onForegroundResume()
        QuickNotifManager.resurfaceNowOrSchedulePending(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        consumeDeepLink(intent)
    }

    private fun consumeDeepLink(srcIntent: Intent?) {
        val uri = srcIntent?.data ?: return
        srcIntent.data = null
        handleDeepLink(uri)
    }

    private fun handleDeepLink(uri: Uri) {
        if (uri.scheme != "nototasks") return
        when (uri.host) {
            "pcloud-callback" -> vm.handlePCloudCallback(uri, BuildConfig.PCLOUD_CLIENT_ID)
            "google-callback" -> vm.handleGoogleTasksCallback(uri)
            "quick-add" -> {
                val dateMs = uri.getQueryParameter("dateMs")?.toLongOrNull()
                val forceInbox = uri.getQueryParameter("inbox") == "1"
                vm.setQuickAddOpen(true, defaultDateMs = dateMs, forceInbox = forceInbox)
            }
            "today" -> vm.selectTab(TasksTab.TODAY, resetDateToToday = true)
            "inbox" -> vm.selectTab(TasksTab.INBOX)
            "calendar" -> {
                vm.selectTab(TasksTab.TODAY)
                vm.setMonthCalendarExpanded(true)
            }
            "overdue" -> vm.selectTab(TasksTab.OVERDUE)
            "upcoming" -> vm.selectTab(TasksTab.UPCOMING)
            "pomodoro" -> vm.selectTab(TasksTab.POMODORO)
            "widgets" -> vm.selectTab(TasksTab.WIDGETS)
            "settings" -> vm.selectTab(TasksTab.SETTINGS)
            "task" -> {
                val id = uri.pathSegments.firstOrNull()
                if (!id.isNullOrBlank()) vm.openTaskDetail(id)
            }
        }
    }

    private fun maybeRequestNotifications() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val granted = ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED
            if (!granted) {
                requestNotifPermission.launch(Manifest.permission.POST_NOTIFICATIONS)
            }
        }
    }

    private companion object {
        const val TAG = "NotoTasksMain"
    }
}
