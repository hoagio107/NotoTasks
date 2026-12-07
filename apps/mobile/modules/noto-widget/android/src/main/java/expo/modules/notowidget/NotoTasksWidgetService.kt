package expo.modules.notowidget

import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import android.widget.RemoteViewsService

class NotoTasksWidgetService : RemoteViewsService() {
  override fun onGetViewFactory(intent: Intent): RemoteViewsFactory {
    return NotoTasksRemoteViewsFactory(applicationContext)
  }
}

internal class NotoTasksRemoteViewsFactory(
  private val context: Context
) : RemoteViewsService.RemoteViewsFactory {

  private var rows: List<WidgetListRow> = emptyList()
  private var isLightTheme: Boolean = false

  override fun onCreate() {
    loadRows()
  }

  override fun onDataSetChanged() {
    loadRows()
  }

  private fun loadRows() {
    val (isLight, parsed) = NotoWidgetPrefs.readParsedActiveRows(context)
    isLightTheme = isLight
    rows = parsed
  }

  override fun onDestroy() {
    rows = emptyList()
  }

  override fun getCount(): Int = rows.size

  override fun getViewAt(position: Int): RemoteViews? {
    if (position < 0 || position >= rows.size) return null
    return WidgetRowBinder.bindRow(context, rows[position], isLightTheme)
  }

  override fun getLoadingView(): RemoteViews? = null
  override fun getViewTypeCount(): Int = 2
  override fun getItemId(position: Int): Long =
    if (position in rows.indices) rows[position].id.hashCode().toLong() else position.toLong()
  override fun hasStableIds(): Boolean = true
}
