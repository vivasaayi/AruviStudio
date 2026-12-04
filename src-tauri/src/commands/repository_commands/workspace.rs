use crate::domain::repository::Repository;
use crate::error::AppError;
use crate::state::AppState;
use git2::{Repository as GitRepository, Signature};
use std::path::PathBuf;
use tauri::State;
use tracing::info;

#[derive(serde::Serialize)]
pub struct WorkspaceProvisionResult {
    pub repository: Repository,
    pub created_path: String,
    pub attached_scope_type: String,
    pub attached_scope_id: String,
}

#[tauri::command]
pub async fn create_local_workspace(
    state: State<'_, AppState>,
    product_id: Option<String>,
    product_area_id: Option<String>,
    work_item_id: Option<String>,
    preferred_path: Option<String>,
) -> Result<WorkspaceProvisionResult, AppError> {
    create_local_workspace_for_scope(
        state.inner(),
        product_id,
        product_area_id,
        work_item_id,
        preferred_path,
        None,
    )
    .await
}

pub(crate) async fn create_local_workspace_for_scope(
    state: &AppState,
    product_id: Option<String>,
    product_area_id: Option<String>,
    work_item_id: Option<String>,
    preferred_path: Option<String>,
    expected: Option<crate::services::work_item_service::WorkspaceCreationBaseline>,
) -> Result<WorkspaceProvisionResult, AppError> {
    // Reserve the database write while resolving scope and creating the workspace,
    // so another Studio process cannot start work or change its assignment midway.
    let mut tx = state.db.begin_with("BEGIN IMMEDIATE").await?;
    let item = match work_item_id.as_deref() {
        Some(id) => {
            Some(crate::persistence::work_item_read_repo::get_work_item_in_conn(&mut tx, id).await?)
        }
        None => None,
    };
    if let Some(expected) = expected {
        let item = item.as_ref().ok_or_else(|| {
            AppError::Validation("Missing work item for workspace baseline".into())
        })?;
        let resolved: Option<String> = sqlx::query_scalar("SELECT COALESCE((SELECT id FROM repositories WHERE id=?),(SELECT id FROM repositories WHERE id=?),(SELECT r.id FROM repositories r JOIN repository_attachments a ON a.repository_id=r.id WHERE a.scope_type='product_area' AND a.scope_id=? AND a.is_default=1 LIMIT 1),(SELECT r.id FROM repositories r JOIN repository_attachments a ON a.repository_id=r.id WHERE a.scope_type='product' AND a.scope_id=? AND a.is_default=1 LIMIT 1))")
            .bind(&item.repo_override_id).bind(&item.active_repo_id).bind(&item.product_area_id).bind(&item.product_id).fetch_one(&mut *tx).await?;
        if resolved != expected.resolved_repository_id
            || item.product_id != expected.product_id
            || item.product_area_id != expected.product_area_id
            || item.repo_override_id != expected.repo_override_id
            || item.active_repo_id != expected.active_repo_id
            || item.branch_name != expected.branch_name
        {
            return Err(AppError::Validation(
                "Work item workspace or scope changed; refresh before creating a workspace".into(),
            ));
        }
    }
    if let Some(ref item) = item {
        let active: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM workflow_runs WHERE work_item_id=? AND status IN ('running','paused') AND current_stage NOT IN ('done','failed','cancelled')) OR EXISTS(SELECT 1 FROM external_cli_runs WHERE work_item_id=? AND status='running')")
            .bind(&item.id).bind(&item.id).fetch_one(&mut *tx).await?;
        if active {
            return Err(AppError::Validation(
                "Cannot create a workspace while this work item has an active workflow or CLI run"
                    .into(),
            ));
        }
    }
    let product_id = if let Some(ref item) = item {
        item.product_id
            .clone()
            .ok_or_else(|| AppError::Validation("Selected work item has no product scope".into()))?
    } else {
        product_id.ok_or_else(|| AppError::Validation("missing product id".into()))?
    };
    let product_area_id = item
        .as_ref()
        .map(|item| item.product_area_id.clone())
        .unwrap_or(product_area_id);
    let inherited_active: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM work_items w WHERE w.product_id=? AND (? IS NULL OR w.product_area_id=?) AND NOT EXISTS(SELECT 1 FROM repositories r WHERE r.id=w.repo_override_id OR r.id=w.active_repo_id) AND (? IS NOT NULL OR w.product_area_id IS NULL OR NOT EXISTS(SELECT 1 FROM repository_attachments a WHERE a.scope_type='product_area' AND a.scope_id=w.product_area_id AND a.is_default=1)) AND (EXISTS(SELECT 1 FROM workflow_runs r WHERE r.work_item_id=w.id AND r.status IN ('running','paused') AND r.current_stage NOT IN ('done','failed','cancelled')) OR EXISTS(SELECT 1 FROM external_cli_runs c WHERE c.work_item_id=w.id AND c.status='running')))")
        .bind(&product_id).bind(&product_area_id).bind(&product_area_id).bind(&product_area_id).fetch_one(&mut *tx).await?;
    if inherited_active {
        return Err(AppError::Validation("Cannot change the scope default while work inheriting it has an active workflow or CLI run".into()));
    }
    let product_name: String = sqlx::query_scalar("SELECT name FROM products WHERE id=?")
        .bind(&product_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Product not found".into()))?;
    let product_area_name: Option<String> = match product_area_id.as_deref() {
        Some(id) => Some(
            sqlx::query_scalar("SELECT name FROM product_areas WHERE id=? AND product_id=?")
                .bind(id)
                .bind(&product_id)
                .fetch_optional(&mut *tx)
                .await?
                .ok_or_else(|| {
                    AppError::Validation(
                        "Product area does not belong to the selected product".into(),
                    )
                })?,
        ),
        None => None,
    };
    if slugify(&product_name).is_empty()
        || product_area_name
            .as_deref()
            .is_some_and(|name| slugify(name).is_empty())
    {
        return Err(AppError::Validation(
            "Product and area names must contain a letter or number to create a workspace".into(),
        ));
    }
    let workspace_root: PathBuf = preferred_path
        .map(PathBuf::from)
        .unwrap_or_else(default_workspace_root);
    if !workspace_root.is_absolute() {
        return Err(AppError::Validation(
            "An absolute parent directory is required".into(),
        ));
    }
    let folder_name = product_area_name
        .as_ref()
        .map(|area| format!("{}-{}", slugify(&product_name), slugify(area)))
        .unwrap_or_else(|| slugify(&product_name));
    std::fs::create_dir_all(&workspace_root)?;
    let workspace_path = std::fs::canonicalize(&workspace_root)?.join(folder_name);
    let normalized = super::normalize_repository_path(&workspace_path.to_string_lossy())?;
    let registered: Vec<String> = sqlx::query_scalar("SELECT local_path FROM repositories")
        .fetch_all(&mut *tx)
        .await?;
    if registered.iter().any(|path| {
        super::normalize_repository_path(path).ok().as_deref() == Some(normalized.as_str())
    }) {
        return Err(AppError::Validation(
            "Workspace path is already registered; choose another location".into(),
        ));
    }
    match std::fs::create_dir(&workspace_path) {
        Ok(()) => {},
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Err(AppError::Validation("Workspace path already exists; register the existing repository or choose another location".into())),
        Err(error) => return Err(error.into()),
    }
    let local_path = workspace_path.to_string_lossy().to_string();
    let result: Result<WorkspaceProvisionResult, AppError> = async {
        let readme = format!("# {}\n\nWorkspace prepared by AruviStudio.\n", product_name);
        let gitignore = "node_modules/\ndist/\nbuild/\ncoverage/\n.env\n.DS_Store\n";
        std::fs::write(workspace_path.join("README.md"), readme)?;
        std::fs::write(workspace_path.join(".gitignore"), gitignore)?;
        std::fs::create_dir_all(workspace_path.join("tests"))?;
        std::fs::write(workspace_path.join("tests/.gitkeep"), "")?;
        std::fs::create_dir_all(workspace_path.join("src"))?;
        std::fs::write(workspace_path.join("src/.gitkeep"), "")?;
        ensure_git_repository(&workspace_path, &product_name)?;
        let id = uuid::Uuid::new_v4().to_string();
        let repository = sqlx::query_as::<_, Repository>("INSERT INTO repositories (id,name,local_path,remote_url,default_branch) VALUES (?,?,?,'','main') RETURNING id,name,local_path,remote_url,default_branch,auth_profile,created_at,updated_at")
            .bind(&id).bind(&product_name).bind(&normalized).fetch_one(&mut *tx).await?;
        let (scope_type, scope_id) = if let Some(area) = product_area_id.as_deref() { ("product_area", area) } else { ("product", product_id.as_str()) };
        sqlx::query("UPDATE repository_attachments SET is_default=0 WHERE scope_type=? AND scope_id=?")
            .bind(scope_type).bind(scope_id).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO repository_attachments (id,scope_type,scope_id,repository_id,is_default) VALUES (?,?,?,?,1)")
            .bind(uuid::Uuid::new_v4().to_string()).bind(scope_type).bind(scope_id).bind(&id).execute(&mut *tx).await?;
        if let Some(ref item) = item {
            sqlx::query("UPDATE work_items SET repo_override_id=NULL,active_repo_id=?,branch_name='main',updated_at=datetime('now') WHERE id=?")
                .bind(&id).bind(&item.id).execute(&mut *tx).await?;
        }
        let result = WorkspaceProvisionResult { repository, created_path: local_path.clone(), attached_scope_type: scope_type.into(), attached_scope_id: scope_id.into() };
        tx.commit().await?;
        Ok(result)
    }.await;
    match result {
        Ok(result) => {
            info!(repository_id = %result.repository.id, local_path = %local_path, scope_type = %result.attached_scope_type, scope_id = %result.attached_scope_id, "create_local_workspace succeeded");
            Ok(result)
        }
        Err(error) => Err(AppError::Internal(format!("Workspace setup failed after creating {local_path}; inspect that folder before removing it: {error}"))),
    }
}

fn default_workspace_root() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("AruviStudioWorkspaces")
}

fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in input.chars() {
        let normalized = if ch.is_ascii_alphanumeric() {
            ch.to_ascii_lowercase()
        } else {
            '-'
        };
        if normalized == '-' {
            if !last_dash && !out.is_empty() {
                out.push('-');
            }
            last_dash = true;
        } else {
            out.push(normalized);
            last_dash = false;
        }
    }
    out.trim_matches('-').to_string()
}

fn ensure_git_repository(workspace_path: &PathBuf, product_name: &str) -> Result<(), AppError> {
    let repo = if workspace_path.join(".git").exists() {
        GitRepository::open(workspace_path)?
    } else {
        GitRepository::init_opts(
            workspace_path,
            git2::RepositoryInitOptions::new().initial_head("main"),
        )?
    };

    let mut index = repo.index()?;
    index.add_path(std::path::Path::new("README.md"))?;
    index.add_path(std::path::Path::new(".gitignore"))?;
    index.add_path(std::path::Path::new("tests/.gitkeep"))?;
    index.add_path(std::path::Path::new("src/.gitkeep"))?;
    index.write()?;
    let tree_id = index.write_tree()?;
    let tree = repo.find_tree(tree_id)?;

    if repo.head().is_err() {
        let signature = Signature::now("AruviStudio", "local@aruvi.studio")
            .or_else(|_| repo.signature())
            .map_err(AppError::Git)?;
        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            &format!("Initialize workspace for {}", product_name),
            &tree,
            &[],
        )?;
    }

    Ok(())
}
