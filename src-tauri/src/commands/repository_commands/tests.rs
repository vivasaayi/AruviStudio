use super::*;
use crate::commands::{product_commands, test_helpers::make_test_app, work_item_commands};
use crate::state::AppState;
use tauri::test::MockRuntime;
use tauri::{Manager, State};

async fn create_work_item_with_product_area(
    state: State<'_, AppState>,
    product_name: &str,
    product_area_name: &str,
    title: &str,
) -> (String, String, String) {
    let product = product_commands::create_product(
        state.clone(),
        product_commands::CreateProductCommand {
            name: product_name.to_string(),
            description: "".to_string(),
            vision: "".to_string(),
            goals: "[]".to_string(),
            tags: "[]".to_string(),
            lifecycle: None,
            health: None,
            owner_label: None,
            investment_status: None,
            roadmap: None,
            evidence: None,
        },
    )
    .await
    .expect("product should be created");
    let product_area = product_commands::hierarchy::create_product_area(
        state.clone(),
        product_commands::CreateProductAreaCommand {
            product_id: product.id.clone(),
            name: product_area_name.to_string(),
            description: "".to_string(),
            purpose: "".to_string(),
            node_kind: Some("product_area".to_string()),
            explanation: None,
            examples: None,
            implementation_notes: None,
            test_guidance: None,
        },
    )
    .await
    .expect("product_area should be created");
    let work_item = work_item_commands::create_work_item(
        state,
        work_item_commands::CreateWorkItemCommand {
            product_id: Some(product.id.clone()),
            product_area_id: Some(product_area.id.clone()),
            capability_id: None,
            source_node_id: None,
            source_node_type: None,
            parent_work_item_id: None,
            title: title.to_string(),
            problem_statement: "Problem".to_string(),
            description: "Description".to_string(),
            acceptance_criteria: "Acceptance".to_string(),
            constraints: "".to_string(),
            work_item_type: "story".to_string(),
            priority: "medium".to_string(),
            complexity: "medium".to_string(),
        },
    )
    .await
    .expect("work item should be created");

    (product.id, product_area.id, work_item.id)
}

#[tokio::test]
async fn repository_resolution_prefers_product_area_attachment_over_product_attachment() {
    let app: tauri::App<MockRuntime> = make_test_app("repository_commands_resolve").await;
    let state = app.state::<AppState>();
    let (product_id, product_area_id, work_item_id) = create_work_item_with_product_area(
        state.clone(),
        "Repository Product",
        "Repository ProductArea",
        "Repository Work Item",
    )
    .await;

    let product_repo = register_repository(
        state.clone(),
        "Product Repo".to_string(),
        "/tmp/product-repo".to_string(),
        "".to_string(),
        "main".to_string(),
    )
    .await
    .expect("product repo should be created");
    let product_area_repo = register_repository(
        state.clone(),
        "ProductArea Repo".to_string(),
        "/tmp/product_area-repo".to_string(),
        "".to_string(),
        "develop".to_string(),
    )
    .await
    .expect("product_area repo should be created");

    attach_repository(
        state.clone(),
        "product".to_string(),
        product_id.clone(),
        product_repo.id.clone(),
        true,
    )
    .await
    .expect("product attachment should be created");
    attach_repository(
        state.clone(),
        "product_area".to_string(),
        product_area_id.clone(),
        product_area_repo.id.clone(),
        true,
    )
    .await
    .expect("product_area attachment should be created");

    let resolved_for_product =
        resolve_repository_for_scope(state.clone(), Some(product_id.clone()), None)
            .await
            .expect("product scope should resolve")
            .expect("product repo should exist");
    let resolved_for_scope =
        resolve_repository_for_scope(state.clone(), Some(product_id), Some(product_area_id))
            .await
            .expect("product area scope should resolve")
            .expect("product area repo should exist");
    let resolved_for_work_item = resolve_repository_for_work_item(state, work_item_id)
        .await
        .expect("work item repo should resolve")
        .expect("work item repo should exist");

    assert_eq!(resolved_for_product.id, product_repo.id);
    assert_eq!(resolved_for_scope.id, product_area_repo.id);
    assert_eq!(resolved_for_work_item.id, product_area_repo.id);
}

#[tokio::test]
async fn product_supports_multiple_repositories_with_one_default_and_detach_fallback() {
    let app: tauri::App<MockRuntime> = make_test_app("repository_commands_multiple").await;
    let state = app.state::<AppState>();
    let (product_id, _, _) = create_work_item_with_product_area(
        state.clone(),
        "Multi Repository Product",
        "Primary Area",
        "Initial Work Item",
    )
    .await;
    let first = register_repository(
        state.clone(),
        "First Repo".to_string(),
        "/tmp/first-repo".to_string(),
        "".to_string(),
        "main".to_string(),
    )
    .await
    .expect("first repository should be created");
    let second = register_repository(
        state.clone(),
        "Second Repo".to_string(),
        "/tmp/second-repo".to_string(),
        "".to_string(),
        "main".to_string(),
    )
    .await
    .expect("second repository should be created");

    attach_repository(
        state.clone(),
        "product".into(),
        product_id.clone(),
        first.id.clone(),
        false,
    )
    .await
    .expect("first attachment should become the default");
    attach_repository(
        state.clone(),
        "product".into(),
        product_id.clone(),
        second.id.clone(),
        false,
    )
    .await
    .expect("second attachment should be added");
    attach_repository(
        state.clone(),
        "product".into(),
        product_id.clone(),
        second.id.clone(),
        true,
    )
    .await
    .expect("second attachment should become default without duplication");

    let attachments =
        list_repository_attachments(state.clone(), "product".into(), product_id.clone())
            .await
            .expect("attachments should list");
    assert_eq!(attachments.len(), 2);
    assert_eq!(attachments.iter().filter(|item| item.is_default).count(), 1);
    assert!(attachments
        .iter()
        .any(|item| item.repository_id == second.id && item.is_default));

    detach_repository(
        state.clone(),
        "product".into(),
        product_id.clone(),
        second.id,
    )
    .await
    .expect("default attachment should detach");
    let remaining = list_repository_attachments(state, "product".into(), product_id)
        .await
        .expect("remaining attachments should list");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].repository_id, first.id);
    assert!(remaining[0].is_default);
}

#[tokio::test]
async fn registering_the_same_workspace_path_is_idempotent() {
    let app: tauri::App<MockRuntime> = make_test_app("repository_commands_path_dedupe").await;
    let state = app.state::<AppState>();
    let first = register_repository(
        state.clone(),
        "Workspace".into(),
        "/tmp/aruvi-same-workspace/".into(),
        "".into(),
        "main".into(),
    )
    .await
    .expect("first registration should succeed");
    let repeated = register_repository(
        state,
        "Workspace duplicate".into(),
        "/tmp/aruvi-same-workspace".into(),
        "".into(),
        "main".into(),
    )
    .await
    .expect("repeat registration should return the existing workspace");

    assert_eq!(first.id, repeated.id);
}

#[tokio::test]
async fn updating_repository_propagates_new_default_branch_to_assigned_work_items() {
    let app: tauri::App<MockRuntime> = make_test_app("repository_commands_update").await;
    let state = app.state::<AppState>();
    let (_, _, work_item_id) = create_work_item_with_product_area(
        state.clone(),
        "Workspace Product",
        "Workspace ProductArea",
        "Workspace Work Item",
    )
    .await;

    let repository = register_repository(
        state.clone(),
        "Workspace Repo".to_string(),
        "/tmp/workspace-repo".to_string(),
        "git@example.com:workspace/repo.git".to_string(),
        "main".to_string(),
    )
    .await
    .expect("repository should be created");

    work_item_commands::assign_work_item_workspace(
        state.clone(),
        work_item_id.clone(),
        Some(repository.id.clone()),
        Some("main".to_string()),
    )
    .await
    .expect("workspace should be assigned");

    let updated_repository = update_repository(
        state.clone(),
        repository.id.clone(),
        "Workspace Repo".to_string(),
        "/tmp/workspace-repo".to_string(),
        "git@example.com:workspace/repo.git".to_string(),
        "develop".to_string(),
    )
    .await
    .expect("repository should update");
    let updated_work_item = work_item_commands::get_work_item(state, work_item_id)
        .await
        .expect("work item should load");

    assert_eq!(updated_repository.default_branch, "develop");
    assert_eq!(
        updated_work_item.active_repo_id.as_deref(),
        Some(repository.id.as_str())
    );
    assert_eq!(updated_work_item.branch_name.as_deref(), Some("develop"));
}

#[cfg(unix)]
#[test]
fn desktop_ipc_reviews_and_guards_cross_repository_file_aliases() {
    use tauri::test::{mock_builder, mock_context, noop_assets, INVOKE_KEY};
    let directory = tempfile::tempdir().unwrap();
    let first = directory.path().join("first");
    let second = directory.path().join("second");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&second).unwrap();
    std::fs::write(first.join("Example.txt"), "old\n").unwrap();
    std::fs::hard_link(first.join("Example.txt"), second.join("Alias.txt")).unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let state = runtime.block_on(async {
        let db = crate::persistence::db::create_pool(&format!(
            "sqlite:{}",
            directory.path().join("db.sqlite").display()
        ))
        .await
        .unwrap();
        AppState::new(db, directory.path().to_path_buf())
            .await
            .unwrap()
    });
    let app = mock_builder()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            super::register_repository,
            super::matching_repository_files,
            super::preview_repository_patch,
            super::apply_reviewed_repository_patch
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let invoke = |cmd: &str, body: serde_json::Value| {
        tauri::test::get_ipc_response(
            &webview,
            tauri::webview::InvokeRequest {
                cmd: cmd.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: tauri::ipc::InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        )
    };
    let register = |name: &str, path: &std::path::Path| {
        invoke("register_repository", serde_json::json!({"name":name, "localPath":path.to_str().unwrap(), "remoteUrl":"", "defaultBranch":"main"}))
            .unwrap().deserialize::<serde_json::Value>().unwrap()["id"].as_str().unwrap().to_string()
    };
    let first_id = register("first", &first);
    let second_id = register("second", &second);
    let matched = invoke("matching_repository_files", serde_json::json!({"repositoryId":first_id, "relativePath":"Example.txt", "openRepositoryId":second_id, "openPaths":["Alias.txt"]})).unwrap().deserialize::<Vec<String>>().unwrap();
    assert_eq!(matched, vec!["Alias.txt"]);
    let first_root = std::fs::canonicalize(&first).unwrap();
    let second_root = std::fs::canonicalize(&second).unwrap();
    let guarded = invoke("matching_repository_files", serde_json::json!({"repositoryId":first_id, "relativePath":"Example.txt", "openRepositoryId":second_id, "openPaths":["Alias.txt"], "expectedRoot":first_root.to_str().unwrap(), "openExpectedRoot":second_root.to_str().unwrap()})).unwrap().deserialize::<Vec<String>>().unwrap();
    assert_eq!(guarded, vec!["Alias.txt"]);
    let stale = invoke("matching_repository_files", serde_json::json!({"repositoryId":first_id, "relativePath":"Example.txt", "openRepositoryId":second_id, "openPaths":["Alias.txt"], "expectedRoot":first_root.to_str().unwrap(), "openExpectedRoot":"/stale"})).unwrap_err();
    assert!(format!("{stale:?}").contains("open file's workspace path changed"));
    if first.join("example.txt").exists() {
        let case_match = invoke("matching_repository_files", serde_json::json!({"repositoryId":first_id, "relativePath":"example.txt", "openRepositoryId":first_id, "openPaths":["Example.txt"]})).unwrap().deserialize::<Vec<String>>().unwrap();
        assert_eq!(case_match, vec!["Example.txt"]);
    }
    let patch = "@@ -1 +1 @@\n-old\n+new\n";
    let preview = invoke("preview_repository_patch", serde_json::json!({"repositoryId":first_id, "relativePath":"Example.txt", "patch":patch, "baseSha256":null})).unwrap().deserialize::<serde_json::Value>().unwrap();
    let apply = |hash: &str| {
        invoke(
            "apply_reviewed_repository_patch",
            serde_json::json!({"repositoryId":first_id, "relativePath":"Example.txt", "patch":patch, "baseSha256":hash, "expectedExists":true}),
        )
    };
    std::fs::write(first.join("Example.txt"), "changed\n").unwrap();
    assert!(apply(preview["base_sha256"].as_str().unwrap()).is_err());
    assert_eq!(
        std::fs::read_to_string(&first.join("Example.txt")).unwrap(),
        "changed\n"
    );
    std::fs::write(first.join("Example.txt"), "old\n").unwrap();
    apply(preview["base_sha256"].as_str().unwrap()).unwrap();
    assert_eq!(
        std::fs::read_to_string(&second.join("Alias.txt")).unwrap(),
        "new\n"
    );
}

#[tokio::test]
async fn desktop_snapshot_save_rejects_changed_content_and_workspace_root() {
    let app: tauri::App<MockRuntime> = make_test_app("desktop_guarded_file_save").await;
    let state = app.state::<AppState>();
    let temp = tempfile::tempdir().unwrap();
    let first = temp.path().join("first");
    let second = temp.path().join("second");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&second).unwrap();
    std::fs::write(first.join("file.txt"), "original").unwrap();
    std::fs::write(second.join("file.txt"), "other root").unwrap();
    let root = first.to_string_lossy().into_owned();
    let new_root = second.to_string_lossy().into_owned();
    repository_repo::create_repository(&state.db, "guarded", "Guarded", &root, "", "main")
        .await
        .unwrap();
    let snapshot =
        read_repository_file_snapshot(state.clone(), "guarded".into(), "file.txt".into(), None)
            .await
            .unwrap();
    assert_eq!(snapshot.workspace_root, root);
    assert_eq!(snapshot.content, "original");
    write_repository_file_guarded(
        state.clone(),
        "guarded".into(),
        "file.txt".into(),
        root.clone(),
        snapshot.content.clone(),
        "saved".into(),
    )
    .await
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(first.join("file.txt")).unwrap(),
        "saved"
    );
    let error = write_repository_file_guarded(
        state.clone(),
        "guarded".into(),
        "file.txt".into(),
        root.clone(),
        snapshot.content,
        "stale".into(),
    )
    .await
    .unwrap_err();
    assert!(error
        .to_string()
        .contains("File changed since it was opened"));
    assert_eq!(
        std::fs::read_to_string(first.join("file.txt")).unwrap(),
        "saved"
    );
    sqlx::query("UPDATE repositories SET local_path=? WHERE id=?")
        .bind(&new_root)
        .bind("guarded")
        .execute(&state.db)
        .await
        .unwrap();
    let error = read_repository_file_snapshot(
        state.clone(),
        "guarded".into(),
        "file.txt".into(),
        Some(root.clone()),
    )
    .await
    .err()
    .unwrap();
    assert!(error.to_string().contains("Workspace path changed"));
    let error = write_repository_file_guarded(
        state.clone(),
        "guarded".into(),
        "file.txt".into(),
        root,
        "saved".into(),
        "redirected".into(),
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("Workspace path changed"));
    assert_eq!(
        std::fs::read_to_string(second.join("file.txt")).unwrap(),
        "other root"
    );
    // Existing callers retain the original command and payload.
    write_repository_file(state, "guarded".into(), "file.txt".into(), "legacy".into())
        .await
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(second.join("file.txt")).unwrap(),
        "legacy"
    );
}

#[test]
fn desktop_guarded_file_commands_accept_camel_case_ipc_and_preserve_legacy_command() {
    use tauri::test::{mock_builder, mock_context, noop_assets, INVOKE_KEY};
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("file.txt"), "initial").unwrap();
    let root = root.to_string_lossy().into_owned();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let state = runtime.block_on(async {
        let db = crate::persistence::db::create_pool(&format!(
            "sqlite:{}",
            directory.path().join("ipc.db").display()
        ))
        .await
        .unwrap();
        let state = AppState::new(db, directory.path().to_path_buf())
            .await
            .unwrap();
        repository_repo::create_repository(&state.db, "ipc-repo", "IPC", &root, "", "main")
            .await
            .unwrap();
        state
    });
    let app = mock_builder()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            super::get_repository_root_snapshot,
            super::read_repository_file_snapshot,
            super::write_repository_file_guarded,
            super::write_repository_file,
            super::preview_repository_patch_snapshot,
            super::apply_reviewed_repository_patch
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let invoke = |command: &str, body: serde_json::Value| {
        tauri::test::get_ipc_response(
            &window,
            tauri::webview::InvokeRequest {
                cmd: command.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: tauri::ipc::InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        )
    };
    let snapshot = invoke(
        "read_repository_file_snapshot",
        serde_json::json!({"repositoryId":"ipc-repo", "relativePath":"file.txt"}),
    )
    .unwrap()
    .deserialize::<serde_json::Value>()
    .unwrap();
    assert_eq!(
        snapshot,
        serde_json::json!({"content":"initial", "workspace_root":root})
    );
    let captured_root = invoke(
        "get_repository_root_snapshot",
        serde_json::json!({"repositoryId":"ipc-repo"}),
    )
    .unwrap()
    .deserialize::<String>()
    .unwrap();
    assert_eq!(captured_root, root);
    invoke("write_repository_file_guarded", serde_json::json!({"repositoryId":"ipc-repo", "relativePath":"file.txt", "expectedRoot":root, "expectedContent":"initial", "content":"updated"})).unwrap();
    let conflict = invoke("write_repository_file_guarded", serde_json::json!({"repositoryId":"ipc-repo", "relativePath":"file.txt", "expectedRoot":root, "expectedContent":"initial", "content":"stale"})).unwrap_err();
    assert!(format!("{conflict:?}").contains("File changed since it was opened"));
    invoke("write_repository_file", serde_json::json!({"repositoryId":"ipc-repo", "relativePath":"file.txt", "content":"legacy\n"})).unwrap();
    assert_eq!(
        std::fs::read_to_string(directory.path().join("repo/file.txt")).unwrap(),
        "legacy\n"
    );
    let patch = "@@ -1 +1 @@\n-legacy\n+patched\n";
    let preview = invoke(
        "preview_repository_patch_snapshot",
        serde_json::json!({"repositoryId":"ipc-repo", "relativePath":"file.txt", "patch":patch}),
    )
    .unwrap()
    .deserialize::<serde_json::Value>()
    .unwrap();
    assert_eq!(preview["workspace_root"], root);
    let sha = preview["base_sha256"].as_str().unwrap();
    let conflict = invoke("apply_reviewed_repository_patch", serde_json::json!({"repositoryId":"ipc-repo", "relativePath":"file.txt", "patch":patch, "baseSha256":sha, "expectedExists":true, "expectedRoot":"/stale"})).unwrap_err();
    assert!(format!("{conflict:?}").contains("Workspace path changed"));
    invoke("apply_reviewed_repository_patch", serde_json::json!({"repositoryId":"ipc-repo", "relativePath":"file.txt", "patch":patch, "baseSha256":sha, "expectedExists":true})).unwrap();
    assert_eq!(
        std::fs::read_to_string(directory.path().join("repo/file.txt")).unwrap(),
        "patched\n"
    );
}

#[tokio::test]
async fn desktop_patch_snapshot_rejects_changed_workspace_even_when_files_match() {
    let app: tauri::App<MockRuntime> = make_test_app("desktop_guarded_patch").await;
    let state = app.state::<AppState>();
    let temp = tempfile::tempdir().unwrap();
    let first = temp.path().join("first");
    let second = temp.path().join("second");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&second).unwrap();
    std::fs::write(first.join("file.txt"), "original\n").unwrap();
    std::fs::write(second.join("file.txt"), "original\n").unwrap();
    let root = first.to_string_lossy().into_owned();
    let new_root = second.to_string_lossy().into_owned();
    repository_repo::create_repository(&state.db, "patch-root", "Patch", &root, "", "main")
        .await
        .unwrap();
    let patch = "@@ -1 +1 @@\n-original\n+changed\n".to_string();
    let preview = preview_repository_patch_snapshot(
        state.clone(),
        "patch-root".into(),
        "file.txt".into(),
        patch.clone(),
        None,
        None,
    )
    .await
    .unwrap();
    assert_eq!(preview.workspace_root, root);
    sqlx::query("UPDATE repositories SET local_path=? WHERE id=?")
        .bind(&new_root)
        .bind("patch-root")
        .execute(&state.db)
        .await
        .unwrap();
    let error = apply_reviewed_repository_patch(
        state.clone(),
        "patch-root".into(),
        "file.txt".into(),
        patch.clone(),
        preview.preview.base_sha256.clone(),
        true,
        Some(root.clone()),
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("Workspace path changed"));
    assert_eq!(
        std::fs::read_to_string(second.join("file.txt")).unwrap(),
        "original\n"
    );
    let error = matching_repository_files(
        state.clone(),
        "patch-root".into(),
        "file.txt".into(),
        vec!["file.txt".into()],
        None,
        Some(new_root.clone()),
        Some(root),
    )
    .await
    .unwrap_err();
    assert!(error
        .to_string()
        .contains("open file's workspace path changed"));
    // An older caller omitting the optional guard remains compatible.
    apply_reviewed_repository_patch(
        state,
        "patch-root".into(),
        "file.txt".into(),
        patch,
        preview.preview.base_sha256,
        true,
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(second.join("file.txt")).unwrap(),
        "changed\n"
    );
}

#[tokio::test]
async fn desktop_root_guard_serializes_workspace_updates() {
    let app: tauri::App<MockRuntime> = make_test_app("desktop_root_guard_serializes").await;
    let state = app.state::<AppState>();
    repository_repo::create_repository(&state.db, "locked-root", "Locked", "/old", "", "main")
        .await
        .unwrap();
    let (transaction, root) = lock_repository_root(&state, "locked-root", Some("/old"))
        .await
        .unwrap();
    assert_eq!(root, "/old");
    let pool = state.db.clone();
    let mut update = tokio::spawn(async move {
        sqlx::query("UPDATE repositories SET local_path='/new' WHERE id='locked-root'")
            .execute(&pool)
            .await
    });
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(150), &mut update)
            .await
            .is_err(),
        "workspace update should wait for the guarded operation"
    );
    transaction.commit().await.unwrap();
    update.await.unwrap().unwrap();
    assert_eq!(
        repository_repo::get_repository(&state.db, "locked-root")
            .await
            .unwrap()
            .local_path,
        "/new"
    );
}
