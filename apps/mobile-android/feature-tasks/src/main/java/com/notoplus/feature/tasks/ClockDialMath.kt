package com.notoplus.feature.tasks

import kotlin.math.PI
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

internal object ClockDialMath {
    private const val TWO_PI = (2.0 * PI).toFloat()
    private const val HALF_PI = (PI / 2.0).toFloat()

    fun h24To12(hour24: Int): Pair<Int, Boolean> {
        val clamped = ((hour24 % 24) + 24) % 24
        val isPm = clamped >= 12
        val h12 = when (val m = clamped % 12) { 0 -> 12; else -> m }
        return h12 to isPm
    }

    fun h12To24(hour12: Int, isPm: Boolean): Int {
        val base = ((hour12 % 12) + 12) % 12
        return if (isPm) base + 12 else base
    }

    fun format12hAmPm(hour24: Int, minute: Int): String {
        val (h12, isPm) = h24To12(hour24)
        val clampedMin = ((minute % 60) + 60) % 60
        return "%02d:%02d%s".format(h12, clampedMin, if (isPm) "PM" else "AM")
    }

    fun angleRadForValue(value: Int, pickingMinutes: Boolean): Float = if (pickingMinutes) {
        val step = ((value % 60) + 60) % 60
        -HALF_PI + step * (TWO_PI / 60f)
    } else {
        val slot = ((value % 12) + 12) % 12
        -HALF_PI + slot * (TWO_PI / 12f)
    }

    fun dialOffset(cx: Float, cy: Float, ringRadius: Float, value: Int, pickingMinutes: Boolean): Pair<Float, Float> {
        val angle = angleRadForValue(value, pickingMinutes)
        return (cx + ringRadius * cos(angle)) to (cy + ringRadius * sin(angle))
    }

    fun valueFromTouch(dx: Float, dy: Float, pickingMinutes: Boolean): Int {
        var norm = (atan2(dy.toDouble(), dx.toDouble()) + PI / 2.0) % (2.0 * PI)
        if (norm < 0.0) norm += 2.0 * PI
        return if (pickingMinutes) {
            (norm / (2.0 * PI) * 60.0).roundToInt() % 60
        } else {
            val slot = (norm / (2.0 * PI) * 12.0).roundToInt() % 12
            if (slot == 0) 12 else slot
        }
    }

    fun parseManualInputs(hhText: String, mmText: String, isPm: Boolean): Pair<Int, Int>? {
        val hh = hhText.trim().toIntOrNull() ?: return null
        val mm = mmText.trim().toIntOrNull() ?: return null
        if (hh !in 0..23 || mm !in 0..59) return null
        val h24 = if (hh in 1..12) h12To24(hh, isPm) else hh
        return h24 to mm
    }
}
