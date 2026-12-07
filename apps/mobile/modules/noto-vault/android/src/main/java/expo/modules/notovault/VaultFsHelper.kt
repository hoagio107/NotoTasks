package expo.modules.notovault

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import androidx.documentfile.provider.DocumentFile
import java.io.File
import java.io.InputStream
import java.io.OutputStream

object VaultFsHelper {
  private val REQUIRED_DIRS = listOf(
    ".localnote",
    ".localnote/backups",
    "Workspace",
    "diary",
    "attachments",
    "templates"
  )

  private fun isSafUri(rootUri: String): Boolean = rootUri.startsWith("content://")

  private fun toRootFile(rootUri: String): File {
    val clean = if (rootUri.startsWith("file://")) Uri.parse(rootUri).path ?: rootUri else rootUri
    return File(clean)
  }

  private fun normalizeSegments(relPath: String): List<String> =
    relPath.replace('\\', '/').split('/').filter { it.isNotBlank() && it != "." && it != ".." }

  fun ensureStructure(context: Context, rootUri: String) {
    for (dir in REQUIRED_DIRS) {
      createDir(context, rootUri, dir)
    }
  }

  fun createDir(context: Context, rootUri: String, relPath: String) {
    val segments = normalizeSegments(relPath)
    if (segments.isEmpty()) return
    if (!isSafUri(rootUri)) {
      val dir = segments.fold(toRootFile(rootUri)) { acc, seg -> File(acc, seg) }
      if (!dir.exists()) dir.mkdirs()
      return
    }
    var current = DocumentFile.fromTreeUri(context, Uri.parse(rootUri)) ?: return
    for (seg in segments) {
      val existing = current.findFile(seg)
      current = if (existing != null && existing.isDirectory) {
        existing
      } else {
        current.createDirectory(seg) ?: return
      }
    }
  }

  private fun findSafFile(context: Context, rootUri: String, relPath: String): DocumentFile? {
    val segments = normalizeSegments(relPath)
    var current = DocumentFile.fromTreeUri(context, Uri.parse(rootUri)) ?: return null
    for (seg in segments) {
      current = current.findFile(seg) ?: return null
    }
    return current
  }

  private fun ensureSafParentAndFile(
    context: Context,
    rootUri: String,
    relPath: String,
    mimeType: String
  ): DocumentFile? {
    val segments = normalizeSegments(relPath)
    if (segments.isEmpty()) return null
    var current = DocumentFile.fromTreeUri(context, Uri.parse(rootUri)) ?: return null
    for (i in 0 until segments.size - 1) {
      val seg = segments[i]
      val existing = current.findFile(seg)
      current = if (existing != null && existing.isDirectory) {
        existing
      } else {
        current.createDirectory(seg) ?: return null
      }
    }
    val fileName = segments.last()
    val existing = current.findFile(fileName)
    if (existing != null && existing.isFile) return existing
    return current.createFile(mimeType, fileName)
  }

  fun readText(context: Context, rootUri: String, relPath: String): String? {
    val segments = normalizeSegments(relPath)
    if (segments.isEmpty()) return null
    if (!isSafUri(rootUri)) {
      val file = segments.fold(toRootFile(rootUri)) { acc, seg -> File(acc, seg) }
      return if (file.exists() && file.isFile) file.readText(Charsets.UTF_8) else null
    }
    val doc = findSafFile(context, rootUri, relPath) ?: return null
    if (!doc.isFile) return null
    return context.contentResolver.openInputStream(doc.uri)?.bufferedReader(Charsets.UTF_8)?.use {
      it.readText()
    }
  }

  fun writeText(context: Context, rootUri: String, relPath: String, content: String) {
    val segments = normalizeSegments(relPath)
    if (segments.isEmpty()) return
    if (!isSafUri(rootUri)) {
      val file = segments.fold(toRootFile(rootUri)) { acc, seg -> File(acc, seg) }
      file.parentFile?.mkdirs()
      val tmp = File(file.parentFile, "${file.name}.tmp")
      tmp.writeText(content, Charsets.UTF_8)
      if (!tmp.renameTo(file)) {
        file.writeText(content, Charsets.UTF_8)
        tmp.delete()
      }
      return
    }
    val mime = if (segments.last().endsWith(".json")) "application/json" else "text/plain"
    val doc = ensureSafParentAndFile(context, rootUri, relPath, mime)
      ?: throw IllegalStateException("Cannot create SAF file: $relPath")
    context.contentResolver.openOutputStream(doc.uri, "wt")?.use { out ->
      out.write(content.toByteArray(Charsets.UTF_8))
      out.flush()
    }
  }

  fun deleteEntry(context: Context, rootUri: String, relPath: String) {
    val segments = normalizeSegments(relPath)
    if (segments.isEmpty()) return
    if (!isSafUri(rootUri)) {
      val target = segments.fold(toRootFile(rootUri)) { acc, seg -> File(acc, seg) }
      if (target.exists()) target.deleteRecursively()
      return
    }
    findSafFile(context, rootUri, relPath)?.delete()
  }

  private fun copySafRecursive(
    context: Context,
    src: DocumentFile,
    destParent: DocumentFile
  ) {
    val name = src.name ?: return
    if (src.isDirectory) {
      val targetDir = destParent.findFile(name) ?: destParent.createDirectory(name) ?: return
      for (child in src.listFiles()) {
        copySafRecursive(context, child, targetDir)
      }
    } else if (src.isFile) {
      val existing = destParent.findFile(name)
      existing?.delete()
      val destFile = destParent.createFile(src.type ?: "application/octet-stream", name) ?: return
      context.contentResolver.openInputStream(src.uri)?.use { input ->
        context.contentResolver.openOutputStream(destFile.uri, "wt")?.use { output ->
          input.copyTo(output)
        }
      }
    }
  }

  fun moveEntry(context: Context, rootUri: String, fromRelPath: String, toRelPath: String) {
    val fromSegs = normalizeSegments(fromRelPath)
    val toSegs = normalizeSegments(toRelPath)
    if (fromSegs.isEmpty() || toSegs.isEmpty() || fromSegs == toSegs) return

    if (!isSafUri(rootUri)) {
      val fromFile = fromSegs.fold(toRootFile(rootUri)) { acc, seg -> File(acc, seg) }
      val toFile = toSegs.fold(toRootFile(rootUri)) { acc, seg -> File(acc, seg) }
      if (!fromFile.exists()) return
      toFile.parentFile?.mkdirs()
      if (!fromFile.renameTo(toFile)) {
        fromFile.copyRecursively(toFile, overwrite = true)
        fromFile.deleteRecursively()
      }
      return
    }

    val srcDoc = findSafFile(context, rootUri, fromRelPath) ?: return
    val fromParent = fromSegs.dropLast(1)
    val toParent = toSegs.dropLast(1)
    if (fromParent == toParent) {
      srcDoc.renameTo(toSegs.last())
      return
    }

    val destParentPath = toParent.joinToString("/")
    if (destParentPath.isNotEmpty()) createDir(context, rootUri, destParentPath)
    val destParentDoc = if (destParentPath.isEmpty()) {
      DocumentFile.fromTreeUri(context, Uri.parse(rootUri))
    } else {
      findSafFile(context, rootUri, destParentPath)
    } ?: return

    if (srcDoc.isFile) {
      val destFile = destParentDoc.findFile(toSegs.last())
        ?: destParentDoc.createFile(srcDoc.type ?: "application/json", toSegs.last())
        ?: return
      context.contentResolver.openInputStream(srcDoc.uri)?.use { input ->
        context.contentResolver.openOutputStream(destFile.uri, "wt")?.use { output ->
          input.copyTo(output)
        }
      }
      srcDoc.delete()
    } else if (srcDoc.isDirectory) {
      val targetDir = destParentDoc.findFile(toSegs.last())
        ?: destParentDoc.createDirectory(toSegs.last())
        ?: return
      for (child in srcDoc.listFiles()) {
        copySafRecursive(context, child, targetDir)
      }
      srcDoc.delete()
    }
  }

  private fun shouldSkipEntry(name: String): Boolean =
    name.startsWith(".") || name.endsWith(".tmp") || name == "meta.json"

  fun listWorkspaceEntries(context: Context, rootUri: String): List<Map<String, Any>> {
    val result = mutableListOf<Map<String, Any>>()
    if (!isSafUri(rootUri)) {
      val wsDir = File(toRootFile(rootUri), "Workspace")
      if (!wsDir.exists() || !wsDir.isDirectory) return result
      walkLocalDir(wsDir, "", result)
      return result
    }
    val wsDoc = findSafFile(context, rootUri, "Workspace") ?: return result
    if (!wsDoc.isDirectory) return result
    val treeUri = Uri.parse(rootUri)
    val wsDocId = DocumentsContract.getDocumentId(wsDoc.uri)
    walkSafDir(context, treeUri, wsDocId, "", result)
    return result
  }

  private fun walkLocalDir(dir: File, prefix: String, out: MutableList<Map<String, Any>>) {
    val children = dir.listFiles() ?: return
    for (child in children) {
      val name = child.name
      if (shouldSkipEntry(name)) continue
      val rel = if (prefix.isEmpty()) name else "$prefix/$name"
      val isDir = child.isDirectory
      out.add(
        mapOf(
          "name" to name,
          "relPath" to rel,
          "isDir" to isDir,
          "mtimeMs" to child.lastModified().toDouble(),
          "size" to if (isDir) 0.0 else child.length().toDouble()
        )
      )
      if (isDir) walkLocalDir(child, rel, out)
    }
  }

  private fun walkSafDir(
    context: Context,
    treeUri: Uri,
    parentDocId: String,
    prefix: String,
    out: MutableList<Map<String, Any>>
  ) {
    val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentDocId)
    val projection = arrayOf(
      DocumentsContract.Document.COLUMN_DOCUMENT_ID,
      DocumentsContract.Document.COLUMN_DISPLAY_NAME,
      DocumentsContract.Document.COLUMN_MIME_TYPE,
      DocumentsContract.Document.COLUMN_LAST_MODIFIED,
      DocumentsContract.Document.COLUMN_SIZE
    )
    val subDirs = mutableListOf<Pair<String, String>>()
    context.contentResolver.query(childrenUri, projection, null, null, null)?.use { cursor ->
      val idIdx = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
      val nameIdx = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
      val mimeIdx = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_MIME_TYPE)
      val mtimeIdx = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_LAST_MODIFIED)
      val sizeIdx = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_SIZE)

      while (cursor.moveToNext()) {
        val docId = if (idIdx >= 0) cursor.getString(idIdx) else continue
        val name = if (nameIdx >= 0) cursor.getString(nameIdx) else continue
        if (name.isNullOrBlank() || shouldSkipEntry(name)) continue
        val mime = if (mimeIdx >= 0) cursor.getString(mimeIdx) else ""
        val isDir = mime == DocumentsContract.Document.MIME_TYPE_DIR
        val mtime = if (mtimeIdx >= 0) cursor.getLong(mtimeIdx) else 0L
        val size = if (sizeIdx >= 0 && !isDir) cursor.getLong(sizeIdx) else 0L
        val rel = if (prefix.isEmpty()) name else "$prefix/$name"

        out.add(
          mapOf(
            "name" to name,
            "relPath" to rel,
            "isDir" to isDir,
            "mtimeMs" to mtime.toDouble(),
            "size" to size.toDouble()
          )
        )
        if (isDir) subDirs.add(docId to rel)
      }
    }
    for ((subId, subRel) in subDirs) {
      walkSafDir(context, treeUri, subId, subRel, out)
    }
  }

  fun importAttachment(
    context: Context,
    rootUri: String,
    sourceUriStr: String,
    suggestedName: String
  ): String? {
    val cleanName = suggestedName.replace(Regex("[^a-zA-Z0-9._-]"), "_")
    val relPath = "attachments/$cleanName"
    val srcUri = Uri.parse(sourceUriStr)
    val input: InputStream = context.contentResolver.openInputStream(srcUri) ?: return null

    input.use { stream ->
      if (!isSafUri(rootUri)) {
        val destFile = normalizeSegments(relPath).fold(toRootFile(rootUri)) { acc, seg -> File(acc, seg) }
        destFile.parentFile?.mkdirs()
        destFile.outputStream().use { out -> stream.copyTo(out) }
        return relPath
      }
      val mime = context.contentResolver.getType(srcUri) ?: "application/octet-stream"
      val destDoc = ensureSafParentAndFile(context, rootUri, relPath, mime) ?: return null
      val output: OutputStream = context.contentResolver.openOutputStream(destDoc.uri, "wt") ?: return null
      output.use { out -> stream.copyTo(out) }
      return relPath
    }
  }

  fun resolveAttachmentUri(context: Context, rootUri: String, relPath: String): String? {
    if (relPath.startsWith("http://") || relPath.startsWith("https://") || relPath.startsWith("content://") || relPath.startsWith("file://")) {
      return relPath
    }
    val cleanRel = relPath.removePrefix("./").removePrefix("/")
    if (!isSafUri(rootUri)) {
      val file = normalizeSegments(cleanRel).fold(toRootFile(rootUri)) { acc, seg -> File(acc, seg) }
      return if (file.exists()) Uri.fromFile(file).toString() else null
    }
    return findSafFile(context, rootUri, cleanRel)?.uri?.toString()
  }
}
