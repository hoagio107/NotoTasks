package com.notoplus.core.ui.i18n

import androidx.compose.runtime.Immutable

@Immutable
interface NotoParityStrings {
    val tabWidgets: String
    val workspaceWidgetsDesc: String
    val inboxSubtitle: String
    val inboxSectionTitle: String
    val overdueSubtitleSuffix: String
    val todoSectionTitle: String
    val todayEmptyTitle: String
    val todayEmptySubtitle: String
    val inboxEmptySubtitle: String
    val overdueEmptyTitle: String
    val overdueEmptySubtitle: String
    val sortByLabel: String
    val allLabel: String
    val moveToProject: String
    val editTags: String
    val deleteTaskTitle: String
    val deleteTaskMsg: String
    val deleteRecurringTitle: String
    val deleteThisOnly: String
    val archiveProjectTitle: String
    val archiveCompleteAndArchive: String
    val archiveKeepAndArchive: String
    val projectIconLabel: String
    val moveUpLabel: String
    val moveDownLabel: String
    val sortByName: String
    val sortByCount: String
    val widgetPinListTitle: String
    val widgetPinListDesc: String
    val widgetPinQuickTitle: String
    val widgetPinQuickDesc: String
    val widgetPinAction: String
    val widgetPinUnsupported: String
    val widgetThemeLabel: String
    val widgetHideCompletedLabel: String
    val widgetSyncNow: String
    val widgetSyncedToast: String
    val widgetDefaultModeLabel: String
    val alarmDefaultToggle: String
    val alarmDefaultDesc: String
    val alarmRingtoneLabel: String
    val alarmRingtoneSystemDefault: String
    val alarmTestButton: String
    val alarmTestTriggeredToast: String
    val voiceTestButton: String
    val voiceCaptureErrorNoMatch: String
    val reminderCustomTitle: String
    val reminderBeforeSuffix: String
    val reminderUnitMinute: String
    val reminderUnitHour: String
    val reminderUnitDay: String
    val reminderUnitWeek: String
    val dateMultiDayToggle: String
    val dateNextMonth: String
    val dateSolarMode: String
    val dateLunarMode: String
    val repeatLunarYearly: String
    val repeatLunarToggle: String
    val statsMetricCompleted: String
    val statsMetricCreated: String
    val statsMetricOverdue: String
    val statsChartBar: String
    val statsChartLine: String
    val statsCompletionRateLabel: String
    val addDraftSubtaskHint: String
    val noTagsYet: String
    val noProjectsYet: String
    val settingsSubtitle: String
    val viewListLabel: String
    val viewSectionsLabel: String
}

@Immutable
private data class NotoParityStringsData(
    override val tabWidgets: String,
    override val workspaceWidgetsDesc: String,
    override val inboxSubtitle: String,
    override val inboxSectionTitle: String,
    override val overdueSubtitleSuffix: String,
    override val todoSectionTitle: String,
    override val todayEmptyTitle: String,
    override val todayEmptySubtitle: String,
    override val inboxEmptySubtitle: String,
    override val overdueEmptyTitle: String,
    override val overdueEmptySubtitle: String,
    override val sortByLabel: String,
    override val allLabel: String,
    override val moveToProject: String,
    override val editTags: String,
    override val deleteTaskTitle: String,
    override val deleteTaskMsg: String,
    override val deleteRecurringTitle: String,
    override val deleteThisOnly: String,
    override val archiveProjectTitle: String,
    override val archiveCompleteAndArchive: String,
    override val archiveKeepAndArchive: String,
    override val projectIconLabel: String,
    override val moveUpLabel: String,
    override val moveDownLabel: String,
    override val sortByName: String,
    override val sortByCount: String,
    override val widgetPinListTitle: String,
    override val widgetPinListDesc: String,
    override val widgetPinQuickTitle: String,
    override val widgetPinQuickDesc: String,
    override val widgetPinAction: String,
    override val widgetPinUnsupported: String,
    override val widgetThemeLabel: String,
    override val widgetHideCompletedLabel: String,
    override val widgetSyncNow: String,
    override val widgetSyncedToast: String,
    override val widgetDefaultModeLabel: String,
    override val alarmDefaultToggle: String,
    override val alarmDefaultDesc: String,
    override val alarmRingtoneLabel: String,
    override val alarmRingtoneSystemDefault: String,
    override val alarmTestButton: String,
    override val alarmTestTriggeredToast: String,
    override val voiceTestButton: String,
    override val voiceCaptureErrorNoMatch: String,
    override val reminderCustomTitle: String,
    override val reminderBeforeSuffix: String,
    override val reminderUnitMinute: String,
    override val reminderUnitHour: String,
    override val reminderUnitDay: String,
    override val reminderUnitWeek: String,
    override val dateMultiDayToggle: String,
    override val dateNextMonth: String,
    override val dateSolarMode: String,
    override val dateLunarMode: String,
    override val repeatLunarYearly: String,
    override val repeatLunarToggle: String,
    override val statsMetricCompleted: String,
    override val statsMetricCreated: String,
    override val statsMetricOverdue: String,
    override val statsChartBar: String,
    override val statsChartLine: String,
    override val statsCompletionRateLabel: String,
    override val addDraftSubtaskHint: String,
    override val noTagsYet: String,
    override val noProjectsYet: String,
    override val settingsSubtitle: String,
    override val viewListLabel: String,
    override val viewSectionsLabel: String,
) : NotoParityStrings

internal fun buildViParityStrings(): NotoParityStrings = NotoParityStringsData(
    tabWidgets = "Widget màn hình chính",
    workspaceWidgetsDesc = "Ghim widget & tuỳ chỉnh giao diện widget",
    inboxSubtitle = "Công việc chưa có ngày giờ cụ thể",
    inboxSectionTitle = "Chưa lên lịch",
    overdueSubtitleSuffix = "công việc cần xử lý hoặc dời lịch",
    todoSectionTitle = "Việc cần làm",
    todayEmptyTitle = "Không có công việc nào",
    todayEmptySubtitle = "Nhấn nút + để thêm công việc cho ngày này",
    inboxEmptySubtitle = "Hộp thư gọn gàng — mọi việc đã được phân loại",
    overdueEmptyTitle = "Không có việc quá hạn",
    overdueEmptySubtitle = "Bạn đang hoàn thành mọi thứ đúng tiến độ",
    sortByLabel = "Sắp xếp theo",
    allLabel = "Tất cả",
    moveToProject = "Chuyển dự án",
    editTags = "Sửa thẻ",
    deleteTaskTitle = "Xoá công việc?",
    deleteTaskMsg = "Chuyển công việc này vào Thùng rác?",
    deleteRecurringTitle = "Xoá công việc lặp lại?",
    deleteThisOnly = "Chỉ xoá lần này",
    archiveProjectTitle = "Lưu trữ dự án?",
    archiveCompleteAndArchive = "Hoàn thành việc còn lại & lưu trữ",
    archiveKeepAndArchive = "Giữ nguyên việc & lưu trữ",
    projectIconLabel = "Biểu tượng",
    moveUpLabel = "Di chuyển lên",
    moveDownLabel = "Di chuyển xuống",
    sortByName = "Sắp xếp theo tên",
    sortByCount = "Sắp xếp theo số lượng",
    widgetPinListTitle = "Widget Danh sách công việc",
    widgetPinListDesc = "Xem lịch trình tuần, Hộp thư, Quá hạn ngay màn hình chính",
    widgetPinQuickTitle = "Widget Thêm nhanh",
    widgetPinQuickDesc = "Thêm việc bằng giọng nói, bàn phím & xem nhanh số lượng",
    widgetPinAction = "Ghim ra màn hình",
    widgetPinUnsupported = "Trình khởi chạy hiện tại không hỗ trợ tự ghim widget",
    widgetThemeLabel = "Giao diện Widget",
    widgetHideCompletedLabel = "Ẩn việc đã hoàn thành trên Widget",
    widgetSyncNow = "Làm mới Widget ngay",
    widgetSyncedToast = "Đã đồng bộ dữ liệu ra Widget",
    widgetDefaultModeLabel = "Chế độ mặc định",
    alarmDefaultToggle = "Mặc định dùng báo thức",
    alarmDefaultDesc = "Tự động bật báo thức toàn màn hình cho lời nhắc mới",
    alarmRingtoneLabel = "Nhạc chuông báo thức",
    alarmRingtoneSystemDefault = "Mặc định hệ thống",
    alarmTestButton = "Thử báo thức ngay",
    alarmTestTriggeredToast = "Đang kích hoạt báo thức thử nghiệm...",
    voiceTestButton = "Thử thêm việc bằng giọng nói",
    voiceCaptureErrorNoMatch = "Không nghe rõ — hãy thử nói lại",
    reminderCustomTitle = "Nhắc tuỳ chỉnh",
    reminderBeforeSuffix = "trước giờ",
    reminderUnitMinute = "Phút",
    reminderUnitHour = "Giờ",
    reminderUnitDay = "Ngày",
    reminderUnitWeek = "Tuần",
    dateMultiDayToggle = "Công việc dài ngày",
    dateNextMonth = "Tháng sau",
    dateSolarMode = "Dương lịch",
    dateLunarMode = "Âm lịch",
    repeatLunarYearly = "Hàng năm (Âm lịch)",
    repeatLunarToggle = "Lặp theo Âm lịch",
    statsMetricCompleted = "Hoàn thành",
    statsMetricCreated = "Tạo mới",
    statsMetricOverdue = "Quá hạn",
    statsChartBar = "Cột",
    statsChartLine = "Đường",
    statsCompletionRateLabel = "Tỷ lệ hoàn thành",
    addDraftSubtaskHint = "Thêm việc con...",
    noTagsYet = "Chưa có thẻ nào",
    noProjectsYet = "Chưa có dự án nào",
    settingsSubtitle = "Giao diện, đồng bộ, báo thức & ngôn ngữ",
    viewListLabel = "Danh sách",
    viewSectionsLabel = "Phân mục",
)

internal fun buildEnParityStrings(): NotoParityStrings = NotoParityStringsData(
    tabWidgets = "Home Widgets",
    workspaceWidgetsDesc = "Pin widgets & configure widget appearance",
    inboxSubtitle = "Tasks without a specific date or time",
    inboxSectionTitle = "Unscheduled",
    overdueSubtitleSuffix = "tasks need attention or rescheduling",
    todoSectionTitle = "To-Do",
    todayEmptyTitle = "No tasks scheduled",
    todayEmptySubtitle = "Tap + to add a task for this day",
    inboxEmptySubtitle = "Inbox zero — everything is organized",
    overdueEmptyTitle = "No overdue tasks",
    overdueEmptySubtitle = "You are right on track with everything",
    sortByLabel = "Sort by",
    allLabel = "All",
    moveToProject = "Move to project",
    editTags = "Edit tags",
    deleteTaskTitle = "Delete task?",
    deleteTaskMsg = "Move this task to Trash?",
    deleteRecurringTitle = "Delete recurring task?",
    deleteThisOnly = "Delete this occurrence only",
    archiveProjectTitle = "Archive project?",
    archiveCompleteAndArchive = "Complete pending tasks & archive",
    archiveKeepAndArchive = "Keep tasks as-is & archive",
    projectIconLabel = "Icon",
    moveUpLabel = "Move up",
    moveDownLabel = "Move down",
    sortByName = "Sort by name",
    sortByCount = "Sort by task count",
    widgetPinListTitle = "Tasks List Widget",
    widgetPinListDesc = "View weekly schedule, Inbox & Overdue on your home screen",
    widgetPinQuickTitle = "Quick-Add Widget",
    widgetPinQuickDesc = "Capture via voice or text and glance at task counts",
    widgetPinAction = "Pin to Home",
    widgetPinUnsupported = "Current launcher does not support pinning widgets automatically",
    widgetThemeLabel = "Widget Theme",
    widgetHideCompletedLabel = "Hide completed tasks on Widget",
    widgetSyncNow = "Refresh Widgets Now",
    widgetSyncedToast = "Widgets refreshed",
    widgetDefaultModeLabel = "Default view",
    alarmDefaultToggle = "Default to Alarm mode",
    alarmDefaultDesc = "Use full-screen ringing alarm for new reminders by default",
    alarmRingtoneLabel = "Alarm ringtone",
    alarmRingtoneSystemDefault = "System default",
    alarmTestButton = "Test Native Alarm",
    alarmTestTriggeredToast = "Triggering test alarm...",
    voiceTestButton = "Test Voice Capture",
    voiceCaptureErrorNoMatch = "Didn't catch that — please try again",
    reminderCustomTitle = "Custom reminder",
    reminderBeforeSuffix = "before",
    reminderUnitMinute = "Min",
    reminderUnitHour = "Hour",
    reminderUnitDay = "Day",
    reminderUnitWeek = "Week",
    dateMultiDayToggle = "Multi-day task",
    dateNextMonth = "Next month",
    dateSolarMode = "Solar",
    dateLunarMode = "Lunar",
    repeatLunarYearly = "Yearly (Lunar)",
    repeatLunarToggle = "Repeat by Lunar calendar",
    statsMetricCompleted = "Completed",
    statsMetricCreated = "Created",
    statsMetricOverdue = "Overdue",
    statsChartBar = "Bar",
    statsChartLine = "Line",
    statsCompletionRateLabel = "Completion rate",
    addDraftSubtaskHint = "Add subtask...",
    noTagsYet = "No tags yet",
    noProjectsYet = "No projects yet",
    settingsSubtitle = "Appearance, sync, alarms & language",
    viewListLabel = "List",
    viewSectionsLabel = "Sections",
)
