package expo.modules.notowidget

import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Paint
import android.view.View
import android.widget.RemoteViews

internal data class WidgetListRow(
  val rowType: String,
  val id: String,
  val sourceTaskId: String,
  val title: String,
  val subtitle: String,
  val timeText: String,
  val projectName: String,
  val projectColor: String,
  val tone: String,
  val count: Int,
  val completed: Boolean,
  val isOverdue: Boolean,
  val priority: String,
  val hasAlarm: Boolean,
  val hasReminder: Boolean,
  val hasRepeat: Boolean,
  val isLastInSection: Boolean
)

internal object WidgetRowBinder {
  private val COLOR_WARNING = Color.parseColor("#F59E0B")
  private val COLOR_INFO = Color.parseColor("#3B82F6")
  private val COLOR_ACCENT = Color.parseColor("#8B5CF6")
  private val COLOR_SUCCESS = Color.parseColor("#10B981")
  private val COLOR_LOW = Color.parseColor("#22C55E")
  private val COLOR_MEDIUM = Color.parseColor("#EAB308")
  private val COLOR_HIGH = Color.parseColor("#EF4444")
  private val COLOR_URGENT = Color.parseColor("#A855F7")

  private fun safeParseColor(hex: String, fallback: Int): Int {
    if (hex.isBlank()) return fallback
    return try {
      Color.parseColor(hex)
    } catch (_: Exception) {
      fallback
    }
  }

  private fun resolveToneColor(tone: String, isLightTheme: Boolean): Int {
    return when (tone) {
      "warning" -> COLOR_WARNING
      "info" -> COLOR_INFO
      "accent" -> COLOR_ACCENT
      "success" -> COLOR_SUCCESS
      "destructive" -> Color.parseColor(if (isLightTheme) "#E5484D" else "#EF5B5B")
      else -> Color.parseColor(if (isLightTheme) "#4772FA" else "#5B84FF")
    }
  }

  fun bindRow(context: Context, item: WidgetListRow, isLightTheme: Boolean): RemoteViews {
    return if (item.rowType == "section") {
      bindSectionRow(context, item, isLightTheme)
    } else {
      bindTaskRow(context, item, isLightTheme)
    }
  }

  private fun bindSectionRow(
    context: Context,
    item: WidgetListRow,
    isLightTheme: Boolean
  ): RemoteViews {
    val rv = RemoteViews(context.packageName, R.layout.widget_section_header)
    val mutedColor = Color.parseColor(if (isLightTheme) "#6B7280" else "#8F96A8")
    val pillBg = if (isLightTheme) R.drawable.widget_count_pill_light else R.drawable.widget_count_pill_dark

    rv.setInt(R.id.widget_section_dot, "setColorFilter", resolveToneColor(item.tone, isLightTheme))
    rv.setTextViewText(R.id.widget_section_title, item.title)
    rv.setTextColor(R.id.widget_section_title, mutedColor)
    if (item.timeText.isNotBlank()) {
      rv.setViewVisibility(R.id.widget_section_time, View.VISIBLE)
      rv.setTextViewText(R.id.widget_section_time, item.timeText)
      rv.setTextColor(R.id.widget_section_time, mutedColor)
    } else {
      rv.setViewVisibility(R.id.widget_section_time, View.GONE)
    }
    rv.setTextViewText(R.id.widget_section_count, item.count.toString())
    rv.setTextColor(R.id.widget_section_count, mutedColor)
    rv.setInt(R.id.widget_section_count, "setBackgroundResource", pillBg)
    return rv
  }

  private fun bindTaskRow(
    context: Context,
    item: WidgetListRow,
    isLightTheme: Boolean
  ): RemoteViews {
    val rv = RemoteViews(context.packageName, R.layout.widget_task_row)

    val primaryText = Color.parseColor(if (isLightTheme) "#171A24" else "#EFF1F5")
    val mutedColor = Color.parseColor(if (isLightTheme) "#6B7280" else "#8F96A8")
    val overdueColor = Color.parseColor(if (isLightTheme) "#E5484D" else "#EF5B5B")
    val accentBlue = Color.parseColor(if (isLightTheme) "#4772FA" else "#5B84FF")
    val dividerColor = Color.parseColor(if (isLightTheme) "#E5E8EF" else "#262B38")

    if (item.isLastInSection) {
      rv.setViewVisibility(R.id.widget_row_divider, View.GONE)
    } else {
      rv.setViewVisibility(R.id.widget_row_divider, View.VISIBLE)
      rv.setInt(R.id.widget_row_divider, "setBackgroundColor", dividerColor)
    }

    if (item.completed) {
      rv.setViewVisibility(R.id.widget_row_checkbox_empty, View.GONE)
      rv.setViewVisibility(R.id.widget_row_checkbox_done, View.VISIBLE)
    } else {
      val checkTint = when {
        item.isOverdue -> overdueColor
        item.priority == "urgent" -> COLOR_URGENT
        item.priority == "high" -> COLOR_HIGH
        item.priority == "medium" -> COLOR_MEDIUM
        item.priority == "low" -> COLOR_LOW
        else -> mutedColor
      }
      rv.setViewVisibility(R.id.widget_row_checkbox_done, View.GONE)
      rv.setViewVisibility(R.id.widget_row_checkbox_empty, View.VISIBLE)
      rv.setInt(R.id.widget_row_checkbox_empty, "setColorFilter", checkTint)
    }

    rv.setTextViewText(R.id.widget_row_title, item.title)
    rv.setTextColor(R.id.widget_row_title, if (item.completed) mutedColor else primaryText)
    rv.setInt(
      R.id.widget_row_title,
      "setPaintFlags",
      if (item.completed) Paint.STRIKE_THRU_TEXT_FLAG or Paint.ANTI_ALIAS_FLAG else Paint.ANTI_ALIAS_FLAG
    )

    val flagColor = when (item.priority) {
      "low" -> COLOR_LOW
      "medium" -> COLOR_MEDIUM
      "high" -> COLOR_HIGH
      "urgent" -> COLOR_URGENT
      else -> 0
    }
    val hasReminderIcon = item.hasAlarm || item.hasReminder
    val showSubtitle = item.subtitle.isNotBlank()
    if (flagColor != 0 || hasReminderIcon || item.hasRepeat || showSubtitle) {
      rv.setViewVisibility(R.id.widget_row_meta, View.VISIBLE)
      if (flagColor != 0) {
        rv.setViewVisibility(R.id.widget_row_flag, View.VISIBLE)
        rv.setInt(R.id.widget_row_flag, "setColorFilter", flagColor)
      } else {
        rv.setViewVisibility(R.id.widget_row_flag, View.GONE)
      }
      if (hasReminderIcon) {
        rv.setViewVisibility(R.id.widget_row_reminder_icon, View.VISIBLE)
        rv.setImageViewResource(
          R.id.widget_row_reminder_icon,
          if (item.hasAlarm) R.drawable.ic_widget_alarm else R.drawable.ic_widget_bell
        )
        rv.setInt(
          R.id.widget_row_reminder_icon,
          "setColorFilter",
          if (item.hasAlarm) COLOR_WARNING else mutedColor
        )
      } else {
        rv.setViewVisibility(R.id.widget_row_reminder_icon, View.GONE)
      }
      if (item.hasRepeat) {
        rv.setViewVisibility(R.id.widget_row_repeat, View.VISIBLE)
        rv.setInt(R.id.widget_row_repeat, "setColorFilter", accentBlue)
      } else {
        rv.setViewVisibility(R.id.widget_row_repeat, View.GONE)
      }
      if (showSubtitle) {
        rv.setViewVisibility(R.id.widget_row_subtitle, View.VISIBLE)
        rv.setTextViewText(R.id.widget_row_subtitle, item.subtitle)
        rv.setTextColor(
          R.id.widget_row_subtitle,
          if (item.isOverdue && !item.completed) overdueColor else mutedColor
        )
      } else {
        rv.setViewVisibility(R.id.widget_row_subtitle, View.GONE)
      }
    } else {
      rv.setViewVisibility(R.id.widget_row_meta, View.GONE)
    }

    val showTime = item.timeText.isNotBlank()
    val showProject = item.projectName.isNotBlank()
    if (showTime || showProject) {
      rv.setViewVisibility(R.id.widget_row_right, View.VISIBLE)
      if (showTime) {
        rv.setViewVisibility(R.id.widget_row_time, View.VISIBLE)
        rv.setTextViewText(R.id.widget_row_time, item.timeText)
        rv.setTextColor(
          R.id.widget_row_time,
          if (item.isOverdue && !item.completed) overdueColor else mutedColor
        )
      } else {
        rv.setViewVisibility(R.id.widget_row_time, View.GONE)
      }
      if (showProject) {
        val projTint = safeParseColor(item.projectColor, accentBlue)
        rv.setViewVisibility(R.id.widget_row_project_wrap, View.VISIBLE)
        rv.setInt(R.id.widget_row_project_dot, "setColorFilter", projTint)
        rv.setTextViewText(R.id.widget_row_project_name, item.projectName)
        rv.setTextColor(R.id.widget_row_project_name, projTint)
      } else {
        rv.setViewVisibility(R.id.widget_row_project_wrap, View.GONE)
      }
    } else {
      rv.setViewVisibility(R.id.widget_row_right, View.GONE)
    }

    val toggleFillIn = Intent().apply {
      putExtra(NotoWidgetPrefs.EXTRA_ACTION_KIND, "TOGGLE")
      putExtra(NotoWidgetPrefs.EXTRA_TASK_ID, item.sourceTaskId)
    }
    rv.setOnClickFillInIntent(R.id.widget_row_check_wrap, toggleFillIn)

    val openFillIn = Intent().apply {
      putExtra(NotoWidgetPrefs.EXTRA_ACTION_KIND, "OPEN")
      putExtra(NotoWidgetPrefs.EXTRA_TASK_ID, item.sourceTaskId)
    }
    rv.setOnClickFillInIntent(R.id.widget_row_content, openFillIn)
    rv.setOnClickFillInIntent(R.id.widget_row_right, openFillIn)

    return rv
  }
}
