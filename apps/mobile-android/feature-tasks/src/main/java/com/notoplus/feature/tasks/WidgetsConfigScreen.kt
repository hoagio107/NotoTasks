package com.notoplus.feature.tasks

import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AddCircleOutline
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.ViewAgenda
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoPrimaryButton
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.widget.NotoQuickAddWidgetProvider
import com.notoplus.feature.widget.NotoTasksWidgetProvider
import com.notoplus.feature.widget.WidgetCardStyle
import com.notoplus.feature.widget.WidgetLayoutStyle
import com.notoplus.feature.widget.WidgetStatePrefs
import kotlinx.coroutines.launch
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun WidgetsConfigScreen(
    @Suppress("UNUSED_PARAMETER") state: TasksUiState,
    vm: TasksViewModel,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    var mode by remember { mutableStateOf(WidgetStatePrefs.readMode(ctx)) }
    var layoutStyle by remember { mutableStateOf(WidgetStatePrefs.readLayoutStyle(ctx)) }
    var cardStyle by remember { mutableStateOf(WidgetStatePrefs.readCardStyle(ctx)) }
    var themeOverride by remember { mutableStateOf(WidgetStatePrefs.readThemeOverride(ctx)) }
    var hideDone by remember { mutableStateOf(WidgetStatePrefs.readHideCompleted(ctx)) }
    var showLunar by remember { mutableStateOf(WidgetStatePrefs.readShowLunar(ctx)) }

    fun refreshWidgetsAsync(toast: String? = null) {
        scope.launch {
            NotoCoreRuntime.onIo { WidgetStatePrefs.refreshAll(ctx) }
            if (toast != null) vm.showToast(toast)
        }
    }

    fun selectLayout(next: WidgetLayoutStyle) {
        layoutStyle = next
        WidgetStatePrefs.saveLayoutStyle(ctx, next)
        refreshWidgetsAsync(s.widgetAppliedToast)
    }

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(
            title = s.tabWidgets,
            subtitle = s.widgetGalleryHint,
            onBack = { vm.selectTab(TasksTab.WORKSPACE) },
        )
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(bottom = 36.dp),
        ) {
            GallerySection(s.widgetGroupQuick) {
                WidgetGalleryPreviewCard(s.widgetLayoutCompact, layoutStyle == WidgetLayoutStyle.COMPACT, 128.dp, 128.dp, { selectLayout(WidgetLayoutStyle.COMPACT) }) {
                    WidgetStylePreviewBody(WidgetLayoutStyle.COMPACT, cardStyle)
                }
                WidgetGalleryPreviewCard(s.widgetLayoutTodaySchedule, layoutStyle == WidgetLayoutStyle.TODAY_SCHEDULE, 196.dp, 128.dp, { selectLayout(WidgetLayoutStyle.TODAY_SCHEDULE) }) {
                    WidgetStylePreviewBody(WidgetLayoutStyle.TODAY_SCHEDULE, cardStyle)
                }
                WidgetGalleryPreviewCard(s.widgetLayoutNextTask, layoutStyle == WidgetLayoutStyle.NEXT_TASK, 144.dp, 128.dp, { selectLayout(WidgetLayoutStyle.NEXT_TASK) }) {
                    WidgetStylePreviewBody(WidgetLayoutStyle.NEXT_TASK, cardStyle)
                }
            }

            GallerySection(s.widgetGroupList) {
                WidgetGalleryPreviewCard(s.widgetLayoutStandardList, layoutStyle == WidgetLayoutStyle.STANDARD_LIST, 176.dp, 138.dp, { selectLayout(WidgetLayoutStyle.STANDARD_LIST) }) {
                    WidgetStylePreviewBody(WidgetLayoutStyle.STANDARD_LIST, cardStyle)
                }
                WidgetGalleryPreviewCard(s.widgetLayoutWeekAgenda, layoutStyle == WidgetLayoutStyle.WEEK_AGENDA, 196.dp, 138.dp, { selectLayout(WidgetLayoutStyle.WEEK_AGENDA) }) {
                    WidgetStylePreviewBody(WidgetLayoutStyle.WEEK_AGENDA, cardStyle)
                }
            }

            GallerySection(s.widgetGroupPlan) {
                WidgetGalleryPreviewCard(s.widgetLayoutMonthSplit, layoutStyle == WidgetLayoutStyle.MONTH_SPLIT, 206.dp, 136.dp, { selectLayout(WidgetLayoutStyle.MONTH_SPLIT) }) {
                    WidgetStylePreviewBody(WidgetLayoutStyle.MONTH_SPLIT, cardStyle)
                }
                WidgetGalleryPreviewCard(s.widgetLayoutMonthGrid, layoutStyle == WidgetLayoutStyle.MONTH_GRID, 196.dp, 136.dp, { selectLayout(WidgetLayoutStyle.MONTH_GRID) }) {
                    WidgetStylePreviewBody(WidgetLayoutStyle.MONTH_GRID, cardStyle)
                }
            }

            GallerySection(s.widgetGroupProgress) {
                WidgetGalleryPreviewCard(s.widgetLayoutCompletedChart, layoutStyle == WidgetLayoutStyle.COMPLETED_CHART, 196.dp, 126.dp, { selectLayout(WidgetLayoutStyle.COMPLETED_CHART) }) {
                    WidgetStylePreviewBody(WidgetLayoutStyle.COMPLETED_CHART, cardStyle)
                }
                WidgetGalleryPreviewCard(s.widgetLayoutQuickCapture, false, 144.dp, 126.dp, {
                    if (!requestPin(ctx, NotoQuickAddWidgetProvider::class.java)) {
                        vm.showToast(s.widgetPinUnsupported)
                    }
                }) {
                    PreviewQuickCaptureBody(s.widgetQuickCapturePrompt)
                }
            }

            NotoDivider()
            NotoListItem(
                title = s.widgetPinListTitle,
                subtitle = s.widgetPinListDesc,
                leadingIcon = Icons.Rounded.ViewAgenda,
                leadingTint = c.primary,
                trailingContent = {
                    NotoPrimaryButton(s.widgetPinAction, onClick = {
                        if (!requestPin(ctx, NotoTasksWidgetProvider::class.java)) vm.showToast(s.widgetPinUnsupported)
                    })
                },
            )
            NotoDivider()
            NotoListItem(
                title = s.widgetPinQuickTitle,
                subtitle = s.widgetPinQuickDesc,
                leadingIcon = Icons.Rounded.AddCircleOutline,
                leadingTint = c.info,
                trailingContent = {
                    NotoPrimaryButton(s.widgetPinAction, onClick = {
                        if (!requestPin(ctx, NotoQuickAddWidgetProvider::class.java)) vm.showToast(s.widgetPinUnsupported)
                    })
                },
            )
            NotoDivider()

            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(s.widgetCardStyleLabel, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                val styles = WidgetCardStyle.entries
                NotoSegmentedControl(
                    labels = listOf(s.widgetCardStyleDefault, s.widgetCardStyleRuled, s.widgetCardStyleGrid, s.widgetCardStyleColorBands),
                    selectedIndex = styles.indexOf(cardStyle).coerceAtLeast(0),
                    onSelect = { idx ->
                        cardStyle = styles[idx]
                        WidgetStatePrefs.saveCardStyle(ctx, styles[idx])
                        refreshWidgetsAsync()
                    },
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            NotoDivider()

            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(s.widgetDefaultModeLabel, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf(
                        MobileTaskViewMode.TIMELINE to s.tabToday,
                        MobileTaskViewMode.INBOX to s.tabInbox,
                        MobileTaskViewMode.OVERDUE to s.tabOverdue,
                    ).forEach { (itemMode, label) ->
                        NotoChip(label, mode == itemMode, onClick = {
                            mode = itemMode
                            WidgetStatePrefs.setMode(ctx, itemMode)
                            refreshWidgetsAsync()
                        })
                    }
                }
            }
            NotoDivider()

            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(s.widgetThemeLabel, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                val themeModes = listOf(AppThemeMode.SYSTEM, AppThemeMode.LIGHT, AppThemeMode.DARK)
                NotoSegmentedControl(
                    labels = listOf(s.themeSystem, s.themeLight, s.themeDark),
                    selectedIndex = themeModes.indexOf(themeOverride).coerceAtLeast(0),
                    onSelect = { idx ->
                        themeOverride = themeModes[idx]
                        WidgetStatePrefs.saveThemeOverride(ctx, themeModes[idx])
                        refreshWidgetsAsync()
                    },
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            NotoDivider()

            NotoListItem(
                title = s.widgetShowLunarLabel,
                leadingIcon = Icons.Rounded.CalendarMonth,
                trailingContent = {
                    Switch(checked = showLunar, onCheckedChange = { v ->
                        showLunar = v
                        WidgetStatePrefs.saveShowLunar(ctx, v)
                        refreshWidgetsAsync()
                    })
                },
                onClick = {
                    val v = !showLunar
                    showLunar = v
                    WidgetStatePrefs.saveShowLunar(ctx, v)
                    refreshWidgetsAsync()
                },
            )
            NotoDivider()
            NotoListItem(
                title = s.widgetHideCompletedLabel,
                leadingIcon = Icons.Rounded.VisibilityOff,
                trailingContent = {
                    Switch(checked = hideDone, onCheckedChange = { v ->
                        hideDone = v
                        WidgetStatePrefs.saveHideCompleted(ctx, v)
                        refreshWidgetsAsync()
                    })
                },
                onClick = {
                    val v = !hideDone
                    hideDone = v
                    WidgetStatePrefs.saveHideCompleted(ctx, v)
                    refreshWidgetsAsync()
                },
            )
            NotoDivider()
            NotoListItem(
                title = s.widgetSyncNow,
                leadingIcon = Icons.Rounded.Refresh,
                leadingTint = c.primary,
                onClick = { refreshWidgetsAsync(s.widgetSyncedToast) },
            )
            NotoDivider()
            NotoListItem(
                title = s.themeDark,
                subtitle = s.widgetThemeLabel,
                leadingIcon = Icons.Rounded.NightsStay,
                onClick = {
                    val next = if (themeOverride == AppThemeMode.DARK) AppThemeMode.LIGHT else AppThemeMode.DARK
                    themeOverride = next
                    WidgetStatePrefs.saveThemeOverride(ctx, next)
                    refreshWidgetsAsync()
                },
            )
        }
    }
}

@Composable
private fun GallerySection(title: String, content: @Composable () -> Unit) {
    val c = NotoThemeTokens.colors
    Column(Modifier.fillMaxWidth().padding(top = 14.dp, bottom = 6.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Text(
            text = title,
            color = c.textPrimary,
            fontSize = 15.sp,
            fontWeight = FontWeight.Bold,
            modifier = Modifier.padding(horizontal = 16.dp),
        )
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            content()
        }
    }
}

private fun requestPin(context: Context, providerClass: Class<*>): Boolean {
    val mgr = AppWidgetManager.getInstance(context)
    if (!mgr.isRequestPinAppWidgetSupported) return false
    return mgr.requestPinAppWidget(ComponentName(context, providerClass), null, null)
}
