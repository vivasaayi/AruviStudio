//! Narrow bridge to Aruvici's private local CI socket.
//!
//! The UI may inspect and queue approved build targets. Production approval,
//! deployment, and arbitrary command execution deliberately remain unavailable.
use crate::services::ci_feedback::{insert_ci_feedback, list_feedback, CiFeedback};
use crate::services::ci_repository::{
    list_repository_branches, list_repository_commits, resolve_ci_revision, CiGitBranch,
    CiGitCommit,
};
use crate::services::ci_targets::{
    delete_target_binding, list_target_bindings, queue_target, queue_target_reference,
    save_target_binding, validate_target_binding, CiTargetBinding, SaveCiTargetBinding,
};
use crate::services::ci_transport::request;
use crate::state::AppState;
use directories::BaseDirs;
use serde_json::{json, Value};
use std::{fs, process::Command};
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub async fn list_ci_repository_branches(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<Vec<CiGitBranch>, String> {
    list_repository_branches(&state, &repository_id).await
}

#[tauri::command]
pub async fn list_ci_repository_commits(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<Vec<CiGitCommit>, String> {
    list_repository_commits(&state, &repository_id).await
}

#[tauri::command]
pub fn get_local_ci_status() -> Result<Value, String> {
    request(json!({"method":"health"}))
}

#[tauri::command]
pub fn list_local_ci_targets() -> Result<Value, String> {
    request(json!({"method":"targets"}))
}

#[tauri::command]
pub fn list_local_ci_runs() -> Result<Value, String> {
    request(json!({"method":"runs"}))
}

#[tauri::command]
pub fn get_local_ci_run(id: i64) -> Result<Value, String> {
    request(json!({"method":"run","id":id}))
}

#[tauri::command]
pub fn cancel_local_ci_run(id: i64) -> Result<Value, String> {
    request(json!({"method":"cancel","id":id}))
}

#[tauri::command]
pub fn retry_local_ci_run(id: i64) -> Result<Value, String> {
    request(json!({
        "method":"retry",
        "id":id,
        "key":format!("studio-retry-{id}-{}", Uuid::new_v4()),
    }))
}

#[tauri::command]
pub fn get_local_ci_log(id: i64, stage: String, offset: Option<u64>) -> Result<Value, String> {
    request(json!({"method":"logs","id":id,"stage":stage,"offset":offset.unwrap_or(0)}))
}

#[tauri::command]
pub fn get_ci_promotion_readiness(artifact_id: i64) -> Result<Value, String> {
    request(json!({"method":"promotion_readiness","id":artifact_id}))
}

/// Reveal only a manager-recorded artifact selected by numeric ID. The UI
/// cannot supply a filesystem path through this command.
#[tauri::command]
pub fn reveal_ci_artifact(artifact_id: i64) -> Result<(), String> {
    // Promotion readiness validates run ownership, path confinement, size and
    // hash for every artifact kind before Finder receives the stored path.
    let artifact = request(json!({"method":"promotion_readiness","id":artifact_id}))?;
    let path = artifact["path"]
        .as_str()
        .ok_or("Aruvici returned an artifact without a path")?;
    let path =
        fs::canonicalize(path).map_err(|error| format!("artifact is unavailable: {error}"))?;
    if !path.is_file() {
        return Err("artifact is not a regular file".into());
    }
    let status = Command::new("/usr/bin/open")
        .arg("-R")
        .arg(&path)
        .status()
        .map_err(|error| format!("reveal artifact in Finder: {error}"))?;
    if !status.success() {
        return Err("Finder could not reveal the artifact".into());
    }
    Ok(())
}

#[tauri::command]
pub fn queue_local_preview(commit: String, product_id: Option<String>) -> Result<Value, String> {
    queue_target(
        "aruvi-studio-preview",
        commit,
        product_id,
        "aruvi-studio-ui",
    )
}

/// Queue a Preview build from a product's registered repository. A branch is
/// resolved here, immediately before dispatch, so Aruvici always receives an
/// immutable SHA rather than a moving branch name.
#[tauri::command]
pub async fn queue_local_preview_reference(
    state: State<'_, AppState>,
    repository_id: String,
    branch: Option<String>,
    commit: Option<String>,
    product_id: Option<String>,
) -> Result<Value, String> {
    let revision = resolve_ci_revision(&state, &repository_id, branch, commit).await?;
    if let Some(product_id) = product_id.as_deref() {
        validate_target_binding(&state, product_id, &repository_id, "aruvi-studio-preview").await?;
    }
    queue_target(
        "aruvi-studio-preview",
        revision,
        product_id,
        "aruvi-studio-ui",
    )
}

/// Queue any explicitly approved target from a product's registered
/// repository. The target/repository binding and Aruvici's target metadata are
/// checked immediately before dispatch; branch names are resolved to immutable
/// Git SHAs in the registered checkout.
#[tauri::command]
pub async fn queue_local_target_reference(
    state: State<'_, AppState>,
    target_id: String,
    repository_id: String,
    branch: Option<String>,
    commit: Option<String>,
    product_id: String,
) -> Result<Value, String> {
    queue_target_reference(&state, target_id, repository_id, branch, commit, product_id).await
}

#[tauri::command]
pub fn queue_local_release(
    target: String,
    commit: String,
    product_id: Option<String>,
) -> Result<Value, String> {
    if !["aruvi-studio", "aruvi-studio-intel"].contains(&target.as_str()) {
        return Err(
            "only the registered ARM64 and Intel AruviStudio release targets may be queued here"
                .into(),
        );
    }
    queue_target(&target, commit, product_id, "aruvi-studio-release-ui")
}

/// Queue an artifact-only production build from a selected local branch or
/// historic commit. This command intentionally cannot install or promote it.
#[tauri::command]
pub async fn queue_local_release_reference(
    state: State<'_, AppState>,
    target: String,
    repository_id: String,
    branch: Option<String>,
    commit: Option<String>,
    product_id: Option<String>,
) -> Result<Value, String> {
    if !["aruvi-studio", "aruvi-studio-intel"].contains(&target.as_str()) {
        return Err(
            "only the registered ARM64 and Intel AruviStudio release targets may be queued here"
                .into(),
        );
    }
    let revision = resolve_ci_revision(&state, &repository_id, branch, commit).await?;
    queue_target(&target, revision, product_id, "aruvi-studio-release-ui")
}

#[tauri::command]
pub fn open_local_preview() -> Result<(), String> {
    let base = BaseDirs::new().ok_or("cannot determine user data directory")?;
    let app = base
        .data_dir()
        .join("aruvici/previews/aruvi-studio-preview/current/AruviStudio Preview.app");
    if !app.is_dir() {
        return Err("No Preview candidate is installed yet".into());
    }
    Command::new("/usr/bin/open")
        .arg(&app)
        .spawn()
        .map_err(|e| format!("open Preview: {e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn list_ci_target_bindings(
    state: State<'_, AppState>,
) -> Result<Vec<CiTargetBinding>, String> {
    list_target_bindings(&state).await
}

#[tauri::command]
pub async fn save_ci_target_binding(
    state: State<'_, AppState>,
    request: SaveCiTargetBinding,
) -> Result<CiTargetBinding, String> {
    save_target_binding(&state, request).await
}

#[tauri::command]
pub async fn delete_ci_target_binding(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    delete_target_binding(&state, id).await
}

#[tauri::command]
pub async fn create_ci_feedback(
    state: State<'_, AppState>,
    ci_run_id: i64,
    commit_sha: String,
    product_id: Option<String>,
    work_item_id: Option<String>,
    verdict: String,
    notes: String,
) -> Result<CiFeedback, String> {
    insert_ci_feedback(
        &state,
        ci_run_id,
        commit_sha,
        product_id,
        work_item_id,
        verdict,
        notes,
    )
    .await
}

#[tauri::command]
pub async fn list_ci_feedback(
    state: State<'_, AppState>,
    ci_run_id: i64,
) -> Result<Vec<CiFeedback>, String> {
    list_feedback(&state, ci_run_id).await
}
