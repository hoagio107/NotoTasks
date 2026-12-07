package expo.modules.notovault

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import androidx.documentfile.provider.DocumentFile
import expo.modules.kotlin.Promise
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import java.io.File

class NotoVaultModule : Module() {
  private var pendingFolderPromise: Promise? = null
  private var pendingImagePromise: Promise? = null

  companion object {
    private const val REQ_OPEN_VAULT_TREE = 44101
    private const val REQ_PICK_ATTACHMENT = 44102
  }

  override fun definition() = ModuleDefinition {
    Name("NotoVault")

    Function("getAppPackageName") {
      appContext.reactContext?.packageName ?: ""
    }

    Function("getDefaultVaultPath") {
      val ctx = appContext.reactContext ?: return@Function ""
      val dir = File(ctx.filesDir, "NotoVault")
      if (!dir.exists()) dir.mkdirs()
      dir.absolutePath
    }

    AsyncFunction("pickVaultDirectory") { promise: Promise ->
      val activity = appContext.currentActivity
      if (activity == null) {
        promise.reject("NO_ACTIVITY", "No active Android activity available", null)
        return@AsyncFunction
      }
      pendingFolderPromise?.resolve(null)
      pendingFolderPromise = promise
      val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
        addFlags(
          Intent.FLAG_GRANT_READ_URI_PERMISSION or
            Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
            Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION or
            Intent.FLAG_GRANT_PREFIX_URI_PERMISSION
        )
      }
      activity.startActivityForResult(intent, REQ_OPEN_VAULT_TREE)
    }

    AsyncFunction("pickImageAttachment") { promise: Promise ->
      val activity = appContext.currentActivity
      if (activity == null) {
        promise.reject("NO_ACTIVITY", "No active Android activity available", null)
        return@AsyncFunction
      }
      pendingImagePromise?.resolve(null)
      pendingImagePromise = promise
      val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
        addCategory(Intent.CATEGORY_OPENABLE)
        type = "image/*"
      }
      activity.startActivityForResult(intent, REQ_PICK_ATTACHMENT)
    }

    OnActivityResult { _, payload ->
      if (payload.requestCode == REQ_OPEN_VAULT_TREE) {
        val promise = pendingFolderPromise
        pendingFolderPromise = null
        if (promise == null) return@OnActivityResult
        val treeUri = payload.data?.data
        if (payload.resultCode != Activity.RESULT_OK || treeUri == null) {
          promise.resolve(null)
          return@OnActivityResult
        }
        val ctx = appContext.reactContext
        if (ctx != null) {
          try {
            val takeFlags =
              Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
            ctx.contentResolver.takePersistableUriPermission(treeUri, takeFlags)
          } catch (_: SecurityException) {
            // Some providers do not support persistable flags; continue with granted URI.
          }
          val doc = DocumentFile.fromTreeUri(ctx, treeUri)
          val name = doc?.name ?: treeUri.lastPathSegment ?: "NotoVault"
          promise.resolve(mapOf("uri" to treeUri.toString(), "displayName" to name))
        } else {
          promise.resolve(mapOf("uri" to treeUri.toString(), "displayName" to "NotoVault"))
        }
      } else if (payload.requestCode == REQ_PICK_ATTACHMENT) {
        val promise = pendingImagePromise
        pendingImagePromise = null
        if (promise == null) return@OnActivityResult
        val fileUri = payload.data?.data
        if (payload.resultCode != Activity.RESULT_OK || fileUri == null) {
          promise.resolve(null)
          return@OnActivityResult
        }
        val name = queryFileName(fileUri) ?: "img_${System.currentTimeMillis()}.jpg"
        promise.resolve(mapOf("uri" to fileUri.toString(), "name" to name))
      }
    }

    AsyncFunction("ensureStructure") { rootUri: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction
      VaultFsHelper.ensureStructure(ctx, rootUri)
    }

    AsyncFunction("readText") { rootUri: String, relPath: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction null
      VaultFsHelper.readText(ctx, rootUri, relPath)
    }

    AsyncFunction("writeText") { rootUri: String, relPath: String, content: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction
      VaultFsHelper.writeText(ctx, rootUri, relPath, content)
    }

    AsyncFunction("deleteEntry") { rootUri: String, relPath: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction
      VaultFsHelper.deleteEntry(ctx, rootUri, relPath)
    }

    AsyncFunction("createDir") { rootUri: String, relPath: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction
      VaultFsHelper.createDir(ctx, rootUri, relPath)
    }

    AsyncFunction("moveEntry") { rootUri: String, fromRelPath: String, toRelPath: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction
      VaultFsHelper.moveEntry(ctx, rootUri, fromRelPath, toRelPath)
    }

    AsyncFunction("listWorkspaceEntries") { rootUri: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction emptyList<Map<String, Any>>()
      VaultFsHelper.listWorkspaceEntries(ctx, rootUri)
    }

    AsyncFunction("importAttachment") { rootUri: String, sourceUri: String, suggestedName: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction null
      VaultFsHelper.importAttachment(ctx, rootUri, sourceUri, suggestedName)
    }

    AsyncFunction("resolveAttachmentUri") { rootUri: String, relPath: String ->
      val ctx = appContext.reactContext ?: return@AsyncFunction null
      VaultFsHelper.resolveAttachmentUri(ctx, rootUri, relPath)
    }
  }

  private fun queryFileName(uri: Uri): String? {
    val ctx = appContext.reactContext ?: return null
    ctx.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
      if (c.moveToFirst()) {
        val idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        if (idx >= 0) return c.getString(idx)
      }
    }
    return null
  }
}
