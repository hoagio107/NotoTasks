package com.notoplus.feature.tasks

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.provider.OpenableColumns
import android.util.LruCache
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.core.content.FileProvider
import java.io.ByteArrayOutputStream
import java.io.File
import java.util.Locale

internal const val MAX_MOBILE_ATTACHMENT_BYTES: Long = 25L * 1024L * 1024L

data class DraftAttachment(
    val id: String,
    val name: String,
    val mimeType: String,
    val bytes: ByteArray,
    val sizeLabel: String,
    val isVisualMedia: Boolean,
    val badgeLabel: String,
    val accentRgb: Long,
)

internal object AttachmentThumbCache {
    private val cache = LruCache<String, ImageBitmap>(64)

    fun get(key: String): ImageBitmap? = cache.get(key)

    fun decodeAndCache(path: String, isVideo: Boolean, targetPx: Int = 96): ImageBitmap? {
        cache.get(path)?.let { return it }
        val file = File(path)
        if (!file.isFile) return null
        val bmp: Bitmap? = runCatching {
            if (isVideo) {
                val retriever = MediaMetadataRetriever()
                try {
                    retriever.setDataSource(path)
                    retriever.getFrameAtTime(0)?.let { frame ->
                        Bitmap.createScaledBitmap(frame, targetPx, targetPx, true)
                    }
                } finally {
                    runCatching { retriever.release() }
                }
            } else {
                val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
                BitmapFactory.decodeFile(path, bounds)
                val maxSide = maxOf(bounds.outWidth, bounds.outHeight).coerceAtLeast(1)
                var sample = 1
                while (maxSide / (sample * 2) >= targetPx) sample *= 2
                BitmapFactory.decodeFile(
                    path,
                    BitmapFactory.Options().apply { inSampleSize = sample },
                )
            }
        }.getOrNull()
        val img = bmp?.asImageBitmap() ?: return null
        cache.put(path, img)
        return img
    }
}

internal object TasksAttachmentHelper {
    fun readUriAttachment(context: Context, uri: Uri): Result<DraftAttachment> = runCatching {
        val resolver = context.contentResolver
        var displayName = "attachment.bin"
        var declaredSize = -1L
        resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { c ->
            if (c.moveToFirst()) {
                val nameIdx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (nameIdx >= 0) c.getString(nameIdx)?.takeIf { it.isNotBlank() }?.let { displayName = it }
                val sizeIdx = c.getColumnIndex(OpenableColumns.SIZE)
                if (sizeIdx >= 0 && !c.isNull(sizeIdx)) declaredSize = c.getLong(sizeIdx)
            }
        }
        if (declaredSize > MAX_MOBILE_ATTACHMENT_BYTES) {
            error("ATTACHMENT_TOO_LARGE")
        }
        val mime = resolver.getType(uri).orEmpty().ifBlank { guessMimeFromName(displayName) }
        val bytes = resolver.openInputStream(uri)?.use { input ->
            val out = ByteArrayOutputStream()
            val buf = ByteArray(16 * 1024)
            var total = 0L
            while (true) {
                val read = input.read(buf)
                if (read <= 0) break
                total += read
                if (total > MAX_MOBILE_ATTACHMENT_BYTES) error("ATTACHMENT_TOO_LARGE")
                out.write(buf, 0, read)
            }
            out.toByteArray()
        } ?: error("UNREADABLE_URI")
        if (bytes.isEmpty()) error("EMPTY_ATTACHMENT")
        val ext = displayName.substringAfterLast('.', "").lowercase(Locale.US)
        val isVisual = mime.startsWith("image/") || mime.startsWith("video/") ||
            ext in setOf("png", "jpg", "jpeg", "webp", "gif", "bmp", "heic", "mp4", "mov", "mkv", "webm")
        val (badge, rgb) = previewBadgeFor(ext, mime)
        DraftAttachment(
            id = java.util.UUID.randomUUID().toString(),
            name = displayName,
            mimeType = mime,
            bytes = bytes,
            sizeLabel = formatSize(bytes.size.toLong()),
            isVisualMedia = isVisual,
            badgeLabel = badge,
            accentRgb = rgb,
        )
    }

    fun openLocalAttachment(context: Context, localPath: String, mimeType: String): Boolean {
        val file = File(localPath)
        if (!file.isFile) return false
        val uri = runCatching {
            FileProvider.getUriForFile(context, "${context.packageName}.attachments.fileprovider", file)
        }.getOrNull() ?: return false
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, mimeType.ifBlank { "*/*" })
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        return runCatching {
            context.startActivity(intent)
            true
        }.getOrDefault(false)
    }

    private fun guessMimeFromName(name: String): String = when (name.substringAfterLast('.', "").lowercase(Locale.US)) {
        "png" -> "image/png"
        "jpg", "jpeg" -> "image/jpeg"
        "webp" -> "image/webp"
        "gif" -> "image/gif"
        "mp4", "m4v" -> "video/mp4"
        "mov" -> "video/quicktime"
        "pdf" -> "application/pdf"
        "doc", "docx" -> "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        "xls", "xlsx" -> "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        "ppt", "pptx" -> "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        "zip" -> "application/zip"
        "txt", "md" -> "text/plain"
        else -> "application/octet-stream"
    }

    private fun previewBadgeFor(ext: String, mime: String): Pair<String, Long> = when {
        ext == "pdf" || mime == "application/pdf" -> "PDF" to 0xE5484DL
        ext in setOf("doc", "docx", "odt") -> "DOC" to 0x2B7DE9L
        ext in setOf("xls", "xlsx", "csv", "ods") -> "XLS" to 0x22A06BL
        ext in setOf("ppt", "pptx", "odp") -> "PPT" to 0xEA6A20L
        ext in setOf("zip", "rar", "7z", "tar", "gz") -> ext.uppercase(Locale.US).take(3) to 0xB08655L
        mime.startsWith("image/") -> "IMG" to 0x0EA5E9L
        mime.startsWith("video/") -> "VID" to 0xE11D48L
        mime.startsWith("audio/") -> "AUD" to 0x8B5CF6L
        ext.isNotBlank() && ext.length <= 3 -> ext.uppercase(Locale.US) to 0x546EB0L
        else -> "FILE" to 0x6B7280L
    }

    private fun formatSize(bytes: Long): String = when {
        bytes < 1024L -> "$bytes B"
        bytes < 1024L * 1024L -> String.format(Locale.US, "%.1f KB", bytes / 1024.0)
        else -> String.format(Locale.US, "%.1f MB", bytes / (1024.0 * 1024.0))
    }
}
