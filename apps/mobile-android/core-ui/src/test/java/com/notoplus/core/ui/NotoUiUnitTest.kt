package com.notoplus.core.ui

import androidx.compose.ui.graphics.Color
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.ui.i18n.NotoStrings
import com.notoplus.core.ui.theme.NotoPaletteSwatches
import com.notoplus.core.ui.theme.parseHexColor
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class NotoUiUnitTest {
    @Test
    fun parseHexColorHandlesValidAndInvalidInputs() {
        val fallback = Color(0xFF123456)
        assertEquals(Color(0xFF4772FA), parseHexColor("#4772FA", fallback))
        assertEquals(Color(0xFF22C55E), parseHexColor("  22c55e ", fallback))
        assertEquals(Color(0x80EF4444), parseHexColor("#80EF4444", fallback))
        assertEquals(fallback, parseHexColor("", fallback))
        assertEquals(fallback, parseHexColor("#ZZZ", fallback))
        assertEquals(fallback, parseHexColor(null, fallback))
    }

    @Test
    fun paletteSwatchesAreValidHexColors() {
        val sentinel = Color(0xFF010203)
        assertTrue(NotoPaletteSwatches.size >= 8)
        for (hex in NotoPaletteSwatches) {
            assertTrue("Expected #RRGGBB: $hex", hex.startsWith("#") && hex.length == 7)
            assertNotEquals(sentinel, parseHexColor(hex, sentinel))
        }
    }

    @Test
    fun bilingualStringsProvideCompleteCalendarAndCoreCopy() {
        val vi = NotoStrings.forLocale(AppLocale.VI)
        val en = NotoStrings.forLocale(AppLocale.EN)
        assertEquals(7, vi.weekdaysShort.size)
        assertEquals(7, en.weekdaysShort.size)
        assertNotEquals(vi.tabToday, en.tabToday)
        assertNotEquals(vi.diaryLockedTitle, en.diaryLockedTitle)
        assertTrue(vi.confirmDeletePermanentMsg.isNotBlank())
        assertTrue(en.confirmDeletePermanentMsg.isNotBlank())
        assertNotEquals(vi.tabWidgets, en.tabWidgets)
        assertNotEquals(vi.repeatLunarYearly, en.repeatLunarYearly)
        assertTrue(vi.archiveCompleteAndArchive.isNotBlank() && en.archiveCompleteAndArchive.isNotBlank())
        assertNotEquals(vi.projectViewList, en.projectViewList)
        assertNotEquals(vi.quickNotifTitle, en.quickNotifTitle)
        assertNotEquals(vi.repeatCustomLabel, en.repeatCustomLabel)
        assertNotEquals(vi.alarmRingingNow, en.alarmRingingNow)
        assertNotEquals(vi.pomodoroFocusMode, en.pomodoroFocusMode)
        assertNotEquals(vi.reliabilityBatteryTitle, en.reliabilityBatteryTitle)
        assertNotEquals(vi.reliabilityAutoStartTitle, en.reliabilityAutoStartTitle)
        assertNotEquals(vi.kanbanMoveColumnTitle, en.kanbanMoveColumnTitle)
        assertNotEquals(vi.settingsCatAppearance, en.settingsCatAppearance)
        assertNotEquals(vi.settingsCatReliability, en.settingsCatReliability)
        assertNotEquals(vi.workspaceGroupPlanning, en.workspaceGroupPlanning)
    }

    @Test
    fun cloudAndVaultOnboardingStringsAreCompleteAndLocalized() {
        val vi = NotoStrings.forLocale(AppLocale.VI)
        val en = NotoStrings.forLocale(AppLocale.EN)
        val pairs = listOf(
            vi.cloudStorageModeLabel to en.cloudStorageModeLabel,
            vi.cloudStorageModeDesc to en.cloudStorageModeDesc,
            vi.gdriveSubtitle to en.gdriveSubtitle,
            vi.gdriveConnect to en.gdriveConnect,
            vi.gdriveSyncNow to en.gdriveSyncNow,
            vi.gdriveDisconnect to en.gdriveDisconnect,
            vi.vaultOnboardingTitle to en.vaultOnboardingTitle,
            vi.vaultOnboardingBody to en.vaultOnboardingBody,
            vi.vaultOnboardingMergeBtn to en.vaultOnboardingMergeBtn,
            vi.vaultOnboardingSeparateBtn to en.vaultOnboardingSeparateBtn,
            vi.vaultWipeCacheToggle to en.vaultWipeCacheToggle,
            vi.vaultWipeCacheDesc to en.vaultWipeCacheDesc,
            vi.vaultWipedToast to en.vaultWipedToast,
            vi.vaultUnitTasks to en.vaultUnitTasks,
            vi.vaultUnitProjects to en.vaultUnitProjects,
            vi.vaultUnitHabits to en.vaultUnitHabits,
            vi.vaultUnitFocus to en.vaultUnitFocus,
        )
        for ((v, e) in pairs) {
            assertTrue("Expected non-blank VI string", v.isNotBlank())
            assertTrue("Expected non-blank EN string", e.isNotBlank())
            assertNotEquals("Expected VI/EN localization for '$e'", v, e)
        }
    }
}
