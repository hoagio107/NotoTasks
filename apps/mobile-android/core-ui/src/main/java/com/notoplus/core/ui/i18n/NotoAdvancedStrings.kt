package com.notoplus.core.ui.i18n

import androidx.compose.runtime.Immutable

@Immutable
interface NotoAdvancedStrings {
    val projectViewList: String
    val projectViewKanban: String
    val editProjectLabel: String
    val kanbanEmptyColumn: String
    val quickNotifTitle: String
    val quickNotifDesc: String
    val quickNotifChannelName: String
    val quickNotifHint: String
    val quickNotifReplyAction: String
    val quickNotifVoiceAction: String
    val quickNotifHideAction: String
    val quickNotifResurfaceLabel: String
    val quickNotifOff: String
    val quickNotifAddedPrefix: String
    val repeatCustomLabel: String
    val repeatEveryLabel: String
    val repeatUnitDay: String
    val repeatUnitWeek: String
    val repeatUnitMonth: String
    val repeatUnitYear: String
    val repeatSkipWeekends: String
    val repeatWeekDaysLabel: String
    val repeatMonthModeEach: String
    val repeatMonthModeOnThe: String
    val repeatYearDatesLabel: String
    val repeatEndLabel: String
    val repeatEndNever: String
    val repeatEndOnDate: String
    val repeatEndAfter: String
    val repeatTimesSuffix: String
    val repeatPosFirst: String
    val repeatPosSecond: String
    val repeatPosThird: String
    val repeatPosFourth: String
    val repeatPosLast: String
    val repeatAddDateLabel: String
    val alarmRingingNow: String
}

@Immutable
private data class NotoAdvancedStringsData(
    override val projectViewList: String,
    override val projectViewKanban: String,
    override val editProjectLabel: String,
    override val kanbanEmptyColumn: String,
    override val quickNotifTitle: String,
    override val quickNotifDesc: String,
    override val quickNotifChannelName: String,
    override val quickNotifHint: String,
    override val quickNotifReplyAction: String,
    override val quickNotifVoiceAction: String,
    override val quickNotifHideAction: String,
    override val quickNotifResurfaceLabel: String,
    override val quickNotifOff: String,
    override val quickNotifAddedPrefix: String,
    override val repeatCustomLabel: String,
    override val repeatEveryLabel: String,
    override val repeatUnitDay: String,
    override val repeatUnitWeek: String,
    override val repeatUnitMonth: String,
    override val repeatUnitYear: String,
    override val repeatSkipWeekends: String,
    override val repeatWeekDaysLabel: String,
    override val repeatMonthModeEach: String,
    override val repeatMonthModeOnThe: String,
    override val repeatYearDatesLabel: String,
    override val repeatEndLabel: String,
    override val repeatEndNever: String,
    override val repeatEndOnDate: String,
    override val repeatEndAfter: String,
    override val repeatTimesSuffix: String,
    override val repeatPosFirst: String,
    override val repeatPosSecond: String,
    override val repeatPosThird: String,
    override val repeatPosFourth: String,
    override val repeatPosLast: String,
    override val repeatAddDateLabel: String,
    override val alarmRingingNow: String,
) : NotoAdvancedStrings

internal fun buildViAdvancedStrings(): NotoAdvancedStrings = NotoAdvancedStringsData(
    projectViewList = "Danh sách",
    projectViewKanban = "Kanban",
    editProjectLabel = "Sửa dự án",
    kanbanEmptyColumn = "Chưa có việc",
    quickNotifTitle = "Thanh tạo việc nhanh",
    quickNotifDesc = "Ghim thông báo im lặng để gõ hoặc nói tạo việc bất cứ lúc nào",
    quickNotifChannelName = "Thanh tạo việc nhanh",
    quickNotifHint = "Nhập việc nhanh (vd: Họp 15h mai)...",
    quickNotifReplyAction = "Thêm việc",
    quickNotifVoiceAction = "Giọng nói",
    quickNotifHideAction = "Ẩn tạm",
    quickNotifResurfaceLabel = "Tự hiện lại sau khi ẩn",
    quickNotifOff = "Tắt",
    quickNotifAddedPrefix = "Đã thêm",
    repeatCustomLabel = "Tuỳ chỉnh...",
    repeatEveryLabel = "Lặp mỗi",
    repeatUnitDay = "Ngày",
    repeatUnitWeek = "Tuần",
    repeatUnitMonth = "Tháng",
    repeatUnitYear = "Năm",
    repeatSkipWeekends = "Bỏ qua cuối tuần (T7, CN)",
    repeatWeekDaysLabel = "Chọn các thứ trong tuần",
    repeatMonthModeEach = "Các ngày cụ thể",
    repeatMonthModeOnThe = "Theo thứ trong tháng",
    repeatYearDatesLabel = "Các ngày trong năm",
    repeatEndLabel = "Kết thúc lặp",
    repeatEndNever = "Không bao giờ",
    repeatEndOnDate = "Vào ngày",
    repeatEndAfter = "Sau số lần",
    repeatTimesSuffix = "lần",
    repeatPosFirst = "Đầu tiên",
    repeatPosSecond = "Thứ 2",
    repeatPosThird = "Thứ 3",
    repeatPosFourth = "Thứ 4",
    repeatPosLast = "Cuối cùng",
    repeatAddDateLabel = "Thêm ngày",
    alarmRingingNow = "Đang đổ chuông báo thức",
)

internal fun buildEnAdvancedStrings(): NotoAdvancedStrings = NotoAdvancedStringsData(
    projectViewList = "List",
    projectViewKanban = "Kanban",
    editProjectLabel = "Edit project",
    kanbanEmptyColumn = "No tasks",
    quickNotifTitle = "Quick-Add Notification Bar",
    quickNotifDesc = "Pin a silent bar in the shade to type or speak tasks anytime",
    quickNotifChannelName = "Quick Add Bar",
    quickNotifHint = "Type a task (e.g. Call Alex 3pm tomorrow)...",
    quickNotifReplyAction = "Quick Add",
    quickNotifVoiceAction = "Voice",
    quickNotifHideAction = "Hide",
    quickNotifResurfaceLabel = "Auto-resurface after hiding",
    quickNotifOff = "Off",
    quickNotifAddedPrefix = "Added",
    repeatCustomLabel = "Custom...",
    repeatEveryLabel = "Repeat every",
    repeatUnitDay = "Day",
    repeatUnitWeek = "Week",
    repeatUnitMonth = "Month",
    repeatUnitYear = "Year",
    repeatSkipWeekends = "Skip weekends (Sat, Sun)",
    repeatWeekDaysLabel = "Repeat on weekdays",
    repeatMonthModeEach = "Specific days",
    repeatMonthModeOnThe = "On the weekday",
    repeatYearDatesLabel = "Dates in year",
    repeatEndLabel = "Ends",
    repeatEndNever = "Never",
    repeatEndOnDate = "On date",
    repeatEndAfter = "After count",
    repeatTimesSuffix = "times",
    repeatPosFirst = "1st",
    repeatPosSecond = "2nd",
    repeatPosThird = "3rd",
    repeatPosFourth = "4th",
    repeatPosLast = "Last",
    repeatAddDateLabel = "Add date",
    alarmRingingNow = "Alarm ringing",
)
