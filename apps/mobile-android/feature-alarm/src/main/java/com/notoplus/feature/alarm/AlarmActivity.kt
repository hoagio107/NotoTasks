package com.notoplus.feature.alarm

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
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AppCompatActivity
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class AlarmActivity : AppCompatActivity() {
    private var currentAlarmId: String? = null
    private var currentAlarmTitle: String = ""
    private var currentRingtoneUri: String? = null
    private var currentSnoozeMinutes: Int = AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES
    private var hasHandledAction: Boolean = false
    private var taskTitleView: TextView? = null
    private var snoozeBtn: Button? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
            setShowWhenLocked(true)
            setTurnScreenOn(true)
        } else {
            @Suppress("DEPRECATION")
            window.addFlags(
                WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or
                    WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON,
            )
        }
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        val s = NotoStrings.forLocale(NotoCoreRuntime.readLocale(this))
        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    dispatchAction(AlarmActionReceiver.ACTION_SNOOZE)
                }
            },
        )
        bindFromIntent(intent, s)
        if (!AlarmSoundPlayer.isPlaying()) {
            AlarmSoundPlayer.start(this, currentRingtoneUri)
        }
        buildAlarmUi(s)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        val s = NotoStrings.forLocale(NotoCoreRuntime.readLocale(this))
        hasHandledAction = false
        bindFromIntent(intent, s)
        taskTitleView?.text = currentAlarmTitle
        snoozeBtn?.text = "${s.alarmSnooze10m} (${currentSnoozeMinutes}m)"
    }

    private fun bindFromIntent(src: Intent, s: NotoStrings) {
        currentAlarmId = src.getStringExtra("ALARM_ID")
        currentAlarmTitle = src.getStringExtra("ALARM_TITLE")?.takeIf { it.isNotBlank() } ?: s.alarmDefaultTitle
        currentRingtoneUri = src.getStringExtra("RINGTONE_URI")
        currentSnoozeMinutes = src.getIntExtra("SNOOZE_MINUTES", AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES)
            .coerceAtLeast(1)
    }

    private fun buildAlarmUi(s: NotoStrings) {
        val timeLabel = SimpleDateFormat("HH:mm", Locale.getDefault()).format(Date())
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setBackgroundColor(BG_DARK)
            setPadding(dp(24), dp(36), dp(24), dp(36))
        }
        val clockView = TextView(this).apply {
            text = timeLabel
            textSize = 56f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(ACCENT_PRIMARY)
            gravity = Gravity.CENTER
        }
        val badgeView = TextView(this).apply {
            text = s.alarmLockTitle
            textSize = 13f
            letterSpacing = 0.12f
            setTextColor(TEXT_MUTED)
            gravity = Gravity.CENTER
            setPadding(0, dp(8), 0, dp(12))
        }
        taskTitleView = TextView(this).apply {
            text = currentAlarmTitle
            textSize = 26f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(TEXT_ON_DARK)
            gravity = Gravity.CENTER
            setPadding(0, dp(6), 0, dp(28))
        }
        val actionsCol = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            )
        }
        actionsCol.addView(createRoundedButton(s.alarmCompleteTask, BTN_SUCCESS, TEXT_ON_DARK) {
            dispatchAction(AlarmActionReceiver.ACTION_COMPLETE)
        })
        actionsCol.addView(TextView(this).apply { height = dp(12) })
        actionsCol.addView(createRoundedButton(s.alarmDismiss, BTN_DESTRUCTIVE, TEXT_ON_DARK) {
            dispatchAction(AlarmActionReceiver.ACTION_DISMISS)
        })
        actionsCol.addView(TextView(this).apply { height = dp(12) })
        snoozeBtn = createRoundedButton("${s.alarmSnooze10m} (${currentSnoozeMinutes}m)", BTN_SURFACE, TEXT_ON_DARK) {
            dispatchAction(AlarmActionReceiver.ACTION_SNOOZE)
        }
        actionsCol.addView(snoozeBtn)

        layout.addView(clockView)
        layout.addView(badgeView)
        layout.addView(taskTitleView)
        layout.addView(actionsCol)
        setContentView(layout)
    }

    private fun createRoundedButton(
        label: String,
        bgColor: Int,
        textColor: Int,
        onClick: () -> Unit,
    ): Button = Button(this).apply {
        text = label
        isAllCaps = false
        textSize = 16f
        typeface = Typeface.DEFAULT_BOLD
        setTextColor(textColor)
        background = GradientDrawable().apply {
            setColor(bgColor)
            cornerRadius = dp(14).toFloat()
        }
        setPadding(dp(16), dp(14), dp(16), dp(14))
        layoutParams = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        )
        setOnClickListener { onClick() }
    }

    private fun dispatchAction(action: String) {
        if (hasHandledAction) return
        hasHandledAction = true
        AlarmSyncCoordinator.clearRingingAlarm(currentAlarmId)
        val broadcast = Intent(this, AlarmActionReceiver::class.java).apply {
            this.action = action
            putExtra("ALARM_ID", currentAlarmId)
            putExtra("ALARM_TITLE", currentAlarmTitle)
            putExtra("IS_ALARM", true)
            putExtra("RINGTONE_URI", currentRingtoneUri)
            putExtra("SNOOZE_MINUTES", currentSnoozeMinutes)
        }
        sendBroadcast(broadcast)
        finish()
    }

    override fun onDestroy() {
        if (!hasHandledAction && !isChangingConfigurations) {
            AlarmSoundPlayer.stop()
            AlarmSyncCoordinator.clearRingingAlarm(currentAlarmId)
        }
        super.onDestroy()
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    private companion object {
        val BG_DARK = Color.rgb(17, 18, 22)
        val ACCENT_PRIMARY = Color.rgb(91, 132, 255)
        val TEXT_MUTED = Color.rgb(143, 150, 168)
        val TEXT_ON_DARK = Color.rgb(239, 241, 245)
        val BTN_SUCCESS = Color.rgb(22, 163, 74)
        val BTN_DESTRUCTIVE = Color.rgb(229, 72, 77)
        val BTN_SURFACE = Color.rgb(37, 40, 51)
    }
}
