package com.notoplus.feature.tasks

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AttachFile
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.CloudDownload
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoFormOptionRow
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.colorFromRgb24
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.notoplus_mobile_ffi.AttachmentDto

@Composable
internal fun TaskRowAttachmentTrail(attachments: List<AttachmentDto>, modifier: Modifier = Modifier) {
    if (attachments.isEmpty()) return
    val c = NotoThemeTokens.colors
    val primary = remember(attachments) { attachments.firstOrNull { it.isVisualMedia } ?: attachments.first() }
    Row(
        modifier = modifier.padding(top = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        TaskAttachmentThumb(att = primary, size = 30.dp)
        if (attachments.size > 1) {
            Box(
                modifier = Modifier
                    .clip(RoundedCornerShape(6.dp))
                    .background(c.surfaceSecondary)
                    .border(1.dp, c.border, RoundedCornerShape(6.dp))
                    .padding(horizontal = 5.dp, vertical = 2.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text("+${attachments.size - 1}", color = c.textMuted, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, maxLines = 1)
            }
        }
    }
}

@Composable
internal fun TaskAttachmentThumb(att: AttachmentDto, size: Dp, modifier: Modifier = Modifier) {
    val c = NotoThemeTokens.colors
    val accent = remember(att.accentRgb) { colorFromRgb24(att.accentRgb.toLong()) }
    val localPath = att.localPath
    var thumb by remember(localPath) { mutableStateOf<ImageBitmap?>(localPath?.let { AttachmentThumbCache.get(it) }) }
    LaunchedEffect(localPath, att.isVisualMedia) {
        if (att.isVisualMedia && !localPath.isNullOrBlank() && thumb == null) {
            thumb = withContext(Dispatchers.IO) { AttachmentThumbCache.decodeAndCache(localPath, isVideo = att.kind == "video") }
        }
    }
    val shape = RoundedCornerShape(7.dp)
    Box(
        modifier = modifier.size(size).clip(shape).background(accent.copy(alpha = 0.16f)).border(1.dp, accent.copy(alpha = 0.45f), shape),
        contentAlignment = Alignment.Center,
    ) {
        val bmp = thumb
        if (bmp != null) {
            Image(bitmap = bmp, contentDescription = att.name, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
            if (att.kind == "video") {
                Box(
                    modifier = Modifier.size(16.dp).clip(RoundedCornerShape(8.dp)).background(c.scrim.copy(alpha = 0.65f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.PlayArrow, contentDescription = null, tint = c.onPrimary, modifier = Modifier.size(12.dp))
                }
            }
        } else {
            Text(att.badgeLabel.take(4), color = accent, fontSize = if (size <= 32.dp) 8.sp else 10.sp, fontWeight = FontWeight.Bold, maxLines = 1)
        }
    }
}

@Composable
internal fun InlineDetailAttachmentsSection(
    attachments: List<AttachmentDto>,
    onPickAttachment: () -> Unit,
    onOpenAttachment: (AttachmentDto) -> Unit,
    onRemoveAttachment: (String) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    Column(modifier = Modifier.fillMaxWidth()) {
        NotoFormOptionRow(
            icon = Icons.Rounded.AttachFile,
            title = if (attachments.isNotEmpty()) "${s.attachmentsLabel} (${attachments.size})" else s.addAttachmentLabel,
            isActive = attachments.isNotEmpty(),
            onClick = onPickAttachment,
        )
        for (att in attachments) {
            Row(
                modifier = Modifier.fillMaxWidth().clickable { onOpenAttachment(att) }.padding(start = 54.dp, end = 12.dp, top = 5.dp, bottom = 5.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                TaskAttachmentThumb(att = att, size = 36.dp)
                Column(modifier = Modifier.weight(1f)) {
                    Text(att.name, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    val meta = if (att.localPath == null && att.isCloudSynced) "${att.sizeLabel} · ${s.attachmentCloudOnlyHint}" else att.sizeLabel
                    Text(meta, color = c.textMuted, fontSize = 12.sp, maxLines = 1)
                }
                if (att.localPath == null && att.isCloudSynced) {
                    Icon(Icons.Rounded.CloudDownload, contentDescription = s.attachmentCloudOnlyHint, tint = c.primary, modifier = Modifier.size(18.dp))
                }
                Box(modifier = Modifier.size(32.dp).clip(RoundedCornerShape(8.dp)).clickable { onRemoveAttachment(att.id) }, contentAlignment = Alignment.Center) {
                    Icon(Icons.Rounded.Close, contentDescription = s.delete, tint = c.textMuted, modifier = Modifier.size(16.dp))
                }
            }
        }
    }
}

@Composable
internal fun InlineDraftAttachmentsSection(
    drafts: List<DraftAttachment>,
    onPickAttachment: () -> Unit,
    onRemoveDraft: (String) -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    Column(modifier = Modifier.fillMaxWidth()) {
        NotoFormOptionRow(
            icon = Icons.Rounded.AttachFile,
            title = if (drafts.isNotEmpty()) "${s.attachmentsLabel} (${drafts.size})" else s.addAttachmentLabel,
            isActive = drafts.isNotEmpty(),
            onClick = onPickAttachment,
        )
        for (item in drafts) {
            val accent = colorFromRgb24(item.accentRgb)
            Row(
                modifier = Modifier.fillMaxWidth().padding(start = 54.dp, end = 12.dp, top = 5.dp, bottom = 5.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier.size(34.dp).clip(RoundedCornerShape(7.dp)).background(accent.copy(alpha = 0.16f)).border(1.dp, accent.copy(alpha = 0.45f), RoundedCornerShape(7.dp)),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(item.badgeLabel.take(4), color = accent, fontSize = 9.sp, fontWeight = FontWeight.Bold, maxLines = 1)
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(item.name, color = c.textPrimary, fontSize = 14.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(item.sizeLabel, color = c.textMuted, fontSize = 12.sp, maxLines = 1)
                }
                Box(modifier = Modifier.size(32.dp).clip(RoundedCornerShape(8.dp)).clickable { onRemoveDraft(item.id) }, contentAlignment = Alignment.Center) {
                    Icon(Icons.Rounded.Close, contentDescription = s.delete, tint = c.textMuted, modifier = Modifier.size(16.dp))
                }
            }
        }
    }
}
