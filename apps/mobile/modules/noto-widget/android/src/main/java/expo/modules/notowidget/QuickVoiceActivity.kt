package expo.modules.notowidget

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.view.Gravity
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat

class QuickVoiceActivity : Activity() {
  private val mainHandler = Handler(Looper.getMainLooper())
  private var recognizer: SpeechRecognizer? = null
  private var statusView: TextView? = null
  private var transcriptView: TextView? = null
  private var isEn = false
  private var hasFinishedSave = false

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
      setShowWhenLocked(true)
      setTurnScreenOn(true)
    }
    window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
    window.setDimAmount(0.32f)

    val dash = NotoWidgetPrefs.readDashboardState(this)
    isEn = dash.locale == "en"
    buildOverlayUi(dash.isLight)

    if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
      beginListening(if (isEn) "en-US" else "vi-VN")
    } else {
      ActivityCompat.requestPermissions(this, arrayOf(Manifest.permission.RECORD_AUDIO), REQ_RECORD_AUDIO)
    }
  }

  override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
    super.onRequestPermissionsResult(requestCode, permissions, grantResults)
    if (requestCode == REQ_RECORD_AUDIO && grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) {
      beginListening(if (isEn) "en-US" else "vi-VN")
    } else {
      showMessageAndFinish(
        if (isEn) "Microphone permission denied" else "Chưa cấp quyền Micro",
        ""
      )
    }
  }

  private fun buildOverlayUi(isLight: Boolean) {
    val bgCard = if (isLight) Color.WHITE else Color.parseColor("#1B1D24")
    val borderCard = if (isLight) Color.parseColor("#E4E7ED") else Color.parseColor("#2C303D")
    val textPrimary = if (isLight) Color.parseColor("#171A24") else Color.parseColor("#EFF1F5")
    val textMuted = if (isLight) Color.parseColor("#6B7280") else Color.parseColor("#8F96A8")
    val accentBlue = Color.parseColor(if (isLight) "#4772FA" else "#5B84FF")

    val root = FrameLayout(this).apply {
      setOnClickListener { cancelAndFinish() }
    }

    val cardBg = GradientDrawable().apply {
      setColor(bgCard)
      setStroke(2, borderCard)
      cornerRadius = dp(20).toFloat()
    }

    val card = LinearLayout(this).apply {
      orientation = LinearLayout.HORIZONTAL
      gravity = Gravity.CENTER_VERTICAL
      background = cardBg
      setPadding(dp(16), dp(14), dp(14), dp(14))
      setOnClickListener { /* Consume tap inside pill */ }
    }

    val micBadgeBg = GradientDrawable().apply {
      shape = GradientDrawable.OVAL
      setColor(accentBlue)
    }
    val micIcon = ImageView(this).apply {
      setImageResource(R.drawable.ic_widget_mic)
      setColorFilter(Color.WHITE)
      background = micBadgeBg
      setPadding(dp(10), dp(10), dp(10), dp(10))
    }
    val micLp = LinearLayout.LayoutParams(dp(42), dp(42)).apply {
      marginEnd = dp(12)
    }

    val textCol = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
    }
    statusView = TextView(this).apply {
      text = if (isEn) "Listening..." else "Đang nghe..."
      textSize = 13f
      setTextColor(accentBlue)
    }
    transcriptView = TextView(this).apply {
      text = if (isEn) "Speak your task naturally" else "Nói công việc bạn muốn thêm..."
      textSize = 15f
      setTextColor(textPrimary)
      maxLines = 3
    }
    textCol.addView(statusView)
    textCol.addView(transcriptView)

    val closeBtn = TextView(this).apply {
      text = "✕"
      textSize = 16f
      setTextColor(textMuted)
      gravity = Gravity.CENTER
      setPadding(dp(10), dp(6), dp(10), dp(6))
      setOnClickListener { cancelAndFinish() }
    }

    card.addView(micIcon, micLp)
    card.addView(textCol, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
    card.addView(closeBtn)

    val cardLp = FrameLayout.LayoutParams(
      ViewGroup.LayoutParams.MATCH_PARENT,
      ViewGroup.LayoutParams.WRAP_CONTENT,
      Gravity.BOTTOM
    ).apply {
      marginStart = dp(16)
      marginEnd = dp(16)
      bottomMargin = dp(40)
    }
    root.addView(card, cardLp)
    setContentView(root)
  }

  private fun beginListening(localeTag: String) {
    if (!SpeechRecognizer.isRecognitionAvailable(this)) {
      showMessageAndFinish(
        if (isEn) "Speech service unavailable" else "Thiết bị chưa bật nhận diện giọng nói",
        ""
      )
      return
    }
    val instance = SpeechRecognizer.createSpeechRecognizer(this)
    recognizer = instance
    instance.setRecognitionListener(createListener())

    val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
      putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
      putExtra(RecognizerIntent.EXTRA_LANGUAGE, localeTag)
      putExtra(RecognizerIntent.EXTRA_LANGUAGE_PREFERENCE, localeTag)
      putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
      putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
      putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_COMPLETE_SILENCE_LENGTH_MILLIS, 1600L)
      putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_POSSIBLY_COMPLETE_SILENCE_LENGTH_MILLIS, 1200L)
    }
    instance.startListening(intent)
  }

  private fun createListener(): RecognitionListener = object : RecognitionListener {
    override fun onReadyForSpeech(params: Bundle?) = Unit
    override fun onBeginningOfSpeech() = Unit
    override fun onRmsChanged(rmsdB: Float) = Unit
    override fun onBufferReceived(buffer: ByteArray?) = Unit

    override fun onEndOfSpeech() {
      statusView?.text = if (isEn) "Processing..." else "Đang xử lý..."
    }

    override fun onPartialResults(partialResults: Bundle?) {
      val partial = partialResults?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull()?.trim()
      if (!partial.isNullOrEmpty()) transcriptView?.text = partial
    }

    override fun onResults(results: Bundle?) {
      val text = results?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull()?.trim().orEmpty()
      if (text.isEmpty()) {
        showMessageAndFinish(if (isEn) "Didn't catch that" else "Chưa nghe rõ câu lệnh", "")
        return
      }
      hasFinishedSave = true
      QuickNotifPrefs.enqueuePendingQuickAdd(this@QuickVoiceActivity, text, System.currentTimeMillis())
      QuickNotifManager.showQuickAddConfirmation(this@QuickVoiceActivity, text)
      QuickNotifReceiver.dispatchQuickAddHeadless(this@QuickVoiceActivity, text)
      showMessageAndFinish(if (isEn) "✓ Saved task" else "✓ Đã thêm công việc", text, 950L)
    }

    override fun onError(error: Int) {
      if (hasFinishedSave) return
      val msg = when (error) {
        SpeechRecognizer.ERROR_NO_MATCH,
        SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> if (isEn) "No speech detected" else "Chưa nghe thấy giọng nói"
        else -> if (isEn) "Voice recognition error" else "Không thể nhận diện giọng nói"
      }
      showMessageAndFinish(msg, "", 1200L)
    }

    override fun onEvent(eventType: Int, params: Bundle?) = Unit
  }

  private fun showMessageAndFinish(status: String, body: String, delayMs: Long = 1400L) {
    statusView?.text = status
    if (body.isNotEmpty()) transcriptView?.text = body
    mainHandler.postDelayed({ finish() }, delayMs)
  }

  private fun cancelAndFinish() {
    destroyRecognizer()
    finish()
  }

  private fun destroyRecognizer() {
    try {
      recognizer?.cancel()
      recognizer?.destroy()
    } catch (_: Exception) {
      // Ignore SpeechRecognizer cleanup errors on dismiss.
    } finally {
      recognizer = null
    }
  }

  override fun onDestroy() {
    mainHandler.removeCallbacksAndMessages(null)
    destroyRecognizer()
    super.onDestroy()
  }

  private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

  companion object {
    private const val REQ_RECORD_AUDIO = 4201
  }
}
