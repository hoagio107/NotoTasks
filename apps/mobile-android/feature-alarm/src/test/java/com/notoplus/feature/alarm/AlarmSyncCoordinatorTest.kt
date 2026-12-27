package com.notoplus.feature.alarm

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AlarmSyncCoordinatorTest {
    @Test
    fun ringingAlarmStateEmitsAndClearsByMatchingId() {
        AlarmSyncCoordinator.clearRingingAlarm()
        assertNull(AlarmSyncCoordinator.activeRingingAlarm.value)

        val event = RingingAlarmEvent("task-1::rem-1", "Morning standup", null, 10)
        AlarmSyncCoordinator.emitRingingAlarm(event)
        assertEquals(event, AlarmSyncCoordinator.activeRingingAlarm.value)

        // Clearing an unrelated alarm ID must not dismiss the currently ringing alarm
        AlarmSyncCoordinator.clearRingingAlarm("other-id")
        assertEquals(event, AlarmSyncCoordinator.activeRingingAlarm.value)

        // Clearing matching alarm ID dismisses it
        AlarmSyncCoordinator.clearRingingAlarm("task-1::rem-1")
        assertNull(AlarmSyncCoordinator.activeRingingAlarm.value)
    }
}
