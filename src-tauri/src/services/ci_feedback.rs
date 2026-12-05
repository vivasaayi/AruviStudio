//! Shared CI feedback storage and verified-run checks.
use crate::services::ci_transport::request;
use crate::state::AppState;
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct CiFeedback {
    pub id: String,
    pub ci_run_id: i64,
    pub commit_sha: String,
    pub product_id: Option<String>,
    pub work_item_id: Option<String>,
    pub verdict: String,
    pub notes: String,
    pub created_at: String,
}

pub(crate) async fn insert_ci_feedback(
    state: &AppState,
    ci_run_id: i64,
    commit_sha: String,
    product_id: Option<String>,
    work_item_id: Option<String>,
    verdict: String,
    notes: String,
) -> Result<CiFeedback, String> {
    if !["works", "needs_changes", "blocked"].contains(&verdict.as_str()) {
        return Err("invalid feedback verdict".into());
    }
    if notes.len() > 20_000 {
        return Err("feedback must be 20,000 characters or fewer".into());
    }
    sqlx::query_as("INSERT INTO ci_feedback(id,ci_run_id,commit_sha,product_id,work_item_id,verdict,notes) VALUES(?,?,?,?,?,?,?) RETURNING id,ci_run_id,commit_sha,product_id,work_item_id,verdict,notes,created_at")
        .bind(Uuid::new_v4().to_string()).bind(ci_run_id).bind(commit_sha).bind(product_id).bind(work_item_id).bind(verdict).bind(notes)
        .fetch_one(&state.db).await.map_err(|e| e.to_string())
}

pub(crate) async fn list_feedback(
    state: &AppState,
    ci_run_id: i64,
) -> Result<Vec<CiFeedback>, String> {
    sqlx::query_as("SELECT id,ci_run_id,commit_sha,product_id,work_item_id,verdict,notes,created_at FROM ci_feedback WHERE ci_run_id=? ORDER BY created_at DESC")
        .bind(ci_run_id).fetch_all(&state.db).await.map_err(|e| e.to_string())
}

pub(crate) async fn record_verified_feedback(
    state: &AppState,
    id: i64,
    verdict: String,
    notes: String,
) -> Result<CiFeedback, String> {
    if id <= 0 {
        return Err("invalid CI run ID".into());
    }
    let run = tokio::task::spawn_blocking(move || request(json!({"method":"run","id":id})))
        .await
        .map_err(|e| e.to_string())??;
    if run.get("id").and_then(Value::as_i64) != Some(id)
        || run.get("status").and_then(Value::as_str) != Some("passed")
    {
        return Err("feedback requires a passed CI run".into());
    }
    let commit = run
        .get("commit")
        .and_then(Value::as_str)
        .filter(|s| matches!(s.len(), 40 | 64) && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("CI run has no valid commit SHA")?;
    insert_ci_feedback(state, id, commit.to_owned(), None, None, verdict, notes).await
}
