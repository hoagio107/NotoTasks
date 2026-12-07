package expo.modules.notowidget

import android.app.Activity
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.text.TextUtils
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

class WidgetModePickerActivity : Activity() {

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
    window.setDimAmount(0.42f)

    val state = NotoWidgetPrefs.readDashboardState(this)
    buildPopoverUi(state)
  }

  private fun finishQuietly() {
    finish()
    @Suppress("DEPRECATION")
    overridePendingTransition(0, 0)
  }

  private fun safeColor(hex: String, fallback: Int): Int {
    if (hex.isBlank()) return fallback
    return try {
      Color.parseColor(hex)
    } catch (_: Exception) {
      fallback
    }
  }

  private fun selectModeAndClose(mode: String, projectId: String? = null) {
    NotoWidgetPrefs.setActiveSelection(this, mode, projectId)
    NotoTasksWidgetProvider.refreshAllWidgets(this)
    finishQuietly()
  }

  private fun buildPopoverUi(state: WidgetDashboardState) {
    val isLight = state.isLight
    val isEn = state.locale == "en"
    val bgCard = if (isLight) Color.WHITE else Color.parseColor("#181A22")
    val selectedBg = if (isLight) Color.parseColor("#EEF3FF") else Color.parseColor("#24304D")
    val textPrimary = if (isLight) Color.parseColor("#171A24") else Color.parseColor("#EFF1F5")
    val textMuted = if (isLight) Color.parseColor("#6B7280") else Color.parseColor("#8F96A8")
    val dividerColor = if (isLight) Color.parseColor("#E5E8EF") else Color.parseColor("#262B38")
    val primaryBlue = Color.parseColor(if (isLight) "#4772FA" else "#5B84FF")
    val overdueRed = Color.parseColor(if (isLight) "#E5484D" else "#EF5B5B")
    val pillBgColor = if (isLight) Color.parseColor("#EEF1F6") else Color.parseColor("#262A36")

    val root = FrameLayout(this).apply {
      setOnClickListener { finishQuietly() }
    }

    val cardBg = GradientDrawable().apply {
      setColor(bgCard)
      cornerRadius = dp(20).toFloat()
    }

    val cardContainer = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
      background = cardBg
      elevation = dp(12).toFloat()
      setPadding(dp(10), dp(12), dp(10), dp(12))
      setOnClickListener { /* Consume tap inside popover */ }
    }

    val heading = TextView(this).apply {
      text = if (isEn) "Widget view" else "Chế độ hiển thị Widget"
      textSize = 13f
      setTypeface(null, Typeface.BOLD)
      setTextColor(textMuted)
      setPadding(dp(12), dp(2), dp(12), dp(8))
    }
    cardContainer.addView(heading)

    val listBox = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
    }

    fun addOptionRow(
      label: String,
      count: Int,
      isSelected: Boolean,
      iconRes: Int? = null,
      iconTint: Int = primaryBlue,
      dotColor: Int? = null,
      countColor: Int = textMuted,
      onClick: () -> Unit
    ) {
      val rowBg = GradientDrawable().apply {
        setColor(if (isSelected) selectedBg else Color.TRANSPARENT)
        cornerRadius = dp(12).toFloat()
      }
      val row = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        background = rowBg
        minimumHeight = dp(48)
        setPadding(dp(12), dp(10), dp(12), dp(10))
        setOnClickListener { onClick() }
      }

      if (iconRes != null) {
        val iv = ImageView(this).apply {
          setImageResource(iconRes)
          setColorFilter(iconTint)
          scaleType = ImageView.ScaleType.CENTER_INSIDE
        }
        val lp = LinearLayout.LayoutParams(dp(20), dp(20)).apply { marginEnd = dp(12) }
        row.addView(iv, lp)
      } else if (dotColor != null) {
        val dot = View(this).apply {
          background = GradientDrawable().apply {
            shape = GradientDrawable.OVAL
            setColor(dotColor)
          }
        }
        val lp = LinearLayout.LayoutParams(dp(10), dp(10)).apply {
          marginStart = dp(5)
          marginEnd = dp(17)
        }
        row.addView(dot, lp)
      }

      val titleView = TextView(this).apply {
        text = label
        textSize = 16f
        setTypeface(null, if (isSelected) Typeface.BOLD else Typeface.NORMAL)
        setTextColor(if (isSelected) primaryBlue else textPrimary)
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
      }
      row.addView(titleView, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))

      val countBadge = TextView(this).apply {
        text = count.toString()
        textSize = 12f
        setTypeface(null, Typeface.BOLD)
        setTextColor(countColor)
        background = GradientDrawable().apply {
          setColor(pillBgColor)
          cornerRadius = dp(999).toFloat()
        }
        setPadding(dp(8), dp(2), dp(8), dp(2))
      }
      val countLp = LinearLayout.LayoutParams(
        ViewGroup.LayoutParams.WRAP_CONTENT,
        ViewGroup.LayoutParams.WRAP_CONTENT
      ).apply { marginStart = dp(8) }
      row.addView(countBadge, countLp)

      if (isSelected) {
        val checkView = TextView(this).apply {
          text = "✓"
          textSize = 16f
          setTypeface(null, Typeface.BOLD)
          setTextColor(primaryBlue)
        }
        val checkLp = LinearLayout.LayoutParams(
          ViewGroup.LayoutParams.WRAP_CONTENT,
          ViewGroup.LayoutParams.WRAP_CONTENT
        ).apply { marginStart = dp(10) }
        row.addView(checkView, checkLp)
      }

      listBox.addView(row)
    }

    addOptionRow(
      label = state.calendarLabel,
      count = state.todayCount,
      isSelected = state.activeMode == "timeline",
      iconRes = R.drawable.ic_widget_calendar,
      iconTint = primaryBlue
    ) { selectModeAndClose("timeline") }

    addOptionRow(
      label = state.inboxLabel,
      count = state.unplannedCount,
      isSelected = state.activeMode == "unplanned",
      iconRes = R.drawable.ic_widget_inbox,
      iconTint = primaryBlue
    ) { selectModeAndClose("unplanned") }

    addOptionRow(
      label = state.overdueLabel,
      count = state.overdueCount,
      isSelected = state.activeMode == "overdue",
      iconRes = R.drawable.ic_widget_alert,
      iconTint = if (state.overdueCount > 0) overdueRed else textMuted,
      countColor = if (state.overdueCount > 0) overdueRed else textMuted
    ) { selectModeAndClose("overdue") }

    if (state.projects.isNotEmpty()) {
      val div = View(this).apply { setBackgroundColor(dividerColor) }
      val divLp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1)).apply {
        topMargin = dp(8)
        bottomMargin = dp(8)
        marginStart = dp(10)
        marginEnd = dp(10)
      }
      listBox.addView(div, divLp)

      val projHeading = TextView(this).apply {
        text = if (isEn) "Projects" else "Dự án"
        textSize = 12f
        setTypeface(null, Typeface.BOLD)
        setTextColor(textMuted)
        setPadding(dp(12), dp(2), dp(12), dp(4))
      }
      listBox.addView(projHeading)

      for (proj in state.projects) {
        val isProjSelected = state.activeMode == "project" && state.activeProjectId == proj.id
        addOptionRow(
          label = proj.name,
          count = proj.pendingCount,
          isSelected = isProjSelected,
          dotColor = safeColor(proj.color, primaryBlue)
        ) { selectModeAndClose("project", proj.id) }
      }
    }

    val scrollView = ScrollView(this).apply {
      isVerticalScrollBarEnabled = false
      addView(listBox)
    }
    cardContainer.addView(
      scrollView,
      LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
    )

    val maxWidth = (resources.displayMetrics.widthPixels * 0.84f).toInt().coerceAtMost(dp(340))
    val cardLp = FrameLayout.LayoutParams(
      maxWidth,
      ViewGroup.LayoutParams.WRAP_CONTENT,
      Gravity.CENTER
    ).apply {
      topMargin = dp(32)
      bottomMargin = dp(32)
    }
    root.addView(cardContainer, cardLp)
    setContentView(root)
  }

  private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()
}
