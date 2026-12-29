package com.notoplus.feature.tasks

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Keyboard
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import kotlin.math.roundToInt

/** Material 3 Analog Radial Clock Time Picker (matching Desktop, Widget & Smooth 1:1). */
@Composable
internal fun TaskTimePickerPanel(
    scheduledDateMs: Long?,
    hasTime: Boolean,
    onSetTime: (Long, Boolean) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val baseMs = scheduledDateMs ?: TaskDateHelpers.localMidnightMs()
    val (initH, initM) = remember(scheduledDateMs, hasTime) {
        if (hasTime && scheduledDateMs != null) TaskDateHelpers.extractHourMinute(scheduledDateMs) else (9 to 0)
    }
    var h24 by remember(scheduledDateMs, hasTime) { mutableIntStateOf(initH) }
    var minute by remember(scheduledDateMs, hasTime) { mutableIntStateOf(initM) }
    var pickingMinutes by remember { mutableStateOf(false) }
    var keyboardMode by remember { mutableStateOf(false) }
    var hhText by remember(scheduledDateMs, hasTime) { mutableStateOf("%02d".format(ClockDialMath.h24To12(initH).first)) }
    var mmText by remember(scheduledDateMs, hasTime) { mutableStateOf("%02d".format(initM)) }

    val (h12, isPm) = ClockDialMath.h24To12(h24)

    fun commit(nextH24: Int, nextMin: Int) {
        h24 = nextH24
        minute = nextMin
        hhText = "%02d".format(ClockDialMath.h24To12(nextH24).first)
        mmText = "%02d".format(nextMin)
        onSetTime(TaskDateHelpers.applyTimeOnDate(baseMs, nextH24, nextMin), true)
    }

    Column(
        modifier = Modifier.fillMaxWidth().padding(top = 6.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(24.dp),
    ) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.Center) {
            if (keyboardMode) {
                ManualDigitColumn(hhText, s.reminderUnitHour) { raw ->
                    hhText = raw.filter(Char::isDigit).take(2)
                    ClockDialMath.parseManualInputs(hhText, mmText, isPm)?.let { (nh, nm) ->
                        h24 = nh; minute = nm; onSetTime(TaskDateHelpers.applyTimeOnDate(baseMs, nh, nm), true)
                    }
                }
                Text(":", color = c.textPrimary, fontSize = 36.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(horizontal = 10.dp).padding(bottom = 20.dp))
                ManualDigitColumn(mmText, s.reminderUnitMinute) { raw ->
                    mmText = raw.filter(Char::isDigit).take(2)
                    ClockDialMath.parseManualInputs(hhText, mmText, isPm)?.let { (nh, nm) ->
                        h24 = nh; minute = nm; onSetTime(TaskDateHelpers.applyTimeOnDate(baseMs, nh, nm), true)
                    }
                }
            } else {
                ClockDigitTile("%02d".format(h12), !pickingMinutes) { pickingMinutes = false }
                Text(":", color = c.textPrimary, fontSize = 36.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(horizontal = 10.dp))
                ClockDigitTile("%02d".format(minute), pickingMinutes) { pickingMinutes = true }
            }
            UnifiedAmPmToggle(
                isPm = isPm,
                modifier = Modifier.padding(start = 16.dp).then(if (keyboardMode) Modifier.padding(bottom = 20.dp) else Modifier),
                onSelectPm = { wantPm -> commit(ClockDialMath.h12To24(h12, wantPm), minute) },
            )
        }

        if (!keyboardMode) {
            AnalogClockDial(
                h12 = h12,
                minute = minute,
                pickingMinutes = pickingMinutes,
                onPickValue = { picked ->
                    if (pickingMinutes) commit(h24, picked) else commit(ClockDialMath.h12To24(picked, isPm), minute)
                },
                onRelease = { if (!pickingMinutes) pickingMinutes = true },
            )
        }

        Row(Modifier.fillMaxWidth().padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(
                modifier = Modifier.size(44.dp).clip(RoundedCornerShape(10.dp))
                    .background(if (keyboardMode) c.primarySoft else Color.Transparent)
                    .clickable {
                        if (!keyboardMode) { hhText = "%02d".format(h12); mmText = "%02d".format(minute) }
                        keyboardMode = !keyboardMode
                    },
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = if (keyboardMode) Icons.Rounded.Schedule else Icons.Rounded.Keyboard,
                    contentDescription = if (keyboardMode) s.pickerClockDialDesc else s.pickerKeyboardInputDesc,
                    tint = if (keyboardMode) c.primary else c.textMuted,
                    modifier = Modifier.size(24.dp),
                )
            }
        }
    }
}

@Composable
private fun ClockDigitTile(value: String, active: Boolean, onClick: () -> Unit) {
    val c = NotoThemeTokens.colors
    val shape = RoundedCornerShape(12.dp)
    val bg = if (active) c.primary else if (c.isDark) c.surface else c.primarySoft
    val fg = if (active) c.onPrimary else if (c.isDark) c.textPrimary else c.primary
    Box(
        modifier = Modifier.width(92.dp).height(76.dp).clip(shape).background(bg).clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) { Text(value, color = fg, fontSize = 42.sp, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center) }
}

@Composable
private fun ManualDigitColumn(value: String, label: String, onValueChange: (String) -> Unit) {
    val c = NotoThemeTokens.colors
    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
        NotoInputField(value, onValueChange, placeholder = "00", modifier = Modifier.width(92.dp), keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number))
        Text(label, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.Medium)
    }
}

@Composable
private fun UnifiedAmPmToggle(isPm: Boolean, modifier: Modifier = Modifier, onSelectPm: (Boolean) -> Unit) {
    val c = NotoThemeTokens.colors
    val shape = RoundedCornerShape(10.dp)
    val borderCol = if (c.isDark) c.border else c.primary.copy(alpha = 0.55f)
    val inactiveFg = if (c.isDark) c.textPrimary else c.primary
    Column(
        modifier = modifier
            .width(58.dp)
            .height(76.dp)
            .clip(shape)
            .background(if (c.isDark) c.surface else Color.Transparent)
            .border(1.5.dp, borderCol, shape),
    ) {
        Box(
            modifier = Modifier.fillMaxWidth().weight(1f).background(if (!isPm) c.primary else Color.Transparent).clickable { onSelectPm(false) },
            contentAlignment = Alignment.Center,
        ) { Text("AM", color = if (!isPm) c.onPrimary else inactiveFg, fontSize = 14.sp, fontWeight = FontWeight.SemiBold) }
        HorizontalDivider(thickness = 1.dp, color = borderCol)
        Box(
            modifier = Modifier.fillMaxWidth().weight(1f).background(if (isPm) c.primary else Color.Transparent).clickable { onSelectPm(true) },
            contentAlignment = Alignment.Center,
        ) { Text("PM", color = if (isPm) c.onPrimary else inactiveFg, fontSize = 14.sp, fontWeight = FontWeight.SemiBold) }
    }
}

@Composable
private fun AnalogClockDial(
    h12: Int,
    minute: Int,
    pickingMinutes: Boolean,
    onPickValue: (Int) -> Unit,
    onRelease: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val dialSize = 268.dp
    val knobRadiusDp = 22.dp
    val dialBg = if (c.isDark) c.surface else c.primarySoft
    val selectedValue = if (pickingMinutes) minute else h12
    val latestPick by rememberUpdatedState(onPickValue)
    val latestRelease by rememberUpdatedState(onRelease)

    BoxWithConstraints(
        modifier = Modifier
            .size(dialSize)
            .pointerInput(pickingMinutes) {
                val cx = size.width / 2f
                val cy = size.height / 2f
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    latestPick(ClockDialMath.valueFromTouch(down.position.x - cx, down.position.y - cy, pickingMinutes))
                    down.consume()
                    while (true) {
                        val event = awaitPointerEvent()
                        val change = event.changes.firstOrNull() ?: break
                        if (!change.pressed) {
                            latestRelease()
                            break
                        }
                        latestPick(ClockDialMath.valueFromTouch(change.position.x - cx, change.position.y - cy, pickingMinutes))
                        change.consume()
                    }
                }
            },
    ) {
        val density = LocalDensity.current
        val sizePx = with(density) { maxWidth.toPx() }
        val knobPx = with(density) { knobRadiusDp.toPx() }
        val dialR = sizePx / 2f
        val ringR = dialR - knobPx - with(density) { 8.dp.toPx() }
        val center = Offset(dialR, dialR)
        val (kx, ky) = ClockDialMath.dialOffset(dialR, dialR, ringR, selectedValue, pickingMinutes)
        val knobCenter = Offset(kx, ky)

        Canvas(Modifier.fillMaxSize()) {
            drawCircle(color = dialBg, radius = dialR, center = center)
            drawLine(color = c.primary, start = center, end = knobCenter, strokeWidth = 2.4.dp.toPx(), cap = StrokeCap.Round)
            drawCircle(color = c.primary, radius = 5.dp.toPx(), center = center)
            drawCircle(color = c.primary, radius = knobPx, center = knobCenter)
            if (pickingMinutes && minute % 5 != 0) {
                drawCircle(color = c.onPrimary, radius = 3.5.dp.toPx(), center = knobCenter)
            }
        }

        val labelBoxPx = (knobPx * 2f).roundToInt()
        for (slot in 0 until 12) {
            val (sx, sy) = ClockDialMath.dialOffset(dialR, dialR, ringR, slot, false)
            val isActive = if (pickingMinutes) minute == slot * 5 else h12 == (if (slot == 0) 12 else slot)
            val label = if (pickingMinutes) "%02d".format(slot * 5) else "${if (slot == 0) 12 else slot}"
            Box(
                modifier = Modifier
                    .offset { IntOffset((sx - labelBoxPx / 2f).roundToInt(), (sy - labelBoxPx / 2f).roundToInt()) }
                    .size(knobRadiusDp * 2),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = label,
                    color = if (isActive) c.onPrimary else c.textPrimary,
                    fontSize = 16.sp,
                    fontWeight = if (isActive) FontWeight.SemiBold else FontWeight.Medium,
                    textAlign = TextAlign.Center,
                )
            }
        }
    }
}
