use super::{
    ApplySemanticTemplateCommand, CreateCapabilityCommand, CreateProductAreaCommand,
    UpdateCapabilityCommand, UpdateProductAreaCommand,
};

#[tauri::command]
pub async fn get_product_book_source(
    state: tauri::State<'_, crate::state::AppState>,
    product_id: String,
) -> Result<crate::persistence::product_book_repo::ProductBookSource, crate::error::AppError> {
    crate::persistence::product_book_repo::get_product_book_source(&state.db, &product_id).await
}

#[tauri::command]
pub async fn render_product_book(
    state: tauri::State<'_, crate::state::AppState>,
    product_id: String,
    format: crate::services::product_book_renderer::ProductBookFormat,
    render_mode: crate::services::product_book_renderer::ProductBookRenderMode,
    trim_preset: crate::services::product_book_renderer::ProductBookTrim,
    locale: Option<String>,
) -> Result<serde_json::Value, crate::error::AppError> {
    crate::services::product_book_renderer::render_product_book_for_product_with_locale(
        &state.db,
        &product_id,
        format,
        render_mode,
        trim_preset,
        locale,
    )
    .await
}
use crate::domain::product::{
    Capability, NodeKindConversionResult, ProductArea, ProductTree, ProductTreeSummary,
    SemanticTemplateApplicationResult,
};
use crate::error::AppError;
use crate::persistence::product_repo;
use crate::services::product_service;
use crate::state::AppState;
use tauri::State;
use tracing::{debug, error, info};

#[tauri::command]
pub async fn create_product_area(
    state: State<'_, AppState>,
    request: CreateProductAreaCommand,
) -> Result<ProductArea, AppError> {
    info!(product_id = %request.product_id, product_area_name = %request.name, "create_product_area requested");
    let id = uuid::Uuid::new_v4().to_string();
    let explanation = request.explanation.unwrap_or_default();
    let examples = request.examples.unwrap_or_default();
    let implementation_notes = request.implementation_notes.unwrap_or_default();
    let test_guidance = request.test_guidance.unwrap_or_default();
    let result = product_repo::create_product_area(
        &state.db,
        product_repo::CreateProductAreaInput {
            id: &id,
            product_id: &request.product_id,
            name: &request.name,
            description: &request.description,
            purpose: &request.purpose,
            node_kind: request.node_kind.as_deref(),
            explanation: &explanation,
            examples: &examples,
            implementation_notes: &implementation_notes,
            test_guidance: &test_guidance,
        },
    )
    .await;
    match &result {
        Ok(product_area) => {
            info!(product_area_id = %product_area.id, product_id = %product_area.product_id, "create_product_area succeeded")
        }
        Err(err) => {
            error!(product_area_id = %id, product_id = %request.product_id, error = %err, "create_product_area failed")
        }
    }
    result
}

#[tauri::command]
pub async fn list_product_areas(
    state: State<'_, AppState>,
    product_id: String,
) -> Result<Vec<ProductArea>, AppError> {
    product_repo::list_product_areas(&state.db, &product_id).await
}

#[tauri::command]
pub async fn update_product_area(
    state: State<'_, AppState>,
    request: UpdateProductAreaCommand,
) -> Result<ProductArea, AppError> {
    info!(product_area_id = %request.id, "update_product_area requested");
    debug!(product_area_id = %request.id, has_name = request.name.is_some(), has_description = request.description.is_some(), has_purpose = request.purpose.is_some(), has_node_kind = request.node_kind.is_some(), "update_product_area payload summary");
    let result = product_repo::update_product_area(
        &state.db,
        product_repo::UpdateProductAreaPatch {
            id: &request.id,
            name: request.name.as_deref(),
            description: request.description.as_deref(),
            purpose: request.purpose.as_deref(),
            node_kind: request.node_kind.as_deref(),
            explanation: request.explanation.as_deref(),
            examples: request.examples.as_deref(),
            implementation_notes: request.implementation_notes.as_deref(),
            test_guidance: request.test_guidance.as_deref(),
        },
    )
    .await;
    match &result {
        Ok(_) => info!(product_area_id = %request.id, "update_product_area succeeded"),
        Err(err) => {
            error!(product_area_id = %request.id, error = %err, "update_product_area failed")
        }
    }
    result
}

#[tauri::command]
pub async fn delete_product_area(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    product_repo::delete_product_area(&state.db, &id).await
}

#[tauri::command]
pub async fn reorder_product_areas(
    state: State<'_, AppState>,
    product_id: String,
    ordered_ids: Vec<String>,
) -> Result<(), AppError> {
    info!(product_id = %product_id, item_count = ordered_ids.len(), "reorder_product_areas requested");
    let result = product_repo::reorder_product_areas(&state.db, &product_id, &ordered_ids).await;
    match &result {
        Ok(_) => info!(product_id = %product_id, "reorder_product_areas succeeded"),
        Err(err) => error!(product_id = %product_id, error = %err, "reorder_product_areas failed"),
    }
    result
}

#[tauri::command]
pub async fn create_capability(
    state: State<'_, AppState>,
    request: CreateCapabilityCommand,
) -> Result<Capability, AppError> {
    info!(product_area_id = %request.product_area_id, parent_capability_id = ?request.parent_capability_id, capability_name = %request.name, "create_capability requested");
    let id = uuid::Uuid::new_v4().to_string();
    let explanation = request.explanation.unwrap_or_default();
    let examples = request.examples.unwrap_or_default();
    let implementation_notes = request.implementation_notes.unwrap_or_default();
    let test_guidance = request.test_guidance.unwrap_or_default();
    let result = product_repo::create_capability(
        &state.db,
        product_repo::CreateCapabilityInput {
            id: &id,
            product_area_id: &request.product_area_id,
            parent_capability_id: request.parent_capability_id.as_deref(),
            name: &request.name,
            description: &request.description,
            acceptance_criteria: &request.acceptance_criteria,
            priority: &request.priority,
            risk: &request.risk,
            technical_notes: &request.technical_notes,
            node_kind: request.node_kind.as_deref(),
            explanation: &explanation,
            examples: &examples,
            implementation_notes: &implementation_notes,
            test_guidance: &test_guidance,
        },
    )
    .await;
    match &result {
        Ok(capability) => {
            info!(capability_id = %capability.id, product_area_id = %capability.product_area_id, parent_capability_id = ?capability.parent_capability_id, "create_capability succeeded")
        }
        Err(err) => {
            error!(capability_id = %id, product_area_id = %request.product_area_id, parent_capability_id = ?request.parent_capability_id, error = %err, "create_capability failed")
        }
    }
    result
}

#[tauri::command]
pub async fn list_capabilities(
    state: State<'_, AppState>,
    product_area_id: String,
) -> Result<Vec<Capability>, AppError> {
    product_repo::list_capabilities(&state.db, &product_area_id).await
}

#[tauri::command]
pub async fn list_product_capabilities(
    state: State<'_, AppState>,
    product_id: String,
) -> Result<Vec<Capability>, AppError> {
    product_repo::list_product_capabilities(&state.db, &product_id).await
}

#[tauri::command]
pub async fn get_capability(
    state: State<'_, AppState>,
    id: String,
) -> Result<Capability, AppError> {
    product_repo::get_capability(&state.db, &id).await
}

#[tauri::command]
pub async fn update_capability(
    state: State<'_, AppState>,
    request: UpdateCapabilityCommand,
) -> Result<Capability, AppError> {
    info!(capability_id = %request.id, "update_capability requested");
    debug!(capability_id = %request.id, has_name = request.name.is_some(), has_description = request.description.is_some(), has_acceptance_criteria = request.acceptance_criteria.is_some(), has_priority = request.priority.is_some(), has_risk = request.risk.is_some(), has_technical_notes = request.technical_notes.is_some(), has_node_kind = request.node_kind.is_some(), "update_capability payload summary");
    let result = product_repo::update_capability(
        &state.db,
        product_repo::UpdateCapabilityPatch {
            id: &request.id,
            name: request.name.as_deref(),
            description: request.description.as_deref(),
            acceptance_criteria: request.acceptance_criteria.as_deref(),
            priority: request.priority.as_deref(),
            risk: request.risk.as_deref(),
            technical_notes: request.technical_notes.as_deref(),
            node_kind: request.node_kind.as_deref(),
            explanation: request.explanation.as_deref(),
            examples: request.examples.as_deref(),
            implementation_notes: request.implementation_notes.as_deref(),
            test_guidance: request.test_guidance.as_deref(),
        },
    )
    .await;
    match &result {
        Ok(_) => info!(capability_id = %request.id, "update_capability succeeded"),
        Err(err) => error!(capability_id = %request.id, error = %err, "update_capability failed"),
    }
    result
}

#[tauri::command]
pub async fn delete_capability(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    product_repo::delete_capability(&state.db, &id).await
}

#[tauri::command]
pub async fn reorder_capabilities(
    state: State<'_, AppState>,
    product_area_id: String,
    parent_capability_id: Option<String>,
    ordered_ids: Vec<String>,
) -> Result<(), AppError> {
    info!(product_area_id = %product_area_id, parent_capability_id = ?parent_capability_id, item_count = ordered_ids.len(), "reorder_capabilities requested");
    let result = product_repo::reorder_capabilities(
        &state.db,
        &product_area_id,
        parent_capability_id.as_deref(),
        &ordered_ids,
    )
    .await;
    match &result {
        Ok(_) => {
            info!(product_area_id = %product_area_id, parent_capability_id = ?parent_capability_id, "reorder_capabilities succeeded")
        }
        Err(err) => {
            error!(product_area_id = %product_area_id, parent_capability_id = ?parent_capability_id, error = %err, "reorder_capabilities failed")
        }
    }
    result
}

#[tauri::command]
pub async fn get_product_tree(
    state: State<'_, AppState>,
    product_id: String,
) -> Result<ProductTree, AppError> {
    debug!(product_id = %product_id, "get_product_tree requested");
    let result = product_repo::get_product_tree(&state.db, &product_id).await;
    if let Err(err) = &result {
        error!(product_id = %product_id, error = %err, "get_product_tree failed");
    }
    result
}

#[tauri::command]
pub async fn summarize_product_tree(
    state: State<'_, AppState>,
    product_id: String,
) -> Result<ProductTreeSummary, AppError> {
    product_repo::summarize_product_tree(&state.db, &product_id).await
}

#[tauri::command]
pub async fn apply_semantic_template(
    state: State<'_, AppState>,
    request: ApplySemanticTemplateCommand,
) -> Result<SemanticTemplateApplicationResult, AppError> {
    let product_area_id = request
        .product_area_id
        .ok_or_else(|| AppError::Validation("missing product_area id".to_string()))?;
    let template_kind = request
        .template_kind
        .ok_or_else(|| AppError::Validation("missing template kind".to_string()))?;
    product_service::apply_semantic_template(
        &state.db,
        product_service::ApplySemanticTemplateInput {
            product_area_id: &product_area_id,
            parent_capability_id: request.parent_capability_id.as_deref(),
            template_kind: &template_kind,
            name: &request.name,
            description: request.description.as_deref().unwrap_or_default(),
            priority: request.priority.as_deref(),
            risk: request.risk.as_deref(),
            explanation: request.explanation.as_deref().unwrap_or_default(),
            examples: request.examples.as_deref().unwrap_or_default(),
            implementation_notes: request.implementation_notes.as_deref().unwrap_or_default(),
            test_guidance: request.test_guidance.as_deref().unwrap_or_default(),
        },
    )
    .await
}

#[tauri::command]
pub async fn convert_capability_kind(
    state: State<'_, AppState>,
    id: String,
    node_kind: Option<String>,
    child_strategy: Option<String>,
) -> Result<NodeKindConversionResult, AppError> {
    let node_kind =
        node_kind.ok_or_else(|| AppError::Validation("missing node kind".to_string()))?;
    product_service::convert_capability_kind(&state.db, &id, &node_kind, child_strategy.as_deref())
        .await
}
