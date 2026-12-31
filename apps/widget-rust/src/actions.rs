use chrono::NaiveDate;
use notoplus_domain::models::{
    AccentPreset, DarkShade, GlassMode, LocaleMode, MotionMode, Priority, RepeatUnit, ThemeMode,
    WidgetCardStyle, WidgetLayoutStyle, WidgetViewMode,
};

use crate::app_state::ReminderPreset;
use crate::quick_add::{QaDurationUnit, QaSubPopover};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum WidgetInput {
    QaTitle,
    QaDesc,
    QaSubtask,
    QaDurationCustom,
    QaTimeHh,
    QaTimeMm,
    QaTagSearch,
    QaProjSearch,
    DetailTitle,
    DetailDesc,
    DetailDate,
    DetailTime,
    DetailSubtask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ActiveOverlay {
    #[default]
    None,
    ModeMenu,
    Settings,
    Detail,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum WidgetAction {
    None,
    DismissOverlay,
    FocusInput(WidgetInput),

    // Navigation & Date
    ToggleModeMenu,
    ToggleSettings,
    SelectViewMode(WidgetViewMode),
    SelectProjectView(String),
    SelectDate(NaiveDate),
    ShiftWeek(i64),
    ShiftMonth(i32),
    StepNextTask(isize),
    JumpToday,
    ToggleCompletedSection,

    // Tasks & Habits
    ToggleTask(String),
    OpenDetail(String),
    ToggleHabit(String),
    IncrementHabit(String, i32),
    SkipHabit(String),

    // Detail Editor
    DetailSetPriority(Priority),
    DetailCycleProject,
    DetailSetDatePreset(i32), // 0=today, 1=tomorrow, 2=+7d, -1=clear
    DetailSetReminder(ReminderPreset),
    DetailSetRepeatUnit(Option<RepeatUnit>),
    DetailToggleLunar,
    DetailToggleSubtask(String),
    DetailDeleteSubtask(String),
    DetailAddSubtask,
    DetailRequestDelete,
    DetailCancelDelete,
    DetailConfirmDelete(bool),
    DetailSave,

    // Quick Add & 8 Sub-Popovers
    QaToggleOpen,
    QaClose,
    QaToggleSub(QaSubPopover),
    QaCloseSub,
    QaApplyTokenHint {
        kind: i32,
        value: String,
        id: String,
    },
    QaDateShortcut(i32),
    QaCalShiftMonth(i32),
    QaSelectDate(NaiveDate),
    QaToggleMultiDay,
    QaClearDate,
    QaTimeSelectMinutes(bool),
    QaTimeSetPm(bool),
    QaTimePickHour12(u32),
    QaTimePickMinute(u32),
    QaTimeToggleKeyboard,
    QaTimeConfirm,
    QaClearTime,
    QaSetDuration(Option<i64>),
    QaSetDurationUnit(QaDurationUnit),
    QaApplyCustomDuration,
    QaSetPriority(Priority),
    QaToggleReminderOffset(i64),
    QaToggleReminderConstant,
    QaClearReminders,
    QaToggleTag(String),
    QaCreateTag,
    QaSelectRepeatPreset(i32),
    QaAdjustRepeatInterval(i32),
    QaSetRepeatLunar(bool),
    QaToggleSubtasksArea,
    QaAddSubtask,
    QaToggleSubtask(String),
    QaRemoveSubtask(String),
    QaPickAttachments,
    QaRemoveAttachment(String),
    PasteClipboardAttachment,
    QaToggleNlp,
    QaSelectProject(Option<String>),
    QaPickNewProjectColor(String),
    QaCreateProject,
    QaReset,
    QaSubmit,

    // Independent Widget Appearance & Behavior Settings
    SetTheme(ThemeMode),
    SetDarkShade(DarkShade),
    SetGlassMode(GlassMode),
    SetGlassTint(f32),
    SetMotionMode(MotionMode),
    ToggleAccentFromWallpaper,
    SetAccentPreset(AccentPreset),
    SetUiZoom(f32),
    SetLayoutStyle(WidgetLayoutStyle),
    SetCardStyle(WidgetCardStyle),
    ToggleShowLunar,
    ToggleHideCompleted,
    TogglePinDesktop,
    ToggleRunOnStartup,
    SetLocale(LocaleMode),
    OpenDesktopApp,
    HideWidget,
}
