package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChevronLeft
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.theme.NotoThemeTokens

internal enum class CalSubView { DATE, MONTH, YEAR }

@Composable
internal fun CalNavBar(
    year: Int,
    monthZero: Int,
    subView: CalSubView,
    onShift: (Int) -> Unit,
    onToggleSubView: (CalSubView) -> Unit,
) {
    val c = NotoThemeTokens.colors
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
        NotoActionIconBtn(Icons.Rounded.ChevronLeft, null, onClick = { onShift(-1) })
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
            val shape = RoundedCornerShape(8.dp)
            Text(
                text = "Tháng ${monthZero + 1}",
                color = c.textPrimary,
                fontSize = 15.sp,
                fontWeight = FontWeight.SemiBold,
                modifier = Modifier
                    .clip(shape)
                    .background(if (subView == CalSubView.MONTH) c.primarySoft else Color.Transparent)
                    .clickable { onToggleSubView(CalSubView.MONTH) }
                    .padding(horizontal = 10.dp, vertical = 6.dp),
            )
            Text(
                text = "$year",
                color = c.primary,
                fontSize = 15.sp,
                fontWeight = FontWeight.Bold,
                modifier = Modifier
                    .clip(shape)
                    .background(if (subView == CalSubView.YEAR) c.primarySoft else Color.Transparent)
                    .clickable { onToggleSubView(CalSubView.YEAR) }
                    .padding(horizontal = 10.dp, vertical = 6.dp),
            )
        }
        NotoActionIconBtn(Icons.Rounded.ChevronRight, null, onClick = { onShift(1) })
    }
}

@Composable
internal fun CalMonthGrid(currentMonthZero: Int, onPickMonth: (Int) -> Unit) {
    val c = NotoThemeTokens.colors
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (r in 0 until 4) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                for (col in 0 until 3) {
                    val m = r * 3 + col
                    val active = m == currentMonthZero
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(46.dp)
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (active) c.primary else c.surface)
                            .clickable { onPickMonth(m) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Text("Th ${m + 1}", color = if (active) c.onPrimary else c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                    }
                }
            }
        }
    }
}

@Composable
internal fun CalYearGrid(currentYear: Int, onPickYear: (Int) -> Unit) {
    val c = NotoThemeTokens.colors
    val base = (currentYear / 12) * 12
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (r in 0 until 4) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                for (col in 0 until 3) {
                    val yr = base + r * 3 + col
                    val active = yr == currentYear
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(46.dp)
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (active) c.primary else c.surface)
                            .clickable { onPickYear(yr) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Text("$yr", color = if (active) c.onPrimary else c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                    }
                }
            }
        }
    }
}
