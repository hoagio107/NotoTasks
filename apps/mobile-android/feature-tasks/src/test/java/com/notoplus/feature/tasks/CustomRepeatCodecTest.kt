package com.notoplus.feature.tasks

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class CustomRepeatCodecTest {
    @Test
    fun daySkipWeekendsAndOccurrencesRoundtrip() {
        val draft = CustomRepeatDraft(
            unit = "Day",
            interval = 2,
            skipWeekends = true,
            endMode = "occurrences",
            endOccurrences = 12,
        )
        val json = CustomRepeatCodec.encode(draft)
        assertTrue(json.contains("\"repeatUnit\":\"Day\""))
        assertTrue(json.contains("\"skipWeekends\":true"))
        assertTrue(json.contains("\"endMode\":\"occurrences\""))
        assertTrue(json.contains("\"endOccurrences\":12"))

        val parsed = CustomRepeatCodec.parse(json)
        assertEquals("Day", parsed.unit)
        assertEquals(2, parsed.interval)
        assertTrue(parsed.skipWeekends)
        assertEquals("occurrences", parsed.endMode)
        assertEquals(12, parsed.endOccurrences)
    }

    @Test
    fun weekMultiDayWithEndDateRoundtrip() {
        val endMs = 1_800_000_000_000L
        val draft = CustomRepeatDraft(
            unit = "Week",
            interval = 3,
            weekDays = setOf(1, 3, 5),
            endMode = "date",
            endDateMs = endMs,
        )
        val json = CustomRepeatCodec.encode(draft)
        assertTrue(json.contains("\"selectedWeekDays\":[1,3,5]"))
        assertTrue(json.contains("\"endDate\":$endMs"))

        val parsed = CustomRepeatCodec.parse(json)
        assertEquals("Week", parsed.unit)
        assertEquals(3, parsed.interval)
        assertEquals(setOf(1, 3, 5), parsed.weekDays)
        assertEquals("date", parsed.endMode)
        assertEquals(endMs, parsed.endDateMs)
    }

    @Test
    fun monthEachAndOnTheSupportLunarAndBounds() {
        val lunarEach = CustomRepeatDraft(
            unit = "Month",
            interval = 1,
            isLunar = true,
            monthMode = "each",
            monthDays = setOf(1, 15, 31),
        )
        val jsonEach = CustomRepeatCodec.encode(lunarEach)
        assertTrue(jsonEach.contains("\"calendarType\":\"lunar\""))
        assertTrue(jsonEach.contains("\"selectedMonthDays\":[1,15,30]"))
        val parsedEach = CustomRepeatCodec.parse(jsonEach)
        assertTrue(parsedEach.isLunar)
        assertEquals("each", parsedEach.monthMode)
        assertEquals(setOf(1, 15, 30), parsedEach.monthDays)

        val onThe = CustomRepeatDraft(
            unit = "Month",
            interval = 2,
            monthMode = "on_the",
            monthPos = -1,
            monthPosDay = 5,
        )
        val jsonOnThe = CustomRepeatCodec.encode(onThe)
        val parsedOnThe = CustomRepeatCodec.parse(jsonOnThe)
        assertEquals("on_the", parsedOnThe.monthMode)
        assertEquals(-1, parsedOnThe.monthPos)
        assertEquals(5, parsedOnThe.monthPosDay)
    }

    @Test
    fun yearMultiDatesGroupByMonthAndRoundtrip() {
        val draft = CustomRepeatDraft(
            unit = "Year",
            interval = 1,
            isLunar = true,
            yearDates = listOf(1 to 1, 1 to 15, 8 to 15),
        )
        val json = CustomRepeatCodec.encode(draft)
        assertTrue(json.contains("\"calendarType\":\"lunar\""))
        assertTrue(json.contains("\"yearRepeatMode\":\"each\""))

        val parsed = CustomRepeatCodec.parse(json)
        assertEquals("Year", parsed.unit)
        assertTrue(parsed.isLunar)
        assertEquals(listOf(1 to 1, 1 to 15, 8 to 15), parsed.yearDates)
    }

    @Test
    fun yearOnTheModeRoundtripsMonthPosAndWeekday() {
        val draft = CustomRepeatDraft(
            unit = "Year",
            interval = 2,
            yearMode = "on_the",
            yearOnTheMonth = 5,
            yearOnThePos = 2,
            yearOnTheDay = 0,
        )
        val json = CustomRepeatCodec.encode(draft)
        assertTrue(json.contains("\"yearRepeatMode\":\"on_the\""))
        assertTrue(json.contains("\"yearOnTheRows\""))
        assertEquals(TaskDateHelpers.REPEAT_CUSTOM, TaskDateHelpers.detectRepeatPresetKey(json))

        val parsed = CustomRepeatCodec.parse(json)
        assertEquals("Year", parsed.unit)
        assertEquals("on_the", parsed.yearMode)
        assertEquals(5, parsed.yearOnTheMonth)
        assertEquals(2, parsed.yearOnThePos)
        assertEquals(0, parsed.yearOnTheDay)
    }

    @Test
    fun malformedOrBlankInputFallsBackSafely() {
        val fallback = CustomRepeatCodec.parse("not-json")
        assertEquals("Week", fallback.unit)
        assertEquals(1, fallback.interval)
        assertFalse(fallback.isLunar)
    }
}
