package com.notoplus.feature.widget

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.util.Log
import android.view.Gravity
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

/**
 * Floating translucent voice quick-capture overlay powered directly by Rust NLP parser.
 */
class QuickVoiceActivity : Activity() {
    private val mainHandler = Handler(Looper.getMainLooper())
    private val scope = CoroutineScope(
        SupervisorJob() + Dispatchers.IO + CoroutineExceptionHandler { _, err ->
            Log.e(TAG, "QuickVoice coroutine error", err)
        },
    )
    private var recognizer: SpeechRecognizer? = null
    private var statusView: TextView? = null
    private var transcriptView: TextView? = null
    private var appLocale: AppLocale = AppLocale.VI
    private var strings: NotoStrings = NotoStrings.Vi
    private var hasFinished = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        window.setDimAmount(0.32f)

        appLocale = NotoCoreRuntime.readLocale(this)
        strings = NotoStrings.forLocale(appLocale)
        buildUi(WidgetStatePrefs.isLightTheme(this))

        val speechTag = if (appLocale == AppLocale.EN) "en-US" else "vi-VN"
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
            startListening(speechTag)
        } else {
            ActivityCompat.requestPermissions(this, arrayOf(Manifest.permission.RECORD_AUDIO), REQ_AUDIO)
        }
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        val speechTag = if (appLocale == AppLocale.EN) "en-US" else "vi-VN"
        if (requestCode == REQ_AUDIO && grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) {
            startListening(speechTag)
        } else {
            showDone(strings.voiceMicDenied, "")
        }
    }

    private fun buildUi(isLight: Boolean) {
        val bg = if (isLight) Color.rgb(255, 255, 255) else Color.rgb(27, 29, 36)
        val border = if (isLight) Color.rgb(228, 231, 237) else Color.rgb(44, 48, 61)
        val primary = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)

        val root = FrameLayout(this).apply { setOnClickListener { finishClean() } }
        val card = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = GradientDrawable().apply {
                setColor(bg)
                setStroke(2, border)
                cornerRadius = dp(20).toFloat()
            }
            setPadding(dp(16), dp(14), dp(14), dp(14))
            setOnClickListener { /* intercept touch inside card */ }
        }
        val mic = ImageView(this).apply {
            setImageResource(R.drawable.ic_widget_mic)
            contentDescription = strings.voiceInputLabel
            setColorFilter(Color.rgb(255, 255, 255))
            background = GradientDrawable().apply {
                shape = GradientDrawable.OVAL
                setColor(accent)
            }
            setPadding(dp(10), dp(10), dp(10), dp(10))
        }
        val textCol = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        statusView = TextView(this).apply {
            text = strings.voiceListening
            textSize = 13f
            setTextColor(accent)
        }
        transcriptView = TextView(this).apply {
            text = strings.voicePromptHint
            textSize = 15f
            setTextColor(primary)
            maxLines = 3
        }
        textCol.addView(statusView)
        textCol.addView(transcriptView)
        val closeBtn = TextView(this).apply {
            text = "✕"
            textSize = 16f
            gravity = Gravity.CENTER
            setTextColor(if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168))
            contentDescription = strings.cancel
            setOnClickListener { finishClean() }
        }
        card.addView(mic, LinearLayout.LayoutParams(dp(42), dp(42)).apply { marginEnd = dp(12) })
        card.addView(textCol, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        card.addView(closeBtn, LinearLayout.LayoutParams(dp(44), dp(44)))
        root.addView(
            card,
            FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM).apply {
                setMargins(dp(16), dp(16), dp(16), dp(36))
            },
        )
        setContentView(root)
    }

    private fun startListening(lang: String) {
        if (!SpeechRecognizer.isRecognitionAvailable(this)) {
            showDone(strings.errorPrefix, strings.voiceInputLabel)
            return
        }
        val sr = SpeechRecognizer.createSpeechRecognizer(this)
        recognizer = sr
        sr.setRecognitionListener(object : RecognitionListener {
            override fun onReadyForSpeech(params: Bundle?) = Unit
            override fun onBeginningOfSpeech() = Unit
            override fun onRmsChanged(rmsdB: Float) = Unit
            override fun onBufferReceived(buffer: ByteArray?) = Unit
            override fun onEndOfSpeech() {
                if (!hasFinished) statusView?.text = strings.notesSavingLabel
            }
            override fun onError(error: Int) {
                if (hasFinished) return
                showDone(strings.voiceCaptureErrorNoMatch, "")
            }
            override fun onPartialResults(partialResults: Bundle?) {
                val text = partialResults?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull()
                if (!text.isNullOrBlank()) transcriptView?.text = text
            }
            override fun onResults(results: Bundle?) {
                val text = results?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull().orEmpty().trim()
                if (text.isBlank()) {
                    finishClean()
                    return
                }
                saveSpokenTask(text)
            }
            override fun onEvent(eventType: Int, params: Bundle?) = Unit
        })
        val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_LANGUAGE, lang)
            putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
        }
        sr.startListening(intent)
    }

    private fun saveSpokenTask(spoken: String) {
        if (hasFinished) return
        hasFinished = true
        val appCtx = applicationContext
        scope.launch {
            val saved = runCatching {
                NotoCoreRuntime.tasksEngine(appCtx).quickCreateFromNaturalText(spoken, null)
                AlarmSyncCoordinator.syncFromRust(appCtx)
                NotoCoreRuntime.notifyTasksChangedExternally()
                WidgetStatePrefs.refreshAll(appCtx)
            }
            mainHandler.post {
                if (saved.isSuccess) {
                    showDone(strings.voiceSavedLabel, spoken)
                } else {
                    showDone("${strings.errorPrefix}: ${saved.exceptionOrNull()?.message.orEmpty()}", spoken)
                }
            }
        }
    }

    private fun showDone(status: String, text: String) {
        statusView?.text = status
        if (text.isNotBlank()) transcriptView?.text = text
        mainHandler.postDelayed({ finishClean() }, CLOSE_DELAY_MS)
    }

    private fun finishClean() {
        runCatching { recognizer?.destroy() }
        recognizer = null
        if (!isFinishing) finish()
    }

    override fun onDestroy() {
        mainHandler.removeCallbacksAndMessages(null)
        scope.cancel()
        runCatching { recognizer?.destroy() }
        recognizer = null
        super.onDestroy()
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    private companion object {
        const val TAG = "QuickVoiceActivity"
        const val REQ_AUDIO = 4101
        const val CLOSE_DELAY_MS = 950L
    }
}
