package com.notoplus.feature.alarm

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
            runCatching { return Uri.parse(ringtoneUri) }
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
            runCatching {
                RingtoneManager.getRingtone(appCtx, uri)?.let { ringtone ->
                    ringtone.audioAttributes = AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_ALARM)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                        .build()
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                        ringtone.isLooping = true
                    }
                    ringtone.play()
                    activeRingtone = ringtone
                }
            }.onFailure { Log.w("NotoAlarm", "Failed to play alarm ringtone", it) }
        }
        if (!shouldVibrate) return
        runCatching {
            val vibrator = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                (appCtx.getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as VibratorManager).defaultVibrator
            } else {
                @Suppress("DEPRECATION")
                appCtx.getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
            }
            vibrator.vibrate(VibrationEffect.createWaveform(longArrayOf(0, 900, 700), 0))
            activeVibrator = vibrator
        }.onFailure { Log.w("NotoAlarm", "Failed to start alarm vibration", it) }
    }

    @Synchronized
    fun isPlaying(): Boolean = runCatching { activeRingtone?.isPlaying == true }.getOrDefault(false)

    @Synchronized
    fun preview(context: Context, ringtoneUri: String?) {
        stop()
        val appCtx = context.applicationContext
        val uri = resolveAlarmUri(ringtoneUri) ?: return
        runCatching {
            RingtoneManager.getRingtone(appCtx, uri)?.let { ringtone ->
                ringtone.audioAttributes = AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_ALARM)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build()
                ringtone.play()
                activeRingtone = ringtone
            }
        }.onFailure { Log.w("NotoAlarm", "Failed to preview alarm ringtone", it) }
    }

    @Synchronized
    fun stop() {
        runCatching { activeRingtone?.stop() }
        activeRingtone = null
        runCatching { activeVibrator?.cancel() }
        activeVibrator = null
    }
}
