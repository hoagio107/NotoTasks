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
)
