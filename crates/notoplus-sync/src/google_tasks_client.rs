use crate::drive_client::AccessTokenSource;
use crate::error::{SyncError, SyncResult};
use crate::http_retry::{
    AuthedBody, DEFAULT_BACKOFF_DELAYS_MS, HTTP_TIMEOUT_SECS, send_authed_with_retry,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use url::Url;

const DEFAULT_TASKS_API_BASE: &str = "https://tasks.googleapis.com/tasks/v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleTasksEndpoints {
    pub api_base: String,
}

impl Default for GoogleTasksEndpoints {
    fn default() -> Self {
        Self {
            api_base: DEFAULT_TASKS_API_BASE.to_string(),
        }
    }
}

impl GoogleTasksEndpoints {
    #[must_use]
    pub fn from_mock_origin(origin: &str) -> Self {
        let trimmed = origin.trim_end_matches('/');
        Self {
            api_base: format!("{trimmed}/tasks/v1"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTaskListResource {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTaskResource {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default = "default_needs_action")]
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
}

fn default_needs_action() -> String {
    "needsAction".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GoogleTaskMutationPayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed: Option<Option<String>>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleListTasksOptions {
    pub show_completed: bool,
    pub show_hidden: bool,
    pub show_deleted: bool,
    pub updated_min_ms: Option<i64>,
}

#[async_trait::async_trait]
pub trait GoogleTasksApi: Send + Sync {
    async fn list_task_lists(&self) -> SyncResult<Vec<GoogleTaskListResource>>;

    async fn list_tasks(
        &self,
        task_list_id: &str,
        options: GoogleListTasksOptions,
    ) -> SyncResult<Vec<GoogleTaskResource>>;

    async fn insert_task(
        &self,
        task_list_id: &str,
        payload: &GoogleTaskMutationPayload,
        parent_google_task_id: Option<&str>,
    ) -> SyncResult<GoogleTaskResource>;

    async fn patch_task(
        &self,
        task_list_id: &str,
        google_task_id: &str,
        payload: &GoogleTaskMutationPayload,
    ) -> SyncResult<GoogleTaskResource>;

    async fn move_task(
        &self,
        task_list_id: &str,
        google_task_id: &str,
        parent_google_task_id: Option<&str>,
    ) -> SyncResult<GoogleTaskResource>;

    async fn delete_task(&self, task_list_id: &str, google_task_id: &str) -> SyncResult<()>;
}

#[derive(Deserialize)]
struct TaskListsPage {
    #[serde(default)]
    items: Vec<GoogleTaskListResource>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct TasksPage {
    #[serde(default)]
    items: Vec<GoogleTaskResource>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
}

fn append_tasks_path(base: &str, segments: &[&str]) -> SyncResult<Url> {
    let mut url = Url::parse(base)?;
    {
        let mut path = url
            .path_segments_mut()
            .map_err(|()| SyncError::InvalidPayload {
                context: "google tasks endpoint url",
                detail: "base URL cannot be a base".to_string(),
            })?;
        for seg in segments {
            path.push(seg);
        }
    }
    Ok(url)
}

pub struct GoogleTasksHttpClient {
    http: reqwest::Client,
    endpoints: GoogleTasksEndpoints,
    token_source: Arc<dyn AccessTokenSource>,
    retry_delays_ms: [u64; 2],
}

impl GoogleTasksHttpClient {
    /// Creates an authenticated HTTP client for the Google Tasks v1 REST API.
    ///
    /// # Errors
    /// Returns `SyncError::Http` if HTTP client initialization fails.
    pub fn new(
        endpoints: GoogleTasksEndpoints,
        token_source: Arc<dyn AccessTokenSource>,
    ) -> SyncResult<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(HTTP_TIMEOUT_SECS))
            .build()?;
        Ok(Self {
            http,
            endpoints,
            token_source,
            retry_delays_ms: DEFAULT_BACKOFF_DELAYS_MS,
        })
    }

    /// Overrides the transient HTTP `429`/`503` exponential backoff delays (useful in fast tests).
    #[must_use]
    pub const fn with_retry_delays(mut self, delays_ms: [u64; 2]) -> Self {
        self.retry_delays_ms = delays_ms;
        self
    }

    async fn send_authed(
        &self,
        method: Method,
        url: &str,
        json_body: Option<serde_json::Value>,
    ) -> SyncResult<reqwest::Response> {
        let body_arg = match json_body.as_ref() {
            Some(json) => AuthedBody::Json(json),
            None => AuthedBody::None,
        };
        match send_authed_with_retry(
            &self.http,
            self.token_source.as_ref(),
            &self.retry_delays_ms,
            method,
            url,
            body_arg,
        )
        .await
        {
            Ok(res) => Ok(res),
            Err(SyncError::HttpStatus {
                status: 403,
                ref detail,
            }) if detail.to_ascii_lowercase().contains("insufficient")
                || detail.to_ascii_lowercase().contains("scope") =>
            {
                Err(SyncError::GoogleTasksScopeRequired)
            }
            Err(err) => Err(err),
        }
    }
}

#[async_trait::async_trait]
impl GoogleTasksApi for GoogleTasksHttpClient {
    async fn list_task_lists(&self) -> SyncResult<Vec<GoogleTaskListResource>> {
        let mut all = Vec::new();
        let mut page_token: Option<String> = None;
        loop {
            let mut url = Url::parse(&format!("{}/users/@me/lists", self.endpoints.api_base))?;
            url.query_pairs_mut().append_pair("maxResults", "100");
            if let Some(tok) = page_token.as_deref() {
                url.query_pairs_mut().append_pair("pageToken", tok);
            }
            let res = self.send_authed(Method::GET, url.as_str(), None).await?;
            let page: TaskListsPage = res.json().await?;
            all.extend(page.items);
            page_token = page.next_page_token.filter(|s| !s.is_empty());
            if page_token.is_none() {
                break;
            }
        }
        Ok(all)
    }

    async fn list_tasks(
        &self,
        task_list_id: &str,
        options: GoogleListTasksOptions,
    ) -> SyncResult<Vec<GoogleTaskResource>> {
        let mut all = Vec::new();
        let mut page_token: Option<String> = None;
        let updated_min_iso = options
            .updated_min_ms
            .and_then(chrono::DateTime::from_timestamp_millis)
            .map(|dt| dt.to_rfc3339());

        loop {
            let mut url =
                append_tasks_path(&self.endpoints.api_base, &["lists", task_list_id, "tasks"])?;
            {
                let mut q = url.query_pairs_mut();
                q.append_pair("maxResults", "100");
                q.append_pair(
                    "showCompleted",
                    if options.show_completed {
                        "true"
                    } else {
                        "false"
                    },
                );
                q.append_pair(
                    "showHidden",
                    if options.show_hidden { "true" } else { "false" },
                );
                q.append_pair(
                    "showDeleted",
                    if options.show_deleted {
                        "true"
                    } else {
                        "false"
                    },
                );
                if let Some(iso) = updated_min_iso.as_deref() {
                    q.append_pair("updatedMin", iso);
                }
                if let Some(tok) = page_token.as_deref() {
                    q.append_pair("pageToken", tok);
                }
            }
            let res = self.send_authed(Method::GET, url.as_str(), None).await?;
            let page: TasksPage = res.json().await?;
            all.extend(page.items);
            page_token = page.next_page_token.filter(|s| !s.is_empty());
            if page_token.is_none() {
                break;
            }
        }
        Ok(all)
    }

    async fn insert_task(
        &self,
        task_list_id: &str,
        payload: &GoogleTaskMutationPayload,
        parent_google_task_id: Option<&str>,
    ) -> SyncResult<GoogleTaskResource> {
        let mut url =
            append_tasks_path(&self.endpoints.api_base, &["lists", task_list_id, "tasks"])?;
        if let Some(parent) = parent_google_task_id.filter(|p| !p.trim().is_empty()) {
            url.query_pairs_mut().append_pair("parent", parent);
        }
        let body = serde_json::to_value(payload).map_err(|source| SyncError::Json {
            context: "google task insert payload",
            source,
        })?;
        let res = self
            .send_authed(Method::POST, url.as_str(), Some(body))
            .await?;
        res.json().await.map_err(Into::into)
    }

    async fn patch_task(
        &self,
        task_list_id: &str,
        google_task_id: &str,
        payload: &GoogleTaskMutationPayload,
    ) -> SyncResult<GoogleTaskResource> {
        let url = append_tasks_path(
            &self.endpoints.api_base,
            &["lists", task_list_id, "tasks", google_task_id],
        )?;
        let body = serde_json::to_value(payload).map_err(|source| SyncError::Json {
            context: "google task patch payload",
            source,
        })?;
        let res = self
            .send_authed(Method::PATCH, url.as_str(), Some(body))
            .await?;
        res.json().await.map_err(Into::into)
    }

    async fn move_task(
        &self,
        task_list_id: &str,
        google_task_id: &str,
        parent_google_task_id: Option<&str>,
    ) -> SyncResult<GoogleTaskResource> {
        let mut url = append_tasks_path(
            &self.endpoints.api_base,
            &["lists", task_list_id, "tasks", google_task_id, "move"],
        )?;
        if let Some(parent) = parent_google_task_id.filter(|p| !p.trim().is_empty()) {
            url.query_pairs_mut().append_pair("parent", parent);
        }
        let res = self
            .send_authed(Method::POST, url.as_str(), Some(serde_json::json!({})))
            .await?;
        res.json().await.map_err(Into::into)
    }

    async fn delete_task(&self, task_list_id: &str, google_task_id: &str) -> SyncResult<()> {
        let url = append_tasks_path(
            &self.endpoints.api_base,
            &["lists", task_list_id, "tasks", google_task_id],
        )?;
        match self.send_authed(Method::DELETE, url.as_str(), None).await {
            Ok(_)
            | Err(SyncError::HttpStatus {
                status: 404 | 410, ..
            }) => Ok(()),
            Err(err) => Err(err),
        }
    }
}
