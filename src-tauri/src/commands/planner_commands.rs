use crate::error::AppError;
use crate::services::planner_service::{
    add_planner_draft_child, analyze_repository_for_planner, clear_planner_pending,
    create_planner_session, delete_planner_draft_node, rename_planner_draft_node,
    submit_planner_turn, update_planner_session, PlannerSessionInfo, PlannerTurnResponse,
};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn planner_suggested_prompts_command(
    node: Option<crate::services::planner_suggestions::SuggestionNode>,
) -> Vec<String> {
    crate::services::planner_suggestions::suggested_prompts(node.as_ref())
}

#[tauri::command]
pub fn planner_relevant_actions_command(
    actions: Vec<serde_json::Value>,
    node: Option<crate::services::planner_suggestions::SuggestionNode>,
) -> Vec<serde_json::Value> {
    crate::services::planner_suggestions::relevant_actions(&actions, node.as_ref())
}

#[tauri::command]
pub async fn build_planner_review_packet_command(
    state: State<'_, AppState>,
    session_id: String,
    expected_nodes: Vec<crate::services::planner_types::PlannerTreeNode>,
    selected_node_id: Option<String>,
) -> Result<crate::services::planner_review_packet::DesignReviewPacket, AppError> {
    crate::services::planner_review_packet::build_desktop_review_packet(
        state.planner_service.clone(),
        &state.db,
        session_id,
        expected_nodes,
        selected_node_id,
    )
    .await
}

#[tauri::command]
pub async fn render_planner_packet_snapshot_command(
    snapshot: serde_json::Value,
) -> Result<crate::services::planner_review_packet::DesignReviewPacket, AppError> {
    crate::services::planner_packet_snapshot::render_snapshot(snapshot).await
}

#[tauri::command]
pub fn validate_planner_tree_command(
    nodes: Vec<crate::services::planner_types::PlannerTreeNode>,
) -> crate::services::planner_validation::DraftValidationSummary {
    crate::services::planner_validation::validate_planner_tree(&nodes)
}

#[tauri::command]
pub async fn create_planner_session_command(
    state: State<'_, AppState>,
    provider_id: Option<String>,
    model_name: Option<String>,
) -> Result<PlannerSessionInfo, AppError> {
    create_planner_session(
        state.planner_service.clone(),
        &state.db,
        provider_id,
        model_name,
    )
    .await
}

#[tauri::command]
pub async fn update_planner_session_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
    provider_id: Option<String>,
    model_name: Option<String>,
) -> Result<PlannerSessionInfo, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    update_planner_session(
        state.planner_service.clone(),
        &state.db,
        session_id,
        provider_id,
        model_name,
    )
    .await
}

#[tauri::command]
pub async fn clear_planner_pending_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
) -> Result<PlannerSessionInfo, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    clear_planner_pending(state.planner_service.clone(), &state.db, session_id).await
}

#[tauri::command]
pub async fn submit_planner_turn_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
    user_input: Option<String>,
    selected_draft_node_id: Option<String>,
    product_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    let user_input =
        user_input.ok_or_else(|| AppError::Validation("missing planner user input".to_string()))?;
    submit_planner_turn(
        state.planner_service.clone(),
        &state,
        session_id,
        user_input,
        selected_draft_node_id,
        product_id,
    )
    .await
}

#[tauri::command]
pub async fn submit_planner_voice_turn_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
    transcript: Option<String>,
    user_input: Option<String>,
    selected_draft_node_id: Option<String>,
    product_id: Option<String>,
    expected_proposal_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    let transcript = transcript
        .or(user_input)
        .ok_or_else(|| AppError::Validation("missing planner voice transcript".to_string()))?;
    crate::services::planner_voice_turn::submit_planner_voice_turn_guarded(
        state.planner_service.clone(),
        &state,
        session_id,
        transcript,
        selected_draft_node_id,
        product_id,
        expected_proposal_id,
    )
    .await
}

#[tauri::command]
pub async fn confirm_planner_plan_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
    product_id: Option<String>,
    confirmation_kind: Option<String>,
    expected_proposal_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    crate::services::planner_text_turn::confirm_planner_turn(
        state.planner_service.clone(),
        &state,
        session_id,
        crate::services::planner_text_turn::planner_confirmation_input(
            confirmation_kind.as_deref(),
        )?,
        product_id,
        expected_proposal_id,
    )
    .await
}

#[tauri::command]
pub async fn stage_planner_catalog_node_command(
    state: State<'_, AppState>,
    session_id: String,
    product_id: String,
    node_type: String,
    node_id: String,
) -> Result<PlannerTurnResponse, AppError> {
    crate::services::planner_catalog_binding::stage_catalog_node(
        state.planner_service.clone(),
        &state.db,
        session_id,
        product_id,
        node_type,
        node_id,
    )
    .await
}

#[tauri::command]
pub async fn rename_planner_draft_node_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
    node_id: Option<String>,
    name: String,
) -> Result<PlannerTurnResponse, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    let node_id =
        node_id.ok_or_else(|| AppError::Validation("missing draft node id".to_string()))?;
    rename_planner_draft_node(
        state.planner_service.clone(),
        &state.db,
        session_id,
        node_id,
        name,
    )
    .await
}

#[tauri::command]
pub async fn add_planner_draft_child_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
    parent_node_id: Option<String>,
    child_type: Option<String>,
    name: String,
    summary: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    let parent_node_id = parent_node_id
        .ok_or_else(|| AppError::Validation("missing parent draft node id".to_string()))?;
    let child_type =
        child_type.ok_or_else(|| AppError::Validation("missing draft child type".to_string()))?;
    add_planner_draft_child(
        state.planner_service.clone(),
        &state.db,
        session_id,
        parent_node_id,
        child_type,
        name,
        summary,
    )
    .await
}

#[tauri::command]
pub async fn delete_planner_draft_node_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
    node_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    let node_id =
        node_id.ok_or_else(|| AppError::Validation("missing draft node id".to_string()))?;
    delete_planner_draft_node(
        state.planner_service.clone(),
        &state.db,
        session_id,
        node_id,
    )
    .await
}

#[tauri::command]
pub async fn analyze_repository_for_planner_command(
    state: State<'_, AppState>,
    session_id: Option<String>,
    repository_id: Option<String>,
    selected_draft_node_id: Option<String>,
    product_id: Option<String>,
) -> Result<PlannerTurnResponse, AppError> {
    let session_id =
        session_id.ok_or_else(|| AppError::Validation("missing planner session id".to_string()))?;
    let repository_id =
        repository_id.ok_or_else(|| AppError::Validation("missing repository id".to_string()))?;
    analyze_repository_for_planner(
        state.planner_service.clone(),
        &state.db,
        &state.artifact_base_path,
        session_id,
        repository_id,
        selected_draft_node_id,
        product_id,
    )
    .await
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod snapshot_packet_ipc_tests {
    use tauri::test::{mock_builder, mock_context, noop_assets, INVOKE_KEY};
    #[test]
    fn desktop_can_render_a_packet_without_a_session() {
        let app = mock_builder()
            .invoke_handler(tauri::generate_handler![
                super::render_planner_packet_snapshot_command
            ])
            .build(mock_context(noop_assets()))
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let snapshot = serde_json::json!({"title":"<Inventory>","generatedAt":"fixture","activeProductName":null,
            "currentProducts":[],"currentProductTrees":[],"currentWorkItems":[],"currentWorkItemsHasMore":false,
            "draftTreeNodes":[],"plan":null,"validation":{"score":0,"issues":[]},"selectedNode":null,"latestAssistantText":null});
        let result = tauri::test::get_ipc_response(
            &webview,
            tauri::webview::InvokeRequest {
                cmd: "render_planner_packet_snapshot_command".into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: tauri::ipc::InvokeBody::Json(serde_json::json!({"snapshot":snapshot})),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        )
        .unwrap()
        .deserialize::<serde_json::Value>()
        .unwrap();
        assert_eq!(result["filename"], "inventory-design-review-packet.html");
        assert!(result["html"]
            .as_str()
            .unwrap()
            .contains("&lt;Inventory&gt;"));
    }
}
