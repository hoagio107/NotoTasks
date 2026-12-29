package com.notoplus.feature.tasks

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.platform.LocalContext
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.LocalNotoStrings
import kotlinx.coroutines.launch

@Composable
internal fun rememberAttachmentPicker(
    onPicked: (DraftAttachment) -> Unit,
    onError: (String) -> Unit,
): () -> Unit {
    val context = LocalContext.current
    val s = LocalNotoStrings.current
    val scope = rememberCoroutineScope()

    val launcher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
        onResult = { uri: Uri? ->
            if (uri == null) return@rememberLauncherForActivityResult
            scope.launch {
                val res = NotoCoreRuntime.onIo { TasksAttachmentHelper.readUriAttachment(context, uri) }
                res.onSuccess(onPicked).onFailure { err ->
                    val msg = if (err.message == "ATTACHMENT_TOO_LARGE") {
                        s.attachmentTooLargeToast
                    } else {
                        "${s.errorPrefix}: ${err.message ?: err.javaClass.simpleName}"
                    }
                    onError(msg)
                }
            }
        },
    )
    return { launcher.launch(arrayOf("*/*")) }
}
