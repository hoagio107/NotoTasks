package expo.modules.notowidget

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

internal data class WidgetDayTile(
  val dateKey: String,
  val dowLabel: String,
  val dayNum: String,
  val lunarShort: String,
  val hasPending: Boolean,
  val isToday: Boolean,
  val isSelected: Boolean
)

internal data class WidgetProjectItem(
  val id: String,
  val name: String,
  val color: String,
  val pendingCount: Int
)

internal data class WidgetDashboardState(
  val activeMode: String,
  val defaultMode: String,
  val headerTitle: String,
  val headerSubtitle: String,
  val isLight: Boolean,
  val showLunar: Boolean,
  val locale: String,
  val activeProjectId: String,
  val todayCount: Int,
  val unplannedCount: Int,
  val overdueCount: Int,
  val projectCount: Int,
  val todayLabel: String,
  val calendarLabel: String,
  val inboxLabel: String,
  val overdueLabel: String,
  val projectLabel: String,
  val quickAddPrompt: String,
  val emptyTitle: String,
  val addNowLabel: String,
  val selectedDateKey: String,
  val weekOffset: Int,
  val canPrevWeek: Boolean,
  val canNextWeek: Boolean,
  val monthLabel: String,
  val daySummaryTitle: String,
  val daySummaryCount: Int,
  val dayLunarFull: String,
  val weekDays: List<WidgetDayTile>,
  val projects: List<WidgetProjectItem>
)

internal object NotoWidgetPrefs {
  const val PREFS_NAME = "NotoWidgetPrefs"
  const val KEY_SNAPSHOT_JSON = "snapshot_json"
  const val KEY_PENDING_TOGGLES = "pending_toggles_json"
  const val KEY_ACTIVE_MODE = "active_widget_mode"
  const val KEY_ACTIVE_PROJECT_ID = "active_widget_project_id"
  const val KEY_LAST_DEFAULT_MODE = "last_default_mode"
  const val KEY_SELECTED_DATE_KEY = "selected_widget_date_key"
  const val KEY_WEEK_OFFSET = "selected_widget_week_offset"
  const val KEY_LAST_SEEN_TODAY = "last_seen_today_key"

  const val ACTION_ITEM_CLICK = "expo.modules.notowidget.ACTION_TOGGLE_TASK"
  const val ACTION_REFRESH_WIDGET = "expo.modules.notowidget.ACTION_REFRESH_WIDGET"
  const val ACTION_SWITCH_MODE = "expo.modules.notowidget.ACTION_SWITCH_MODE"
  const val ACTION_CYCLE_MODE = "expo.modules.notowidget.ACTION_CYCLE_MODE"
  const val ACTION_SELECT_DATE = "expo.modules.notowidget.ACTION_SELECT_DATE"
  const val ACTION_SHIFT_WEEK = "expo.modules.notowidget.ACTION_SHIFT_WEEK"

  const val EXTRA_ACTION_KIND = "EXTRA_ACTION_KIND"
  const val EXTRA_TASK_ID = "EXTRA_TASK_ID"
  const val EXTRA_WIDGET_MODE = "EXTRA_WIDGET_MODE"
  const val EXTRA_DATE_KEY = "EXTRA_DATE_KEY"
  const val EXTRA_WEEK_DELTA = "EXTRA_WEEK_DELTA"

  private val MODE_KEYS = listOf("timeline", "unplanned", "overdue", "project")

  // In-memory cache prevents re-parsing snapshot JSON on main thread during rapid taps.
  private var cachedRawSnapshot: String? = null
  private var cachedRootJson: JSONObject? = null

  fun currentLocalDateKey(): String {
    return SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())
  }

  fun currentShortDateLabel(): String {
    return SimpleDateFormat("d/M", Locale.US).format(Date())
  }

  private fun normalizeMode(raw: String?): String {
    if (raw == "today" || raw == "calendar") return "timeline"
    return if (MODE_KEYS.contains(raw)) raw!! else "timeline"
  }

  @Synchronized
  private fun getCachedRoot(context: Context): JSONObject? {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val raw = prefs.getString(KEY_SNAPSHOT_JSON, null)
    if (raw.isNullOrBlank()) {
      cachedRawSnapshot = null
      cachedRootJson = null
      return null
    }
    if (raw == cachedRawSnapshot && cachedRootJson != null) {
      return cachedRootJson
    }
    return try {
      val parsed = JSONObject(raw)
      cachedRawSnapshot = raw
      cachedRootJson = parsed
      parsed
    } catch (_: Exception) {
      null
    }
  }

  @Synchronized
  private fun persistCachedRoot(context: Context, root: JSONObject) {
    val serialized = root.toString()
    cachedRawSnapshot = serialized
    cachedRootJson = root
    context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
      .edit()
      .putString(KEY_SNAPSHOT_JSON, serialized)
      .apply()
  }

  @Synchronized
  fun saveSyncedSnapshot(context: Context, payloadJson: String) {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val editor = prefs.edit().putString(KEY_SNAPSHOT_JSON, payloadJson)
    val todayKey = currentLocalDateKey()
    val prevToday = prefs.getString(KEY_LAST_SEEN_TODAY, null)
    if (prevToday != todayKey) {
      editor.putString(KEY_LAST_SEEN_TODAY, todayKey)
      editor.putString(KEY_SELECTED_DATE_KEY, todayKey)
      editor.putInt(KEY_WEEK_OFFSET, 0)
    }
    try {
      val obj = JSONObject(payloadJson)
      cachedRawSnapshot = payloadJson
      cachedRootJson = obj

      val incomingDefault = normalizeMode(obj.optString("defaultMode", "timeline"))
      val prevDefault = prefs.getString(KEY_LAST_DEFAULT_MODE, null)
      if (prevDefault != incomingDefault) {
        editor.putString(KEY_ACTIVE_MODE, incomingDefault)
        editor.putString(KEY_LAST_DEFAULT_MODE, incomingDefault)
      }
      val savedDate = prefs.getString(KEY_SELECTED_DATE_KEY, null)
      val days = obj.optJSONObject("days")
      if (savedDate.isNullOrBlank() || (days != null && !days.has(savedDate))) {
        editor.putString(KEY_SELECTED_DATE_KEY, todayKey)
        editor.putInt(KEY_WEEK_OFFSET, 0)
      }
    } catch (_: Exception) {
      cachedRawSnapshot = null
      cachedRootJson = null
    }
    editor.apply()
  }

  @Synchronized
  fun setActiveMode(context: Context, mode: String) {
    val normalized = normalizeMode(mode)
    context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
      .edit()
      .putString(KEY_ACTIVE_MODE, normalized)
      .apply()
  }

  @Synchronized
  fun setActiveSelection(context: Context, mode: String, projectId: String? = null) {
    val normalized = normalizeMode(mode)
    val editor = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
      .edit()
      .putString(KEY_ACTIVE_MODE, normalized)
    if (normalized == "project" && !projectId.isNullOrBlank()) {
      editor.putString(KEY_ACTIVE_PROJECT_ID, projectId)
    }
    editor.apply()
  }

  @Synchronized
  fun cycleActiveMode(context: Context) {
    val current = readActiveMode(context)
    val idx = MODE_KEYS.indexOf(current).coerceAtLeast(0)
    val next = MODE_KEYS[(idx + 1) % MODE_KEYS.size]
    setActiveMode(context, next)
  }

  @Synchronized
  fun setSelectedDate(context: Context, dateKey: String) {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val todayKey = currentLocalDateKey()
    if (dateKey.isBlank()) {
      prefs.edit()
        .putString(KEY_SELECTED_DATE_KEY, todayKey)
        .putInt(KEY_WEEK_OFFSET, 0)
        .apply()
      return
    }
    var resolvedWeekOffset = prefs.getInt(KEY_WEEK_OFFSET, 0)
    val root = getCachedRoot(context)
    val weeks = root?.optJSONArray("weeks")
    if (weeks != null) {
      for (i in 0 until weeks.length()) {
        val w = weeks.optJSONObject(i) ?: continue
        val keys = w.optJSONArray("dayKeys") ?: continue
        for (j in 0 until keys.length()) {
          if (keys.optString(j) == dateKey) {
            resolvedWeekOffset = w.optInt("weekOffset", 0)
            break
          }
        }
      }
    }
    prefs.edit()
      .putString(KEY_SELECTED_DATE_KEY, dateKey)
      .putInt(KEY_WEEK_OFFSET, resolvedWeekOffset)
      .apply()
  }

  @Synchronized
  fun shiftWeek(context: Context, delta: Int) {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val root = getCachedRoot(context) ?: return
    val weeks = root.optJSONArray("weeks") ?: return
    if (weeks.length() == 0) return

    val currentOffset = prefs.getInt(KEY_WEEK_OFFSET, 0)
    var currentIdx = 0
    for (i in 0 until weeks.length()) {
      if (weeks.optJSONObject(i)?.optInt("weekOffset", 0) == currentOffset) {
        currentIdx = i
        break
      }
    }
    val nextIdx = (currentIdx + delta).coerceIn(0, weeks.length() - 1)
    if (nextIdx == currentIdx) return
    val nextWeek = weeks.optJSONObject(nextIdx) ?: return
    val nextOffset = nextWeek.optInt("weekOffset", 0)
    val nextKeys = nextWeek.optJSONArray("dayKeys")
    val todayKey = currentLocalDateKey()
    val nextSelected = if (nextOffset != 0 && nextKeys != null && nextKeys.length() > 0) {
      nextKeys.optString(0, todayKey)
    } else {
      todayKey
    }
    prefs.edit()
      .putInt(KEY_WEEK_OFFSET, nextOffset)
      .putString(KEY_SELECTED_DATE_KEY, nextSelected)
      .apply()
  }

  @Synchronized
  fun readActiveMode(context: Context): String {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val root = getCachedRoot(context)
    val defaultMode = normalizeMode(root?.optString("defaultMode", "timeline"))
    val saved = prefs.getString(KEY_ACTIVE_MODE, defaultMode)
    return normalizeMode(saved ?: defaultMode)
  }

  private fun readSelectedProjectObj(context: Context, root: JSONObject): JSONObject? {
    val projectsArr = root.optJSONArray("projects") ?: return null
    if (projectsArr.length() == 0) return null
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val savedProjId = prefs.getString(KEY_ACTIVE_PROJECT_ID, null)
      ?.takeIf { it.isNotBlank() }
      ?: root.optString("projectId", "")
    for (i in 0 until projectsArr.length()) {
      val obj = projectsArr.optJSONObject(i) ?: continue
      if (obj.optString("id") == savedProjId) return obj
    }
    return projectsArr.optJSONObject(0)
  }

  private fun readSelectedDateKey(context: Context, root: JSONObject): String {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val todayKey = currentLocalDateKey()
    val saved = prefs.getString(KEY_SELECTED_DATE_KEY, todayKey) ?: todayKey
    val days = root.optJSONObject("days")
    return if (days != null && days.has(saved)) saved else todayKey
  }

  @Synchronized
  fun readActiveRows(context: Context): Pair<Boolean, JSONArray> {
    val root = getCachedRoot(context) ?: return Pair(false, JSONArray())
    val isLight = root.optString("theme", "dark") == "light"
    val activeMode = readActiveMode(context)
    if (activeMode == "timeline") {
      val selectedDateKey = readSelectedDateKey(context, root)
      val dayRows = root.optJSONObject("days")?.optJSONObject(selectedDateKey)?.optJSONArray("rows")
      if (dayRows != null) return Pair(isLight, dayRows)
    }
    if (activeMode == "project") {
      val projRows = readSelectedProjectObj(context, root)?.optJSONArray("rows")
      if (projRows != null) return Pair(isLight, projRows)
    }
    val modes = root.optJSONObject("modes")
    val rows = modes?.optJSONObject(activeMode)?.optJSONArray("rows")
      ?: modes?.optJSONObject("today")?.optJSONArray("rows")
      ?: root.optJSONArray("tasks")
      ?: JSONArray()
    return Pair(isLight, rows)
  }

  @Synchronized
  fun readParsedActiveRows(context: Context): Pair<Boolean, List<WidgetListRow>> {
    val (isLight, items) = readActiveRows(context)
    val parsed = ArrayList<WidgetListRow>(items.length())
    for (i in 0 until items.length()) {
      val obj = items.optJSONObject(i) ?: continue
      val id = obj.optString("id", "")
      parsed.add(
        WidgetListRow(
          rowType = obj.optString("rowType", "task"),
          id = id,
          sourceTaskId = obj.optString("sourceTaskId", id).ifBlank { id },
          title = obj.optString("title", ""),
          subtitle = obj.optString("subtitle", ""),
          timeText = obj.optString("timeText", ""),
          projectName = obj.optString("projectName", ""),
          projectColor = obj.optString("projectColor", ""),
          tone = obj.optString("tone", "primary"),
          count = obj.optInt("count", 0),
          completed = obj.optBoolean("completed", false),
          isOverdue = obj.optBoolean("isOverdue", false),
          priority = obj.optString("priority", "none"),
          hasAlarm = obj.optBoolean("hasAlarm", false),
          hasReminder = obj.optBoolean("hasReminder", false),
          hasRepeat = obj.optBoolean("hasRepeat", false),
          isLastInSection = obj.optBoolean("isLastInSection", i == items.length() - 1)
        )
      )
    }
    return Pair(isLight, parsed)
  }

  @Synchronized
  fun readDashboardState(context: Context): WidgetDashboardState {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val todayKey = currentLocalDateKey()
    val fallbackState = WidgetDashboardState(
      activeMode = "timeline",
      defaultMode = "timeline",
      headerTitle = "Lịch trình",
      headerSubtitle = currentShortDateLabel(),
      isLight = false,
      showLunar = true,
      locale = "vi",
      activeProjectId = "",
      todayCount = 0,
      unplannedCount = 0,
      overdueCount = 0,
      projectCount = 0,
      todayLabel = "Hôm nay",
      calendarLabel = "Lịch trình",
      inboxLabel = "Hộp thư",
      overdueLabel = "Quá hạn",
      projectLabel = "Dự án",
      quickAddPrompt = "Thêm công việc nhanh...",
      emptyTitle = "Tuyệt vời! Chưa có việc tồn đọng",
      addNowLabel = "Thêm việc",
      selectedDateKey = todayKey,
      weekOffset = 0,
      canPrevWeek = false,
      canNextWeek = false,
      monthLabel = currentShortDateLabel(),
      daySummaryTitle = "Hôm nay",
      daySummaryCount = 0,
      dayLunarFull = "",
      weekDays = emptyList(),
      projects = emptyList()
    )
    val root = getCachedRoot(context) ?: return fallbackState

    val locale = root.optString("locale", "vi")
    val isEn = locale == "en"
    val isLight = root.optString("theme", "dark") == "light"
    val showLunar = root.optBoolean("showLunar", true)
    val defaultMode = normalizeMode(root.optString("defaultMode", "timeline"))
    val activeMode = readActiveMode(context)
    val labels = root.optJSONObject("labels")
    val counts = root.optJSONObject("counts")
    val modes = root.optJSONObject("modes")
    val days = root.optJSONObject("days")
    val weeks = root.optJSONArray("weeks")

    val projectsList = ArrayList<WidgetProjectItem>()
    val projectsArr = root.optJSONArray("projects")
    if (projectsArr != null) {
      for (i in 0 until projectsArr.length()) {
        val pObj = projectsArr.optJSONObject(i) ?: continue
        val pId = pObj.optString("id", "")
        if (pId.isBlank()) continue
        projectsList.add(
          WidgetProjectItem(
            id = pId,
            name = pObj.optString("name", ""),
            color = pObj.optString("color", ""),
            pendingCount = pObj.optInt("pendingCount", 0)
          )
        )
      }
    }

    val selectedProjObj = readSelectedProjectObj(context, root)
    val activeProjectId = selectedProjObj?.optString("id", "") ?: root.optString("projectId", "")

    val todayLabel = labels?.optString("today")?.takeIf { it.isNotBlank() }
      ?: if (isEn) "Today" else "Hôm nay"
    val calendarLabel = labels?.optString("calendar")?.takeIf { it.isNotBlank() }
      ?: if (isEn) "Timeline" else "Lịch trình"
    val inboxLabel = labels?.optString("inbox")?.takeIf { it.isNotBlank() }
      ?: if (isEn) "Inbox" else "Hộp thư"
    val overdueLabel = labels?.optString("overdue")?.takeIf { it.isNotBlank() }
      ?: if (isEn) "Overdue" else "Quá hạn"
    val projectLabel = selectedProjObj?.optString("name")?.takeIf { it.isNotBlank() }
      ?: modes?.optJSONObject("project")?.optString("title")?.takeIf { it.isNotBlank() }
      ?: labels?.optString("project")?.takeIf { it.isNotBlank() }
      ?: if (isEn) "Project" else "Dự án"
    val projectCount = selectedProjObj?.optInt("pendingCount", counts?.optInt("project", 0) ?: 0)
      ?: (counts?.optInt("project", 0) ?: 0)

    val activeTitle = when (activeMode) {
      "timeline" -> calendarLabel
      "unplanned" -> inboxLabel
      "overdue" -> overdueLabel
      "project" -> projectLabel
      else -> calendarLabel
    }

    val selectedDateKey = readSelectedDateKey(context, root)
    val savedWeekOffset = prefs.getInt(KEY_WEEK_OFFSET, 0)
    var weekIdx = -1
    if (weeks != null && weeks.length() > 0) {
      for (i in 0 until weeks.length()) {
        if (weeks.optJSONObject(i)?.optInt("weekOffset", 0) == savedWeekOffset) {
          weekIdx = i
          break
        }
      }
      if (weekIdx < 0) {
        for (i in 0 until weeks.length()) {
          if (weeks.optJSONObject(i)?.optInt("weekOffset", 0) == 0) {
            weekIdx = i
            break
          }
        }
      }
      if (weekIdx < 0) weekIdx = 0
    }

    val activeWeek = if (weeks != null && weekIdx >= 0) weeks.optJSONObject(weekIdx) else null
    val monthLabel = activeWeek?.optString("monthLabel")?.takeIf { it.isNotBlank() }
      ?: root.optString("headerSubtitle", currentShortDateLabel())
    val canPrevWeek = weeks != null && weekIdx > 0
    val canNextWeek = weeks != null && weekIdx >= 0 && weekIdx < weeks.length() - 1

    val weekTiles = ArrayList<WidgetDayTile>(7)
    val weekDayKeys = activeWeek?.optJSONArray("dayKeys")
    if (weekDayKeys != null && days != null) {
      for (i in 0 until weekDayKeys.length()) {
        val key = weekDayKeys.optString(i)
        val dObj = days.optJSONObject(key) ?: continue
        weekTiles.add(
          WidgetDayTile(
            dateKey = key,
            dowLabel = dObj.optString("dowLabel", ""),
            dayNum = dObj.optString("dayNum", ""),
            lunarShort = dObj.optString("lunarShort", ""),
            hasPending = dObj.optBoolean("hasPending", false),
            isToday = key == todayKey,
            isSelected = key == selectedDateKey
          )
        )
      }
    }

    val selectedDayObj = days?.optJSONObject(selectedDateKey)
    val daySummaryTitle = selectedDayObj?.optString("summaryTitle")?.takeIf { it.isNotBlank() }
      ?: todayLabel
    val daySummaryCount = selectedDayObj?.optInt("pendingCount", counts?.optInt("today", 0) ?: 0)
      ?: (counts?.optInt("today", 0) ?: 0)
    val dayLunarFull = selectedDayObj?.optString("lunarFull", "") ?: ""

    return WidgetDashboardState(
      activeMode = activeMode,
      defaultMode = defaultMode,
      headerTitle = activeTitle,
      headerSubtitle = root.optString("headerSubtitle", "NotoTasks").ifBlank { "NotoTasks" },
      isLight = isLight,
      showLunar = showLunar,
      locale = locale,
      activeProjectId = activeProjectId,
      todayCount = counts?.optInt("today", 0) ?: 0,
      unplannedCount = counts?.optInt("unplanned", 0) ?: 0,
      overdueCount = counts?.optInt("overdue", 0) ?: 0,
      projectCount = projectCount,
      todayLabel = todayLabel,
      calendarLabel = calendarLabel,
      inboxLabel = inboxLabel,
      overdueLabel = overdueLabel,
      projectLabel = projectLabel,
      quickAddPrompt = labels?.optString("quickAddPrompt")?.takeIf { it.isNotBlank() }
        ?: if (isEn) "Quick add task..." else "Thêm công việc nhanh...",
      emptyTitle = labels?.optString("emptyTitle")?.takeIf { it.isNotBlank() }
        ?: if (isEn) "All caught up!" else "Tuyệt vời! Chưa có việc tồn đọng",
      addNowLabel = labels?.optString("addNow")?.takeIf { it.isNotBlank() }
        ?: if (isEn) "Add task" else "Thêm việc",
      selectedDateKey = selectedDateKey,
      weekOffset = activeWeek?.optInt("weekOffset", 0) ?: 0,
      canPrevWeek = canPrevWeek,
      canNextWeek = canNextWeek,
      monthLabel = monthLabel,
      daySummaryTitle = daySummaryTitle,
      daySummaryCount = daySummaryCount,
      dayLunarFull = dayLunarFull,
      weekDays = weekTiles,
      projects = projectsList
    )
  }

  private fun mutateArrayToggle(items: JSONArray?, taskId: String, hideCompleted: Boolean): Pair<JSONArray, Int> {
    if (items == null) return Pair(JSONArray(), 0)
    val updated = JSONArray()
    var pendingCount = 0
    for (i in 0 until items.length()) {
      val row = items.optJSONObject(i) ?: continue
      if (row.optString("rowType", "task") == "section") {
        updated.put(row)
        continue
      }
      val rowId = row.optString("id", "")
      val sourceId = row.optString("sourceTaskId", rowId)
      if (rowId == taskId || sourceId == taskId) {
        val nextDone = !row.optBoolean("completed", false)
        if (hideCompleted && nextDone) continue
        row.put("completed", nextDone)
      }
      if (!row.optBoolean("completed", false)) pendingCount++
      updated.put(row)
    }
    return Pair(updated, pendingCount)
  }

  @Synchronized
  fun toggleTaskInSnapshot(context: Context, taskId: String) {
    val root = getCachedRoot(context) ?: return
    val hideCompleted = root.optBoolean("hideCompleted", false)
    val modes = root.optJSONObject("modes")
    val counts = root.optJSONObject("counts") ?: JSONObject()

    if (modes != null) {
      for (key in MODE_KEYS) {
        val bucket = modes.optJSONObject(key) ?: continue
        val (updatedRows, pendingCount) = mutateArrayToggle(bucket.optJSONArray("rows"), taskId, hideCompleted)
        bucket.put("rows", updatedRows)
        counts.put(key, pendingCount)
        if (key == "timeline") counts.put("today", pendingCount)
      }
      root.put("counts", counts)
    }

    val projectsArr = root.optJSONArray("projects")
    if (projectsArr != null) {
      for (i in 0 until projectsArr.length()) {
        val pObj = projectsArr.optJSONObject(i) ?: continue
        val (updatedRows, pendingCount) = mutateArrayToggle(pObj.optJSONArray("rows"), taskId, hideCompleted)
        pObj.put("rows", updatedRows)
        pObj.put("pendingCount", pendingCount)
      }
    }

    val days = root.optJSONObject("days")
    val todayKey = currentLocalDateKey()
    if (days != null) {
      val keys = days.keys()
      while (keys.hasNext()) {
        val dayKey = keys.next()
        val dayObj = days.optJSONObject(dayKey) ?: continue
        val (updatedRows, pendingCount) = mutateArrayToggle(dayObj.optJSONArray("rows"), taskId, hideCompleted)
        dayObj.put("rows", updatedRows)
        dayObj.put("pendingCount", pendingCount)
        dayObj.put("hasPending", pendingCount > 0)
        if (dayKey == todayKey) {
          counts.put("today", pendingCount)
          counts.put("timeline", pendingCount)
        }
      }
      root.put("counts", counts)
    }

    val (updatedLegacy, _) = mutateArrayToggle(root.optJSONArray("tasks"), taskId, hideCompleted)
    root.put("tasks", updatedLegacy)
    persistCachedRoot(context, root)
  }

  @Synchronized
  fun enqueuePendingToggle(context: Context, taskId: String, timestampMs: Long) {
    if (taskId.isBlank()) return
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val raw = prefs.getString(KEY_PENDING_TOGGLES, "[]") ?: "[]"
    val queue = try {
      JSONArray(raw)
    } catch (_: Exception) {
      JSONArray()
    }
    val entry = JSONObject().apply {
      put("taskId", taskId)
      put("timestamp", timestampMs)
    }
    queue.put(entry)
    prefs.edit().putString(KEY_PENDING_TOGGLES, queue.toString()).commit()
  }

  @Synchronized
  fun drainPendingToggles(context: Context): String {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val raw = prefs.getString(KEY_PENDING_TOGGLES, "[]") ?: "[]"
    prefs.edit().remove(KEY_PENDING_TOGGLES).commit()
    return raw
  }

  private fun pruneArrayForToday(
    items: JSONArray?,
    todayKey: String,
    hasDayRolledOver: Boolean,
    hideCompleted: Boolean
  ): Triple<JSONArray, Int, Boolean> {
    if (items == null) return Triple(JSONArray(), 0, false)
    val updated = JSONArray()
    var pendingCount = 0
    var mutated = false
    for (i in 0 until items.length()) {
      val row = items.optJSONObject(i) ?: continue
      if (row.optString("rowType", "task") == "section") {
        updated.put(row)
        continue
      }
      val isCompleted = row.optBoolean("completed", false)
      if (isCompleted && (hasDayRolledOver || hideCompleted)) {
        mutated = true
        continue
      }
      val dueDateKey = row.optString("dueDateKey", "")
      if (!isCompleted && dueDateKey.isNotEmpty() && dueDateKey < todayKey && !row.optBoolean("isOverdue", false)) {
        row.put("isOverdue", true)
        mutated = true
      }
      if (!isCompleted) pendingCount++
      updated.put(row)
    }
    return Triple(updated, pendingCount, mutated)
  }

  @Synchronized
  fun pruneStaleSnapshotTasksForToday(context: Context) {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val root = getCachedRoot(context) ?: return
    val todayKey = currentLocalDateKey()
    val snapshotDateKey = root.optString("snapshotDateKey", "")
    val hasDayRolledOver = snapshotDateKey.isNotEmpty() && snapshotDateKey != todayKey
    val hideCompleted = root.optBoolean("hideCompleted", false)
    var didMutate = hasDayRolledOver

    val modes = root.optJSONObject("modes")
    val counts = root.optJSONObject("counts") ?: JSONObject()
    if (modes != null) {
      for (key in MODE_KEYS) {
        val bucket = modes.optJSONObject(key) ?: continue
        val (updatedRows, pendingCount, bucketMutated) =
          pruneArrayForToday(bucket.optJSONArray("rows"), todayKey, hasDayRolledOver, hideCompleted)
        bucket.put("rows", updatedRows)
        counts.put(key, pendingCount)
        if (bucketMutated) didMutate = true
      }
      root.put("counts", counts)
    }

    val (updatedLegacy, _, legacyMutated) =
      pruneArrayForToday(root.optJSONArray("tasks"), todayKey, hasDayRolledOver, hideCompleted)
    if (legacyMutated) didMutate = true

    if (hasDayRolledOver) {
      prefs.edit()
        .putString(KEY_SELECTED_DATE_KEY, todayKey)
        .putInt(KEY_WEEK_OFFSET, 0)
        .putString(KEY_LAST_SEEN_TODAY, todayKey)
        .apply()
    }
    if (didMutate) {
      root.put("snapshotDateKey", todayKey)
      root.put("tasks", updatedLegacy)
      persistCachedRoot(context, root)
    }
  }
}
