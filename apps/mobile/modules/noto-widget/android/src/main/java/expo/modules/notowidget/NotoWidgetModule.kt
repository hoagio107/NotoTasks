package expo.modules.notowidget

import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.os.Build
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

class NotoWidgetModule : Module() {
  override fun definition() = ModuleDefinition {
    Name("NotoWidget")

    Function("syncWidgetData") { payloadJson: String ->
      val context = appContext.reactContext ?: return@Function
      NotoWidgetPrefs.saveSyncedSnapshot(context, payloadJson)
      NotoTasksWidgetProvider.refreshAllWidgets(context)
      NotoQuickAddWidgetProvider.refreshAllQuickWidgets(context)
      QuickNotifManager.showOrUpdateNotification(context)
    }

    Function("drainPendingToggles") {
      val context = appContext.reactContext ?: return@Function "[]"
      return@Function NotoWidgetPrefs.drainPendingToggles(context)
    }

    Function("drainPendingQuickAdds") {
      val context = appContext.reactContext ?: return@Function "[]"
      return@Function QuickNotifPrefs.drainPendingQuickAdds(context)
    }

    Function("configureQuickNotif") { isEnabled: Boolean, resurfaceMinutes: Int ->
      val context = appContext.reactContext ?: return@Function
      QuickNotifPrefs.saveConfig(context, isEnabled, resurfaceMinutes)
      if (isEnabled) {
        QuickNotifManager.showOrUpdateNotification(context, forceShow = true)
      } else {
        QuickNotifManager.cancelAll(context)
      }
    }

    Function("getQuickNotifConfig") {
      val context = appContext.reactContext
      val cfg = if (context != null) {
        QuickNotifPrefs.readConfig(context)
      } else {
        QuickNotifConfig(
          isEnabled = true,
          resurfaceMinutes = QuickNotifPrefs.DEFAULT_RESURFACE_MINUTES,
          resurfaceAtMs = 0L
        )
      }
      return@Function mapOf(
        "isEnabled" to cfg.isEnabled,
        "resurfaceMinutes" to cfg.resurfaceMinutes
      )
    }

    Function("requestPinWidget") { kind: String ->
      val context = appContext.reactContext ?: return@Function false
      if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
        return@Function false
      }
      val appWidgetManager = AppWidgetManager.getInstance(context)
      if (!appWidgetManager.isRequestPinAppWidgetSupported) {
        return@Function false
      }
      val providerClass = if (kind == "quick_add") {
        NotoQuickAddWidgetProvider::class.java
      } else {
        NotoTasksWidgetProvider::class.java
      }
      val providerComponent = ComponentName(context, providerClass)
      return@Function appWidgetManager.requestPinAppWidget(providerComponent, null, null)
    }
  }
}
