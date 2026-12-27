package com.notoplus.core.rust

import org.junit.Assert.assertEquals
import org.junit.Test

class AppPrefsUnitTest {
    @Test
    fun themeLocaleAndDateFormatWireMappingRoundtrips() {
        assertEquals(AppThemeMode.DARK, AppThemeMode.fromWire("dark"))
        assertEquals(AppThemeMode.LIGHT, AppThemeMode.fromWire("light"))
        assertEquals(AppThemeMode.SYSTEM, AppThemeMode.fromWire("system"))
        assertEquals(AppThemeMode.SYSTEM, AppThemeMode.fromWire("unknown"))

        assertEquals(AppLocale.EN, AppLocale.fromWire("en"))
        assertEquals(AppLocale.EN, AppLocale.fromWire("EN"))
        assertEquals(AppLocale.VI, AppLocale.fromWire("vi"))
        assertEquals(AppLocale.VI, AppLocale.fromWire(null))

        assertEquals(AppDateFormat.DMY, AppDateFormat.fromWire("dmy"))
        assertEquals(AppDateFormat.MDY, AppDateFormat.fromWire("mdy"))
        assertEquals(AppDateFormat.MDY, AppDateFormat.fromWire("MDY"))
        assertEquals(AppDateFormat.DMY, AppDateFormat.fromWire("invalid"))
        assertEquals("dd/MM/yyyy", AppDateFormat.DMY.pattern)
        assertEquals("MM/dd/yyyy", AppDateFormat.MDY.pattern)
    }
}
