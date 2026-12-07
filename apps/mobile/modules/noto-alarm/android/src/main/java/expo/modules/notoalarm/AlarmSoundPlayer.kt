package expo.modules.notoalarm

import android.content.Context
import android.media.AudioAttributes
import android.media.Ringtone
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.util.Log

internal object AlarmSoundPlayer {
  private var activeRingtone: Ringtone? = null
  private var activeVibrator: Vibrator? = null

  private fun resolveAlarmUri(ringtoneUri: String?): Uri? {
    if (!ringtoneUri.isNullOrBlank()) {
      try {
        return Uri.parse(ringtoneUri)
      } catch (_: Exception) {
        // Fall through to system default alarm ringtone.
      }
    }
    return RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM)
      ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE)
      ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION)
  }

  @Synchronized
  fun start(context: Context, ringtoneUri: String? = null, shouldVibrate: Boolean = true) {
    stop()
    val appCtx = context.applicationContext
    val uri = resolveAlarmUri(ringtoneUri)
    if (uri != null) {
      try {
        val ringtone = RingtoneManager.getRingtone(appCtx, uri)
        if (ringtone != null) {
          val audioAttributes = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_ALARM)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()
          ringtone.audioAttributes = audioAttributes
          if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            ringtone.isLooping = true
          }
          ringtone.play()
          activeRingtone = ringtone
        }
      } catch (e: Exception) {
        Log.w("NotoAlarm", "Failed to play alarm ringtone", e)
      }
    }

    if (!shouldVibrate) return
    try {
      val vibrator = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        val manager = appCtx.getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as VibratorManager
        manager.defaultVibrator
      } else {
        @Suppress("DEPRECATION")
        appCtx.getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
      }
      val pattern = longArrayOf(0, 900, 700)
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
        vibrator.vibrate(VibrationEffect.createWaveform(pattern, 0))
      } else {
        @Suppress("DEPRECATION")
        vibrator.vibrate(pattern, 0)
      }
      activeVibrator = vibrator
    } catch (e: Exception) {
      Log.w("NotoAlarm", "Failed to start alarm vibration", e)
    }
  }

  @Synchronized
  fun stop() {
    try {
      activeRingtone?.stop()
    } catch (_: Exception) {
      // Ignore ringtone stop failure.
    }
    activeRingtone = null

    try {
      activeVibrator?.cancel()
    } catch (_: Exception) {
      // Ignore vibrator cancel failure.
    }
    activeVibrator = null
  }
}
