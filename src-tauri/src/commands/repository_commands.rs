use crate::domain::repository::{Repository, RepositoryAttachment, RepositoryTreeNode};
use crate::error::AppError;
use crate::persistence::repository_repo;
use crate::services::repo_service;
use crate::services::repo_service::lock_repository_root;
use crate::services::workspace_registry::{
    register_repository_for_state, update_repository_for_state,
};
use crate::state::AppState;
use std::process::Command;
use tauri::State;

pub(crate) mod exports;
pub mod workspace;

#[tauri::command]
pub async fn register_repository(
    state: State<'_, AppState>,
    name: String,
    local_path: String,
    remote_url: String,
    default_branch: String,
) -> Result<Repository, AppError> {
    register_repository_for_state(&state, name, local_path, remote_url, default_branch).await
}

#[tauri::command]
pub async fn update_repository(
    state: State<'_, AppState>,
    id: String,
    name: String,
    local_path: String,
    remote_url: String,
    default_branch: String,
) -> Result<Repository, AppError> {
    update_repository_for_state(
        &state,
        id,
        name,
        local_path,
        remote_url,
        default_branch,
        None,
    )
    .await?
    .ok_or_else(|| AppError::Validation("Workspace changed or was removed".into()))
}

#[tauri::command]
pub async fn list_repositories(state: State<'_, AppState>) -> Result<Vec<Repository>, AppError> {
    repository_repo::list_repositories(&state.db).await
}

#[tauri::command]
pub async fn delete_repository(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    repository_repo::delete_repository(&state.db, &id).await
}

#[tauri::command]
pub async fn attach_repository(
    state: State<'_, AppState>,
    scope_type: String,
    scope_id: String,
    repository_id: String,
    is_default: bool,
) -> Result<(), AppError> {
    validate_attachment_scope(&scope_type, &scope_id)?;
    let id = uuid::Uuid::new_v4().to_string();
    repository_repo::attach_repository(
        &state.db,
        &id,
        &scope_type,
        &scope_id,
        &repository_id,
        is_default,
    )
    .await
}

fn validate_attachment_scope(scope_type: &str, scope_id: &str) -> Result<(), AppError> {
    if !matches!(scope_type, "product" | "product_area") {
        return Err(AppError::Validation(
            "workspace scope must be product or product_area".into(),
        ));
    }
    if scope_id.trim().is_empty() {
        return Err(AppError::Validation(
            "workspace scope ID is required".into(),
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn list_repository_attachments(
    state: State<'_, AppState>,
    scope_type: String,
    scope_id: String,
) -> Result<Vec<RepositoryAttachment>, AppError> {
    validate_attachment_scope(&scope_type, &scope_id)?;
    repository_repo::list_repository_attachments(&state.db, &scope_type, &scope_id).await
}

#[tauri::command]
pub async fn list_all_repository_attachments(
    state: State<'_, AppState>,
) -> Result<Vec<RepositoryAttachment>, AppError> {
    repository_repo::list_all_repository_attachments(&state.db).await
}

#[tauri::command]
pub async fn detach_repository(
    state: State<'_, AppState>,
    scope_type: String,
    scope_id: String,
    repository_id: String,
) -> Result<(), AppError> {
    validate_attachment_scope(&scope_type, &scope_id)?;
    repository_repo::detach_repository(&state.db, &scope_type, &scope_id, &repository_id).await
}

#[tauri::command]
pub async fn resolve_repository_for_work_item(
    state: State<'_, AppState>,
    work_item_id: String,
) -> Result<Option<Repository>, AppError> {
    repository_repo::resolve_repository_for_work_item(&state.db, &work_item_id).await
}

#[tauri::command]
pub async fn resolve_repository_for_scope(
    state: State<'_, AppState>,
    product_id: Option<String>,
    product_area_id: Option<String>,
) -> Result<Option<Repository>, AppError> {
    repository_repo::resolve_repository_for_scope(
        &state.db,
        product_id.as_deref(),
        product_area_id.as_deref(),
    )
    .await
}

#[tauri::command]
pub async fn browse_for_repository_path() -> Result<Option<String>, AppError> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(r#"POSIX path of (choose folder with prompt "Select repository folder")"#)
        .output()
        .map_err(|error| AppError::Validation(format!("Failed to open folder picker: {error}")))?;

    if !output.status.success() {
        return Ok(None);
    }

    let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if selected.is_empty() {
        Ok(None)
    } else {
        Ok(Some(selected))
    }
}

#[tauri::command]
pub async fn reveal_in_finder(path: String) -> Result<(), AppError> {
    let status = Command::new("open")
        .arg("-R")
        .arg(&path)
        .status()
        .map_err(|error| {
            AppError::Validation(format!("Failed to reveal path in Finder: {error}"))
        })?;

    if status.success() {
        Ok(())
    } else {
        Err(AppError::Validation(
            "Finder could not reveal the requested path".to_string(),
        ))
    }
}

#[tauri::command]
pub async fn list_repository_tree(
    state: State<'_, AppState>,
    repository_id: String,
    include_hidden: Option<bool>,
    max_depth: Option<i64>,
) -> Result<Vec<RepositoryTreeNode>, AppError> {
    let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
    let depth = max_depth.map(|value| value.clamp(1, 32) as usize);
    repo_service::list_repository_tree(
        &repository.local_path,
        include_hidden.unwrap_or(false),
        depth,
    )
}

#[derive(serde::Serialize)]
pub struct RepositoryFileSnapshot {
    pub content: String,
    pub workspace_root: String,
}

#[tauri::command]
pub async fn get_repository_root_snapshot(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<String, AppError> {
    let (transaction, root) = lock_repository_root(&state, &repository_id, None).await?;
    transaction.commit().await?;
    Ok(root)
}

#[tauri::command]
pub async fn read_repository_file_snapshot(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    expected_root: Option<String>,
) -> Result<RepositoryFileSnapshot, AppError> {
    let (transaction, root) =
        lock_repository_root(&state, &repository_id, expected_root.as_deref()).await?;
    let content = repo_service::read_repository_file(&root, &relative_path)?;
    transaction.commit().await?;
    Ok(RepositoryFileSnapshot {
        content,
        workspace_root: root,
    })
}

#[tauri::command]
pub async fn write_repository_file_guarded(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    expected_root: String,
    expected_content: String,
    content: String,
) -> Result<(), AppError> {
    let (transaction, root) =
        lock_repository_root(&state, &repository_id, Some(&expected_root)).await?;
    let current = repo_service::read_repository_file(&root, &relative_path)?;
    if current != expected_content {
        return Err(AppError::Validation(
            "File changed since it was opened. Copy or discard your edits, then reopen the file."
                .into(),
        ));
    }
    repo_service::write_repository_file(&root, &relative_path, &content)?;
    transaction.commit().await?;
    Ok(())
}

#[tauri::command]
pub async fn read_repository_file(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
) -> Result<String, AppError> {
    let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
    repo_service::read_repository_file(&repository.local_path, &relative_path)
}

#[tauri::command]
pub async fn write_repository_file(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    content: String,
) -> Result<(), AppError> {
    let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
    repo_service::write_repository_file(&repository.local_path, &relative_path, &content)
}

#[tauri::command]
pub async fn get_repository_file_sha256(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
) -> Result<String, AppError> {
    let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
    repo_service::get_repository_file_sha256(&repository.local_path, &relative_path)
}

#[tauri::command]
pub async fn apply_repository_patch(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    patch: String,
    base_sha256: Option<String>,
) -> Result<String, AppError> {
    let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
    repo_service::apply_repository_patch(
        &repository.local_path,
        &relative_path,
        &patch,
        base_sha256.as_deref(),
    )
}

#[tauri::command]
pub async fn matching_repository_files(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    open_paths: Vec<String>,
    open_repository_id: Option<String>,
    expected_root: Option<String>,
    open_expected_root: Option<String>,
) -> Result<Vec<String>, AppError> {
    let (mut transaction, root) =
        lock_repository_root(&state, &repository_id, expected_root.as_deref()).await?;
    let open_root = match open_repository_id {
        Some(id) if id != repository_id => {
            sqlx::query_scalar::<_, String>("SELECT local_path FROM repositories WHERE id=?")
                .bind(id)
                .fetch_optional(&mut *transaction)
                .await?
                .ok_or_else(|| AppError::NotFound("Workspace not found".into()))?
        }
        _ => root.clone(),
    };
    if open_expected_root
        .as_deref()
        .is_some_and(|expected| expected != open_root)
    {
        return Err(AppError::Validation(
            "An open file's workspace path changed. Reopen the workspace before applying a patch"
                .into(),
        ));
    }
    let matches = crate::services::repo_file_service::matching_repository_files(
        &root,
        &relative_path,
        &open_root,
        &open_paths,
    )?;
    transaction.commit().await?;
    Ok(matches)
}

#[tauri::command]
pub async fn preview_repository_patch(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    patch: String,
    base_sha256: Option<String>,
) -> Result<crate::services::repo_file_service::RepositoryPatchPreview, AppError> {
    let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
    repo_service::preview_repository_patch(
        &repository.local_path,
        &relative_path,
        &patch,
        base_sha256.as_deref(),
    )
}

#[derive(serde::Serialize)]
pub struct RepositoryPatchSnapshot {
    #[serde(flatten)]
    pub preview: crate::services::repo_file_service::RepositoryPatchPreview,
    pub workspace_root: String,
}

#[tauri::command]
pub async fn preview_repository_patch_snapshot(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    patch: String,
    base_sha256: Option<String>,
    expected_root: Option<String>,
) -> Result<RepositoryPatchSnapshot, AppError> {
    let (transaction, root) =
        lock_repository_root(&state, &repository_id, expected_root.as_deref()).await?;
    let preview = repo_service::preview_repository_patch(
        &root,
        &relative_path,
        &patch,
        base_sha256.as_deref(),
    )?;
    transaction.commit().await?;
    Ok(RepositoryPatchSnapshot {
        preview,
        workspace_root: root,
    })
}

#[tauri::command]
pub async fn apply_reviewed_repository_patch(
    state: State<'_, AppState>,
    repository_id: String,
    relative_path: String,
    patch: String,
    base_sha256: String,
    expected_exists: bool,
    expected_root: Option<String>,
) -> Result<String, AppError> {
    let (transaction, root) =
        lock_repository_root(&state, &repository_id, expected_root.as_deref()).await?;
    let result = repo_service::apply_reviewed_repository_patch(
        &root,
        &relative_path,
        &patch,
        &base_sha256,
        expected_exists,
    )?;
    transaction.commit().await?;
    Ok(result)
}

#[cfg(test)]
mod tests;
