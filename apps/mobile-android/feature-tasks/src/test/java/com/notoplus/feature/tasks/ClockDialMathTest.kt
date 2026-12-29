package com.notoplus.feature.tasks

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs

class ClockDialMathTest {
    @Test
    fun h24AndH12RoundTripForEveryHourOfDay() {
        for (h24 in 0..23) {
            val (h12, isPm) = ClockDialMath.h24To12(h24)
            assertTrue("h12 in 1..12 for $h24", h12 in 1..12)
            assertEquals(h24 >= 12, isPm)
            assertEquals(h24, ClockDialMath.h12To24(h12, isPm))
        }
        assertEquals(12 to false, ClockDialMath.h24To12(0))
        assertEquals(12 to true, ClockDialMath.h24To12(12))
        assertEquals(1 to true, ClockDialMath.h24To12(13))
    }

    @Test
    fun dialOffsetPlacesCardinalHoursAndMinutesAccurately() {
        val (x12, y12) = ClockDialMath.dialOffset(100f, 100f, 80f, 12, pickingMinutes = false)
        val (x3, y3) = ClockDialMath.dialOffset(100f, 100f, 80f, 3, pickingMinutes = false)
        val (x6, y6) = ClockDialMath.dialOffset(100f, 100f, 80f, 6, pickingMinutes = false)
        val (x9, y9) = ClockDialMath.dialOffset(100f, 100f, 80f, 9, pickingMinutes = false)
        assertTrue(abs(x12 - 100f) < 0.05f && abs(y12 - 20f) < 0.05f)
        assertTrue(abs(x3 - 180f) < 0.05f && abs(y3 - 100f) < 0.05f)
        assertTrue(abs(x6 - 100f) < 0.05f && abs(y6 - 180f) < 0.05f)
        assertTrue(abs(x9 - 20f) < 0.05f && abs(y9 - 100f) < 0.05f)

        val (xm15, ym15) = ClockDialMath.dialOffset(100f, 100f, 80f, 15, pickingMinutes = true)
        assertTrue(abs(xm15 - 180f) < 0.05f && abs(ym15 - 100f) < 0.05f)
    }

    @Test
    fun valueFromTouchResolvesAllFourQuadrantsAndTwelveOClockWraparound() {
        assertEquals(12, ClockDialMath.valueFromTouch(0f, -80f, pickingMinutes = false))
        assertEquals(12, ClockDialMath.valueFromTouch(-1f, -80f, pickingMinutes = false))
        assertEquals(3, ClockDialMath.valueFromTouch(80f, 0f, pickingMinutes = false))
        assertEquals(6, ClockDialMath.valueFromTouch(0f, 80f, pickingMinutes = false))
        assertEquals(9, ClockDialMath.valueFromTouch(-80f, 0f, pickingMinutes = false))

        assertEquals(0, ClockDialMath.valueFromTouch(0f, -80f, pickingMinutes = true))
        assertEquals(15, ClockDialMath.valueFromTouch(80f, 0f, pickingMinutes = true))
        assertEquals(30, ClockDialMath.valueFromTouch(0f, 80f, pickingMinutes = true))
        assertEquals(45, ClockDialMath.valueFromTouch(-80f, 0f, pickingMinutes = true))
    }

    @Test
    fun parseManualInputsHandles12Hour24HourAndRejectsOutOfRange() {
        assertEquals(13 to 0, ClockDialMath.parseManualInputs("01", "00", isPm = true))
        assertEquals(0 to 30, ClockDialMath.parseManualInputs("12", "30", isPm = false))
        assertEquals(14 to 23, ClockDialMath.parseManualInputs("14", "23", isPm = false))
        assertNull(ClockDialMath.parseManualInputs("24", "00", isPm = false))
        assertNull(ClockDialMath.parseManualInputs("09", "60", isPm = false))
        assertNull(ClockDialMath.parseManualInputs("", "15", isPm = false))
    }

    @Test
    fun format12hAmPmMatchesExpectedZeroPaddedFormat() {
        assertEquals("12:25AM", ClockDialMath.format12hAmPm(0, 25))
        assertEquals("09:05AM", ClockDialMath.format12hAmPm(9, 5))
        assertEquals("12:00PM", ClockDialMath.format12hAmPm(12, 0))
        assertEquals("03:25PM", ClockDialMath.format12hAmPm(15, 25))
        assertEquals("11:59PM", ClockDialMath.format12hAmPm(23, 59))
    }
}
