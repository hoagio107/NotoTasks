package com.notoplus.feature.tasks

import com.notoplus.core.rust.AppDateFormat
import com.notoplus.core.ui.i18n.NotoStrings
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.MobileTaskSort
import uniffi.notoplus_mobile_ffi.ReminderDto
import uniffi.notoplus_mobile_ffi.TaskUpdatePatchDto
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale
import java.util.UUID

/**
 * Pure date, duration, reminder, and recurrence helpers for NotoTasks Android.
 * Normalized local-midnight timestamps prevent all-day tasks from turning overdue immediately.
 */
object TaskDateHelpers {
    const val REPEAT_OFF = "off"
    const val REPEAT_DAILY = "daily"
    const val REPEAT_WEEKDAYS = "weekdays"
    const val REPEAT_WEEKLY = "weekly"
    const val REPEAT_MONTHLY = "monthly"
    const val REPEAT_YEARLY = "yearly"
    const val REPEAT_LUNAR_MONTHLY = "lunar_monthly"
    const val REPEAT_LUNAR_YEARLY = "lunar_yearly"
    const val REPEAT_CUSTOM = "custom"

    fun localMidnightMs(epochMs: Long = System.currentTimeMillis()): Long {
        val cal = Calendar.getInstance().apply {
            timeInMillis = epochMs
            set(Calendar.HOUR_OF_DAY, 0)
            set(Calendar.MINUTE, 0)
            set(Calendar.SECOND, 0)
            set(Calendar.MILLISECOND, 0)
        }
        return cal.timeInMillis
    }

    fun shiftLocalDaysMidnightMs(baseMs: Long, deltaDays: Int): Long {
        val cal = Calendar.getInstance().apply {
            timeInMillis = localMidnightMs(baseMs)
            add(Calendar.DAY_OF_YEAR, deltaDays)
        }
        return cal.timeInMillis
    }

    fun shiftLocalMonthsMidnightMs(baseMs: Long, deltaMonths: Int): Long {
        val cal = Calendar.getInstance().apply {
            timeInMillis = localMidnightMs(baseMs)
            add(Calendar.MONTH, deltaMonths)
        }
        return cal.timeInMillis
    }

    fun isSameLocalDay(aMs: Long, bMs: Long): Boolean = localMidnightMs(aMs) == localMidnightMs(bMs)

    fun applyDatePreservingTime(existingMs: Long?, hasTime: Boolean, targetDayMidnightMs: Long): Long {
        if (!hasTime || existingMs == null) return localMidnightMs(targetDayMidnightMs)
        val (h, m) = extractHourMinute(existingMs)
        return applyTimeOnDate(targetDayMidnightMs, h, m)
    }

    fun applyTimeOnDate(dateMs: Long, hour: Int, minute: Int): Long {
        val cal = Calendar.getInstance().apply {
            timeInMillis = localMidnightMs(dateMs)
            set(Calendar.HOUR_OF_DAY, hour.coerceIn(0, 23))
            set(Calendar.MINUTE, minute.coerceIn(0, 59))
            set(Calendar.SECOND, 0)
            set(Calendar.MILLISECOND, 0)
        }
        return cal.timeInMillis
    }

    fun extractHourMinute(epochMs: Long?): Pair<Int, Int> {
        if (epochMs == null) return 9 to 0
        val cal = Calendar.getInstance().apply { timeInMillis = epochMs }
        return cal.get(Calendar.HOUR_OF_DAY) to cal.get(Calendar.MINUTE)
    }

    fun formatDate(epochMs: Long, format: AppDateFormat): String =
        SimpleDateFormat(format.pattern, Locale.getDefault()).format(Date(epochMs))

    fun formatTimeHm(epochMs: Long): String =
        SimpleDateFormat("HH:mm", Locale.getDefault()).format(Date(epochMs))

    fun formatTime12hAmPm(epochMs: Long): String {
        val (h24, m) = extractHourMinute(epochMs)
        return ClockDialMath.format12hAmPm(h24, m)
    }

    fun formatDurationHuman(minutes: Long): String {
        if (minutes <= 0L) return ""
        val days = minutes / 1440L
        val remAfterDays = minutes % 1440L
        val hours = remAfterDays / 60L
        val mins = remAfterDays % 60L
        return buildString {
            if (days > 0L) append("${days}d")
            if (hours > 0L) {
                if (isNotEmpty()) append(' ')
                append("${hours}h")
            }
            if (mins > 0L) {
                if (isNotEmpty()) append(' ')
                append("${mins}m")
            }
        }
    }

    fun toggleRelativeReminder(
        existing: List<ReminderDto>,
        offsetMinutes: Long,
        isAlarm: Boolean,
        snoozeMinutes: Long = 10L,
        isConstant: Boolean = false,
        ringtonePath: String? = null,
    ): List<ReminderDto> {
        val already = existing.any { it.isRelative && it.offsetMinutes == offsetMinutes }
        if (already) {
            return existing.filterNot { it.isRelative && it.offsetMinutes == offsetMinutes }
        }
        val next = ReminderDto(
            id = "rem-${UUID.randomUUID()}",
            timeMs = 0L,
            isRelative = true,
            offsetMinutes = offsetMinutes,
            isConstant = isConstant,
            isAlarm = isAlarm,
            snoozeMinutes = snoozeMinutes.coerceAtLeast(1L),
            ringtonePath = ringtonePath,
            status = null,
        )
        return existing + next
    }

    fun formatReminderLabel(rem: ReminderDto, hasTime: Boolean, s: NotoStrings): String {
        val offset = rem.offsetMinutes
        return when {
            rem.isRelative && offset != null && hasTime -> when (offset) {
                0L -> s.reminderAtTime
                -15L -> s.reminderBefore15m
                -30L -> s.reminderBefore30m
                -60L -> s.reminderBefore1h
                else -> {
                    val abs = kotlin.math.abs(offset)
                    when {
                        abs % 10080L == 0L -> "-${abs / 10080L}w"
                        abs % 1440L == 0L -> "-${abs / 1440L}d"
                        abs % 60L == 0L -> "-${abs / 60L}h"
                        else -> "-${abs}m"
                    }
                }
            }
            rem.isRelative && offset != null && !hasTime -> {
                if (offset >= 0L) {
                    val clamped = offset.coerceIn(0L, 1439L)
                    String.format(Locale.US, "%02d:%02d", clamped / 60L, clamped % 60L)
                } else {
                    val daysBefore = ((-offset) + 1439L) / 1440L
                    val minuteOfDay = ((offset + daysBefore * 1440L)).coerceIn(0L, 1439L)
                    String.format(Locale.US, "-%dd %02d:%02d", daysBefore, minuteOfDay / 60L, minuteOfDay % 60L)
                }
            }
            rem.timeMs > 0L -> formatTimeHm(rem.timeMs)
            else -> s.remindersLabel
        }
    }

    fun isCustomRepeat(repeatConfigJson: String?): Boolean {
        val raw = repeatConfigJson?.trim().orEmpty()
        if (raw.isEmpty()) return false
        return raw.contains("\"selectedWeekDays\"") ||
            raw.contains("\"selectedMonthDays\"") ||
            raw.contains("\"monthOnTheRows\"") ||
            raw.contains("\"yearEachRows\"") ||
            raw.contains("\"yearOnTheRows\"") ||
            raw.contains("\"endMode\"")
    }

    fun detectRepeatPresetKey(repeatConfigJson: String?): String {
        val raw = repeatConfigJson?.trim().orEmpty()
        if (raw.isEmpty()) return REPEAT_OFF
        if (isCustomRepeat(raw)) return REPEAT_CUSTOM
        val isLunar = raw.contains("\"calendarType\":\"lunar\"", ignoreCase = true) ||
            raw.contains("\"calendarType\": \"lunar\"", ignoreCase = true)
        val skipWk = raw.contains("\"skipWeekends\":true", ignoreCase = true) ||
            raw.contains("\"skipWeekends\": true", ignoreCase = true)
        return when {
            isLunar && raw.contains("\"Year\"", ignoreCase = true) -> REPEAT_LUNAR_YEARLY
            isLunar && raw.contains("\"Month\"", ignoreCase = true) -> REPEAT_LUNAR_MONTHLY
            raw.contains("\"Workday\"", ignoreCase = true) -> REPEAT_WEEKDAYS
            skipWk && raw.contains("\"Day\"", ignoreCase = true) -> REPEAT_WEEKDAYS
            raw.contains("\"Day\"", ignoreCase = true) -> REPEAT_DAILY
            raw.contains("\"Week\"", ignoreCase = true) -> REPEAT_WEEKLY
            raw.contains("\"Month\"", ignoreCase = true) -> REPEAT_MONTHLY
            raw.contains("\"Year\"", ignoreCase = true) -> REPEAT_YEARLY
            else -> REPEAT_DAILY
        }
    }

    fun extractRepeatInterval(repeatConfigJson: String?): Int {
        val raw = repeatConfigJson ?: return 1
        val match = Regex("\"repeatInterval\"\\s*:\\s*(\\d+)").find(raw)
        return match?.groupValues?.getOrNull(1)?.toIntOrNull()?.coerceIn(1, 365) ?: 1
    }

    fun buildRepeatConfigJson(presetKey: String, interval: Int = 1): String? {
        val n = interval.coerceIn(1, 365)
        return when (presetKey) {
            REPEAT_OFF -> null
            REPEAT_DAILY -> """{"repeatUnit":"Day","repeatInterval":$n}"""
            REPEAT_WEEKDAYS -> """{"repeatUnit":"Day","repeatInterval":1,"skipWeekends":true}"""
            REPEAT_WEEKLY -> """{"repeatUnit":"Week","repeatInterval":$n}"""
            REPEAT_MONTHLY -> """{"repeatUnit":"Month","repeatInterval":$n}"""
            REPEAT_YEARLY -> """{"repeatUnit":"Year","repeatInterval":$n}"""
            REPEAT_LUNAR_MONTHLY -> """{"repeatUnit":"Month","repeatInterval":$n,"calendarType":"lunar"}"""
            REPEAT_LUNAR_YEARLY -> """{"repeatUnit":"Year","repeatInterval":$n,"calendarType":"lunar"}"""
            else -> null
        }
    }

    fun priorityLabel(priority: MobilePriority, s: NotoStrings): String = when (priority) {
        MobilePriority.NONE -> s.priorityNone
        MobilePriority.LOW -> s.priorityLow
        MobilePriority.MEDIUM -> s.priorityMedium
        MobilePriority.HIGH -> s.priorityHigh
        MobilePriority.URGENT -> s.priorityUrgent
    }

    fun sortLabel(sort: MobileTaskSort, s: NotoStrings): String = when (sort) {
        MobileTaskSort.DEFAULT -> s.sortDefault
        MobileTaskSort.TIME_ASC -> s.sortTimeAsc
        MobileTaskSort.TIME_DESC -> s.sortTimeDesc
        MobileTaskSort.NAME_ASC -> s.sortNameAsc
        MobileTaskSort.NAME_DESC -> s.sortNameDesc
        MobileTaskSort.PRIORITY_DESC -> s.sortPriorityDesc
        MobileTaskSort.PRIORITY_ASC -> s.sortPriorityAsc
    }

    fun emptyPatch(
        title: String? = null,
        description: String? = null,
        scheduledDateMs: Long? = null,
        clearScheduledDate: Boolean = false,
        dueDateMs: Long? = null,
        clearDueDate: Boolean = false,
        hasTime: Boolean? = null,
        durationMinutes: Long? = null,
        clearDuration: Boolean = false,
        priority: MobilePriority? = null,
        projectId: String? = null,
        clearProject: Boolean = false,
        sectionId: String? = null,
        clearSection: Boolean = false,
        tags: List<String>? = null,
        repeatConfigJson: String? = null,
        clearRepeatConfig: Boolean = false,
        reminders: List<ReminderDto>? = null,
    ): TaskUpdatePatchDto = TaskUpdatePatchDto(
        title = title,
        description = description,
        scheduledDateMs = scheduledDateMs,
        clearScheduledDate = clearScheduledDate,
        dueDateMs = dueDateMs,
        clearDueDate = clearDueDate,
        hasTime = hasTime,
        durationMinutes = durationMinutes,
        clearDuration = clearDuration,
        priority = priority,
        projectId = projectId,
        clearProject = clearProject,
        sectionId = sectionId,
        clearSection = clearSection,
        tags = tags,
        repeatConfigJson = repeatConfigJson,
        clearRepeatConfig = clearRepeatConfig,
        reminders = reminders,
    )
}
