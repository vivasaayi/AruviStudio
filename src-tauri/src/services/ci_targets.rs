//! CI target bindings and guarded queueing shared by desktop, web and MCP.
use crate::services::ci_repository::{registered_repository_path, resolve_ci_revision};
use crate::services::ci_transport::request;
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::FromRow;
use std::{
    fs,
    path::{Component, Path, PathBuf},
};
use uuid::Uuid;

#[cfg(test)]
mod socket_tests {
    use super::*;

    #[test]
    fn explicit_repository_mapping_confines_paths_and_rejects_escapes() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path().join("shared");
        let repo = root.join("project");
        let outside = temporary.path().join("outside");
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("escape")).unwrap();
        let host = Path::new("/host/repos");
        let registered = repo.to_str().unwrap();
        assert!(
            repository_paths_match(registered, "/host/repos/project", Some((host, &root))).unwrap()
        );
        assert!(!repository_paths_match(
            outside.to_str().unwrap(),
            "/host/repos/project",
            Some((host, &root))
        )
        .is_ok());
        assert!(repository_paths_match(
            registered,
            "/host/repos-other/project",
            Some((host, &root))
        )
        .is_err());
        assert!(
            repository_paths_match(registered, "/host/repos/../outside", Some((host, &root)))
                .is_err()
        );
        assert!(
            repository_paths_match(registered, "/host/repos/escape", Some((host, &root))).is_err()
        );
        assert!(repository_paths_match(
            registered,
            "/host/repos/project",
            Some((Path::new("/"), &root))
        )
        .is_err());
        assert!(repository_paths_match(registered, registered, None).unwrap());
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct CiTargetBinding {
    pub id: String,
    pub product_id: String,
    pub repository_id: String,
    pub target_id: String,
    pub auto_preview: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct SaveCiTargetBinding {
    pub product_id: String,
    pub repository_id: String,
    pub target_id: String,
    pub auto_preview: bool,
}

#[derive(Debug, Deserialize)]
struct LocalCiTarget {
    repository: Option<String>,
    approval: Option<Value>,
    plan: Option<Value>,
}

fn normalized_repository_path(path: &str) -> Result<PathBuf, String> {
    let path = Path::new(path);
    if !path.is_absolute() {
        return Err("repository path must be absolute".into());
    }
    fs::canonicalize(path).map_err(|error| {
        format!(
            "repository path must exist and be accessible ({}): {error}",
            path.display()
        )
    })
}

fn configured_repository_mapping() -> Result<Option<(PathBuf, PathBuf)>, String> {
    let host = std::env::var_os("ARUVI_CI_HOST_REPOSITORY_ROOT").filter(|s| !s.is_empty());
    let container =
        std::env::var_os("ARUVI_CI_CONTAINER_REPOSITORY_ROOT").filter(|s| !s.is_empty());
    match (host, container) {
        (None, None) => Ok(None),
        (Some(host), Some(container)) => Ok(Some((host.into(), container.into()))),
        _ => Err("Both CI repository mapping roots must be configured".into()),
    }
}

fn clean_absolute_path(path: &Path) -> bool {
    path.is_absolute()
        && path.components().count() > 1
        && path
            .components()
            .all(|part| matches!(part, Component::RootDir | Component::Normal(_)))
}

fn repository_paths_match(
    registered: &str,
    target: &str,
    mapping: Option<(&Path, &Path)>,
) -> Result<bool, String> {
    let registered = normalized_repository_path(registered)?;
    let Some((host_root, container_root)) = mapping else {
        return Ok(registered == normalized_repository_path(target)?);
    };
    let target = Path::new(target);
    if !clean_absolute_path(host_root)
        || !clean_absolute_path(container_root)
        || !clean_absolute_path(target)
    {
        return Err(
            "CI repository mapping requires specific absolute paths without parent components"
                .into(),
        );
    }
    let relative = target
        .strip_prefix(host_root)
        .map_err(|_| "CI target is outside the configured host repository root")?;
    let root = fs::canonicalize(container_root)
        .map_err(|_| "CI container repository root is unavailable")?;
    let mapped =
        fs::canonicalize(root.join(relative)).map_err(|_| "Mapped CI repository is unavailable")?;
    if !mapped.starts_with(&root) || !registered.starts_with(&root) {
        return Err("CI repository mapping escapes its configured container root".into());
    }
    Ok(registered == mapped)
}

fn configured_paths_match(registered: &str, target: &str) -> Result<bool, String> {
    let mapping = configured_repository_mapping()?;
    repository_paths_match(
        registered,
        target,
        mapping
            .as_ref()
            .map(|(host, container)| (host.as_path(), container.as_path())),
    )
}

fn target_metadata(target_id: &str) -> Result<LocalCiTarget, String> {
    let targets = request(json!({"method":"targets"}))?;
    targets
        .as_array()
        .and_then(|items| {
            items.iter().find_map(|item| {
                (item.get("id").and_then(Value::as_str) == Some(target_id))
                    .then(|| serde_json::from_value::<LocalCiTarget>(item.clone()).ok())
                    .flatten()
            })
        })
        .ok_or_else(|| format!("CI target '{target_id}' is not registered in Aruvici"))
}

pub(crate) async fn validate_target_binding(
    state: &AppState,
    product_id: &str,
    repository_id: &str,
    target_id: &str,
) -> Result<(), String> {
    if product_id.trim().is_empty() || repository_id.trim().is_empty() {
        return Err("a product and repository are required for an approved build target".into());
    }
    let bound: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM ci_target_bindings WHERE product_id=? AND repository_id=? AND target_id=?)",
    )
    .bind(product_id)
    .bind(repository_id)
    .bind(target_id)
    .fetch_one(&state.db)
    .await
    .map_err(|error| error.to_string())?;
    if !bound {
        return Err(format!(
            "CI target '{target_id}' is not approved for this product and repository"
        ));
    }

    validate_repository_attachment(state, product_id, repository_id).await?;
    validate_target_repository(state, repository_id, target_id).await
}

async fn validate_repository_attachment(
    state: &AppState,
    product_id: &str,
    repository_id: &str,
) -> Result<(), String> {
    let attached: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM repository_attachments WHERE scope_type='product' AND scope_id=? AND repository_id=?)",
    )
    .bind(product_id)
    .bind(repository_id)
    .fetch_one(&state.db)
    .await
    .map_err(|error| error.to_string())?;
    if !attached {
        return Err("the repository must be attached to the selected product before approving or queueing a build target".into());
    }
    Ok(())
}

async fn validate_target_repository(
    state: &AppState,
    repository_id: &str,
    target_id: &str,
) -> Result<(), String> {
    let repository_path = registered_repository_path(state, repository_id).await?;
    let owned_target = target_id.to_owned();
    let target = tokio::task::spawn_blocking(move || target_metadata(&owned_target))
        .await
        .map_err(|e| e.to_string())??;
    let Some(target_path) = target.repository.as_deref() else {
        return Err(format!(
            "CI target '{target_id}' has no repository metadata"
        ));
    };
    if !configured_paths_match(&repository_path, target_path)? {
        return Err(format!(
            "CI target '{target_id}' repository does not match the registered repository path"
        ));
    }
    Ok(())
}

pub(crate) async fn queue_target_reference(
    state: &AppState,
    target_id: String,
    repository_id: String,
    branch: Option<String>,
    commit: Option<String>,
    product_id: String,
) -> Result<Value, String> {
    validate_target_binding(state, &product_id, &repository_id, &target_id).await?;
    let readiness_target = target_id.clone();
    let metadata = tokio::task::spawn_blocking(move || target_metadata(&readiness_target))
        .await
        .map_err(|error| error.to_string())??;
    let target_path = metadata
        .repository
        .as_deref()
        .ok_or("CI target has no repository metadata")?;
    if !configured_paths_match(
        &registered_repository_path(state, &repository_id).await?,
        target_path,
    )? {
        return Err("CI target repository changed before queueing".into());
    }
    if metadata
        .approval
        .as_ref()
        .and_then(|value| value.get("approved"))
        .and_then(Value::as_bool)
        != Some(true)
    {
        return Err("CI pipeline approval is required before queueing".into());
    }
    if metadata
        .plan
        .as_ref()
        .and_then(|value| value.get("issues"))
        .and_then(Value::as_array)
        .is_some_and(|issues| !issues.is_empty())
    {
        return Err("CI target has configuration issues".into());
    }
    let revision = resolve_ci_revision(state, &repository_id, branch, commit).await?;
    tokio::task::spawn_blocking(move || {
        queue_target(
            &target_id,
            revision,
            Some(product_id),
            "aruvi-studio-target-ui",
        )
    })
    .await
    .map_err(|error| error.to_string())?
}

pub(crate) fn queue_target(
    target: &str,
    commit: String,
    product_id: Option<String>,
    trigger: &str,
) -> Result<Value, String> {
    if !matches!(commit.len(), 40 | 64) || !commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("builds require a committed 40- or 64-character Git revision".into());
    }
    request(json!({
        "method":"enqueue",
        "target":target,
        "commit":commit,
        "key":format!("studio-{target}-{commit}"),
        "context":{"trigger":trigger,"product_id":product_id},
    }))
}

pub(crate) async fn list_target_bindings(state: &AppState) -> Result<Vec<CiTargetBinding>, String> {
    sqlx::query_as("SELECT id,product_id,repository_id,target_id,auto_preview,created_at,updated_at FROM ci_target_bindings ORDER BY product_id,repository_id,target_id,created_at")
        .fetch_all(&state.db).await.map_err(|e| e.to_string())
}

pub(crate) async fn save_target_binding(
    state: &AppState,
    request: SaveCiTargetBinding,
) -> Result<CiTargetBinding, String> {
    if request.target_id.is_empty()
        || !request
            .target_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
    {
        return Err("invalid CI target ID".into());
    }
    if request.auto_preview && !request.target_id.ends_with("-preview") {
        return Err("automatic delivery is restricted to Preview targets".into());
    }
    validate_repository_attachment(state, &request.product_id, &request.repository_id).await?;
    validate_target_repository(state, &request.repository_id, &request.target_id).await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query_as("INSERT INTO ci_target_bindings(id,product_id,repository_id,target_id,auto_preview) SELECT ?,?,?,?,? WHERE EXISTS(SELECT 1 FROM repository_attachments WHERE scope_type='product' AND scope_id=? AND repository_id=?) ON CONFLICT(product_id,repository_id,target_id) DO UPDATE SET auto_preview=excluded.auto_preview,updated_at=datetime('now') RETURNING id,product_id,repository_id,target_id,auto_preview,created_at,updated_at")
        .bind(id).bind(&request.product_id).bind(&request.repository_id).bind(&request.target_id).bind(request.auto_preview).bind(&request.product_id).bind(&request.repository_id)
        .fetch_optional(&state.db).await.map_err(|e| e.to_string())?.ok_or_else(|| "repository attachment changed before assignment".into())
}

pub(crate) async fn delete_target_binding(state: &AppState, id: String) -> Result<(), String> {
    let result = sqlx::query("DELETE FROM ci_target_bindings WHERE id=?")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|error| error.to_string())?;
    if result.rows_affected() == 0 {
        return Err("CI binding was not found".into());
    }
    Ok(())
}
