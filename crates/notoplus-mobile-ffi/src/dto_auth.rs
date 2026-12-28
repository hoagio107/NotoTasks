use notoplus_auth::PCloudAccountMeta;
use notoplus_sync::{GoogleTaskListMapping, GoogleTaskTargetType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, uniffi::Enum)]
pub enum MobileCloudProvider {
    #[default]
    PCloud,
    GoogleDrive,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct PCloudAuthStartDto {
    pub authorize_url: String,
    pub state: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct PCloudAccountDto {
    pub client_id: String,
    pub uid: u64,
    pub email: String,
    pub location_id: u8,
    pub api_hostname: String,
    pub connected_at_ms: i64,
}

impl From<&PCloudAccountMeta> for PCloudAccountDto {
    fn from(meta: &PCloudAccountMeta) -> Self {
        Self {
            client_id: meta.client_id.clone(),
            uid: meta.uid,
            email: meta.email.clone(),
            location_id: meta.location_id,
            api_hostname: meta.api_hostname.clone(),
            connected_at_ms: meta.connected_at_ms,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct GooglePkceStartDto {
    pub authorize_url: String,
    pub state: String,
    pub code_verifier: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct GoogleAccountDto {
    pub sub: String,
    pub email: String,
    pub name: String,
    pub picture_url: Option<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct GoogleTaskListMappingDto {
    pub google_task_list_id: String,
    pub google_task_list_title: String,
    pub is_enabled: bool,
    pub target_is_project: bool,
    pub project_id: Option<String>,
}

impl From<&GoogleTaskListMapping> for GoogleTaskListMappingDto {
    fn from(m: &GoogleTaskListMapping) -> Self {
        Self {
            google_task_list_id: m.google_task_list_id.clone(),
            google_task_list_title: m.google_task_list_title.clone(),
            is_enabled: m.is_enabled,
            target_is_project: m.target_type == GoogleTaskTargetType::Project,
            project_id: m.project_id.clone(),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct GoogleTasksConfigDto {
    pub is_enabled: bool,
    pub last_synced_at_ms: Option<i64>,
    pub mappings: Vec<GoogleTaskListMappingDto>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct AccountVaultTransitionDto {
    pub needs_local_merge_choice: bool,
    pub switched_immediately: bool,
    pub account_label: String,
    pub provider: MobileCloudProvider,
    pub local_tasks_count: u32,
    pub local_projects_count: u32,
    pub local_habits_count: u32,
    pub local_focus_count: u32,
}
