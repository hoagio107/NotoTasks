package expo.modules.notowidget

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

internal data class QuickNotifConfig(
  val isEnabled: Boolean,
  val resurfaceMinutes: Int,
  val resurfaceAtMs: Long
)

internal object QuickNotifPrefs {
  private const val PREFS_NAME = "NotoQuickNotifPrefs"
  private const val KEY_ENABLED = "quick_notif_enabled"
  private const val KEY_RESURFACE_MINUTES = "quick_notif_resurface_minutes"
  private const val KEY_RESURFACE_AT_MS = "quick_notif_resurface_at_ms"
  private const val KEY_PENDING_QUICK_ADDS = "pending_quick_adds_json"
  private const val KEY_LAST_ADDED_TEXT = "last_added_text"
  private const val KEY_LAST_ADDED_AT_MS = "last_added_at_ms"

  const val DEFAULT_RESURFACE_MINUTES = 15
  private const val CONFIRMATION_TTL_MS = 10_000L

  fun readConfig(context: Context): QuickNotifConfig {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    return QuickNotifConfig(
      isEnabled = prefs.getBoolean(KEY_ENABLED, true),
      resurfaceMinutes = prefs.getInt(KEY_RESURFACE_MINUTES, DEFAULT_RESURFACE_MINUTES).coerceAtLeast(0),
      resurfaceAtMs = prefs.getLong(KEY_RESURFACE_AT_MS, 0L)
    )
  }

  fun saveConfig(context: Context, isEnabled: Boolean, resurfaceMinutes: Int) {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    prefs.edit()
      .putBoolean(KEY_ENABLED, isEnabled)
      .putInt(KEY_RESURFACE_MINUTES, resurfaceMinutes.coerceAtLeast(0))
      .apply()
  }

  fun setResurfaceAtMs(context: Context, timestampMs: Long) {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    prefs.edit().putLong(KEY_RESURFACE_AT_MS, timestampMs).apply()
  }

  fun recordConfirmation(context: Context, text: String, nowMs: Long) {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    prefs.edit()
      .putString(KEY_LAST_ADDED_TEXT, text.trim())
      .putLong(KEY_LAST_ADDED_AT_MS, nowMs)
      .apply()
  }

  fun readRecentConfirmation(context: Context, nowMs: Long = System.currentTimeMillis()): String? {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val text = prefs.getString(KEY_LAST_ADDED_TEXT, null)?.trim().orEmpty()
    val ts = prefs.getLong(KEY_LAST_ADDED_AT_MS, 0L)
    if (text.isEmpty() || nowMs - ts > CONFIRMATION_TTL_MS) return null
    return text
  }

  @Synchronized
  fun enqueuePendingQuickAdd(context: Context, text: String, timestampMs: Long) {
    val clean = text.trim()
    if (clean.isEmpty()) return
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val raw = prefs.getString(KEY_PENDING_QUICK_ADDS, "[]") ?: "[]"
    val queue = try {
      JSONArray(raw)
    } catch (_: Exception) {
      JSONArray()
    }
    val entry = JSONObject().apply {
      put("text", clean)
      put("timestamp", timestampMs)
    }
    queue.put(entry)
    prefs.edit().putString(KEY_PENDING_QUICK_ADDS, queue.toString()).commit()
  }

  @Synchronized
  fun drainPendingQuickAdds(context: Context): String {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val raw = prefs.getString(KEY_PENDING_QUICK_ADDS, "[]") ?: "[]"
    prefs.edit().remove(KEY_PENDING_QUICK_ADDS).commit()
    return raw
  }
}
