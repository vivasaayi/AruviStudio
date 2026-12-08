use crate::error::AppError;
use crate::persistence::repository_repo;
use crate::services::repo_service;
use crate::services::repo_service::lock_repository_root;
use crate::services::workspace_provision::create_local_workspace_for_scope;
use crate::services::workspace_registry::{
    register_repository_for_state, update_repository_for_state,
};
use crate::state::AppState;
use serde_json::{json, Value};

use super::action_args::ToolAction;
use super::repository_helpers::{
    normalize_repository_scope_type, repository_git_diff, repository_git_status,
};
use super::{action_ok, action_result};

pub(super) async fn handle(state: &AppState, payload: Value) -> Result<Value, AppError> {
    let tool_action = ToolAction::parse(payload)?;
    let args = tool_action.args();

    match tool_action.action.as_str() {
        "register_repository" => {
            let repository = register_repository_for_state(
                state,
                args.required_string(&["name"], "name")?,
                args.required_string(&["local_path", "localPath"], "local_path")?,
                args.string_or_default(&["remote_url", "remoteUrl"], "")?,
                args.string_or_default(&["default_branch", "defaultBranch"], "main")?,
            )
            .await?;
            action_result("register_repository", repository)
        }
        "update_repository" => {
            let repository = update_repository_for_state(
                state,
                args.required_string(&["id"], "id")?,
                args.required_string(&["name"], "name")?,
                args.required_string(&["local_path", "localPath"], "local_path")?,
                args.required_string(&["remote_url", "remoteUrl"], "remote_url")?,
                args.required_string(&["default_branch", "defaultBranch"], "default_branch")?,
                Some(args.required_deserialize(&["expected"], "expected")?),
            )
            .await?
            .ok_or_else(|| AppError::Validation("Workspace changed or was removed".into()))?;
            action_result("update_repository", repository)
        }
        "list_repositories" => action_result(
            "list_repositories",
            repository_repo::list_repositories(&state.db).await?,
        ),
        "delete_repository" => {
            let id = args.required_string(&["id"], "id")?;
            repository_repo::delete_repository(&state.db, &id).await?;
            Ok(action_ok("delete_repository"))
        }
        "attach_repository" => {
            let attachment_id = uuid::Uuid::new_v4().to_string();
            let scope_type = normalize_repository_scope_type(
                &args.required_string(&["scope_type", "scopeType"], "scope_type")?,
            )?;
            repository_repo::attach_repository(
                &state.db,
                &attachment_id,
                &scope_type,
                &args.required_string(&["scope_id", "scopeId"], "scope_id")?,
                &args.required_string(&["repository_id", "repositoryId"], "repository_id")?,
                args.bool_or_default(&["is_default", "isDefault"], false)?,
            )
            .await?;
            Ok(json!({
                "action": "attach_repository",
                "result": {
                    "ok": true,
                    "attachment_id": attachment_id
                }
            }))
        }
        "list_repository_attachments" => {
            let scope_type = normalize_repository_scope_type(
                &args.required_string(&["scope_type", "scopeType"], "scope_type")?,
            )?;
            let scope_id = args.required_string(&["scope_id", "scopeId"], "scope_id")?;
            action_result(
                "list_repository_attachments",
                repository_repo::list_repository_attachments(&state.db, &scope_type, &scope_id)
                    .await?,
            )
        }
        "list_all_repository_attachments" => action_result(
            "list_all_repository_attachments",
            repository_repo::list_all_repository_attachments(&state.db).await?,
        ),
        "set_default_repository" | "detach_repository" => {
            let scope_type = normalize_repository_scope_type(
                &args.required_string(&["scope_type", "scopeType"], "scope_type")?,
            )?;
            let scope_id = args.required_string(&["scope_id", "scopeId"], "scope_id")?;
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            if tool_action.action == "set_default_repository" {
                repository_repo::set_default_repository(
                    &state.db,
                    &scope_type,
                    &scope_id,
                    &repository_id,
                )
                .await?;
            } else {
                repository_repo::detach_repository(
                    &state.db,
                    &scope_type,
                    &scope_id,
                    &repository_id,
                )
                .await?;
            }
            Ok(action_ok(&tool_action.action))
        }
        "resolve_repository_for_work_item" => {
            let work_item_id =
                args.required_string(&["work_item_id", "workItemId"], "work_item_id")?;
            action_result(
                "resolve_repository_for_work_item",
                repository_repo::resolve_repository_for_work_item(&state.db, &work_item_id).await?,
            )
        }
        "resolve_repository_for_scope" => action_result(
            "resolve_repository_for_scope",
            repository_repo::resolve_repository_for_scope(
                &state.db,
                args.optional_string(&["product_id", "productId"])?
                    .as_deref(),
                args.optional_string(&["product_area_id", "productAreaId"])?
                    .as_deref(),
            )
            .await?,
        ),
        "create_local_workspace" => {
            let workspace = create_local_workspace_for_scope(
                state,
                args.optional_string(&["product_id", "productId"])?,
                args.optional_string(&["product_area_id", "productAreaId"])?,
                args.optional_string(&["work_item_id", "workItemId"])?,
                args.optional_string(&["preferred_path", "preferredPath"])?,
                args.optional_deserialize::<crate::services::work_item_service::WorkspaceCreationBaseline>(&["expected"], "expected")?,
            )
            .await?;
            action_result("create_local_workspace", workspace)
        }
        "list_repository_tree" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
            let max_depth = args.optional_i64(&["max_depth", "maxDepth"])?;
            let tree = repo_service::list_repository_tree(
                &repository.local_path,
                args.bool_or_default(&["include_hidden", "includeHidden"], false)?,
                max_depth.map(|value| value.clamp(1, 32) as usize),
            )?;
            action_result("list_repository_tree", tree)
        }
        "read_repository_file" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let expected = args.optional_string(&["expected_root", "expectedRoot"])?;
            let (transaction, root) =
                lock_repository_root(state, &repository_id, expected.as_deref()).await?;
            let content = repo_service::read_repository_file(
                &root,
                &args.required_string(&["relative_path", "relativePath"], "relative_path")?,
            )?;
            transaction.commit().await?;
            action_result(
                "read_repository_file",
                json!({ "content": content, "workspace_root": root }),
            )
        }
        "read_repository_binary" => {
            use base64::Engine as _;
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let expected = args.optional_string(&["expected_root", "expectedRoot"])?;
            let (transaction, root) =
                lock_repository_root(state, &repository_id, expected.as_deref()).await?;
            let path = args.required_string(&["relative_path", "relativePath"], "relative_path")?;
            let bytes = crate::services::repo_file_service::read_repository_binary(&root, &path)?;
            let result = json!({"content_base64":base64::engine::general_purpose::STANDARD.encode(&bytes), "size":bytes.len(), "workspace_root":root});
            transaction.commit().await?;
            action_result("read_repository_binary", result)
        }
        "write_repository_file" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let expected = args.optional_string(&["expected_root", "expectedRoot"])?;
            let expected_content = args.optional_deserialize::<String>(
                &["expected_content", "expectedContent"],
                "expected_content",
            )?;
            if expected_content
                .as_ref()
                .is_some_and(|content| content.len() > 2 * 1024 * 1024)
            {
                return Err(AppError::Validation(
                    "Expected file content exceeds the 2 MiB limit".into(),
                ));
            }
            let (transaction, root) =
                lock_repository_root(state, &repository_id, expected.as_deref()).await?;
            let relative_path =
                args.required_string(&["relative_path", "relativePath"], "relative_path")?;
            if let Some(expected_content) = expected_content {
                let current = repo_service::read_repository_file(&root, &relative_path)?;
                if current != expected_content {
                    return Err(AppError::Validation(
                        "File changed since it was opened; reopen it before saving".into(),
                    ));
                }
            }
            repo_service::write_repository_file(
                &root,
                &relative_path,
                &args.required_string(&["content"], "content")?,
            )?;
            transaction.commit().await?;
            Ok(action_ok("write_repository_file"))
        }
        "get_repository_file_sha256" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let expected = args.optional_string(&["expected_root", "expectedRoot"])?;
            let (transaction, root) =
                lock_repository_root(state, &repository_id, expected.as_deref()).await?;
            let sha = repo_service::get_repository_file_sha256(
                &root,
                &args.required_string(&["relative_path", "relativePath"], "relative_path")?,
            )?;
            transaction.commit().await?;
            action_result(
                "get_repository_file_sha256",
                json!({ "sha256": sha, "workspace_root": root }),
            )
        }
        "apply_reviewed_repository_patch" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let expected = args.optional_string(&["expected_root", "expectedRoot"])?;
            let (transaction, root) =
                lock_repository_root(state, &repository_id, expected.as_deref()).await?;
            let expected_exists = args
                .optional_bool(&["expected_exists", "expectedExists"])?
                .ok_or_else(|| AppError::Validation("missing expected_exists".into()))?;
            let sha = repo_service::apply_reviewed_repository_patch(
                &root,
                &args.required_string(&["relative_path", "relativePath"], "relative_path")?,
                &args.required_string(&["patch"], "patch")?,
                &args.required_string(&["base_sha256", "baseSha256"], "base_sha256")?,
                expected_exists,
            )?;
            transaction.commit().await?;
            action_result("apply_reviewed_repository_patch", json!({ "sha256": sha }))
        }
        "apply_reviewed_repository_patches" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let expected =
                args.required_string(&["expected_root", "expectedRoot"], "expected_root")?;
            let patches: Vec<crate::services::repo_file_service::ReviewedRepositoryPatch> =
                args.required_deserialize(&["patches"], "patches")?;
            let (transaction, root) =
                lock_repository_root(state, &repository_id, Some(&expected)).await?;
            let mut result = repo_service::apply_reviewed_repository_patches(&root, &patches)?;
            if transaction.commit().await.is_err() {
                let message = "Workspace lock could not be released cleanly; inspect all targets";
                result.error = Some(match result.error {
                    Some(error) => format!("{error}; {message}"),
                    None => message.into(),
                });
            }
            action_result("apply_reviewed_repository_patches", result)
        }
        "preview_repository_patch" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let expected = args.optional_string(&["expected_root", "expectedRoot"])?;
            let (transaction, root) =
                lock_repository_root(state, &repository_id, expected.as_deref()).await?;
            let preview = repo_service::preview_repository_patch(
                &root,
                &args.required_string(&["relative_path", "relativePath"], "relative_path")?,
                &args.required_string(&["patch"], "patch")?,
                args.optional_string(&["base_sha256", "baseSha256"])?
                    .as_deref(),
            )?;
            let mut result = serde_json::to_value(preview)?;
            result["workspace_root"] = json!(root);
            transaction.commit().await?;
            action_result("preview_repository_patch", result)
        }
        "apply_repository_patch" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let expected = args.optional_string(&["expected_root", "expectedRoot"])?;
            let (transaction, root) =
                lock_repository_root(state, &repository_id, expected.as_deref()).await?;
            let sha = repo_service::apply_repository_patch(
                &root,
                &args.required_string(&["relative_path", "relativePath"], "relative_path")?,
                &args.required_string(&["patch"], "patch")?,
                args.optional_string(&["base_sha256", "baseSha256"])?
                    .as_deref(),
            )?;
            transaction.commit().await?;
            action_result("apply_repository_patch", json!({ "sha256": sha }))
        }
        "get_git_status" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
            action_result(
                "get_git_status",
                repository_git_status(
                    &repository.local_path,
                    args.bool_or_default(&["include_ignored", "includeIgnored"], false)?,
                )?,
            )
        }
        "get_git_diff" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
            action_result(
                "get_git_diff",
                repository_git_diff(
                    &repository.local_path,
                    args.optional_i64(&["max_bytes", "maxBytes"])?
                        .unwrap_or(200_000),
                )?,
            )
        }
        "list_git_changed_files" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
            let status = repository_git_status(&repository.local_path, false)?;
            action_result(
                "list_git_changed_files",
                json!({
                    "changedFiles": status.get("changedFiles").cloned().unwrap_or_else(|| json!([]))
                }),
            )
        }
        "get_git_current_branch" => {
            let repository_id =
                args.required_string(&["repository_id", "repositoryId"], "repository_id")?;
            let repository = repository_repo::get_repository(&state.db, &repository_id).await?;
            let status = repository_git_status(&repository.local_path, false)?;
            action_result(
                "get_git_current_branch",
                json!({
                    "branch": status.get("branch").cloned().unwrap_or(Value::Null),
                    "headSha": status.get("headSha").cloned().unwrap_or(Value::Null)
                }),
            )
        }
        other => Err(AppError::Validation(format!(
            "unsupported aruvi_repositories action: {other}"
        ))),
    }
}
