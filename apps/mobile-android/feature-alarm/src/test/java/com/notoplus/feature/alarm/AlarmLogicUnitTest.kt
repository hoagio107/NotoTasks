package com.notoplus.feature.alarm

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AlarmLogicUnitTest {
    @Test
    fun alarmActionIntentMapsCleanlyToRustCommands() {
        assertEquals("SNOOZE", AlarmActionReceiver.mapActionToRust(AlarmActionReceiver.ACTION_SNOOZE))
        assertEquals("COMPLETE", AlarmActionReceiver.mapActionToRust(AlarmActionReceiver.ACTION_COMPLETE))
        assertEquals("DISMISS", AlarmActionReceiver.mapActionToRust(AlarmActionReceiver.ACTION_DISMISS))
        assertEquals("DISMISS", AlarmActionReceiver.mapActionToRust(null))
        assertEquals("DISMISS", AlarmActionReceiver.mapActionToRust("unexpected.action"))
    }

    @Test
    fun triggerTimestampDropsStaleAlarmsAndClampsNearDueGraceWindow() {
        val now = 1_700_000_000_000L
        assertNull(AlarmSyncCoordinator.computeTriggerTimestamp(now - 10_000L, now))
        assertNull(AlarmSyncCoordinator.computeTriggerTimestamp(now - 10_001L, now))
        assertNull(AlarmSyncCoordinator.computeTriggerTimestamp(now - 60_000L, now))

        // Exact inside-grace boundary: -9,999ms -> scheduled 2 seconds ahead so AlarmManager fires promptly
        assertEquals(now + 2_000L, AlarmSyncCoordinator.computeTriggerTimestamp(now - 9_999L, now))
        assertEquals(now + 2_000L, AlarmSyncCoordinator.computeTriggerTimestamp(now - 3_000L, now))
        assertEquals(now + 2_000L, AlarmSyncCoordinator.computeTriggerTimestamp(now, now))

        // Strictly in the future (even +1ms) -> preserved verbatim
        assertEquals(now + 1L, AlarmSyncCoordinator.computeTriggerTimestamp(now + 1L, now))
        assertEquals(now + 300_000L, AlarmSyncCoordinator.computeTriggerTimestamp(now + 300_000L, now))
    }

    @Test
    fun persistedAlarmEntryDefaultsAreConsistent() {
        val entry = PersistedAlarmEntry(id = "t1::r1", timestamp = 1_700_000_000_000L, title = "Standup")
        assertEquals(AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES, entry.snoozeMinutes)
        assertEquals(false, entry.isAlarm)
        assertNull(entry.ringtoneUri)
    }
}
