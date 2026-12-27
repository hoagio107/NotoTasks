package com.notoplus.core.ui.i18n

import androidx.compose.runtime.Immutable

@Immutable
interface NotoTasksExtraStrings {
    val tabMatrix: String
    val tabTrash: String
    val trashEmptyMsg: String
    val trashMovedToast: String
    val trashRestoredToast: String
    val deleteForever: String
    val sectionLabel: String
    val sectionUnassigned: String
    val addSectionLabel: String
    val sectionNameHint: String
    val matrixQ1: String
    val matrixQ2: String
    val matrixQ3: String
    val matrixQ4: String
    val matrixMoveTitle: String
    val recurringUpcomingBadge: String
    val recurringCurrentBadge: String
    val recurringDoneBadge: String
    val recurringOccurrencesLabel: String
    val tabWorkspace: String
    val viewOptionsTitle: String
    val sortAndFilterTitle: String
    val showDescriptionsLabel: String
    val showTagsLabel: String
    val showProjectsLabel: String
    val showSubtasksLabel: String
    val selectMultipleLabel: String
    val calendarWeekMode: String
    val calendarMonthMode: String
    val moreActionsTitle: String
    val newProjectLabel: String
    val newTagLabel: String
    val doneLabel: String
    val clearFiltersLabel: String
    val workspaceOverdueDesc: String
    val workspaceUpcomingDesc: String
    val workspaceTagsDesc: String
    val workspaceRecurringDesc: String
    val workspaceMatrixDesc: String
    val workspaceTrashDesc: String
    val workspaceStatsDesc: String
    val workspaceSettingsDesc: String
    val alarmModeTitle: String
    val alarmModeDesc: String
    val anytimeSubtitle: String
    val archivedProjectsLabel: String
    val resetDraftLabel: String
}

@Immutable
internal data class NotoTasksExtraStringsData(
    override val tabMatrix: String,
    override val tabTrash: String,
    override val trashEmptyMsg: String,
    override val trashMovedToast: String,
    override val trashRestoredToast: String,
    override val deleteForever: String,
    override val sectionLabel: String,
    override val sectionUnassigned: String,
    override val addSectionLabel: String,
    override val sectionNameHint: String,
    override val matrixQ1: String,
    override val matrixQ2: String,
    override val matrixQ3: String,
    override val matrixQ4: String,
    override val matrixMoveTitle: String,
    override val recurringUpcomingBadge: String,
    override val recurringCurrentBadge: String,
    override val recurringDoneBadge: String,
    override val recurringOccurrencesLabel: String,
    override val tabWorkspace: String,
    override val viewOptionsTitle: String,
    override val sortAndFilterTitle: String,
    override val showDescriptionsLabel: String,
    override val showTagsLabel: String,
    override val showProjectsLabel: String,
    override val showSubtasksLabel: String,
    override val selectMultipleLabel: String,
    override val calendarWeekMode: String,
    override val calendarMonthMode: String,
    override val moreActionsTitle: String,
    override val newProjectLabel: String,
    override val newTagLabel: String,
    override val doneLabel: String,
    override val clearFiltersLabel: String,
    override val workspaceOverdueDesc: String,
    override val workspaceUpcomingDesc: String,
    override val workspaceTagsDesc: String,
    override val workspaceRecurringDesc: String,
    override val workspaceMatrixDesc: String,
    override val workspaceTrashDesc: String,
    override val workspaceStatsDesc: String,
    override val workspaceSettingsDesc: String,
    override val alarmModeTitle: String,
    override val alarmModeDesc: String,
    override val anytimeSubtitle: String,
    override val archivedProjectsLabel: String,
    override val resetDraftLabel: String,
) : NotoTasksExtraStrings
