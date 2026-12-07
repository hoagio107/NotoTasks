package expo.modules.notovoice

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import androidx.core.content.ContextCompat
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

class NotoVoiceModule : Module() {
  private val mainHandler = Handler(Looper.getMainLooper())
  private var recognizer: SpeechRecognizer? = null
  private var isListening = false

  override fun definition() = ModuleDefinition {
    Name("NotoVoice")

    Events(
      "onVoicePartial",
      "onVoiceResult",
      "onVoiceError",
      "onVoiceStatus",
      "onVoiceRms"
    )

    Function("isAvailable") {
      val context = appContext.reactContext ?: return@Function false
      return@Function SpeechRecognizer.isRecognitionAvailable(context)
    }

    Function("hasAudioPermission") {
      val context = appContext.reactContext ?: return@Function false
      return@Function ContextCompat.checkSelfPermission(
        context,
        Manifest.permission.RECORD_AUDIO
      ) == PackageManager.PERMISSION_GRANTED
    }

    Function("startListening") { localeTag: String ->
      val context = appContext.reactContext ?: return@Function false
      val hasPerm = ContextCompat.checkSelfPermission(
        context,
        Manifest.permission.RECORD_AUDIO
      ) == PackageManager.PERMISSION_GRANTED
      if (!hasPerm || !SpeechRecognizer.isRecognitionAvailable(context)) {
        return@Function false
      }
      mainHandler.post {
        startRecognizerOnMainThread(context, localeTag)
      }
      return@Function true
    }

    Function("stopListening") {
      mainHandler.post {
        recognizer?.stopListening()
        isListening = false
        emitStatus("processing")
      }
    }

    Function("cancelListening") {
      mainHandler.post {
        destroyRecognizer()
        isListening = false
        emitStatus("idle")
      }
    }

    OnDestroy {
      mainHandler.post {
        destroyRecognizer()
        isListening = false
      }
    }
  }

  private fun startRecognizerOnMainThread(context: Context, localeTag: String) {
    destroyRecognizer()
    val instance = SpeechRecognizer.createSpeechRecognizer(context)
    recognizer = instance
    instance.setRecognitionListener(createListener())

    val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
      putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
      putExtra(RecognizerIntent.EXTRA_LANGUAGE, localeTag.ifBlank { "vi-VN" })
      putExtra(RecognizerIntent.EXTRA_LANGUAGE_PREFERENCE, localeTag.ifBlank { "vi-VN" })
      putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
      putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 3)
      putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_COMPLETE_SILENCE_LENGTH_MILLIS, 1800L)
      putExtra(RecognizerIntent.EXTRA_SPEECH_INPUT_POSSIBLY_COMPLETE_SILENCE_LENGTH_MILLIS, 1500L)
    }

    isListening = true
    emitStatus("listening")
    instance.startListening(intent)
  }

  private fun destroyRecognizer() {
    try {
      recognizer?.cancel()
      recognizer?.destroy()
    } catch (_: Exception) {
      // Ignore cleanup exceptions during shutdown
    } finally {
      recognizer = null
    }
  }

  private fun emitStatus(status: String) {
    sendEvent("onVoiceStatus", mapOf("status" to status))
  }

  private fun createListener(): RecognitionListener {
    return object : RecognitionListener {
      override fun onReadyForSpeech(params: Bundle?) {
        emitStatus("listening")
      }

      override fun onBeginningOfSpeech() {
        emitStatus("listening")
      }

      override fun onRmsChanged(rmsdB: Float) {
        sendEvent("onVoiceRms", mapOf("rms" to rmsdB.toDouble()))
      }

      override fun onBufferReceived(buffer: ByteArray?) = Unit

      override fun onEndOfSpeech() {
        isListening = false
        emitStatus("processing")
      }

      override fun onError(error: Int) {
        isListening = false
        emitStatus("idle")
        sendEvent(
          "onVoiceError",
          mapOf(
            "code" to error,
            "message" to mapErrorMessage(error)
          )
        )
      }

      override fun onResults(results: Bundle?) {
        isListening = false
        emitStatus("idle")
        val matches = results?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
        val best = matches?.firstOrNull()?.trim().orEmpty()
        sendEvent("onVoiceResult", mapOf("text" to best))
      }

      override fun onPartialResults(partialResults: Bundle?) {
        val matches = partialResults?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
        val partial = matches?.firstOrNull()?.trim().orEmpty()
        if (partial.isNotEmpty()) {
          sendEvent("onVoicePartial", mapOf("text" to partial))
        }
      }

      override fun onEvent(eventType: Int, params: Bundle?) = Unit
    }
  }

  private fun mapErrorMessage(error: Int): String {
    return when (error) {
      SpeechRecognizer.ERROR_AUDIO -> "AUDIO_ERROR"
      SpeechRecognizer.ERROR_CLIENT -> "CLIENT_ERROR"
      SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> "PERMISSION_DENIED"
      SpeechRecognizer.ERROR_NETWORK, SpeechRecognizer.ERROR_NETWORK_TIMEOUT -> "NETWORK_ERROR"
      SpeechRecognizer.ERROR_NO_MATCH -> "NO_MATCH"
      SpeechRecognizer.ERROR_RECOGNIZER_BUSY -> "BUSY"
      SpeechRecognizer.ERROR_SERVER -> "SERVER_ERROR"
      SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> "SPEECH_TIMEOUT"
      else -> "UNKNOWN_ERROR"
    }
  }
}
