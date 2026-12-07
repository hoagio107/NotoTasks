package expo.modules.notoalarm

import android.app.Activity
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.view.WindowManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class AlarmActivity : Activity() {
  private var currentAlarmId: String? = null
  private var currentAlarmTitle: String = "NotoTasks"
  private var currentRingtoneUri: String? = null
  private var currentSnoozeMinutes: Int = AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES
  private var hasHandledAction: Boolean = false

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)

    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
      setShowWhenLocked(true)
      setTurnScreenOn(true)
    } else {
      @Suppress("DEPRECATION")
      window.addFlags(
        WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or
          WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON
      )
    }
    window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

    currentAlarmId = intent.getStringExtra("ALARM_ID")
    currentAlarmTitle = intent.getStringExtra("ALARM_TITLE") ?: "NotoTasks"
    currentRingtoneUri = intent.getStringExtra("RINGTONE_URI")
    currentSnoozeMinutes = intent.getIntExtra("SNOOZE_MINUTES", AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES)
      .coerceAtLeast(1)

    val timeLabel = SimpleDateFormat("HH:mm", Locale.getDefault()).format(Date())

    val layout = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
      gravity = Gravity.CENTER
      setBackgroundColor(Color.parseColor("#121317"))
      setPadding(64, 96, 64, 96)
    }

    val clockView = TextView(this).apply {
      text = timeLabel
      textSize = 56f
      typeface = Typeface.DEFAULT_BOLD
      setTextColor(Color.parseColor("#5B84FF"))
      gravity = Gravity.CENTER
    }

    val badgeView = TextView(this).apply {
      text = "CHUÔNG BÁO THỨC CÔNG VIỆC"
      textSize = 13f
      letterSpacing = 0.12f
      setTextColor(Color.parseColor("#8F96A8"))
      gravity = Gravity.CENTER
      setPadding(0, 16, 0, 24)
    }

    val taskTitleView = TextView(this).apply {
      text = currentAlarmTitle
      textSize = 28f
      typeface = Typeface.DEFAULT_BOLD
      setTextColor(Color.WHITE)
      gravity = Gravity.CENTER
      setPadding(0, 12, 0, 72)
    }

    val actionsCol = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
      gravity = Gravity.CENTER
      layoutParams = LinearLayout.LayoutParams(
        LinearLayout.LayoutParams.MATCH_PARENT,
        LinearLayout.LayoutParams.WRAP_CONTENT
      )
    }

    val dismissBtn = createRoundedButton(
      label = "Dừng báo thức",
      bgColorHex = "#E5484D",
      textColorHex = "#FFFFFF"
    ) {
      handleAction("DISMISS")
    }

    val spacer = TextView(this).apply {
      height = 28
    }

    val snoozeBtn = createRoundedButton(
      label = "Báo lại ${currentSnoozeMinutes} phút",
      bgColorHex = "#252833",
      textColorHex = "#EFF1F5"
    ) {
      handleAction("SNOOZE")
    }

    actionsCol.addView(dismissBtn)
    actionsCol.addView(spacer)
    actionsCol.addView(snoozeBtn)

    layout.addView(clockView)
    layout.addView(badgeView)
    layout.addView(taskTitleView)
    layout.addView(actionsCol)

    setContentView(layout)
    AlarmSoundPlayer.start(this, currentRingtoneUri, shouldVibrate = true)
  }

  private fun createRoundedButton(
    label: String,
    bgColorHex: String,
    textColorHex: String,
    onClick: () -> Unit,
  ): Button {
    val bg = GradientDrawable().apply {
      cornerRadius = 36f
      setColor(Color.parseColor(bgColorHex))
    }
    return Button(this).apply {
      text = label
      textSize = 17f
      isAllCaps = false
      typeface = Typeface.DEFAULT_BOLD
      setTextColor(Color.parseColor(textColorHex))
      background = bg
      setPadding(48, 36, 48, 36)
      layoutParams = LinearLayout.LayoutParams(
        LinearLayout.LayoutParams.MATCH_PARENT,
        LinearLayout.LayoutParams.WRAP_CONTENT
      )
      setOnClickListener { onClick() }
    }
  }

  private fun handleAction(action: String) {
    if (hasHandledAction) return
    hasHandledAction = true
    AlarmSoundPlayer.stop()

    val alarmId = currentAlarmId
    if (!alarmId.isNullOrBlank()) {
      val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
      nm.cancel(alarmId.hashCode())

      if (action == "SNOOZE") {
        val snoozeTriggerAt = System.currentTimeMillis() + currentSnoozeMinutes * 60_000L
        val snoozedEntry = PersistedAlarmEntry(
          id = alarmId,
          timestamp = snoozeTriggerAt,
          title = currentAlarmTitle,
          isAlarm = true,
          ringtoneUri = currentRingtoneUri,
          snoozeMinutes = currentSnoozeMinutes,
        )
        AlarmStoragePrefs.saveAlarm(this, snoozedEntry)
        AlarmStoragePrefs.scheduleSystemAlarm(this, snoozedEntry)
      }
    }

    try {
      val serviceIntent = Intent(applicationContext, AlarmHeadlessJsTaskService::class.java).apply {
        putExtra("ALARM_ID", alarmId)
        putExtra("ACTION", action)
      }
      applicationContext.startService(serviceIntent)
    } catch (_: Exception) {
      // Ignore background service start restriction if headless service is blocked.
    }

    finish()
  }

  override fun onDestroy() {
    super.onDestroy()
    AlarmSoundPlayer.stop()
  }
}
