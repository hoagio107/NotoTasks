package com.notoplus.core.rust

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.withContext
import uniffi.notoplus_mobile_ffi.MobileAuthEngine
import uniffi.notoplus_mobile_ffi.TasksMobileEngine
import java.io.File

enum class AppThemeMode(val wire: String) {
    SYSTEM("system"),
    LIGHT("light"),
    DARK("dark");

    companion object {
        fun fromWire(value: String?): AppThemeMode = entries.firstOrNull { it.wire == value } ?: SYSTEM
    }
}

enum class AppLocale(val wire: String) {
    VI("vi"),
    EN("en");

    companion object {
        fun fromWire(value: String?): AppLocale = if (value.equals("en", ignoreCase = true)) EN else VI
    }
}

enum class AppDateFormat(val wire: String, val pattern: String) {
    DMY("dmy", "dd/MM/yyyy"),
    MDY("mdy", "MM/dd/yyyy");

    companion object {
        fun fromWire(value: String?): AppDateFormat = if (value.equals("mdy", ignoreCase = true)) MDY else DMY
    }
}

/**
 * Process-wide lazy holder for NotoTasks Rust UniFFI engines, app preferences, and refresh bus.
 */
object NotoCoreRuntime {
    private const val PREFS_NAME = "notoplus_app_prefs_v1"
    private const val KEY_THEME = "theme_mode"
    private const val KEY_LOCALE = "locale_mode"
    private const val KEY_DATE_FORMAT = "date_format"
    private const val KEY_SHOW_LUNAR = "show_lunar"
    private const val KEY_GROUP_TIME_BLOCKS = "group_time_blocks"
    private const val KEY_SHOW_COMPLETED = "show_completed_tasks"
    private const val KEY_SHOW_DESCRIPTIONS = "show_descriptions"
    private const val KEY_SHOW_TAGS = "show_tags"
    private const val KEY_SHOW_PROJECTS = "show_projects"
    private const val KEY_SHOW_SUBTASKS_INLINE = "show_subtasks_inline"
    private const val KEY_SYNC_INTERVAL_MINS = "sync_interval_minutes"
    private const val KEY_TASKS_LAST_SYNC = "tasks_last_sync_ms"
    private const val KEY_PCLOUD_CLIENT_OVERRIDE = "pcloud_client_id_override"
    private const val KEY_GOOGLE_CLIENT_OVERRIDE = "google_client_id_override"

    private val lock = Any()

    @Volatile
    private var authInstance: MobileAuthEngine? = null

    @Volatile
    private var tasksInstance: TasksMobileEngine? = null

    private val _tasksRefreshEvents = MutableSharedFlow<Unit>(extraBufferCapacity = 4)
    val tasksRefreshEvents: SharedFlow<Unit> = _tasksRefreshEvents.asSharedFlow()

    fun notifyTasksChangedExternally() {
        _tasksRefreshEvents.tryEmit(Unit)
    }

    fun dataDir(context: Context): File = File(context.applicationContext.filesDir, "notoplus_data").apply { mkdirs() }

    fun vaultDir(context: Context): File = File(context.applicationContext.filesDir, "vault").apply { mkdirs() }

    fun authEngine(context: Context): MobileAuthEngine {
        authInstance?.let { return it }
        synchronized(lock) {
            authInstance?.let { return it }
            val appCtx = context.applicationContext
            val engine = MobileAuthEngine(
                dataDir = dataDir(appCtx).absolutePath,
                vaultDir = vaultDir(appCtx).absolutePath,
                secretBridge = AndroidKeystoreVault(appCtx),
            )
            authInstance = engine
            return engine
        }
    }

    fun tasksEngine(context: Context): TasksMobileEngine {
        tasksInstance?.let { return it }
        synchronized(lock) {
            tasksInstance?.let { return it }
            val appCtx = context.applicationContext
            val engine = TasksMobileEngine(
                vaultDir = vaultDir(appCtx).absolutePath,
                auth = authEngine(appCtx),
            )
            tasksInstance = engine
            return engine
        }
    }

    suspend fun <T> onIo(block: () -> T): T = withContext(Dispatchers.IO) { block() }

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    fun readThemeMode(context: Context): AppThemeMode =
        AppThemeMode.fromWire(prefs(context).getString(KEY_THEME, AppThemeMode.SYSTEM.wire))

    fun saveThemeMode(context: Context, mode: AppThemeMode) {
        prefs(context).edit().putString(KEY_THEME, mode.wire).apply()
    }

    fun readLocale(context: Context): AppLocale =
        AppLocale.fromWire(prefs(context).getString(KEY_LOCALE, AppLocale.VI.wire))

    fun saveLocale(context: Context, locale: AppLocale) {
        prefs(context).edit().putString(KEY_LOCALE, locale.wire).apply()
    }

    fun readDateFormat(context: Context): AppDateFormat =
        AppDateFormat.fromWire(prefs(context).getString(KEY_DATE_FORMAT, AppDateFormat.DMY.wire))

    fun saveDateFormat(context: Context, fmt: AppDateFormat) {
        prefs(context).edit().putString(KEY_DATE_FORMAT, fmt.wire).apply()
    }

    fun readShowLunar(context: Context): Boolean = prefs(context).getBoolean(KEY_SHOW_LUNAR, true)

    fun saveShowLunar(context: Context, show: Boolean) {
        prefs(context).edit().putBoolean(KEY_SHOW_LUNAR, show).apply()
    }

    fun readGroupTimeBlocks(context: Context): Boolean = prefs(context).getBoolean(KEY_GROUP_TIME_BLOCKS, true)

    fun saveGroupTimeBlocks(context: Context, group: Boolean) {
        prefs(context).edit().putBoolean(KEY_GROUP_TIME_BLOCKS, group).apply()
    }

    fun readShowCompleted(context: Context): Boolean = prefs(context).getBoolean(KEY_SHOW_COMPLETED, true)

    fun saveShowCompleted(context: Context, show: Boolean) {
        prefs(context).edit().putBoolean(KEY_SHOW_COMPLETED, show).apply()
    }

    fun readShowDescriptions(context: Context): Boolean = prefs(context).getBoolean(KEY_SHOW_DESCRIPTIONS, false)

    fun saveShowDescriptions(context: Context, show: Boolean) {
        prefs(context).edit().putBoolean(KEY_SHOW_DESCRIPTIONS, show).apply()
    }

    fun readShowTags(context: Context): Boolean = prefs(context).getBoolean(KEY_SHOW_TAGS, true)

    fun saveShowTags(context: Context, show: Boolean) {
        prefs(context).edit().putBoolean(KEY_SHOW_TAGS, show).apply()
    }

    fun readShowProjects(context: Context): Boolean = prefs(context).getBoolean(KEY_SHOW_PROJECTS, true)

    fun saveShowProjects(context: Context, show: Boolean) {
        prefs(context).edit().putBoolean(KEY_SHOW_PROJECTS, show).apply()
    }

    fun readShowSubtasksInline(context: Context): Boolean = prefs(context).getBoolean(KEY_SHOW_SUBTASKS_INLINE, false)

    fun saveShowSubtasksInline(context: Context, show: Boolean) {
        prefs(context).edit().putBoolean(KEY_SHOW_SUBTASKS_INLINE, show).apply()
    }

    fun readSyncIntervalMinutes(context: Context): Int = prefs(context).getInt(KEY_SYNC_INTERVAL_MINS, 30)

    fun saveSyncIntervalMinutes(context: Context, minutes: Int) {
        prefs(context).edit().putInt(KEY_SYNC_INTERVAL_MINS, minutes).apply()
    }

    fun readTasksLastSyncMs(context: Context): Long = prefs(context).getLong(KEY_TASKS_LAST_SYNC, 0L)

    fun saveTasksLastSyncMs(context: Context, ms: Long) {
        prefs(context).edit().putLong(KEY_TASKS_LAST_SYNC, ms).apply()
    }

    fun readPCloudClientIdOverride(context: Context): String =
        prefs(context).getString(KEY_PCLOUD_CLIENT_OVERRIDE, "")?.trim().orEmpty()

    fun savePCloudClientIdOverride(context: Context, id: String) {
        prefs(context).edit().putString(KEY_PCLOUD_CLIENT_OVERRIDE, id.trim()).apply()
    }

    fun readGoogleClientIdOverride(context: Context): String =
        prefs(context).getString(KEY_GOOGLE_CLIENT_OVERRIDE, "")?.trim().orEmpty()

    fun saveGoogleClientIdOverride(context: Context, id: String) {
        prefs(context).edit().putString(KEY_GOOGLE_CLIENT_OVERRIDE, id.trim()).apply()
    }
}
