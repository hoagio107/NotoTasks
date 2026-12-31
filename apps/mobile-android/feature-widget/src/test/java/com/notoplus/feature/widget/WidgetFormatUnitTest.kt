package com.notoplus.feature.widget

import org.junit.Assert.assertEquals
import org.junit.Test

class WidgetFormatUnitTest {
    @Test
    fun formatCompactLunarPreservesDayAndMonthWithoutTruncation() {
        assertEquals("1/9", NotoQuickAddWidgetProvider.formatCompactLunar("Mùng 1/9"))
        assertEquals("10/3", NotoQuickAddWidgetProvider.formatCompactLunar("Mùng 10/3 ÂL"))
        assertEquals("15/8", NotoQuickAddWidgetProvider.formatCompactLunar("15/8 ÂL"))
        assertEquals("29/12", NotoQuickAddWidgetProvider.formatCompactLunar("  29/12  "))
        assertEquals("", NotoQuickAddWidgetProvider.formatCompactLunar("   "))
    }

    @Test
    fun widgetLayoutAndCardStylesRoundTripFromWireAndFallbackSafely() {
        for (layout in WidgetLayoutStyle.entries) {
            assertEquals(layout, WidgetLayoutStyle.fromWire(layout.wire))
            assertEquals(layout, WidgetLayoutStyle.fromWire("  ${layout.wire.uppercase()}  "))
        }
        assertEquals(WidgetLayoutStyle.WEEK_AGENDA, WidgetLayoutStyle.fromWire(null))
        assertEquals(WidgetLayoutStyle.WEEK_AGENDA, WidgetLayoutStyle.fromWire("unknown_layout"))

        for (style in WidgetCardStyle.entries) {
            assertEquals(style, WidgetCardStyle.fromWire(style.wire))
            assertEquals(style, WidgetCardStyle.fromWire(" ${style.wire.uppercase()} "))
        }
        assertEquals(WidgetCardStyle.DEFAULT, WidgetCardStyle.fromWire(null))
        assertEquals(WidgetCardStyle.DEFAULT, WidgetCardStyle.fromWire("unknown_card"))
    }
}
