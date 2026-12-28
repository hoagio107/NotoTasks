package com.notoplus.feature.alarm

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PomodoroModelsTest {
    @Test
    fun effectiveRemainingAndProgressReflectWallClockWhileRunning() {
        val state = PomodoroState(
            mode = PomodoroMode.FOCUS,
            status = PomodoroStatus.RUNNING,
            focusMinutes = 25,
            totalSeconds = 1500,
            remainingSeconds = 1500,
            endAtMs = 1_000_000L + 750_000L,
            startedAtMs = 1_000_000L - 750_000L,
        )
        assertEquals(750, state.effectiveRemainingSeconds(1_000_000L))
        assertEquals(0.5f, state.progressFraction(1_000_000L), 0.001f)
        assertEquals(0, state.effectiveRemainingSeconds(2_000_000L))
        assertEquals(1.0f, state.progressFraction(2_000_000L), 0.001f)
    }

    @Test
    fun nextModeCyclesToLongBreakEveryFourthFocus() {
        assertEquals(PomodoroMode.SHORT_BREAK, PomodoroEngine.nextModeAfter(PomodoroMode.FOCUS, 0))
        assertEquals(PomodoroMode.SHORT_BREAK, PomodoroEngine.nextModeAfter(PomodoroMode.FOCUS, 1))
        assertEquals(PomodoroMode.SHORT_BREAK, PomodoroEngine.nextModeAfter(PomodoroMode.FOCUS, 3))
        assertEquals(PomodoroMode.LONG_BREAK, PomodoroEngine.nextModeAfter(PomodoroMode.FOCUS, 4))
        assertEquals(PomodoroMode.LONG_BREAK, PomodoroEngine.nextModeAfter(PomodoroMode.FOCUS, 8))
        assertEquals(PomodoroMode.FOCUS, PomodoroEngine.nextModeAfter(PomodoroMode.SHORT_BREAK, 1))
        assertEquals(PomodoroMode.FOCUS, PomodoroEngine.nextModeAfter(PomodoroMode.LONG_BREAK, 4))
    }

    @Test
    fun pausedAndIdleStatesIgnoreWallClockDrift() {
        val paused = PomodoroState(
            mode = PomodoroMode.FOCUS,
            status = PomodoroStatus.PAUSED,
            focusMinutes = 25,
            totalSeconds = 1500,
            remainingSeconds = 600,
            endAtMs = 1_000L,
        )
        assertEquals(600, paused.effectiveRemainingSeconds(9_999_999L))
        assertEquals(0.6f, paused.progressFraction(9_999_999L), 0.001f)
    }

    @Test
    fun focusSessionCodecRoundtripsUnicodeTabsAndNullTasksLosslessly() {
        val records = listOf(
            FocusSessionRecord(
                id = "sess-1",
                startedAtMs = 1_760_000_000_000L,
                endedAtMs = 1_760_001_500_000L,
                durationMinutes = 25,
                taskId = "task-123",
                taskTitle = "Họp nhóm\tQ4\\2026\nkhẩn",
            ),
            FocusSessionRecord(
                id = "sess-2",
                startedAtMs = 1_760_002_000_000L,
                endedAtMs = 1_760_004_700_000L,
                durationMinutes = 45,
                taskId = null,
                taskTitle = null,
            ),
        )
        val encoded = FocusSessionCodec.encode(records)
        val decoded = FocusSessionCodec.decode(encoded)
        assertEquals(2, decoded.size)
        assertEquals(records[0], decoded[0])
        assertEquals(records[1], decoded[1])
        assertNull(decoded[1].taskId)
        assertNull(decoded[1].taskTitle)
        assertTrue(FocusSessionCodec.decode("bad-line").isEmpty())
    }
}
