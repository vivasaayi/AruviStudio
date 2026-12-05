use crate::error::AppError;
use crate::services::workspace_provision::{
    create_local_workspace_for_scope, WorkspaceProvisionResult,
};
use crate::state::AppState;
use tauri::State;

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
