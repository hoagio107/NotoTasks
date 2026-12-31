package com.notoplus.core.ui.i18n

import androidx.compose.runtime.Immutable

@Immutable
interface NotoWidgetStrings {
    val widgetGalleryHint: String
    val widgetGroupQuick: String
    val widgetGroupList: String
    val widgetGroupPlan: String
    val widgetGroupProgress: String
    val widgetLayoutCompact: String
    val widgetLayoutTodaySchedule: String
    val widgetLayoutNextTask: String
    val widgetLayoutStandardList: String
    val widgetLayoutWeekAgenda: String
    val widgetLayoutMonthSplit: String
    val widgetLayoutMonthGrid: String
    val widgetLayoutCompletedChart: String
    val widgetLayoutQuickCapture: String
    val widgetCardStyleLabel: String
    val widgetCardStyleDefault: String
    val widgetCardStyleRuled: String
    val widgetCardStyleGrid: String
    val widgetCardStyleColorBands: String
    val widgetShowLunarLabel: String
    val widgetAppliedToast: String
    val widgetQuickCapturePrompt: String
    val widgetNextTaskTitle: String
    val widgetCompleted7dTitle: String
}

@Immutable
private data class NotoWidgetStringsData(
    override val widgetGalleryHint: String,
    override val widgetGroupQuick: String,
    override val widgetGroupList: String,
    override val widgetGroupPlan: String,
    override val widgetGroupProgress: String,
    override val widgetLayoutCompact: String,
    override val widgetLayoutTodaySchedule: String,
    override val widgetLayoutNextTask: String,
    override val widgetLayoutStandardList: String,
    override val widgetLayoutWeekAgenda: String,
    override val widgetLayoutMonthSplit: String,
    override val widgetLayoutMonthGrid: String,
    override val widgetLayoutCompletedChart: String,
    override val widgetLayoutQuickCapture: String,
    override val widgetCardStyleLabel: String,
    override val widgetCardStyleDefault: String,
    override val widgetCardStyleRuled: String,
    override val widgetCardStyleGrid: String,
    override val widgetCardStyleColorBands: String,
    override val widgetShowLunarLabel: String,
    override val widgetAppliedToast: String,
    override val widgetQuickCapturePrompt: String,
    override val widgetNextTaskTitle: String,
    override val widgetCompleted7dTitle: String,
) : NotoWidgetStrings

internal fun buildViWidgetStrings(): NotoWidgetStrings = NotoWidgetStringsData(
    widgetGalleryHint = "Chạm vào tiện ích để áp dụng giao diện, sau đó ghim lên Màn hình chính.",
    widgetGroupQuick = "Xem nhanh công việc",
    widgetGroupList = "Danh sách công việc",
    widgetGroupPlan = "Lập kế hoạch & Tổng quan tháng",
    widgetGroupProgress = "Tiến độ và Ghi nhanh",
    widgetLayoutCompact = "Gọn",
    widgetLayoutTodaySchedule = "Lịch trình hôm nay",
    widgetLayoutNextTask = "Việc tiếp theo",
    widgetLayoutStandardList = "Thông thường",
    widgetLayoutWeekAgenda = "Tuần",
    widgetLayoutMonthSplit = "Danh sách lịch tháng",
    widgetLayoutMonthGrid = "Chế độ xem tháng",
    widgetLayoutCompletedChart = "Việc đã hoàn thành",
    widgetLayoutQuickCapture = "Ghi nhanh",
    widgetCardStyleLabel = "Phong cách nền & thẻ",
    widgetCardStyleDefault = "Mặc định",
    widgetCardStyleRuled = "Kẻ dòng",
    widgetCardStyleGrid = "Ô lưới",
    widgetCardStyleColorBands = "Dải màu",
    widgetShowLunarLabel = "Hiển thị ngày Âm lịch trên tiện ích",
    widgetAppliedToast = "Đã áp dụng giao diện tiện ích",
    widgetQuickCapturePrompt = "Hôm nay bạn có kế hoạch gì?",
    widgetNextTaskTitle = "Việc tiếp theo",
    widgetCompleted7dTitle = "Công việc đã hoàn thành (7 ngày)",
)

internal fun buildEnWidgetStrings(): NotoWidgetStrings = NotoWidgetStringsData(
    widgetGalleryHint = "Tap any widget style to apply it, then pin it to your Home screen.",
    widgetGroupQuick = "Quick Overview",
    widgetGroupList = "Task Lists",
    widgetGroupPlan = "Planning & Month Overview",
    widgetGroupProgress = "Progress & Quick Capture",
    widgetLayoutCompact = "Compact",
    widgetLayoutTodaySchedule = "Today Schedule",
    widgetLayoutNextTask = "Next Task",
    widgetLayoutStandardList = "Standard",
    widgetLayoutWeekAgenda = "Week",
    widgetLayoutMonthSplit = "Month + Tasks",
    widgetLayoutMonthGrid = "Month Grid",
    widgetLayoutCompletedChart = "Completed (7d)",
    widgetLayoutQuickCapture = "Quick Capture",
    widgetCardStyleLabel = "Card & surface style",
    widgetCardStyleDefault = "Default",
    widgetCardStyleRuled = "Ruled",
    widgetCardStyleGrid = "Grid",
    widgetCardStyleColorBands = "Color Bands",
    widgetShowLunarLabel = "Show lunar date on widgets",
    widgetAppliedToast = "Widget style applied",
    widgetQuickCapturePrompt = "What is your plan today?",
    widgetNextTaskTitle = "Up Next",
    widgetCompleted7dTitle = "Completed Tasks (7 Days)",
)
