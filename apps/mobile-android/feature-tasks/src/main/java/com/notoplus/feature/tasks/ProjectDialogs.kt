package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Archive
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FitnessCenter
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.School
import androidx.compose.material.icons.rounded.ShoppingBag
import androidx.compose.material.icons.rounded.Star
import androidx.compose.material.icons.rounded.Unarchive
import androidx.compose.material.icons.rounded.Work
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoColorSwatch
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoModalActionFooter
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoPaletteSwatches
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.core.ui.theme.parseHexColor
import uniffi.notoplus_mobile_ffi.ProjectDto

internal val ProjectIconOptions: List<Pair<String, ImageVector>> = listOf(
    "folder" to Icons.Rounded.Folder,
    "work" to Icons.Rounded.Work,
    "home" to Icons.Rounded.Home,
    "star" to Icons.Rounded.Star,
    "heart" to Icons.Rounded.Favorite,
    "bolt" to Icons.Rounded.Bolt,
    "school" to Icons.Rounded.School,
    "shopping" to Icons.Rounded.ShoppingBag,
    "fitness" to Icons.Rounded.FitnessCenter,
)

internal fun projectIconVector(icon: String?): ImageVector =
    ProjectIconOptions.firstOrNull { it.first == icon }?.second ?: Icons.Rounded.Folder

@Composable
internal fun ProjectFormSheet(
    title: String,
    initialName: String,
    initialColor: String,
    initialIcon: String?,
    onSave: (String, String, String?) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var name by remember(initialName) { mutableStateOf(initialName) }
    var color by remember(initialColor) { mutableStateOf(initialColor) }
    var icon by remember(initialIcon) { mutableStateOf(initialIcon ?: "folder") }
    val selectedColor = parseHexColor(color, c.primary)

    V1OptionSheet(title = title, onDismiss = onDismiss, scrollable = true) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            NotoInputField(name, { name = it }, s.projectLabel, showClearButton = true)
            Row(
                modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                for (hex in NotoPaletteSwatches) {
                    NotoColorSwatch(parseHexColor(hex, c.primary), color.equals(hex, ignoreCase = true), { color = hex })
                }
            }
            Text(s.projectIconLabel, color = c.textMuted, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            Row(
                modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                for ((key, vec) in ProjectIconOptions) {
                    val active = icon == key
                    val shape = RoundedCornerShape(12.dp)
                    Box(
                        modifier = Modifier
                            .size(44.dp)
                            .clip(shape)
                            .background(if (active) selectedColor.copy(alpha = 0.16f) else c.surfaceSecondary)
                            .border(1.5.dp, if (active) selectedColor else Color.Transparent, shape)
                            .clickable { icon = key },
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(vec, contentDescription = key, tint = if (active) selectedColor else c.textMuted, modifier = Modifier.size(20.dp))
                    }
                }
            }
            NotoModalActionFooter(
                cancelDesc = s.cancel,
                confirmDesc = s.save,
                confirmEnabled = name.isNotBlank(),
                onCancel = onDismiss,
                onConfirm = { onSave(name.trim(), color, icon) },
            )
        }
    }
}

@Composable
internal fun ProjectArchiveSheet(
    project: ProjectDto,
    onCompleteAndArchive: () -> Unit,
    onKeepAndArchive: () -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    V1OptionSheet(title = "${s.archiveProjectTitle} (${project.name})", onDismiss = onDismiss) {
        NotoListItem(
            title = s.archiveCompleteAndArchive,
            leadingIcon = Icons.Rounded.CheckCircle,
            leadingTint = c.success,
            onClick = { onDismiss(); onCompleteAndArchive() },
        )
        NotoDivider()
        NotoListItem(
            title = s.archiveKeepAndArchive,
            leadingIcon = Icons.Rounded.Archive,
            leadingTint = c.primary,
            onClick = { onDismiss(); onKeepAndArchive() },
        )
    }
}

@Composable
internal fun ArchivedProjectsSheet(
    archivedProjects: List<ProjectDto>,
    onUnarchive: (ProjectDto) -> Unit,
    onDelete: (ProjectDto) -> Unit,
    onDismiss: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    V1OptionSheet(title = s.archivedProjectsLabel, onDismiss = onDismiss, scrollable = true) {
        if (archivedProjects.isEmpty()) {
            NotoEmptyState(Icons.Rounded.Archive, s.archivedProjectsLabel)
        } else {
            for ((idx, proj) in archivedProjects.withIndex()) {
                if (idx > 0) NotoDivider()
                val total = proj.taskCount + proj.completedCount
                NotoListItem(
                    title = proj.name,
                    subtitle = "${proj.completedCount}/$total",
                    leadingIcon = projectIconVector(proj.icon),
                    leadingTint = parseHexColor(proj.colorHex, c.textMuted),
                    trailingContent = {
                        NotoActionIconBtn(Icons.Rounded.Unarchive, s.activeLabel, tone = c.primary, onClick = { onUnarchive(proj) })
                        NotoActionIconBtn(Icons.Rounded.Delete, s.delete, tone = c.destructive, onClick = { onDelete(proj) })
                    },
                )
            }
        }
    }
}
