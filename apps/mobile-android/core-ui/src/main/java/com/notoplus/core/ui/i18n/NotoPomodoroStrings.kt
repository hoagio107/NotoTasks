package com.notoplus.core.ui.i18n

import androidx.compose.runtime.Immutable

@Immutable
interface NotoPomodoroStrings {
    val tabPomodoro: String
    val workspacePomodoroDesc: String
    val pomodoroFocusMode: String
    val pomodoroShortBreak: String
    val pomodoroLongBreak: String
    val pomodoroReady: String
    val pomodoroRunning: String
    val pomodoroPaused: String
    val pomodoroBreakRunning: String
    val pomodoroStayFocusPrefix: String
    val pomodoroStayFocusSuffix: String
    val pomodoroStart: String
    val pomodoroPause: String
    val pomodoroResume: String
    val pomodoroReset: String
    val pomodoroSkip: String
    val pomodoroStop: String
    val pomodoroAttachTask: String
    val pomodoroFreeFocus: String
    val pomodoroPickTaskTitle: String
    val pomodoroStartForTask: String
    val pomodoroTodayFocus: String
    val pomodoroSessionsUnit: String
    val pomodoroHistoryTitle: String
    val pomodoroHistoryEmpty: String
    val pomodoroDoneNotifTitle: String
    val pomodoroDoneFocusBody: String
    val pomodoroDoneBreakBody: String
    val pomodoroChannelRunning: String
    val pomodoroChannelDone: String
    val reliabilitySectionTitle: String
    val reliabilityBannerText: String
    val reliabilityBannerAction: String
    val reliabilityBatteryTitle: String
    val reliabilityBatteryDesc: String
    val reliabilityBatteryUnrestricted: String
    val reliabilityBatteryFixAction: String
    val reliabilityHibernationTitle: String
    val reliabilityHibernationDesc: String
    val reliabilityHighPriorityTitle: String
    val reliabilityHighPriorityDesc: String
    val reliabilityResyncButton: String
    val reliabilityResyncDoneToast: String
    val reliabilityAutoStartTitle: String
    val reliabilityAutoStartDesc: String
    val kanbanMoveColumnTitle: String
    val settingsCatAppearance: String
    val settingsCatAppearanceDesc: String
    val settingsCatAlarms: String
    val settingsCatAlarmsDesc: String
    val settingsCatReliability: String
    val settingsCatReliabilityDesc: String
    val settingsCatSync: String
    val settingsCatSyncDesc: String
    val settingsGroupGeneral: String
    val settingsGroupSystem: String
    val settingsGroupCalendarDisplay: String
    val settingsGroupQuickTests: String
    val settingsGroupPermissions: String
    val settingsThemeLabel: String
    val settingsLanguageLabel: String
    val settingsDateFormatLabel: String
    val settingsStatusConnected: String
    val settingsStatusNotConnected: String
    val settingsHealthOkTitle: String
    val settingsHealthOkDesc: String
    val settingsHealthWarnTitle: String
    val settingsHealthWarnDesc: String
    val workspaceGroupPlanning: String
    val workspaceGroupFocus: String
    val workspaceGroupSystem: String
}

@Immutable
private data class NotoPomodoroStringsData(
    override val tabPomodoro: String,
    override val workspacePomodoroDesc: String,
    override val pomodoroFocusMode: String,
    override val pomodoroShortBreak: String,
    override val pomodoroLongBreak: String,
    override val pomodoroReady: String,
    override val pomodoroRunning: String,
    override val pomodoroPaused: String,
    override val pomodoroBreakRunning: String,
    override val pomodoroStayFocusPrefix: String,
    override val pomodoroStayFocusSuffix: String,
    override val pomodoroStart: String,
    override val pomodoroPause: String,
    override val pomodoroResume: String,
    override val pomodoroReset: String,
    override val pomodoroSkip: String,
    override val pomodoroStop: String,
    override val pomodoroAttachTask: String,
    override val pomodoroFreeFocus: String,
    override val pomodoroPickTaskTitle: String,
    override val pomodoroStartForTask: String,
    override val pomodoroTodayFocus: String,
    override val pomodoroSessionsUnit: String,
    override val pomodoroHistoryTitle: String,
    override val pomodoroHistoryEmpty: String,
    override val pomodoroDoneNotifTitle: String,
    override val pomodoroDoneFocusBody: String,
    override val pomodoroDoneBreakBody: String,
    override val pomodoroChannelRunning: String,
    override val pomodoroChannelDone: String,
    override val reliabilitySectionTitle: String,
    override val reliabilityBannerText: String,
    override val reliabilityBannerAction: String,
    override val reliabilityBatteryTitle: String,
    override val reliabilityBatteryDesc: String,
    override val reliabilityBatteryUnrestricted: String,
    override val reliabilityBatteryFixAction: String,
    override val reliabilityHibernationTitle: String,
    override val reliabilityHibernationDesc: String,
    override val reliabilityHighPriorityTitle: String,
    override val reliabilityHighPriorityDesc: String,
    override val reliabilityResyncButton: String,
    override val reliabilityResyncDoneToast: String,
    override val reliabilityAutoStartTitle: String,
    override val reliabilityAutoStartDesc: String,
    override val kanbanMoveColumnTitle: String,
    override val settingsCatAppearance: String,
    override val settingsCatAppearanceDesc: String,
    override val settingsCatAlarms: String,
    override val settingsCatAlarmsDesc: String,
    override val settingsCatReliability: String,
    override val settingsCatReliabilityDesc: String,
    override val settingsCatSync: String,
    override val settingsCatSyncDesc: String,
    override val settingsGroupGeneral: String,
    override val settingsGroupSystem: String,
    override val settingsGroupCalendarDisplay: String,
    override val settingsGroupQuickTests: String,
    override val settingsGroupPermissions: String,
    override val settingsThemeLabel: String,
    override val settingsLanguageLabel: String,
    override val settingsDateFormatLabel: String,
    override val settingsStatusConnected: String,
    override val settingsStatusNotConnected: String,
    override val settingsHealthOkTitle: String,
    override val settingsHealthOkDesc: String,
    override val settingsHealthWarnTitle: String,
    override val settingsHealthWarnDesc: String,
    override val workspaceGroupPlanning: String,
    override val workspaceGroupFocus: String,
    override val workspaceGroupSystem: String,
) : NotoPomodoroStrings

internal fun buildViPomodoroStrings(): NotoPomodoroStrings = NotoPomodoroStringsData(
    tabPomodoro = "Pomodoro",
    workspacePomodoroDesc = "Tập trung theo phiên đếm ngược & lưu lịch sử focus",
    pomodoroFocusMode = "Tập trung",
    pomodoroShortBreak = "Nghỉ ngắn",
    pomodoroLongBreak = "Nghỉ dài",
    pomodoroReady = "Sẵn sàng",
    pomodoroRunning = "Đang tập trung",
    pomodoroPaused = "Đang tạm dừng",
    pomodoroBreakRunning = "Đang nghỉ ngơi",
    pomodoroStayFocusPrefix = "Tập trung trong",
    pomodoroStayFocusSuffix = "phút",
    pomodoroStart = "Bắt đầu",
    pomodoroPause = "Tạm dừng",
    pomodoroResume = "Tiếp tục",
    pomodoroReset = "Đặt lại",
    pomodoroSkip = "Chuyển phiên",
    pomodoroStop = "Dừng",
    pomodoroAttachTask = "Chọn công việc để tập trung...",
    pomodoroFreeFocus = "Tập trung tự do",
    pomodoroPickTaskTitle = "Gắn công việc vào Pomodoro",
    pomodoroStartForTask = "Tập trung Pomodoro",
    pomodoroTodayFocus = "Tập trung hôm nay",
    pomodoroSessionsUnit = "phiên",
    pomodoroHistoryTitle = "Lịch sử tập trung",
    pomodoroHistoryEmpty = "Chưa có phiên tập trung nào hoàn thành",
    pomodoroDoneNotifTitle = "Hoàn thành phiên Pomodoro",
    pomodoroDoneFocusBody = "Bạn vừa hoàn thành phiên tập trung! Hãy nghỉ ngắn nhé.",
    pomodoroDoneBreakBody = "Hết giờ nghỉ rồi! Sẵn sàng quay lại tập trung.",
    pomodoroChannelRunning = "Đếm ngược Pomodoro đang chạy",
    pomodoroChannelDone = "Thông báo hoàn thành Pomodoro",
    reliabilitySectionTitle = "Chống tối ưu pin & lỡ lịch (Widget)",
    reliabilityBannerText = "Android đang giới hạn chạy nền — có thể làm trễ báo thức khi bạn chỉ dùng Widget.",
    reliabilityBannerAction = "Sửa ngay",
    reliabilityBatteryTitle = "Tắt tối ưu hoá pin (Không giới hạn)",
    reliabilityBatteryDesc = "Ngăn Android đưa app vào chế độ ngủ sâu khi ít mở app chính",
    reliabilityBatteryUnrestricted = "Không giới hạn",
    reliabilityBatteryFixAction = "Tắt giới hạn",
    reliabilityHibernationTitle = "Tắt tạm dừng ứng dụng khi ít dùng",
    reliabilityHibernationDesc = "Ngăn Android tự thu hồi quyền thông báo nếu bạn chỉ dùng Widget lâu ngày",
    reliabilityHighPriorityTitle = "Ưu tiên báo thức cho mọi nhắc nhở",
    reliabilityHighPriorityDesc = "Dùng AlarmClock vượt chế độ Doze cho cả thông báo thường",
    reliabilityResyncButton = "Nạp lại lịch báo thức 14 ngày tới",
    reliabilityResyncDoneToast = "Đã đồng bộ lại toàn bộ lịch báo thức 14 ngày",
    reliabilityAutoStartTitle = "Quyền tự khởi chạy (Xiaomi / Oppo / Samsung)",
    reliabilityAutoStartDesc = "Mở cài đặt hãng để cho phép chạy nền và nhận báo thức sau khi khởi động lại",
    kanbanMoveColumnTitle = "Chuyển sang cột ưu tiên",
    settingsCatAppearance = "Giao diện & Hiển thị",
    settingsCatAppearanceDesc = "Chủ đề sáng/tối, ngôn ngữ, định dạng ngày & lịch âm",
    settingsCatAlarms = "Báo thức & Thanh tạo nhanh",
    settingsCatAlarmsDesc = "Nhạc chuông, báo lại, thanh thông báo ghim & thử chuông",
    settingsCatReliability = "Chạy nền & Quyền hệ thống",
    settingsCatReliabilityDesc = "Chống tối ưu pin khi dùng Widget, tự khởi chạy & nạp lịch 14 ngày",
    settingsCatSync = "Đồng bộ Đám mây",
    settingsCatSyncDesc = "pCloud, Google Tasks & lịch tự động đồng bộ",
    settingsGroupGeneral = "Chung",
    settingsGroupSystem = "Hệ thống & Đồng bộ",
    settingsGroupCalendarDisplay = "Lịch & Danh sách việc",
    settingsGroupQuickTests = "Kiểm thử nhanh",
    settingsGroupPermissions = "Quyền Android",
    settingsThemeLabel = "Chủ đề",
    settingsLanguageLabel = "Ngôn ngữ",
    settingsDateFormatLabel = "Định dạng ngày",
    settingsStatusConnected = "Đã kết nối",
    settingsStatusNotConnected = "Chưa kết nối",
    settingsHealthOkTitle = "Báo thức chạy nền đã sẵn sàng",
    settingsHealthOkDesc = "Hệ thống không giới hạn pin và đã cấp đủ quyền nhắc nhở",
    settingsHealthWarnTitle = "Cần cấp quyền để tránh lỡ báo thức",
    settingsHealthWarnDesc = "Hãy tắt tối ưu pin và bật đủ quyền bên dưới khi bạn chủ yếu dùng Widget",
    workspaceGroupPlanning = "Kế hoạch",
    workspaceGroupFocus = "Tập trung & Phân tích",
    workspaceGroupSystem = "Tiện ích & Hệ thống",
)

internal fun buildEnPomodoroStrings(): NotoPomodoroStrings = NotoPomodoroStringsData(
    tabPomodoro = "Pomodoro",
    workspacePomodoroDesc = "Focused countdown timer with background alerts & history",
    pomodoroFocusMode = "Focus",
    pomodoroShortBreak = "Short Break",
    pomodoroLongBreak = "Long Break",
    pomodoroReady = "Ready",
    pomodoroRunning = "Focusing",
    pomodoroPaused = "Paused",
    pomodoroBreakRunning = "On Break",
    pomodoroStayFocusPrefix = "Stay focus for",
    pomodoroStayFocusSuffix = "min",
    pomodoroStart = "Start",
    pomodoroPause = "Pause",
    pomodoroResume = "Resume",
    pomodoroReset = "Reset",
    pomodoroSkip = "Skip",
    pomodoroStop = "Stop",
    pomodoroAttachTask = "Attach a task to focus on...",
    pomodoroFreeFocus = "Free focus session",
    pomodoroPickTaskTitle = "Attach Task to Pomodoro",
    pomodoroStartForTask = "Focus with Pomodoro",
    pomodoroTodayFocus = "Today's focus",
    pomodoroSessionsUnit = "sessions",
    pomodoroHistoryTitle = "Focus History",
    pomodoroHistoryEmpty = "No completed focus sessions yet",
    pomodoroDoneNotifTitle = "Pomodoro Session Complete",
    pomodoroDoneFocusBody = "Focus session finished! Time for a quick break.",
    pomodoroDoneBreakBody = "Break finished! Ready for your next focus session.",
    pomodoroChannelRunning = "Active Pomodoro Countdown",
    pomodoroChannelDone = "Pomodoro Completion Alerts",
    reliabilitySectionTitle = "Background & Widget Reliability",
    reliabilityBannerText = "Android battery limits may delay alarms when you mostly use widgets.",
    reliabilityBannerAction = "Fix now",
    reliabilityBatteryTitle = "Ignore Battery Optimizations",
    reliabilityBatteryDesc = "Prevent Android Doze from sleeping alarms when you rarely open the app",
    reliabilityBatteryUnrestricted = "Unrestricted",
    reliabilityBatteryFixAction = "Allow",
    reliabilityHibernationTitle = "Disable App Hibernation",
    reliabilityHibernationDesc = "Stop Android from auto-revoking notification permissions while using widgets only",
    reliabilityHighPriorityTitle = "High-priority Doze-proof reminders",
    reliabilityHighPriorityDesc = "Use AlarmClock scheduling for regular reminders so Doze never delays them",
    reliabilityResyncButton = "Re-arm next 14 days of alarms",
    reliabilityResyncDoneToast = "Re-armed upcoming 14-day alarm schedule",
    reliabilityAutoStartTitle = "OEM Auto-Start (Xiaomi / Oppo / Samsung)",
    reliabilityAutoStartDesc = "Open manufacturer background/auto-start manager so alarms survive reboots",
    kanbanMoveColumnTitle = "Move to priority column",
    settingsCatAppearance = "Appearance & Display",
    settingsCatAppearanceDesc = "Theme, language, date format & lunar calendar",
    settingsCatAlarms = "Alarms & Quick-Add Bar",
    settingsCatAlarmsDesc = "Default ringtone, snooze, pinned quick-add bar & tests",
    settingsCatReliability = "Background & Permissions",
    settingsCatReliabilityDesc = "Widget Doze protection, battery optimization & 14-day schedule",
    settingsCatSync = "Cloud Sync",
    settingsCatSyncDesc = "pCloud, Google Tasks & sync interval",
    settingsGroupGeneral = "General",
    settingsGroupSystem = "System & Cloud",
    settingsGroupCalendarDisplay = "Calendar & Task List",
    settingsGroupQuickTests = "Diagnostics",
    settingsGroupPermissions = "Android Permissions",
    settingsThemeLabel = "Theme",
    settingsLanguageLabel = "Language",
    settingsDateFormatLabel = "Date format",
    settingsStatusConnected = "Connected",
    settingsStatusNotConnected = "Not connected",
    settingsHealthOkTitle = "Background alarms ready",
    settingsHealthOkDesc = "Battery is unrestricted and alarm permissions are granted",
    settingsHealthWarnTitle = "Action needed for reliable alarms",
    settingsHealthWarnDesc = "Disable battery optimization and grant permissions below for widget-only use",
    workspaceGroupPlanning = "Planning",
    workspaceGroupFocus = "Focus & Insights",
    workspaceGroupSystem = "Tools & System",
)
