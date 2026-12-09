//! Shared workspace registration and conflict-aware update operations.
use crate::domain::repository::Repository;
use crate::error::AppError;
use crate::state::AppState;
use std::path::{Component, Path, PathBuf};

pub(crate) async fn register_repository_for_state(
    state: &AppState,
    name: String,
    local_path: String,
    remote_url: String,
    default_branch: String,
) -> Result<Repository, AppError> {
    let local_path = normalize_repository_path(&local_path)?;
    let mut transaction = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let all: Vec<Repository> = sqlx::query_as("SELECT id,name,local_path,remote_url,default_branch,auth_profile,created_at,updated_at FROM repositories")
        .fetch_all(&mut *transaction).await?;
    if let Some(existing) = all.into_iter().find(|entry| {
        normalize_repository_path(&entry.local_path).ok().as_deref() == Some(local_path.as_str())
    }) {
        transaction.commit().await?;
        return Ok(existing);
    }
    let id = uuid::Uuid::new_v4().to_string();
    let repository = sqlx::query_as::<_, Repository>("INSERT INTO repositories (id,name,local_path,remote_url,default_branch) VALUES (?,?,?,?,?) RETURNING id,name,local_path,remote_url,default_branch,auth_profile,created_at,updated_at")
        .bind(id).bind(&name).bind(&local_path).bind(&remote_url).bind(&default_branch)
        .fetch_one(&mut *transaction).await?;
    transaction.commit().await?;
    Ok(repository)
}

pub(crate) fn normalize_repository_path(raw: &str) -> Result<String, AppError> {
    let path = Path::new(raw.trim());
    if !path.is_absolute() {
        return Err(AppError::Validation(
            "workspace path must be absolute".into(),
        ));
    }
    let normalized = std::fs::canonicalize(path).unwrap_or_else(|_| {
        path.components()
            .fold(PathBuf::new(), |mut output, component| {
                match component {
                    Component::ParentDir => {
                        output.pop();
                    }
                    Component::CurDir => {}
                    other => output.push(other.as_os_str()),
                }
                output
            })
    });
    normalized
        .into_os_string()
        .into_string()
        .map_err(|_| AppError::Validation("workspace path must be valid UTF-8".into()))
}

/// Update the workspace and inherited work-item branches under one write lock.
pub(crate) async fn update_repository_for_state(
    state: &AppState,
    id: String,
    name: String,
    local_path: String,
    remote_url: String,
    default_branch: String,
    expected: Option<Repository>,
) -> Result<Option<Repository>, AppError> {
    let trimmed_name = name.trim();
    let trimmed_path = local_path.trim();
    let trimmed_branch = default_branch.trim();
    if trimmed_name.is_empty() {
        return Err(AppError::Validation("Workspace name is required".into()));
    }
    if trimmed_path.is_empty() {
        return Err(AppError::Validation("Local path is required".into()));
    }
    if trimmed_branch.is_empty() {
        return Err(AppError::Validation("Default branch is required".into()));
    }
    let normalized_path = normalize_repository_path(trimmed_path)?;
    let mut transaction = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let all: Vec<Repository> = sqlx::query_as("SELECT id,name,local_path,remote_url,default_branch,auth_profile,created_at,updated_at FROM repositories")
        .fetch_all(&mut *transaction).await?;
    let Some(existing) = all.iter().find(|row| row.id == id) else {
        return Ok(None);
    };
    if expected.as_ref().is_some_and(|snapshot| {
        snapshot.id != existing.id
            || snapshot.name != existing.name
            || snapshot.local_path != existing.local_path
            || snapshot.remote_url != existing.remote_url
            || snapshot.default_branch != existing.default_branch
    }) {
        return Ok(None);
    }
    if all.iter().any(|other| {
        other.id != id
            && normalize_repository_path(&other.local_path).ok().as_deref()
                == Some(normalized_path.as_str())
    }) {
        return Err(AppError::Validation(
            "Another workspace is already registered for this local path".into(),
        ));
    }
    if existing.local_path != normalized_path
        || existing.default_branch != trimmed_branch
        || existing.remote_url != remote_url.trim()
    {
        let active: i64 = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM work_items w WHERE (w.active_repo_id=? OR w.repo_override_id=? OR EXISTS (SELECT 1 FROM repository_attachments a WHERE a.repository_id=? AND a.is_default=1 AND ((a.scope_type='product' AND a.scope_id=w.product_id) OR (a.scope_type='product_area' AND a.scope_id=w.product_area_id)))) AND (EXISTS (SELECT 1 FROM workflow_runs r WHERE r.work_item_id=w.id AND r.status IN ('running','paused') AND r.current_stage NOT IN ('done','failed','cancelled')) OR EXISTS (SELECT 1 FROM external_cli_runs c WHERE c.work_item_id=w.id AND c.status='running')))")
            .bind(&id).bind(&id).bind(&id).fetch_one(&mut *transaction).await?;
        if active != 0 {
            return Err(AppError::Validation(
                "Workspace is used by an active workflow or CLI run".into(),
            ));
        }
    }
    let repository: Repository = sqlx::query_as("UPDATE repositories SET name=?,local_path=?,remote_url=?,default_branch=?,updated_at=datetime('now') WHERE id=? RETURNING id,name,local_path,remote_url,default_branch,auth_profile,created_at,updated_at")
        .bind(trimmed_name).bind(&normalized_path).bind(remote_url.trim()).bind(trimmed_branch).bind(&id)
        .fetch_one(&mut *transaction).await?;
    if existing.default_branch != repository.default_branch {
        sqlx::query("UPDATE work_items SET branch_name=?,updated_at=datetime('now') WHERE active_repo_id=? AND (branch_name IS NULL OR branch_name=?)")
            .bind(&repository.default_branch).bind(&repository.id).bind(&existing.default_branch)
            .execute(&mut *transaction).await?;
    }
    transaction.commit().await?;
    Ok(Some(repository))
}
