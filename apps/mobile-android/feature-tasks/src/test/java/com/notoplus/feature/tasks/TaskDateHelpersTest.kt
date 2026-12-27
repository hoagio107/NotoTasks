package com.notoplus.feature.tasks

import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.i18n.NotoStrings
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.MobileTaskSort
import java.util.Calendar

class TaskDateHelpersTest {
    @Test
    fun localMidnightAndDayShiftPreserveLocalMidnight() {
        val sample = Calendar.getInstance().apply {
            set(2026, Calendar.MARCH, 15, 14, 42, 19)
            set(Calendar.MILLISECOND, 321)
        }.timeInMillis
        val midnight = TaskDateHelpers.localMidnightMs(sample)
        val (h, m) = TaskDateHelpers.extractHourMinute(midnight)
        assertEquals(0, h)
        assertEquals(0, m)
        assertTrue(TaskDateHelpers.isSameLocalDay(sample, midnight))

        val tomorrow = TaskDateHelpers.shiftLocalDaysMidnightMs(midnight, 1)
        assertFalse(TaskDateHelpers.isSameLocalDay(midnight, tomorrow))
        assertEquals(0 to 0, TaskDateHelpers.extractHourMinute(tomorrow))
    }

    @Test
    fun applyDatePreservingTimeRespectsHasTimeFlag() {
        val baseDay = TaskDateHelpers.localMidnightMs(1_760_000_000_000L)
        val existingTimed = TaskDateHelpers.applyTimeOnDate(baseDay, 9, 30)
        val nextDay = TaskDateHelpers.shiftLocalDaysMidnightMs(baseDay, 2)

        val preserved = TaskDateHelpers.applyDatePreservingTime(existingTimed, hasTime = true, targetDayMidnightMs = nextDay)
        assertEquals(9 to 30, TaskDateHelpers.extractHourMinute(preserved))
        assertTrue(TaskDateHelpers.isSameLocalDay(preserved, nextDay))

        val allDay = TaskDateHelpers.applyDatePreservingTime(existingTimed, hasTime = false, targetDayMidnightMs = nextDay)
        assertEquals(0 to 0, TaskDateHelpers.extractHourMinute(allDay))
        assertTrue(TaskDateHelpers.isSameLocalDay(allDay, nextDay))
    }

    @Test
    fun formatDurationHumanFormatsMinutesHoursAndDays() {
        assertEquals("", TaskDateHelpers.formatDurationHuman(0L))
        assertEquals("15m", TaskDateHelpers.formatDurationHuman(15L))
        assertEquals("1h", TaskDateHelpers.formatDurationHuman(60L))
        assertEquals("1h 30m", TaskDateHelpers.formatDurationHuman(90L))
        assertEquals("1d", TaskDateHelpers.formatDurationHuman(1440L))
        assertEquals("2d 3h 15m", TaskDateHelpers.formatDurationHuman(2L * 1440L + 3L * 60L + 15L))
    }

    @Test
    fun relativeReminderToggleAndLabelsWorkForTimedAndAllDayTasks() {
        val vi = NotoStrings.forLocale(AppLocale.VI)
        val added = TaskDateHelpers.toggleRelativeReminder(emptyList(), offsetMinutes = -15L, isAlarm = true, snoozeMinutes = 5L)
        assertEquals(1, added.size)
        assertEquals(0L, added[0].timeMs)
        assertTrue(added[0].isRelative)
        assertTrue(added[0].isAlarm)
        assertEquals(5L, added[0].snoozeMinutes)
        assertEquals(vi.reminderBefore15m, TaskDateHelpers.formatReminderLabel(added[0], hasTime = true, s = vi))

        // Toggling same offset removes it idempotently
        val removed = TaskDateHelpers.toggleRelativeReminder(added, offsetMinutes = -15L, isAlarm = true)
        assertTrue(removed.isEmpty())

        // All-day relative offset (+540 = 09:00) & multi-day advance reminders
        val allDayRem = TaskDateHelpers.toggleRelativeReminder(emptyList(), offsetMinutes = 540L, isAlarm = false, isConstant = false, ringtonePath = "content://alarm/1")
        assertEquals("09:00", TaskDateHelpers.formatReminderLabel(allDayRem[0], hasTime = false, s = vi))
        assertFalse(allDayRem[0].isConstant)
        assertEquals("content://alarm/1", allDayRem[0].ringtonePath)

        val dayBeforeTimed = TaskDateHelpers.toggleRelativeReminder(emptyList(), offsetMinutes = -1440L, isAlarm = true)
        assertEquals("-1d", TaskDateHelpers.formatReminderLabel(dayBeforeTimed[0], hasTime = true, s = vi))
        assertFalse(dayBeforeTimed[0].isConstant)

        val dayBeforeAllDay = TaskDateHelpers.toggleRelativeReminder(emptyList(), offsetMinutes = -900L, isAlarm = false)
        assertEquals("-1d 09:00", TaskDateHelpers.formatReminderLabel(dayBeforeAllDay[0], hasTime = false, s = vi))
    }

    @Test
    fun repeatPresetBuildAndDetectRoundtripsAllModes() {
        assertNull(TaskDateHelpers.buildRepeatConfigJson(TaskDateHelpers.REPEAT_OFF, 1))
        assertEquals(TaskDateHelpers.REPEAT_OFF, TaskDateHelpers.detectRepeatPresetKey(null))

        val presets = listOf(
            TaskDateHelpers.REPEAT_DAILY to 3,
            TaskDateHelpers.REPEAT_WEEKDAYS to 1,
            TaskDateHelpers.REPEAT_WEEKLY to 2,
            TaskDateHelpers.REPEAT_MONTHLY to 1,
            TaskDateHelpers.REPEAT_YEARLY to 1,
            TaskDateHelpers.REPEAT_LUNAR_MONTHLY to 1,
            TaskDateHelpers.REPEAT_LUNAR_YEARLY to 2,
        )
        for ((preset, interval) in presets) {
            val json = TaskDateHelpers.buildRepeatConfigJson(preset, interval)
            assertEquals(preset, TaskDateHelpers.detectRepeatPresetKey(json))
            assertEquals(interval, TaskDateHelpers.extractRepeatInterval(json))
        }

        // Verify Rust RepeatConfig serde compatibility: lowercase "lunar" and skipWeekends for weekdays
        val wkJson = TaskDateHelpers.buildRepeatConfigJson(TaskDateHelpers.REPEAT_WEEKDAYS, 1).orEmpty()
        assertTrue(wkJson.contains("\"repeatUnit\":\"Day\""))
        assertTrue(wkJson.contains("\"skipWeekends\":true"))

        val lunarJson = TaskDateHelpers.buildRepeatConfigJson(TaskDateHelpers.REPEAT_LUNAR_YEARLY, 1).orEmpty()
        assertTrue(lunarJson.contains("\"calendarType\":\"lunar\""))

        val customJson = CustomRepeatCodec.encode(CustomRepeatDraft(unit = "Week", weekDays = setOf(1, 3, 5)))
        assertEquals(TaskDateHelpers.REPEAT_CUSTOM, TaskDateHelpers.detectRepeatPresetKey(customJson))
    }

    @Test
    fun priorityAndSortLabelsCoverAllEnumVariantsInBothLocales() {
        for (locale in listOf(AppLocale.VI, AppLocale.EN)) {
            val s = NotoStrings.forLocale(locale)
            for (p in MobilePriority.entries) {
                assertTrue(TaskDateHelpers.priorityLabel(p, s).isNotBlank())
            }
            for (sort in MobileTaskSort.entries) {
                assertTrue(TaskDateHelpers.sortLabel(sort, s).isNotBlank())
            }
        }
    }
}
