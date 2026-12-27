package com.notoplus.feature.tasks

import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AddCircleOutline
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
import com.notoplus.feature.widget.WidgetStatePrefs
import kotlinx.coroutines.launch
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun WidgetsConfigScreen(
    state: TasksUiState,
    vm: TasksViewModel,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    var mode by remember { mutableStateOf(WidgetStatePrefs.readMode(ctx)) }
    var themeOverride by remember { mutableStateOf(WidgetStatePrefs.readThemeOverride(ctx)) }
    var hideDone by remember { mutableStateOf(WidgetStatePrefs.readHideCompleted(ctx)) }

    fun refreshWidgetsAsync(toast: String? = null) {
        scope.launch {
            NotoCoreRuntime.onIo { WidgetStatePrefs.refreshAll(ctx) }
            if (toast != null) vm.showToast(toast)
        }
    }

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(
            title = s.tabWidgets,
            subtitle = s.workspaceWidgetsDesc,
            onBack = { vm.selectTab(TasksTab.WORKSPACE) },
        )
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(bottom = 36.dp),
        ) {
            NotoListItem(
                title = s.widgetPinListTitle,
                subtitle = s.widgetPinListDesc,
                leadingIcon = Icons.Rounded.ViewAgenda,
                leadingTint = c.primary,
                trailingContent = {
                    NotoPrimaryButton(s.widgetPinAction, onClick = {
                        if (!requestPin(ctx, NotoTasksWidgetProvider::class.java)) {
                            vm.showToast(s.widgetPinUnsupported)
                        }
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
                        if (!requestPin(ctx, NotoQuickAddWidgetProvider::class.java)) {
                            vm.showToast(s.widgetPinUnsupported)
                        }
                    })
                },
            )
            NotoDivider()

            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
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

            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(s.widgetThemeLabel, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                val themeModes = listOf(AppThemeMode.SYSTEM, AppThemeMode.LIGHT, AppThemeMode.DARK)
                NotoSegmentedControl(
                    labels = listOf(s.themeSystem, s.themeLight, s.themeDark),
                    selectedIndex = themeModes.indexOf(themeOverride).coerceAtLeast(0),
                    onSelect = { idx ->
                        val next = themeModes[idx]
                        themeOverride = next
                        WidgetStatePrefs.saveThemeOverride(ctx, next)
                        refreshWidgetsAsync()
                    },
                    modifier = Modifier.fillMaxWidth(),
                )
            }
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
                title = s.showLunarLabel,
                leadingIcon = Icons.Rounded.NightsStay,
                trailingContent = {
                    Switch(checked = state.showLunar, onCheckedChange = { v ->
                        vm.setShowLunar(v)
                        refreshWidgetsAsync()
                    })
                },
                onClick = {
                    vm.setShowLunar(!state.showLunar)
                    refreshWidgetsAsync()
                },
            )
            NotoDivider()

            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 16.dp)) {
                NotoPrimaryButton(
                    text = s.widgetSyncNow,
                    icon = Icons.Rounded.Refresh,
                    onClick = { refreshWidgetsAsync(s.widgetSyncedToast) },
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
    }
}

private fun requestPin(context: Context, providerClass: Class<*>): Boolean {
    val mgr = AppWidgetManager.getInstance(context)
    if (!mgr.isRequestPinAppWidgetSupported) return false
    return runCatching {
        mgr.requestPinAppWidget(ComponentName(context, providerClass), null, null)
    }.getOrDefault(false)
}
