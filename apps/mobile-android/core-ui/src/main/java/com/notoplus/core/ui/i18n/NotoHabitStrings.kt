package com.notoplus.core.ui.i18n

import androidx.compose.runtime.Immutable

@Immutable
interface NotoHabitStrings {
    val tabHabits: String
    val habitNewTitle: String
    val habitEditTitle: String
    val habitEmptyTitle: String
    val habitEmptyDesc: String
    val habitNameHint: String
    val habitDescHint: String
    val habitGoalLabel: String
    val habitGoalCheck: String
    val habitGoalCount: String
    val habitTargetLabel: String
    val habitUnitHint: String
    val habitFreqLabel: String
    val habitFreqDaily: String
    val habitFreqSpecific: String
    val habitFreqWeekly: String
    val habitTimeOfDayLabel: String
    val habitTimeAnytime: String
    val habitTimeMorning: String
    val habitTimeAfternoon: String
    val habitTimeEvening: String
    val habitReminderLabel: String
    val habitStreakCurrent: String
    val habitStreakBest: String
    val habitRate30d: String
    val habitTotalDone: String
    val habitSkipDay: String
    val habitUnskipDay: String
    val habitSkippedBadge: String
    val habitNoteHint: String
    val habitHeatmapTitle: String
    val habitShowArchived: String
    val habitArchive: String
    val habitUnarchive: String
    val habitDeleteConfirmMsg: String
    val habitColorLabel: String
    val habitIconLabel: String
    val habitTimesPerWeekSuffix: String
}

@Immutable
internal data class NotoHabitStringsData(
    override val tabHabits: String,
    override val habitNewTitle: String,
    override val habitEditTitle: String,
    override val habitEmptyTitle: String,
    override val habitEmptyDesc: String,
    override val habitNameHint: String,
    override val habitDescHint: String,
    override val habitGoalLabel: String,
    override val habitGoalCheck: String,
    override val habitGoalCount: String,
    override val habitTargetLabel: String,
    override val habitUnitHint: String,
    override val habitFreqLabel: String,
    override val habitFreqDaily: String,
    override val habitFreqSpecific: String,
    override val habitFreqWeekly: String,
    override val habitTimeOfDayLabel: String,
    override val habitTimeAnytime: String,
    override val habitTimeMorning: String,
    override val habitTimeAfternoon: String,
    override val habitTimeEvening: String,
    override val habitReminderLabel: String,
    override val habitStreakCurrent: String,
    override val habitStreakBest: String,
    override val habitRate30d: String,
    override val habitTotalDone: String,
    override val habitSkipDay: String,
    override val habitUnskipDay: String,
    override val habitSkippedBadge: String,
    override val habitNoteHint: String,
    override val habitHeatmapTitle: String,
    override val habitShowArchived: String,
    override val habitArchive: String,
    override val habitUnarchive: String,
    override val habitDeleteConfirmMsg: String,
    override val habitColorLabel: String,
    override val habitIconLabel: String,
    override val habitTimesPerWeekSuffix: String,
) : NotoHabitStrings

internal fun buildViHabitStrings(): NotoHabitStrings = NotoHabitStringsData(
    tabHabits = "Thói quen",
    habitNewTitle = "Tạo thói quen",
    habitEditTitle = "Sửa thói quen",
    habitEmptyTitle = "Chưa có thói quen nào",
    habitEmptyDesc = "Tạo thói quen hằng ngày hoặc theo tuần để theo dõi chuỗi streak và heatmap",
    habitNameHint = "VD: Uống nước, Đọc sách, Chạy bộ...",
    habitDescHint = "Mô tả ngắn hoặc lý do duy trì...",
    habitGoalLabel = "Mục tiêu",
    habitGoalCheck = "Hoàn thành",
    habitGoalCount = "Đếm số lượng",
    habitTargetLabel = "Mục tiêu / ngày",
    habitUnitHint = "Đơn vị (ly, trang, phút...)",
    habitFreqLabel = "Tần suất",
    habitFreqDaily = "Mỗi ngày",
    habitFreqSpecific = "Chọn thứ",
    habitFreqWeekly = "Lần / tuần",
    habitTimeOfDayLabel = "Khung giờ",
    habitTimeAnytime = "Bất kỳ lúc nào",
    habitTimeMorning = "Buổi sáng",
    habitTimeAfternoon = "Buổi chiều",
    habitTimeEvening = "Buổi tối",
    habitReminderLabel = "Nhắc nhở hàng ngày",
    habitStreakCurrent = "Chuỗi hiện tại",
    habitStreakBest = "Kỷ lục",
    habitRate30d = "Tỷ lệ 30 ngày",
    habitTotalDone = "Tổng lượt",
    habitSkipDay = "Bỏ qua ngày này",
    habitUnskipDay = "Huỷ bỏ qua",
    habitSkippedBadge = "Đã bỏ qua",
    habitNoteHint = "Ghi chú ngắn cho ngày này...",
    habitHeatmapTitle = "Biểu đồ duy trì (20 tuần)",
    habitShowArchived = "Hiện đã lưu trữ",
    habitArchive = "Lưu trữ",
    habitUnarchive = "Bỏ lưu trữ",
    habitDeleteConfirmMsg = "Xoá thói quen này sẽ xoá toàn bộ lịch sử check-in và chuỗi streak.",
    habitColorLabel = "Màu sắc",
    habitIconLabel = "Biểu tượng",
    habitTimesPerWeekSuffix = "lần / tuần",
)

internal fun buildEnHabitStrings(): NotoHabitStrings = NotoHabitStringsData(
    tabHabits = "Habits",
    habitNewTitle = "New habit",
    habitEditTitle = "Edit habit",
    habitEmptyTitle = "No habits yet",
    habitEmptyDesc = "Build daily or weekly routines and track streaks and heatmaps",
    habitNameHint = "e.g. Drink water, Read 20 pages, Run...",
    habitDescHint = "Short cue or why this habit matters...",
    habitGoalLabel = "Goal",
    habitGoalCheck = "Check-in",
    habitGoalCount = "Count goal",
    habitTargetLabel = "Daily target",
    habitUnitHint = "Unit (cups, pages, mins...)",
    habitFreqLabel = "Frequency",
    habitFreqDaily = "Daily",
    habitFreqSpecific = "Specific days",
    habitFreqWeekly = "Times / week",
    habitTimeOfDayLabel = "Time of day",
    habitTimeAnytime = "Anytime",
    habitTimeMorning = "Morning",
    habitTimeAfternoon = "Afternoon",
    habitTimeEvening = "Evening",
    habitReminderLabel = "Daily reminder",
    habitStreakCurrent = "Current streak",
    habitStreakBest = "Best streak",
    habitRate30d = "30-day rate",
    habitTotalDone = "Completions",
    habitSkipDay = "Skip day",
    habitUnskipDay = "Undo skip",
    habitSkippedBadge = "Skipped",
    habitNoteHint = "Quick note for this day...",
    habitHeatmapTitle = "Consistency Heatmap (20 weeks)",
    habitShowArchived = "Show archived",
    habitArchive = "Archive",
    habitUnarchive = "Unarchive",
    habitDeleteConfirmMsg = "Deleting this habit permanently removes its check-in history and streaks.",
    habitColorLabel = "Color",
    habitIconLabel = "Icon",
    habitTimesPerWeekSuffix = "times / week",
)
