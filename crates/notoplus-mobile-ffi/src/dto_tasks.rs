use notoplus_domain::attachments::{attachment_badge_spec, format_file_size};
use notoplus_domain::filters::{ProjectedTaskRow, WeekDayCell};
use notoplus_domain::models::{
    AttachmentRecord, Priority, ProjectRecord, ProjectSectionRecord, ReminderMode, ReminderRecord,
    TaskRecord, TaskSortOption, WidgetViewMode,
};
use notoplus_domain::nlp_parser::ParsedNaturalTask;
use notoplus_domain::tasks_analytics::{
    PriorityStatRow, ProjectStatRow, StatisticsBucket, StatisticsRange, TagSummaryRow,
    TaskStatisticsSummary,
};
use notoplus_domain::tasks_ops::{MatrixQuadrant, parse_task_description_display};
use notoplus_storage::existing_local_attachment_path;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MobilePriority {
    None,
    Low,
    Medium,
    High,
    Urgent,
}

impl From<Priority> for MobilePriority {
    fn from(p: Priority) -> Self {
        match p {
            Priority::None => Self::None,
            Priority::Low => Self::Low,
            Priority::Medium => Self::Medium,
            Priority::High => Self::High,
            Priority::Urgent => Self::Urgent,
        }
    }
}

impl From<MobilePriority> for Priority {
    fn from(p: MobilePriority) -> Self {
        match p {
            MobilePriority::None => Self::None,
            MobilePriority::Low => Self::Low,
            MobilePriority::Medium => Self::Medium,
            MobilePriority::High => Self::High,
            MobilePriority::Urgent => Self::Urgent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MobileTaskViewMode {
    Timeline,
    Inbox,
    Overdue,
    Upcoming,
    Project,
    Tag,
    All,
}

impl From<MobileTaskViewMode> for WidgetViewMode {
    fn from(m: MobileTaskViewMode) -> Self {
        match m {
            MobileTaskViewMode::Timeline => Self::Timeline,
            MobileTaskViewMode::Inbox => Self::Inbox,
            MobileTaskViewMode::Overdue => Self::Overdue,
            MobileTaskViewMode::Upcoming
            | MobileTaskViewMode::Project
            | MobileTaskViewMode::Tag
            | MobileTaskViewMode::All => Self::Project,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MobileTaskSort {
    Default,
    TimeAsc,
    TimeDesc,
    NameAsc,
    NameDesc,
    PriorityDesc,
    PriorityAsc,
}

impl From<MobileTaskSort> for TaskSortOption {
    fn from(s: MobileTaskSort) -> Self {
        match s {
            MobileTaskSort::Default => Self::Default,
            MobileTaskSort::TimeAsc => Self::TimeAsc,
            MobileTaskSort::TimeDesc => Self::TimeDesc,
            MobileTaskSort::NameAsc => Self::NameAsc,
            MobileTaskSort::NameDesc => Self::NameDesc,
            MobileTaskSort::PriorityDesc => Self::PriorityDesc,
            MobileTaskSort::PriorityAsc => Self::PriorityAsc,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MobileStatsRange {
    Days7,
    Days30,
    ThisMonth,
    ThisYear,
}

impl From<MobileStatsRange> for StatisticsRange {
    fn from(r: MobileStatsRange) -> Self {
        match r {
            MobileStatsRange::Days7 => Self::Days7,
            MobileStatsRange::Days30 => Self::Days30,
            MobileStatsRange::ThisMonth => Self::ThisMonth,
            MobileStatsRange::ThisYear => Self::ThisYear,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ReminderDto {
    pub id: String,
    pub time_ms: i64,
    pub is_relative: bool,
    pub offset_minutes: Option<i64>,
    pub is_constant: bool,
    pub is_alarm: bool,
    pub snooze_minutes: Option<i64>,
    pub ringtone_path: Option<String>,
    pub status: Option<String>,
}

impl From<&ReminderRecord> for ReminderDto {
    fn from(r: &ReminderRecord) -> Self {
        let is_relative = r.reminder_mode == Some(ReminderMode::Relative)
            || (r.reminder_mode.is_none() && r.offset_minutes.is_some());
        Self {
            id: r.id.clone(),
            time_ms: r.time,
            is_relative,
            offset_minutes: r.offset_minutes,
            is_constant: r.constant.unwrap_or(false),
            is_alarm: r.is_alarm.unwrap_or(false),
            snooze_minutes: r.snooze_minutes,
            ringtone_path: r.ringtone_path.clone(),
            status: r.status.clone(),
        }
    }
}

impl ReminderDto {
    #[must_use]
    pub fn into_record(self) -> ReminderRecord {
        ReminderRecord {
            id: if self.id.trim().is_empty() {
                uuid::Uuid::new_v4().to_string()
            } else {
                self.id
            },
            r#type: "once".to_string(),
            time: self.time_ms,
            reminder_mode: Some(if self.is_relative {
                ReminderMode::Relative
            } else {
                ReminderMode::Absolute
            }),
            offset_minutes: self.offset_minutes,
            constant: Some(self.is_constant),
            is_alarm: Some(self.is_alarm),
            snooze_minutes: self.snooze_minutes,
            ringtone_path: self.ringtone_path,
            status: self.status,
            ..ReminderRecord::default()
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct AttachmentDto {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub size_label: String,
    pub kind: String,
    pub badge_label: String,
    pub accent_rgb: u32,
    pub is_visual_media: bool,
    pub local_path: Option<String>,
    pub is_cloud_synced: bool,
    pub created_at_ms: i64,
}

impl AttachmentDto {
    #[must_use]
    pub fn from_record(att: &AttachmentRecord, vault_dir: &Path) -> Self {
        let spec = attachment_badge_spec(&att.name, &att.mime_type);
        let local_path = existing_local_attachment_path(vault_dir, att)
            .map(|p| p.to_string_lossy().into_owned());
        Self {
            id: att.id.clone(),
            name: att.name.clone(),
            mime_type: att.mime_type.clone(),
            size_bytes: att.size_bytes,
            size_label: format_file_size(att.size_bytes),
            kind: spec.kind.as_str().to_string(),
            badge_label: spec.short_label,
            accent_rgb: spec.accent_rgb,
            is_visual_media: spec.kind.is_visual_media(),
            local_path,
            is_cloud_synced: att
                .cloud_file_id
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty()),
            created_at_ms: att.created_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SubtaskDto {
    pub id: String,
    pub parent_id: String,
    pub title: String,
    pub completed: bool,
    pub order: f64,
}

#[derive(Debug, Clone, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "UniFFI task row DTO mirrors projected row state flags directly for Kotlin Compose"
)]
pub struct TaskRowDto {
    pub id: String,
    pub source_task_id: String,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub cancelled: bool,
    pub is_overdue: bool,
    pub is_virtual: bool,
    pub priority: MobilePriority,
    pub time_label: String,
    pub hour_of_day: Option<u32>,
    pub date_label: String,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub project_name: String,
    pub project_color: String,
    pub tags: Vec<String>,
    pub duration_minutes: Option<i64>,
    pub subtask_summary: String,
    pub has_repeat: bool,
    pub has_reminder: bool,
    pub has_alarm: bool,
    pub attachments: Vec<AttachmentDto>,
    pub sort_time_ms: i64,
    pub sort_order: f64,
}

impl TaskRowDto {
    #[must_use]
    pub fn from_projected(
        row: &ProjectedTaskRow,
        source: Option<&TaskRecord>,
        vault_dir: &Path,
    ) -> Self {
        let has_alarm = source
            .and_then(|t| t.reminders.as_ref())
            .is_some_and(|rems| rems.iter().any(|r| r.is_alarm.unwrap_or(false)));
        let attachments = row
            .attachments
            .iter()
            .map(|att| AttachmentDto::from_record(att, vault_dir))
            .collect();
        Self {
            id: row.id.clone(),
            source_task_id: row.source_task_id.clone(),
            title: row.title.clone(),
            description: row.description.clone(),
            completed: row.completed,
            cancelled: source.is_some_and(TaskRecord::is_cancelled),
            is_overdue: row.is_overdue(),
            is_virtual: row.is_virtual(),
            priority: row.priority.into(),
            time_label: row.time_label.clone(),
            hour_of_day: row.hour_of_day,
            date_label: row.date_label.clone(),
            project_id: row.project_id.clone(),
            section_id: source.and_then(|t| t.section_id.clone()),
            project_name: row.project_name.clone(),
            project_color: row.project_color.clone(),
            tags: row.tags.clone(),
            duration_minutes: row.duration_minutes,
            subtask_summary: row.subtask_summary.clone(),
            has_repeat: row.has_repeat,
            has_reminder: row.has_reminder,
            has_alarm,
            attachments,
            sort_time_ms: row.sort_time_ms,
            sort_order: row.sort_order,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct TaskDetailDto {
    pub id: String,
    pub title: String,
    pub description: String,
    pub completed: bool,
    pub cancelled: bool,
    pub scheduled_date_ms: Option<i64>,
    pub due_date_ms: Option<i64>,
    pub has_time: bool,
    pub duration_minutes: Option<i64>,
    pub priority: MobilePriority,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub tags: Vec<String>,
    pub repeat_config_json: Option<String>,
    pub repeat_summary: String,
    pub reminders: Vec<ReminderDto>,
    pub subtasks: Vec<SubtaskDto>,
    pub attachments: Vec<AttachmentDto>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl TaskDetailDto {
    #[must_use]
    pub fn from_record(
        task: &TaskRecord,
        subtasks: Vec<SubtaskDto>,
        repeat_summary: String,
        vault_dir: &Path,
    ) -> Self {
        let repeat_config_json = task
            .repeat_config
            .as_ref()
            .and_then(|cfg| serde_json::to_string(cfg).ok());
        let reminders = task.reminders.as_ref().map_or_else(Vec::new, |list| {
            list.iter().map(ReminderDto::from).collect()
        });
        let attachments = task.attachments.as_ref().map_or_else(Vec::new, |list| {
            list.iter()
                .map(|att| AttachmentDto::from_record(att, vault_dir))
                .collect()
        });
        Self {
            id: task.id.clone(),
            title: task.title.clone(),
            description: task
                .description
                .as_deref()
                .map_or_default(parse_task_description_display),
            completed: task.completed,
            cancelled: task.is_cancelled(),
            scheduled_date_ms: task.scheduled_date,
            due_date_ms: task.due_date,
            has_time: task.has_time.unwrap_or(false),
            duration_minutes: task.duration,
            priority: task.priority.unwrap_or_default().into(),
            project_id: task.project_id.clone(),
            section_id: task.section_id.clone(),
            tags: task.tags.clone().unwrap_or_default(),
            repeat_config_json,
            repeat_summary,
            reminders,
            subtasks,
            attachments,
            created_at_ms: task.created_at,
            updated_at_ms: task.updated_at,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct TaskCreateInputDto {
    pub title: String,
    pub description: Option<String>,
    pub scheduled_date_ms: Option<i64>,
    pub due_date_ms: Option<i64>,
    pub has_time: bool,
    pub duration_minutes: Option<i64>,
    pub priority: MobilePriority,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub tags: Vec<String>,
    pub repeat_config_json: Option<String>,
    pub reminders: Vec<ReminderDto>,
}

#[derive(Debug, Clone, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Explicit clear flags avoid nested Option<Option<T>> across UniFFI boundary"
)]
pub struct TaskUpdatePatchDto {
    pub title: Option<String>,
    pub description: Option<String>,
    pub scheduled_date_ms: Option<i64>,
    pub clear_scheduled_date: bool,
    pub due_date_ms: Option<i64>,
    pub clear_due_date: bool,
    pub has_time: Option<bool>,
    pub duration_minutes: Option<i64>,
    pub clear_duration: bool,
    pub priority: Option<MobilePriority>,
    pub project_id: Option<String>,
    pub clear_project: bool,
    pub section_id: Option<String>,
    pub clear_section: bool,
    pub tags: Option<Vec<String>>,
    pub repeat_config_json: Option<String>,
    pub clear_repeat_config: bool,
    pub reminders: Option<Vec<ReminderDto>>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct TaskFilterQueryDto {
    pub view_mode: MobileTaskViewMode,
    pub selected_date_ms: i64,
    pub project_id: Option<String>,
    pub tag_name: Option<String>,
    pub search_query: String,
    pub sort_by: MobileTaskSort,
    pub filter_priorities: Vec<MobilePriority>,
    pub filter_project_ids: Vec<String>,
    pub filter_tags: Vec<String>,
    pub filter_overdue: bool,
    pub show_completed: bool,
    pub locale: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FilteredTasksViewDto {
    pub active: Vec<TaskRowDto>,
    pub completed: Vec<TaskRowDto>,
    pub timeline_today_count: i32,
    pub inbox_count: i32,
    pub overdue_count: i32,
    pub trash_count: i32,
}

#[derive(Debug, Clone, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Mirrors concrete/virtual recurring child state flags for Compose tree UI"
)]
pub struct RecurringChildDto {
    pub id: String,
    pub source_task_id: String,
    pub date_ms: i64,
    pub completed: bool,
    pub cancelled: bool,
    pub is_overdue: bool,
    pub is_virtual: bool,
    pub is_current_head: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct RecurringSeriesItemDto {
    pub head: TaskDetailDto,
    pub series_id: String,
    pub completed_count: u32,
    pub total_spawned_count: u32,
    pub end_occurrences: Option<u32>,
    pub children: Vec<RecurringChildDto>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct RecurringOverviewDto {
    pub active: Vec<RecurringSeriesItemDto>,
    pub ended: Vec<RecurringSeriesItemDto>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ProjectSectionDto {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub order: f64,
    pub task_count: u32,
}

impl ProjectSectionDto {
    #[must_use]
    pub fn from_record(section: &ProjectSectionRecord, task_count: u32) -> Self {
        Self {
            id: section.id.clone(),
            project_id: section.project_id.clone(),
            name: section.name.clone(),
            order: section.order.unwrap_or(0.0),
            task_count,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MobileMatrixQuadrant {
    UrgentImportant,
    NotUrgentImportant,
    UrgentNotImportant,
    NotUrgentNotImportant,
}

impl From<MatrixQuadrant> for MobileMatrixQuadrant {
    fn from(q: MatrixQuadrant) -> Self {
        match q {
            MatrixQuadrant::UrgentImportant => Self::UrgentImportant,
            MatrixQuadrant::NotUrgentImportant => Self::NotUrgentImportant,
            MatrixQuadrant::UrgentNotImportant => Self::UrgentNotImportant,
            MatrixQuadrant::NotUrgentNotImportant => Self::NotUrgentNotImportant,
        }
    }
}

impl From<MobileMatrixQuadrant> for MatrixQuadrant {
    fn from(q: MobileMatrixQuadrant) -> Self {
        match q {
            MobileMatrixQuadrant::UrgentImportant => Self::UrgentImportant,
            MobileMatrixQuadrant::NotUrgentImportant => Self::NotUrgentImportant,
            MobileMatrixQuadrant::UrgentNotImportant => Self::UrgentNotImportant,
            MobileMatrixQuadrant::NotUrgentNotImportant => Self::NotUrgentNotImportant,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct MatrixViewDto {
    pub urgent_important: Vec<TaskRowDto>,
    pub not_urgent_important: Vec<TaskRowDto>,
    pub urgent_not_important: Vec<TaskRowDto>,
    pub not_urgent_not_important: Vec<TaskRowDto>,
}

#[derive(Debug, Clone, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Matches WeekDayCell calendar flags for Compose day strip and month grid"
)]
pub struct WeekDayCellDto {
    pub date_ms: i64,
    pub weekday_label: String,
    pub solar_day: i32,
    pub lunar_label: String,
    pub is_today: bool,
    pub is_selected: bool,
    pub is_current_month: bool,
    pub has_tasks: bool,
    pub task_count: i32,
    pub virtual_count: i32,
}

impl From<&WeekDayCell> for WeekDayCellDto {
    fn from(c: &WeekDayCell) -> Self {
        Self {
            date_ms: notoplus_domain::recurrence::naive_date_to_local_midnight_ms(c.date),
            weekday_label: c.weekday_label.to_string(),
            solar_day: c.solar_day,
            lunar_label: c.lunar_label.clone(),
            is_today: c.is_today,
            is_selected: c.is_selected,
            is_current_month: c.is_current_month,
            has_tasks: c.has_tasks,
            task_count: c.task_count,
            virtual_count: c.virtual_count,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct LunarYmdDto {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub is_leap: bool,
    pub days_in_month: i32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ProjectDto {
    pub id: String,
    pub name: String,
    pub color_hex: String,
    pub icon: Option<String>,
    pub is_archived: bool,
    pub task_count: u32,
    pub completed_count: u32,
    pub order: f64,
}

impl ProjectDto {
    #[must_use]
    pub fn from_record(p: &ProjectRecord, task_count: u32, completed_count: u32) -> Self {
        Self {
            id: p.id.clone(),
            name: p.name.clone(),
            color_hex: notoplus_domain::filters::project_color_hex(p),
            icon: p.icon.clone().or_else(|| p.emoji.clone()),
            is_archived: p.status.as_deref() == Some("archived"),
            task_count,
            completed_count,
            order: p.order.unwrap_or(0.0),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct TagDto {
    pub id: Option<String>,
    pub name: String,
    pub color: String,
    pub task_count: u32,
}

impl From<&TagSummaryRow> for TagDto {
    fn from(row: &TagSummaryRow) -> Self {
        Self {
            id: row.id.clone(),
            name: row.name.clone(),
            color: row.color.clone(),
            task_count: u32::try_from(row.task_count).unwrap_or(u32::MAX),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ParsedNaturalTaskDto {
    pub title: String,
    pub scheduled_date_ms: Option<i64>,
    pub due_date_ms: Option<i64>,
    pub has_time: bool,
    pub is_alarm: bool,
    pub priority: MobilePriority,
    pub tags: Vec<String>,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub is_new_project: bool,
    pub reminders: Vec<ReminderDto>,
    pub repeat_config_json: Option<String>,
    pub repeat_summary: String,
}

impl ParsedNaturalTaskDto {
    #[must_use]
    pub fn from_parsed(p: &ParsedNaturalTask, repeat_summary: String) -> Self {
        Self {
            title: p.title.clone(),
            scheduled_date_ms: p.scheduled_date,
            due_date_ms: p.due_date,
            has_time: p.has_time,
            is_alarm: p.is_alarm,
            priority: p.priority.into(),
            tags: p.tags.clone(),
            project_id: p.project_id.clone(),
            project_name: p.project_name.clone(),
            is_new_project: p.is_new_project,
            reminders: p.reminders.iter().map(ReminderDto::from).collect(),
            repeat_config_json: p
                .repeat_config
                .as_ref()
                .and_then(|cfg| serde_json::to_string(cfg).ok()),
            repeat_summary,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ScheduledAlarmDto {
    pub alarm_id: String,
    pub task_id: String,
    pub reminder_id: String,
    pub title: String,
    pub trigger_at_ms: i64,
    pub is_alarm: bool,
    pub snooze_minutes: i32,
    pub ringtone_uri: Option<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct WidgetDashboardDto {
    pub today_count: i32,
    pub inbox_count: i32,
    pub overdue_count: i32,
    pub lunar_today: String,
    pub lunar_selected: String,
    pub items: Vec<TaskRowDto>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct StatsBucketDto {
    pub label: String,
    pub completed: u32,
    pub created: u32,
    pub overdue: u32,
}

impl From<&StatisticsBucket> for StatsBucketDto {
    fn from(b: &StatisticsBucket) -> Self {
        Self {
            label: b.label.clone(),
            completed: u32::try_from(b.completed).unwrap_or(u32::MAX),
            created: u32::try_from(b.created).unwrap_or(u32::MAX),
            overdue: u32::try_from(b.overdue).unwrap_or(u32::MAX),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct PriorityStatDto {
    pub priority: MobilePriority,
    pub count: u32,
}

impl From<&PriorityStatRow> for PriorityStatDto {
    fn from(r: &PriorityStatRow) -> Self {
        Self {
            priority: r.priority.into(),
            count: u32::try_from(r.count).unwrap_or(u32::MAX),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct ProjectStatDto {
    pub project_name: String,
    pub total: u32,
    pub completed: u32,
}

impl From<&ProjectStatRow> for ProjectStatDto {
    fn from(r: &ProjectStatRow) -> Self {
        Self {
            project_name: r.project_name.clone(),
            total: u32::try_from(r.total).unwrap_or(u32::MAX),
            completed: u32::try_from(r.completed).unwrap_or(u32::MAX),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct TasksStatisticsDto {
    pub total_tasks: u32,
    pub completed_tasks: u32,
    pub active_tasks: u32,
    pub overdue_tasks: u32,
    pub completion_rate_pct: u32,
    pub buckets: Vec<StatsBucketDto>,
    pub by_priority: Vec<PriorityStatDto>,
    pub by_project: Vec<ProjectStatDto>,
}

impl From<&TaskStatisticsSummary> for TasksStatisticsDto {
    fn from(s: &TaskStatisticsSummary) -> Self {
        Self {
            total_tasks: u32::try_from(s.total_tasks).unwrap_or(u32::MAX),
            completed_tasks: u32::try_from(s.completed_tasks).unwrap_or(u32::MAX),
            active_tasks: u32::try_from(s.active_tasks).unwrap_or(u32::MAX),
            overdue_tasks: u32::try_from(s.overdue_tasks).unwrap_or(u32::MAX),
            completion_rate_pct: s.completion_rate_pct,
            buckets: s.buckets.iter().map(StatsBucketDto::from).collect(),
            by_priority: s.by_priority.iter().map(PriorityStatDto::from).collect(),
            by_project: s.by_project.iter().map(ProjectStatDto::from).collect(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct TasksSyncReportDto {
    pub pulled_tasks: u32,
    pub pushed_tasks: u32,
    pub deduplicated_count: u32,
    pub google_tasks_pulled: u32,
    pub google_tasks_pushed: u32,
    pub google_tasks_deleted: u32,
    pub synced_at_ms: i64,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FocusSessionDto {
    pub id: String,
    pub task_id: Option<String>,
    pub label: String,
    pub started_at_ms: i64,
    pub ended_at_ms: i64,
    pub duration_minutes: u32,
    pub is_stopwatch: bool,
}

impl From<&notoplus_domain::models::FocusSessionRecord> for FocusSessionDto {
    fn from(r: &notoplus_domain::models::FocusSessionRecord) -> Self {
        Self {
            id: r.id.clone(),
            task_id: r.task_id.clone(),
            label: r.label.clone(),
            started_at_ms: r.started_at_ms,
            ended_at_ms: r.ended_at_ms,
            duration_minutes: r.duration_minutes,
            is_stopwatch: r.is_stopwatch,
        }
    }
}

impl From<FocusSessionDto> for notoplus_domain::models::FocusSessionRecord {
    fn from(d: FocusSessionDto) -> Self {
        Self {
            id: d.id,
            task_id: d.task_id,
            label: d.label,
            started_at_ms: d.started_at_ms,
            ended_at_ms: d.ended_at_ms,
            duration_minutes: d.duration_minutes.clamp(1, 720),
            is_stopwatch: d.is_stopwatch,
        }
    }
}
